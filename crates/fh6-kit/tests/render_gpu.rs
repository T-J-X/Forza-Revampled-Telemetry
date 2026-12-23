//! GPU tests of the kit: every primitive, text, glass, bloom and blur render without validation
//! errors and put pixels where they should.
#![cfg(not(target_arch = "wasm32"))]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test helpers: a GPU setup or readback that fails should stop the test with its message"
)]

use fh6_core::config::{AppConfig, ScrimStyle};
use fh6_core::stencil::{GaugeShape, Stencil};
use fh6_core::{CarDatabase, FitView, ScrimFit};
use fh6_gpu::GpuContext;
use fh6_kit::color::srgb_to_linear;
use fh6_kit::images::{decode_png_mips, MipChain};
use fh6_kit::logo::{self, CarLogo, LogoIndex, LogoStyle};
use fh6_kit::math::{vec3, Mat4};
use fh6_kit::mesh::{MeshData, MeshDraw, MeshShading};
use fh6_kit::optics::Dispersion;
use fh6_kit::perspective::Camera25;
use fh6_kit::scrim::{draw_scrim, draw_scrim_with, draw_seat, pools, PlateLook, ScrimPlates, Seat, Stand};
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{
    deg, vec2, Affine, Align, Cap, Color, Environment, Glass, Glow, Gradient, ImagePaint, Kit, LayerOptions, Layout,
    Logo, LogoZone, OpticalGlass, Painter, Piece, Pool, Rect, Relight, SegmentedBar, Shadow, Shape, Stroke, TextStyle,
    TickRing, Tokens, VAlign, Vec2,
};

const W: u32 = 960;
const H: u32 = 540;

fn render(kit: &mut Kit, ctx: &GpuContext, draw: impl FnOnce(&mut Painter<'_>)) -> RgbaImage {
    render_named(kit, ctx, "frame", draw)
}

/// Renders and, when `FH6_KIT_DUMP` names a folder, saves `<name>.png` there for inspection.
fn render_named(kit: &mut Kit, ctx: &GpuContext, name: &str, draw: impl FnOnce(&mut Painter<'_>)) -> RgbaImage {
    let layout = Layout::centered(vec2(W as f32 * 0.5, H as f32 * 0.5), 0.5, (W, H));
    {
        let mut p = kit.begin_frame(&layout);
        draw(&mut p);
    }
    let target = Offscreen::new(&ctx.device, W, H);
    let mut encoder = ctx.device.create_command_encoder(&Default::default());
    let stats = kit.render(
        &ctx.device,
        &ctx.queue,
        &mut encoder,
        target.view(),
        OFFSCREEN_FORMAT,
        (W, H),
        1.0,
    );
    target.copy_out(&mut encoder);
    ctx.queue.submit(Some(encoder.finish()));
    let img = target.read(&ctx.device).expect("readback");
    assert!(!ctx.has_failed(), "wgpu reported a validation error");
    assert_eq!(stats.dropped, 0);
    if let Ok(dir) = std::env::var("FH6_KIT_DUMP") {
        let _ = img
            .over([24, 24, 28])
            .save_png(&std::path::Path::new(&dir).join(format!("{name}.png")));
    }
    img
}

fn setup() -> (GpuContext, Kit) {
    let ctx = GpuContext::headless().expect("a DX12 adapter or WARP");
    let kit = Kit::new(&ctx.device, &ctx.queue, Tokens::default()).expect("kit");
    (ctx, kit)
}

/// Pixel at local coordinates (layout scale 0.5 around the centre).
fn at(img: &RgbaImage, local: Vec2) -> [u8; 4] {
    let x = (W as f32 * 0.5 + local.x * 0.5) as u32;
    let y = (H as f32 * 0.5 + local.y * 0.5) as u32;
    img.pixel(x, y).unwrap_or([0; 4])
}

#[test]
fn shapes_render_where_expected() {
    let (ctx, mut kit) = setup();
    let pts = [
        vec2(-700.0, 300.0),
        vec2(-600.0, 200.0),
        vec2(-500.0, 300.0),
        vec2(-400.0, 200.0),
    ];
    let tri = [vec2(500.0, 200.0), vec2(700.0, 200.0), vec2(600.0, 350.0)];
    let img = render_named(&mut kit, &ctx, "shapes", |p| {
        let white = Color::WHITE;
        p.fill(
            &Shape::round_rect(Rect::from_xywh(-800.0, -400.0, 300.0, 200.0), 40.0),
            white,
        );
        p.fill(&Shape::circle(vec2(0.0, -300.0), 80.0), Color::rgb_u32(0xFF2D3A));
        p.fill(
            &Shape::arc(vec2(400.0, -300.0), 90.0, 20.0, deg(180.0), deg(180.0), Cap::Round),
            white,
        );
        p.fill(&Shape::needle(vec2(-200.0, 50.0), 0.0, 200.0, 20.0, 14.0, 3.0), white);
        p.fill(
            &Shape::Polyline {
                points: &pts,
                width: 12.0,
                closed: false,
            },
            white,
        );
        p.fill(&Shape::Polygon { points: &tri }, white);
        p.fill(
            &Shape::Ticks(TickRing::new(vec2(200.0, 150.0), 120.0, deg(135.0), deg(270.0), 28).major(3, 30.0, 6.0)),
            white,
        );
        p.fill(
            &Shape::Chevron {
                center: vec2(0.0, 300.0),
                size: vec2(60.0, 80.0),
                thickness: 10.0,
                angle: 0.0,
            },
            white,
        );
        p.fill(
            &Shape::Bar(SegmentedBar {
                rect: Rect::from_xywh(-300.0, 380.0, 600.0, 30.0),
                count: 10,
                gap: 8.0,
                lit: 4.5,
                radius: 4.0,
                unlit: Color::WHITE.with_alpha8(22),
                axis: fh6_kit::Axis::Horizontal,
            }),
            Color::rgb_u32(0x2BE37A),
        );
        p.fill(
            &Shape::SevenSeg {
                rect: Rect::from_xywh(-700.0, -100.0, 60.0, 100.0),
                thickness: 12.0,
                mask: fh6_kit::shape::seven_seg_mask('8'),
            },
            white,
        );
        p.stroke(&Shape::circle(vec2(0.0, -300.0), 100.0), white, Stroke::rim_px(1.0));
    });
    assert_eq!(at(&img, vec2(-650.0, -300.0))[3], 255, "rounded rect centre is opaque");
    assert_eq!(at(&img, vec2(-799.0, -399.0))[3], 0, "rounded corner is cut");
    let red = at(&img, vec2(0.0, -300.0));
    assert!(
        red[0] > 240 && red[1] < 80 && red[3] == 255,
        "circle is #FF2D3A, got {red:?}"
    );
    assert!(at(&img, vec2(400.0, -390.0))[3] > 200, "arc top (12 o'clock) is drawn");
    assert_eq!(at(&img, vec2(400.0, -210.0))[3], 0, "arc bottom half is not drawn");
    assert!(at(&img, vec2(-100.0, 50.0))[3] > 200, "needle body");
    assert!(at(&img, vec2(600.0, 250.0))[3] > 200, "polygon interior");
    assert!(at(&img, vec2(-280.0, 395.0))[1] > 150, "first bar segment lit green");
    let unlit = at(&img, vec2(270.0, 395.0));
    assert!(
        unlit[3] > 0 && unlit[3] < 60,
        "last bar segment unlit ghost, got {unlit:?}"
    );
    assert!(at(&img, vec2(-670.0, -95.0))[3] > 200, "seven-seg top segment");
    assert!(img.covered() > 10_000);
}

#[test]
fn gradients_and_text() {
    let (ctx, mut kit) = setup();
    let font = kit.fonts().role(fh6_kit::FontRole::Display);
    let img = render_named(&mut kit, &ctx, "text", |p| {
        let g = Gradient::linear(vec2(-600.0, 0.0), vec2(600.0, 0.0))
            .stop(0.0, Color::rgb_u32(0xFF0000))
            .stop(1.0, Color::rgb_u32(0x0000FF));
        p.fill(&Shape::rect(Rect::from_xywh(-600.0, -400.0, 1200.0, 100.0)), g);
        let style = TextStyle::new(font, 160.0).tabular();
        p.text(vec2(0.0, 100.0), "188", &style);
    });
    let left = at(&img, vec2(-580.0, -350.0));
    let right = at(&img, vec2(580.0, -350.0));
    assert!(left[0] > 200 && left[2] < 60, "left is red: {left:?}");
    assert!(right[2] > 200 && right[0] < 60, "right is blue: {right:?}");
    // The text "188" (cap 160 around y = 100) covers a good share of its box, and nothing above.
    let in_box = (0..60)
        .flat_map(|i| (0..30).map(move |j| vec2(-180.0 + i as f32 * 6.0, 30.0 + j as f32 * 5.0)))
        .filter(|v| at(&img, *v)[3] > 128)
        .count();
    assert!(in_box > 250, "glyph coverage in the text box: {in_box}");
    assert_eq!(at(&img, vec2(0.0, -100.0))[3], 0, "no text above the cap line");
}

#[test]
fn text_under_the_least_size_is_left_out_but_keeps_its_bounds() {
    let (ctx, mut kit) = setup();
    let font = kit.fonts().role(fh6_kit::FontRole::Display);
    let style = TextStyle::new(font, 160.0).tabular();
    // Cap 160 local units at layout scale 0.5 is 80 target pixels.
    let mut bounds = [Rect::from_xywh(0.0, 0.0, 0.0, 0.0); 3];
    let mut inked = [0usize; 3];
    for (i, least) in [0.0, 60.0, 100.0].into_iter().enumerate() {
        // Twice: the first frame queues the glyphs.
        let mut img = None;
        for _ in 0..2 {
            img = Some(render(&mut kit, &ctx, |p| {
                p.save();
                p.set_min_text_px(least);
                bounds[i] = p.text(vec2(0.0, 100.0), "188", &style);
                p.restore();
                // Restore lifts the limit again.
                p.text(vec2(0.0, -150.0), "1", &style);
            }));
        }
        let img = img.expect("rendered");
        inked[i] = (0..60)
            .flat_map(|x| (0..30).map(move |y| vec2(-180.0 + x as f32 * 6.0, 30.0 + y as f32 * 5.0)))
            .filter(|v| at(&img, *v)[3] > 128)
            .count();
        let after = (0..20)
            .flat_map(|x| (0..20).map(move |y| vec2(-60.0 + x as f32 * 6.0, -220.0 + y as f32 * 6.0)))
            .filter(|v| at(&img, *v)[3] > 128)
            .count();
        assert!(after > 20, "text after the restore draws (least {least}): {after}");
    }
    assert!(
        inked[0] > 250 && inked[1] > 250,
        "over the least size it draws: {inked:?}"
    );
    assert_eq!(inked[2], 0, "under it nothing draws");
    assert_eq!(bounds[0], bounds[2], "the bounds stay the same either way");
}

/// A letter's distance field ends 4 texels outside its strokes, and an added weight takes 2 of them.
/// Small on the screen, that end lies less than half a pixel out, was still covered, and the letter
/// stood in a grey box (T50Floodlit's labels, 2026-12-22).
#[test]
fn a_small_or_heavy_letter_does_not_light_its_box() {
    let (ctx, mut kit) = setup();
    let font = kit.fonts().role(fh6_kit::FontRole::Display);
    // Caps of 5 to 14 target pixels: ems of about 7 to 20.
    let caps = [10.0_f32, 14.0, 20.0, 28.0];
    let mut faults = Vec::new();
    for weight in [0.0, 1.0] {
        let mut style = TextStyle::new(font, 10.0)
            .paint(Color::WHITE)
            .align(Align::Left, VAlign::CapTop);
        style.weight = weight;
        let mut bounds = [Rect::from_xywh(0.0, 0.0, 0.0, 0.0); 4];
        // Twice: the first frame queues the glyphs.
        let mut img = None;
        for _ in 0..2 {
            img = Some(render(&mut kit, &ctx, |p| {
                for (i, cap) in caps.into_iter().enumerate() {
                    style.cap = cap;
                    bounds[i] = p.text(vec2(-300.0 + 160.0 * i as f32, 0.0), "L", &style);
                }
            }));
        }
        let img = img.expect("rendered");
        for (cap, b) in caps.into_iter().zip(bounds) {
            // Between the L's two arms, well clear of both; and on its stem.
            let clear = at(&img, vec2(b.min.x + 0.85 * b.width(), b.min.y + 0.2 * cap))[3];
            let stem = (0..8)
                .map(|x| at(&img, vec2(b.min.x + x as f32 * 0.1 * b.width(), b.min.y + 0.5 * cap))[3])
                .max();
            assert!(stem > Some(60), "cap {cap}, weight {weight}: the stem reads {stem:?}");
            if clear > 0 {
                faults.push(format!("cap {cap}, weight {weight}: {clear} of 255 beside the stem"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn glass_bloom_blur_and_effects() {
    let (ctx, mut kit) = setup();
    let img = render_named(&mut kit, &ctx, "glass", |p| {
        // Something behind the glass.
        p.fill(
            &Shape::rect(Rect::from_xywh(-500.0, -150.0, 1000.0, 60.0)),
            Color::rgb_u32(0x38BDF8),
        );
        p.layer(LayerOptions::glass(16.0), |p| {
            p.fill(
                &Shape::round_rect(Rect::from_xywh(-400.0, -300.0, 800.0, 400.0), 48.0),
                Glass::default(),
            );
        });
        p.layer(LayerOptions::bloom(), |p| {
            p.fill(&Shape::circle(vec2(0.0, 250.0), 30.0), Color::WHITE);
        });
        p.layer(LayerOptions::blurred(20.0), |p| {
            p.fill(&Shape::rect(Rect::from_xywh(500.0, 200.0, 100.0, 100.0)), Color::WHITE);
        });
        p.glow(
            &Shape::circle(vec2(-600.0, 250.0), 30.0),
            Color::rgb_u32(0xFF2D3A),
            Glow::new(20.0, 1.0),
        );
        p.shadow(
            &Shape::round_rect(Rect::from_xywh(-800.0, -400.0, 100.0, 100.0), 10.0),
            Shadow::new(vec2(10.0, 10.0), 12.0, Color::BLACK.with_alpha(0.8)),
        );
    });
    let glass_mid = at(&img, vec2(0.0, -280.0));
    assert!(glass_mid[3] > 20, "glass tint covers its interior: {glass_mid:?}");
    let rim = at(&img, vec2(0.0, -299.0));
    assert!(rim[0] > glass_mid[0], "the top rim is brighter than the interior");
    let halo = at(&img, vec2(0.0, 250.0 - 60.0));
    assert!(halo[0] > 0, "bloom spreads light beyond the circle: {halo:?}");
    let blurred_edge = at(&img, vec2(500.0 - 20.0, 250.0));
    assert!(blurred_edge[3] > 0, "blur spreads the layer: {blurred_edge:?}");
    assert!(at(&img, vec2(-600.0, 250.0 - 50.0))[0] > 0, "outer glow");
    assert!(at(&img, vec2(-690.0, -290.0))[3] > 0, "shadow offset beyond the shape");
}

/// The OSD draws its thumbnails without backdrops: their glass keeps its tint and its rim, and
/// what else is drawn into that layer stays as it is.
#[test]
fn glass_is_drawn_without_a_backdrop_too() {
    let (ctx, mut kit) = setup();
    let plate = Shape::round_rect(Rect::from_xywh(-400.0, -300.0, 800.0, 400.0), 48.0);
    let lens = [Piece::pill(Rect::from_xywh(-300.0, 150.0, 600.0, 160.0)).section(24.0, 30.0, 10.0)];
    let mut tinted = OpticalGlass::new(&Dispersion::SAPPHIRE);
    tinted.environment = Environment::Uniform;
    tinted.env_gain = [0.5; 3];
    let img = render_named(&mut kit, &ctx, "glass_without_backdrop", |p| {
        p.set_backdrops(false);
        p.layer(LayerOptions::glass(16.0), |p| {
            p.fill(&plate, Glass::default());
            p.fill(&Shape::circle(vec2(0.0, -100.0), 30.0), Color::WHITE);
        });
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &lens,
                    smooth: 0.0,
                },
                tinted,
            );
        });
    });
    let inside = at(&img, vec2(-200.0, -200.0));
    assert!(inside[3] > 20, "the plate keeps its tint: {inside:?}");
    let rim = at(&img, vec2(0.0, -299.0));
    assert!(rim[0] > inside[0], "and its bright top rim: {rim:?}");
    assert_eq!(at(&img, vec2(0.0, -100.0)), [255; 4], "a white dot on it");
    let glass = at(&img, vec2(0.0, 156.0));
    assert!(
        glass[0] > 0,
        "optical glass mirrors its surroundings at the rim: {glass:?}"
    );
}

#[test]
fn a_frame_that_starts_in_a_blurred_layer_shows_nothing_of_the_frame_before() {
    // A blurred layer is drawn into its own target. When it is the frame's first layer, putting it
    // on the scene is the first thing that touches the scene, so that pass has to clear it. It did
    // not, and the frame before stayed visible round the layer.
    let (ctx, mut kit) = setup();
    let layer = |p: &mut Painter<'_>| {
        p.layer(LayerOptions::blurred(20.0), |p| {
            p.fill(&Shape::rect(Rect::from_xywh(-50.0, -50.0, 100.0, 100.0)), Color::WHITE);
        });
    };
    let first = render_named(&mut kit, &ctx, "blur_first", layer);
    let _ = render_named(&mut kit, &ctx, "blur_red_frame", |p| {
        p.fill(
            &Shape::rect(Rect::from_xywh(-960.0, -540.0, 1920.0, 1080.0)),
            Color::rgb_u32(0xFF2D3A),
        );
    });
    let after = render_named(&mut kit, &ctx, "blur_after_red", layer);
    // The full frame also grew the kit's targets, so the same layer is filtered at other texture
    // coordinates and its soft edge may round to the next level. The red frame would be 255 off.
    let mut worst = 0u8;
    for y in 0..H {
        for x in 0..W {
            let (a, b) = (first.pixel(x, y).unwrap_or([0; 4]), after.pixel(x, y).unwrap_or([0; 4]));
            for (ca, cb) in a.iter().zip(b.iter()) {
                worst = worst.max(ca.abs_diff(*cb));
            }
        }
    }
    assert!(worst <= 2, "the frame before still shows: {worst} levels");
    assert!(at(&after, vec2(0.0, 0.0))[3] > 200, "the layer is drawn");
}

#[test]
fn a_blurred_layer_looks_the_same_when_far_draws_widen_the_work_rectangle() {
    // A blurred layer is blurred and composited only round what it drew, so a dot in the far
    // corner, which stretches the work rectangle over most of the target, changes nothing.
    let (ctx, mut kit) = setup();
    let layer = |p: &mut Painter<'_>| {
        p.layer(LayerOptions::blurred(20.0), |p| {
            p.fill(&Shape::rect(Rect::from_xywh(500.0, 200.0, 100.0, 100.0)), Color::WHITE);
        });
    };
    let alone = render_named(&mut kit, &ctx, "blur_alone", layer);
    let widened = render_named(&mut kit, &ctx, "blur_widened", |p| {
        p.fill(&Shape::circle(vec2(-850.0, -450.0), 10.0), Color::WHITE);
        layer(p);
    });
    let mut worst = 0u8;
    for y in 250..H {
        for x in 600..W {
            let (a, b) = (
                alone.pixel(x, y).unwrap_or([0; 4]),
                widened.pixel(x, y).unwrap_or([0; 4]),
            );
            for (ca, cb) in a.iter().zip(b.iter()) {
                worst = worst.max(ca.abs_diff(*cb));
            }
        }
    }
    assert!(worst <= 2, "the far dot changed the blurred layer by {worst}");
    assert!(
        at(&widened, vec2(500.0 - 20.0, 250.0))[3] > 0,
        "blur still spreads the layer"
    );
    assert!(at(&widened, vec2(-850.0, -450.0))[3] > 200, "the far dot is drawn");
}

#[test]
fn a_mesh_in_a_blurred_layer_spreads_the_bounds_as_a_shape_does() {
    // The renderer blurs and composites a layer only inside the bounds its draws recorded, so a
    // mesh has to record the same three sigma of spread a shape does.
    let (ctx, mut kit) = setup();
    let car = kit.upload_mesh(&ctx.device, &ctx.queue, &MeshData::car_proxy(4.6, 1.9, 1.3));
    let layout = Layout::centered(vec2(W as f32 * 0.5, H as f32 * 0.5), 0.5, (W, H));
    let viewport = Rect::from_xywh(-200.0, -100.0, 400.0, 200.0);
    let cam = Camera25::adas(900.0, 900.0, 0.0, 0.0);
    let car = MeshDraw {
        mesh: car,
        model: Mat4::translation(vec3(0.0, 0.0, 3.2)),
        view_proj: cam.view_proj(&viewport),
        eye: cam.eye,
        viewport,
        color: Color::WHITE,
        rim: Color::WHITE,
        light: vec3(0.3, 1.0, -0.4),
        shading: MeshShading::Matcap,
    };
    let mut bounds_in = |layer: LayerOptions| {
        {
            let mut p = kit.begin_frame(&layout);
            p.layer(layer, |p| p.mesh(&car));
        }
        kit.scene().bounds()
    };
    let plain = bounds_in(LayerOptions::default());
    let blurred = bounds_in(LayerOptions::blurred(20.0));
    // The viewport at this layout's half scale, round the centre of the target.
    assert_eq!(plain, Rect::from_xywh(380.0, 220.0, 200.0, 100.0));
    // Sigma 20 in local units is 10 px here: 30 px of spread on every side.
    assert_eq!(blurred, plain.expand(30.0));
}

/// Two pools that overlap a little, as `Kit::set_pools` takes them (target pixels).
const POOLS: [Pool; 2] = [
    Pool::Ellipse {
        center: Vec2 { x: 330.0, y: 220.0 },
        radii: Vec2 { x: 200.0, y: 125.0 },
        alpha: 0.45,
    },
    Pool::RoundRect {
        rect: Rect {
            min: Vec2 { x: 580.0, y: 95.0 },
            max: Vec2 { x: 830.0, y: 395.0 },
        },
        radius: 20.0,
        sigma: 30.0,
        alpha: 0.78,
    },
];

/// A pool under an arched lip (target pixels).
const ARCHED: Pool = Pool::Arched {
    rect: Rect {
        min: Vec2 { x: 250.0, y: 230.0 },
        max: Vec2 { x: 710.0, y: 430.0 },
    },
    radius: 40.0,
    rise: 70.0,
    sigma: 14.0,
    alpha: 0.9,
};

/// The same two pools drawn with the painter, in the test layout's local units (half scale
/// round the centre): a radial gradient on an ellipse and a shadow.
fn paint_pools(p: &mut Painter<'_>) {
    p.save();
    let world = p.current_transform();
    p.set_transform(
        Affine::scale_xy(400.0, 250.0)
            .then(&Affine::translate(vec2(-300.0, -100.0)))
            .then(&world),
    );
    p.fill(
        &Shape::circle(Vec2::ZERO, 1.0),
        Gradient::radial(Vec2::ZERO, 1.0)
            .stop(0.0, Color::BLACK.with_alpha(0.45))
            .stop(0.55, Color::BLACK.with_alpha(0.45 * 0.75))
            .stop(1.0, Color::BLACK.with_alpha(0.0)),
    );
    p.restore();
    p.shadow(
        &Shape::round_rect(Rect::from_xywh(200.0, -350.0, 500.0, 600.0), 40.0),
        Shadow {
            offset: Vec2::ZERO,
            sigma: 60.0,
            spread: 0.0,
            color: Color::BLACK.with_alpha(0.78),
        },
    );
}

/// The largest difference between two renders in any channel of any pixel, and where it is.
fn worst_difference(a: &RgbaImage, b: &RgbaImage) -> (u8, u32, u32) {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let mut worst = (0, 0, 0);
    for y in 0..a.height {
        for x in 0..a.width {
            let (pa, pb) = (a.pixel(x, y).unwrap_or([0; 4]), b.pixel(x, y).unwrap_or([0; 4]));
            let d = pa.iter().zip(&pb).map(|(u, v)| u.abs_diff(*v)).max().unwrap_or(0);
            if d > worst.0 {
                worst = (d, x, y);
            }
        }
    }
    worst
}

#[test]
fn pools_are_the_same_picture_as_painting_them_first() {
    // Opaque, translucent, glowing, blurred and glass content, over the pools and beside them.
    // Translucent light is encoded by the alpha under it and glass reads the alpha of what it
    // bends, so each of these would show a pool that was not truly the scene's first layer.
    let content = |p: &mut Painter<'_>| {
        p.fill(
            &Shape::rect(Rect::from_xywh(-700.0, -160.0, 1500.0, 70.0)),
            Color::rgb_u32(0x38BDF8).with_alpha(0.35),
        );
        p.fill(&Shape::circle(vec2(420.0, 60.0), 70.0), Color::WHITE);
        p.glow(
            &Shape::circle(vec2(-420.0, 120.0), 30.0),
            Color::rgb_u32(0xFF2D3A),
            Glow::new(24.0, 1.0),
        );
        p.layer(LayerOptions::blurred(12.0), |p| {
            p.fill(
                &Shape::rect(Rect::from_xywh(120.0, 150.0, 160.0, 60.0)),
                Color::WHITE.with_alpha(0.6),
            );
        });
        p.layer(LayerOptions::glass(8.0), |p| {
            p.fill(
                &Shape::round_rect(Rect::from_xywh(-560.0, -260.0, 1200.0, 240.0), 48.0),
                Glass::default(),
            );
        });
        // Bloom whose faint halo crosses the ellipse's edge but stays clear of the rectangle's:
        // a painted shadow stops three sigmas out, and faint light shows that edge (see
        // `a_faint_halo_does_not_show_where_a_pool_ends`).
        p.layer(LayerOptions::bloom(), |p| {
            p.fill(&Shape::circle(vec2(-600.0, 300.0), 24.0), Color::WHITE);
        });
    };
    let (ctx, mut kit) = setup();
    let painted = render_named(&mut kit, &ctx, "pools_painted", |p| {
        paint_pools(p);
        content(p);
    });
    kit.set_pools(&POOLS);
    let pooled = render_named(&mut kit, &ctx, "pools_set", content);
    let (worst, x, y) = worst_difference(&painted, &pooled);
    assert!(
        worst <= 2,
        "pools set on the kit differ from pools painted first by {worst} at ({x}, {y}): {:?} painted, {:?} set",
        painted.pixel(x, y),
        pooled.pixel(x, y)
    );
    // The pools are there: black at their core alpha, nothing where neither reaches.
    let core = pooled.pixel(760, 300).unwrap_or([0; 4]);
    assert_eq!(&core[..3], &[0, 0, 0], "a pool adds no colour: {core:?}");
    let want = (POOLS[1].alpha_at(vec2(760.5, 300.5)) * 255.0).round() as u8;
    assert!(want > 190, "deep inside the rectangle: {want}");
    assert!(
        core[3].abs_diff(want) <= 1,
        "{want} deep inside the rectangle: {core:?}"
    );
    assert_eq!(pooled.pixel(40, 500), Some([0; 4]), "clear outside every pool");

    // They stay until they are cleared, and an empty slice clears them.
    let again = render_named(&mut kit, &ctx, "pools_again", content);
    assert_eq!(
        worst_difference(&pooled, &again).0,
        0,
        "pools stay set from frame to frame"
    );
    kit.set_pools(&[]);
    let cleared = render_named(&mut kit, &ctx, "pools_cleared", content);
    assert_eq!(
        cleared.pixel(760, 300),
        Some([0; 4]),
        "a cleared pool leaves nothing behind"
    );
    // A kit that never had pools draws the same frame. Its work targets are smaller, so its
    // blur and bloom pyramids fall on other texels: the same picture within the usual 2.
    let bare = {
        let (ctx, mut fresh) = setup();
        render_named(&mut fresh, &ctx, "pools_never", content)
    };
    let (worst, x, y) = worst_difference(&cleared, &bare);
    assert!(worst <= 2, "cleared pools left {worst} behind at ({x}, {y})");
}

#[test]
fn a_faint_halo_does_not_show_where_a_pool_ends() {
    // The resolve encodes light up to the alpha under it as coverage, so an alpha of 0.001
    // holds back a bloom halo of 3/255 and the halo steps up where that alpha stops. A pool's
    // bounds reach far enough out that nothing is left to hold the halo back.
    let (ctx, mut kit) = setup();
    kit.set_pools(&POOLS[1..]);
    let edge = POOLS[1].bounds().min.x as u32;
    let img = render_named(&mut kit, &ctx, "pools_halo", |p| {
        p.layer(LayerOptions::bloom(), |p| {
            p.fill(&Shape::circle(vec2(-240.0, -50.0), 24.0), Color::WHITE);
        });
    });
    let mut lit = 0;
    for y in 150..340 {
        let (out, inside) = (
            img.pixel(edge - 1, y).unwrap_or([0; 4]),
            img.pixel(edge, y).unwrap_or([0; 4]),
        );
        lit += u32::from(out[0] >= 2);
        let step = out.iter().zip(&inside).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
        assert!(
            step <= 1,
            "the pool's bounds show at y {y}: {out:?} outside, {inside:?} inside"
        );
    }
    assert!(lit > 20, "the halo reaches the pool's edge ({lit} rows)");
}

#[test]
fn pools_show_under_an_empty_frame_and_match_their_formula() {
    let (ctx, mut kit) = setup();
    let mut check = |pools: &[Pool], name: &str| {
        kit.set_pools(pools);
        let img = render_named(&mut kit, &ctx, name, |_| {});
        let mut worst = 0u8;
        for y in (0..H).step_by(3) {
            for x in (0..W).step_by(3) {
                let centre = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let inside = pools.iter().any(|pool| pool.bounds().contains(centre));
                let want = if inside {
                    (Pool::combined_alpha(pools, centre) * 255.0).round() as u8
                } else {
                    0
                };
                let got = img.pixel(x, y).unwrap_or([0; 4]);
                assert_eq!(&got[..3], &[0, 0, 0], "{name}: pools are black at ({x}, {y})");
                worst = worst.max(got[3].abs_diff(want));
            }
        }
        assert!(worst <= 1, "{name}: the pool pass is off its formula by {worst}");
        img
    };
    check(&[ARCHED], "pool_arched");
    let img = check(&POOLS, "pools_alone");
    // Both pools reach this pixel: together they are darker than either alone.
    let both = vec2(520.5, 220.5);
    let (a, b) = (POOLS[0].alpha_at(both), POOLS[1].alpha_at(both));
    assert!(a > 0.02 && b > 0.01, "the test pools overlap here: {a} {b}");
    let got = f32::from(img.pixel(520, 220).unwrap_or([0; 4])[3]) / 255.0;
    assert!(
        (got - (a + b * (1.0 - a))).abs() < 0.006,
        "overlap: {got} against {a} and {b}"
    );
}

#[test]
fn warm_frames_do_not_grow_the_arena() {
    let (ctx, mut kit) = setup();
    let font = kit.fonts().role(fh6_kit::FontRole::Text);
    let draw = |p: &mut Painter<'_>| {
        for i in 0..200 {
            let a = i as f32 * 0.03;
            p.fill(&Shape::circle(Vec2::from_angle(a) * 300.0, 8.0), Color::WHITE);
        }
        p.number(vec2(0.0, 0.0), 118, 3, &TextStyle::new(font, 80.0), None);
    };
    render(&mut kit, &ctx, draw);
    let before = kit.scene().capacities();
    for _ in 0..5 {
        render(&mut kit, &ctx, draw);
    }
    assert_eq!(kit.scene().capacities(), before);
}

#[test]
fn recycled_upload_staging_draws_every_frame_exactly_like_write_buffer() {
    // Kit `a` hands its staging slots back after each submit (the live app's path), except on
    // frames 5 to 8: by frame 8 all three slots are out, so frames 8 and 9 fall back to
    // `Queue::write_buffer`, and frame 10 is a slot frame right after fallback frames. Kit `b`
    // never hands back, so from its fourth frame on it always falls back. Each frame moves the
    // shapes, so a slot that carried stale bytes would show as a difference.
    let (ctx, mut a) = setup();
    let mut b = Kit::new(&ctx.device, &ctx.queue, Tokens::default()).expect("kit");
    let font = a.fonts().role(fh6_kit::FontRole::Text);
    let mut previous: Option<RgbaImage> = None;
    for frame in 0..16u32 {
        let draw = |p: &mut Painter<'_>| {
            let shift = frame as f32 * 37.0;
            for i in 0..40 {
                let at = vec2(-700.0 + shift + i as f32 * 30.0, -200.0 + (i % 7) as f32 * 40.0);
                p.fill(&Shape::circle(at, 12.0), Color::rgb_u32(0x38BDF8));
            }
            p.number(
                vec2(0.0, 250.0),
                100 + i64::from(frame),
                3,
                &TextStyle::new(font, 80.0),
                None,
            );
        };
        let got = render(&mut a, &ctx, draw);
        if !(5..=8).contains(&frame) {
            a.frame_submitted();
        }
        let want = render(&mut b, &ctx, draw);
        assert!(got == want, "frame {frame}: the recycled upload drew something else");
        if let Some(prev) = &previous {
            assert!(prev != &got, "frame {frame} repeats the previous frame");
        }
        previous = Some(got);
    }
}

#[test]
fn dome_scrim_is_opaque_black_core_with_feather_and_void() {
    let (ctx, mut kit) = setup();
    // The image spans local +-960 x +-540, so this dome is the SCRIM_FIT shape at about 60%.
    let dome = fh6_kit::Dome {
        center: vec2(0.0, 0.0),
        semi_axes: vec2(400.0, 300.0),
        exponent_top: 2.6,
        exponent_bottom: 2.6,
        feather_top: 80.0,
        feather_side: 100.0,
        feather_bottom: 120.0,
        void_half_width: 60.0,
        void_top: 150.0,
        void_feather: 12.0,
    };
    let img = render_named(&mut kit, &ctx, "dome", |p| {
        p.fill(&Shape::Dome(dome), Color::BLACK);
    });
    let core = at(&img, vec2(0.0, 0.0));
    assert_eq!(core, [0, 0, 0, 255], "OLED core is pure black at alpha 255");
    assert_eq!(at(&img, vec2(330.0, 60.0))[3], 255, "still core near the sides");
    // Top edge at -300; half-way through the 80 feather is about half alpha.
    let mid = at(&img, vec2(0.0, -340.0))[3];
    assert!((90..=165).contains(&mid), "feather mid alpha {mid}");
    assert_eq!(at(&img, vec2(0.0, -390.0))[3], 0, "outside the feather");
    assert_eq!(at(&img, vec2(-900.0, 0.0))[3], 0, "A-pillar region clear");
    assert!(at(&img, vec2(0.0, 270.0))[3] < 8, "column void open");
    assert_eq!(at(&img, vec2(200.0, 250.0))[3], 255, "void is narrow");
    // Monotonic fall-off along the top (no banding steps back up beyond dither).
    let mut prev = 255i32;
    for i in 0..60 {
        let a = i32::from(at(&img, vec2(0.0, -296.0 - i as f32 * 2.0))[3]);
        assert!(a <= prev + 2, "alpha rises at step {i}: {prev} -> {a}");
        prev = a;
    }
}

/// A file loads once: the app builds a cluster again on every view or theme change, and the
/// second build must get the textures it already has, not a second upload of each file.
#[test]
fn a_file_loads_once_until_it_changes() {
    let (ctx, mut kit) = setup();
    let dir = std::env::temp_dir().join(format!("fh6-kit-load-once-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("tile.png");
    let image = |w: u32| RgbaImage {
        width: w,
        height: 2,
        pixels: vec![200; (w * 2 * 4) as usize],
    };
    image(2).save_png(&path).expect("write png");
    let first = kit
        .images_mut()
        .load_file(&ctx.device, &ctx.queue, &path, None)
        .expect("load");
    let count = kit.images().len();
    let again = kit
        .images_mut()
        .load_file(&ctx.device, &ctx.queue, &path, None)
        .expect("load again");
    assert_eq!(first, again, "the same file gives the same image");
    assert_eq!(kit.images().len(), count, "and uploads nothing new");
    // A changed file (here a different length) is read again.
    image(4).save_png(&path).expect("rewrite png");
    let changed = kit
        .images_mut()
        .load_file(&ctx.device, &ctx.queue, &path, None)
        .expect("load changed");
    assert_ne!(changed, first);
    assert_eq!(kit.images().size(changed), Some((4, 2)));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A relit image (the dash blocker's carbon) is one grey surface: each end of the key's swing and
/// the rest position show their own render, brightest in the middle of the pool of light.
#[test]
fn a_relit_image_follows_the_key_and_its_pool() {
    let (ctx, mut kit) = setup();
    let image = kit.images_mut().upload_rgba8(
        &ctx.device,
        &ctx.queue,
        4,
        4,
        &[200, 100, 50, 255].repeat(16),
        "three keys",
    );
    let plate = Rect::from_center_size(Vec2::ZERO, vec2(800.0, 400.0));
    let mut shown = |swing: f32, ambient: f32, pool: f32| {
        let light = Relight {
            swing,
            center: Vec2::ZERO,
            half: vec2(200.0, 100.0),
            ambient,
            pool,
            veil: 0.0,
        };
        render(&mut kit, &ctx, |p| {
            p.fill(&Shape::rect(plate), ImagePaint::new(image, plate).relight(light));
        })
    };
    for (swing, level) in [(-1.0, 200_u8), (0.0, 100), (1.0, 50)] {
        let px = at(&shown(swing, 1.0, 0.0), vec2(300.0, 100.0));
        assert!(px[..3].iter().all(|v| v.abs_diff(level) <= 1), "key at {swing}: {px:?}");
        assert_eq!(px[3], 255);
    }
    // A quarter of the light away from the pool: 100 of 255 falls to 50 (sRGB).
    let lit = shown(0.0, 0.25, 0.75);
    let (middle, corner) = (at(&lit, Vec2::ZERO)[1], at(&lit, vec2(390.0, 190.0))[1]);
    assert!(middle.abs_diff(100) <= 1, "the middle of the pool: {middle}");
    assert!(corner.abs_diff(50) <= 1, "away from it: {corner}");
}

/// What a dash stands on in the car's binnacle: black glass (off pixels) whose ground edge is
/// bright towards the key and dark away from it, and, round a dash's own case, a dark gap.
#[test]
fn a_dash_stands_on_black_glass_or_in_the_shadow_of_its_case() {
    let (ctx, mut kit) = setup();
    let carbon = Rect::from_center_size(Vec2::ZERO, vec2(1900.0, 1060.0));
    let mut shown = |name: &str, stand: Stand, swing: f32| {
        // Two local units per 4K px, so the 3 px edge covers 3 px of this small target.
        let seat = Seat { stand, px: 2.0 };
        render_named(&mut kit, &ctx, name, |p| {
            p.fill(&Shape::rect(carbon), Color::linear(0.2, 0.2, 0.2, 1.0));
            draw_seat(p, &seat, PlateLook::DEFAULT.swung(swing));
        })
    };
    let marks = Rect::from_points(vec2(-400.0, -150.0), vec2(400.0, 150.0));
    let pane = shown("seat_pane", Stand::Pane(marks), 0.0);
    assert_eq!(at(&pane, Vec2::ZERO), [0, 0, 0, 255], "an off pixel");
    // The middle of the edge on each side: 24 units outside the marks, 6 wide.
    let edge = |img: &RgbaImage, x: f32, y: f32| at(img, vec2(x, y))[1];
    let (top, foot) = (edge(&pane, -200.0, -171.0), edge(&pane, 200.0, 171.0));
    let (left, right) = (edge(&pane, -421.0, -60.0), edge(&pane, 421.0, 60.0));
    assert!(top > 2 * foot && left > 2 * right, "{top} {foot}, {left} {right}");
    assert!((60..=125).contains(&top) && foot <= 60, "{top} {foot}");
    let grey = at(&pane, vec2(-800.0, -400.0))[1];
    let shade = edge(&pane, 0.0, 178.0);
    assert!(shade + 30 < grey, "its shadow on the carbon: {shade} of {grey}");
    // The key's swing moves the light along the edge.
    let (l, r) = (
        shown("seat_left", Stand::Pane(marks), -1.0),
        shown("seat_right", Stand::Pane(marks), 1.0),
    );
    assert!(edge(&l, -421.0, 60.0) > edge(&r, -421.0, 60.0), "from the left");
    assert!(edge(&r, 200.0, -171.0) > edge(&l, 200.0, -171.0), "from the top");

    const DIALS: [(Vec2, f32); 2] = [(vec2(-250.0, 0.0), 200.0), (vec2(250.0, 0.0), 200.0)];
    let dials = shown("seat_dials", Stand::Dials(&DIALS), 0.0);
    for (centre, _) in DIALS {
        assert_eq!(at(&dials, centre), [0, 0, 0, 255], "each dial on glass");
    }
    assert_eq!(at(&dials, vec2(-460.0, -210.0))[1], grey, "none in the corners");

    let case = shown("seat_case", Stand::Case(Shape::round_rect(marks, 40.0)), 0.0);
    let (gap, near) = (edge(&case, 0.0, 152.0), edge(&case, 0.0, 170.0));
    assert!(gap < 40 && gap < near && near < grey, "{gap} {near} {grey}");
}

/// The plate, the glass and the edges are drawn only where they show: what a dash's glass or case
/// hides is left out, and the picture is the one that drawing all of it gives.
#[test]
fn the_carbon_a_dash_hides_is_left_out_without_a_trace() {
    let (ctx, mut kit) = setup();
    // Another value in every texel, so a seam between two strips or a shifted tile would show.
    let grain: Vec<u8> = (0..64 * 64_u32)
        .flat_map(|i| {
            let v = (i.wrapping_mul(2_654_435_761) >> 24) as u8;
            [v, v / 2, v / 3, 255]
        })
        .collect();
    let images = kit.images_mut();
    let frosted = Some(images.upload_rgba8(&ctx.device, &ctx.queue, 64, 64, &grain, "grain"));
    images.set_scrim_plates(ScrimPlates {
        frosted,
        ..ScrimPlates::default()
    });
    // A wide plate under an arched lip, in the pixels of this small target.
    let cfg = AppConfig {
        oem_dash_style: ScrimStyle::CarbonFrosted,
        oem_dash_opaque_pct: 100,
        ..AppConfig::default()
    };
    let (half, rise, w) = (364.0_f32, 30.0, 16.0);
    let r = (half * half + rise * rise) / (2.0 * rise);
    let fit = ScrimFit {
        stencil: Stencil::from_shapes(&[
            GaugeShape::round_rect(480.0 - half - w, 80.0, 480.0 + half + w, 470.0, w),
            GaugeShape::Arch {
                cx: 480.0,
                cy: 80.0 + w - rise + r,
                r,
                w,
                a: (half / r).asin(),
            },
        ]),
        cluster_origin: (480.0, 270.0),
        cluster_scale: 0.5,
        ..ScrimFit::from_config(&cfg, FitView::Cockpit)
    };
    const DIALS: [(Vec2, f32); 3] = [
        (vec2(-420.0, 20.0), 130.0),
        (vec2(0.0, 0.0), 220.0),
        (vec2(420.0, 20.0), 130.0),
    ];
    const FACE: [Vec2; 6] = [
        vec2(-420.0, -200.0),
        vec2(420.0, -200.0),
        vec2(560.0, -80.0),
        vec2(500.0, 230.0),
        vec2(-500.0, 230.0),
        vec2(-560.0, -80.0),
    ];
    let marks = Rect::from_points(vec2(-560.3, -200.7), vec2(560.9, 230.1));
    let stands = [
        ("pane", Stand::Pane(marks)),
        ("dials", Stand::Dials(&DIALS)),
        ("case", Stand::Case(Shape::round_rect(marks, 60.0))),
        ("face", Stand::Case(Shape::Polygon { points: &FACE })),
    ];
    let look = PlateLook::DEFAULT.swung(0.4);
    let styles = [ScrimStyle::CarbonFrosted, ScrimStyle::CarbonShadow];
    for ((name, stand), style) in stands.into_iter().flat_map(|s| styles.map(|style| (s, style))) {
        let seat = Seat { stand, px: 2.0 };
        let fit = ScrimFit { style, ..fit };
        let mut shown = |whole: bool| {
            render_named(&mut kit, &ctx, &format!("hidden_{name}_{style}_{whole}"), |p| {
                if whole {
                    // Under the slightest turn nothing is cut into strips.
                    p.transform(&Affine::rotate(1e-9));
                }
                draw_scrim_with(p, &fit, look, (!whole).then_some(&seat));
                draw_seat(p, &seat, look);
                if let Stand::Case(case) = &seat.stand {
                    p.fill(case, Color::linear(0.05, 0.05, 0.05, 1.0));
                }
            })
        };
        let (strips, whole) = (shown(false), shown(true));
        let off = strips.pixels.iter().zip(&whole.pixels).map(|(a, b)| a.abs_diff(*b));
        assert!(off.max() <= Some(1), "{name} on {style}: a pixel changed");
        assert!(at(&strips, vec2(-700.0, 150.0))[1] > 0, "{name}: carbon beside it");
    }
}

/// One outline in five materials: every plate style hides all of it, only carbon gives light, and
/// only a shadow reaches past it.
#[test]
fn each_plate_style_hides_its_outline_and_only_a_shadow_reaches_past_it() {
    let (ctx, mut kit) = setup();
    // 600 x 300 target pixels round the middle of this small target.
    let outline = Stencil::from_shapes(&[GaugeShape::round_rect(180.0, 120.0, 780.0, 420.0, 16.0)]);
    let layout = Layout::centered(vec2(480.0, 270.0), 0.5, (W, H));
    // How much of the cabin is hidden 8, 30 and 60 px below the foot (of 255).
    let none = [0..=0, 0..=0, 0..=0];
    let styles = [
        (ScrimStyle::CarbonGloss, none.clone()),
        (ScrimStyle::CarbonFrosted, none.clone()),
        (ScrimStyle::CarbonShadow, [60..=110, 10..=40, 0..=3]),
        (ScrimStyle::BlackOled, none),
        (ScrimStyle::SoftShadow, [240..=254, 170..=205, 15..=40]),
    ];
    for (style, below) in styles {
        let cfg = AppConfig {
            oem_dash_style: style,
            oem_dash_opaque_pct: 100,
            ..AppConfig::default()
        };
        let fit = ScrimFit {
            stencil: outline,
            cluster_origin: (480.0, 270.0),
            cluster_scale: 0.5,
            ..ScrimFit::from_config(&cfg, FitView::Cockpit)
        };
        kit.set_pools(pools(&fit, &layout, 0.0).as_slice());
        let img = render_named(&mut kit, &ctx, &format!("style_{style}"), |p| draw_scrim(p, &fit));
        for (x, y) in [
            (-290.0, -130.0),
            (0.0, -145.0),
            (290.0, 130.0),
            (0.0, 145.0),
            (0.0, 0.0),
        ] {
            let [r, g, b, a] = at(&img, vec2(x, y) * 2.0);
            assert!(a >= 252, "{style}: ({x}, {y}) is {a} covered");
            if !style.is_carbon() {
                assert_eq!([r, g, b], [0; 3], "{style}: an off pixel");
            }
        }
        assert_eq!(at(&img, Vec2::ZERO)[1] > 0, style.is_carbon(), "{style}'s own light");
        for (past, hidden) in [8.0, 30.0, 60.0].into_iter().zip(below) {
            let [r, g, b, a] = at(&img, vec2(0.0, 2.0 * (150.0 + past)));
            assert!(hidden.contains(&a), "{style}, {past} px below: {a}, not {hidden:?}");
            assert_eq!([r, g, b], [0; 3], "{style}: only shade {past} px below");
        }
    }
    kit.set_pools(&[]);
}

/// A solid plate is a board seen from above: its top wall shows over the face and nowhere else, and
/// no light of the cabin comes through where two parts of its edge meet.
#[test]
fn a_solid_plate_shows_its_thickness_along_the_top_and_leaks_no_light() {
    let (ctx, mut kit) = setup();
    // An arched top, so its edge crosses the pixels at every height.
    let (half, rise, w) = (284.0_f32, 30.0, 16.0);
    let r = (half * half + rise * rise) / (2.0 * rise);
    let stencil = Stencil::from_shapes(&[
        GaugeShape::round_rect(480.0 - half - w, 120.0, 480.0 + half + w, 420.0, w),
        GaugeShape::Arch {
            cx: 480.0,
            cy: 120.0 + w - rise + r,
            r,
            w,
            a: (half / r).asin(),
        },
    ]);
    for style in ScrimStyle::ALL.into_iter().filter(|style| style.is_carbon()) {
        for pct in [100, 80] {
            let cfg = AppConfig {
                oem_dash_style: style,
                oem_dash_opaque_pct: pct,
                ..AppConfig::default()
            };
            let fit = ScrimFit {
                stencil,
                cluster_origin: (480.0, 270.0),
                cluster_scale: 0.5,
                ..ScrimFit::from_config(&cfg, FitView::Cockpit)
            };
            // The flat face: every part of it has the same light.
            let look = PlateLook::DEFAULT.with_lip_shadow(0.0);
            let img = render_named(&mut kit, &ctx, &format!("edge_{style}_{pct}"), |p| {
                draw_scrim_with(p, &fit, look, None);
            });
            let px = |x: u32, y: u32| {
                let i = ((y * W + x) * 4) as usize;
                [img.pixels[i], img.pixels[i + 3]]
            };
            // The top of the face in the middle column is at y 90, its foot at 420.
            let [face, _] = px(480, 270);
            let ([wall, over], [_, clear]) = (px(480, 87), px(480, 78));
            // Over the outline there is nothing, or the soft shadow of the style that has one.
            let most = if style == ScrimStyle::CarbonShadow { 60 } else { 0 };
            assert!(clear <= most, "{style} at {pct}%: {clear} over the outline");
            assert_eq!(
                wall > face + 10,
                pct == 100,
                "{style} at {pct}%: wall {wall}, face {face}"
            );
            assert_eq!(over == 255, pct == 100, "{style} at {pct}%: {over} of the cabin hidden");
            // The dark gap, not a wall, beside it and below it.
            for (x, y) in [(177, 270), (782, 270), (480, 422)] {
                let [light, hidden] = px(x, y);
                assert!(
                    light == 0 && hidden > 150,
                    "{style} at {pct}%: {light}, {hidden} at ({x}, {y})"
                );
            }
            if pct == 100 {
                // From outside to the middle on all four sides, past the end of the wall too.
                let least = |line: &mut dyn Iterator<Item = u8>| line.skip_while(|a| *a < 225).min();
                for x in 200..760 {
                    let (down, up) = (
                        least(&mut (60..270).map(|y| px(x, y)[1])),
                        least(&mut (270..440).rev().map(|y| px(x, y)[1])),
                    );
                    assert!(
                        down.min(up) >= Some(225),
                        "{style}: light comes through in column {x}: {down:?}, {up:?}"
                    );
                }
                // The gap beside the plate shows no spot where the wall ends.
                let step = (136..400).map(|y| px(177, y)[1].abs_diff(px(177, y + 1)[1])).max();
                assert!(step <= Some(1), "{style}: a step of {step:?} in the gap");
                for y in 110..400 {
                    let (left, right) = (
                        least(&mut (160..480).map(|x| px(x, y)[1])),
                        least(&mut (480..800).rev().map(|x| px(x, y)[1])),
                    );
                    assert!(
                        left.min(right) >= Some(225),
                        "{style}: light comes through in row {y}: {left:?}, {right:?}"
                    );
                }
            }
        }
    }
}

/// A dark cabin takes all of the plate down with it: its edge and its top wall, not the face alone.
#[test]
fn a_dark_cabin_dims_the_edge_with_the_face() {
    let (ctx, mut kit) = setup();
    let cfg = AppConfig {
        oem_dash_style: ScrimStyle::CarbonFrosted,
        oem_dash_opaque_pct: 100,
        ..AppConfig::default()
    };
    let fit = ScrimFit {
        stencil: Stencil::from_shapes(&[GaugeShape::round_rect(180.0, 120.0, 780.0, 420.0, 16.0)]),
        cluster_origin: (480.0, 270.0),
        cluster_scale: 0.5,
        ..ScrimFit::from_config(&cfg, FitView::Cockpit)
    };
    // The brightest pixel of each part in a column left of the middle: the wall, the edge, the face.
    let mut parts = |cowl_luma: f32| {
        let img = render_named(&mut kit, &ctx, &format!("cabin_{cowl_luma}"), |p| {
            draw_scrim_with(
                p,
                &ScrimFit { cowl_luma, ..fit },
                PlateLook::DEFAULT.with_lip_shadow(0.0),
                None,
            );
        });
        [115..119, 120..124, 260..280].map(|rows| rows.map(|y| img.pixels[((y * W + 300) * 4) as usize]).max())
    };
    let (day, night) = (parts(0.0), parts(0.002));
    for (name, (day, night)) in ["wall", "edge", "face"].into_iter().zip(day.into_iter().zip(night)) {
        assert!(
            night > Some(0) && night < day,
            "{name}: {night:?} by night, {day:?} by day"
        );
    }
}

/// The brand logo path the app takes on a car change: the index names the car's brand, its dial
/// is decoded without a device (the app does that on its worker thread) and uploaded from 512 px
/// down, and the logo zone draws that image instead of the wordmark.
#[test]
fn a_cars_brand_logo_decodes_uploads_and_draws() {
    let (ctx, mut kit) = setup();
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let index = LogoIndex::load(&assets).expect("assets/logos/logos.json");
    let cars = CarDatabase::load(assets.join("car_brands/car_brands.json")).expect("car_brands.json");
    // The 2021 Porsche 911 GT3, and the 2019 911 (992) of the same brand.
    let porsche = index.car_brand(&cars, 3667).logo.expect("the GT3 has a brand logo");
    assert_eq!(index.car_brand(&cars, 3123).logo, Some(porsche), "one brand");
    let chain = index.decode_dial(porsche).expect("the dial decodes");
    let image = kit
        .images_mut()
        .upload_mips(&ctx.device, &ctx.queue, &chain, "PORSCHE")
        .expect("the dial uploads");
    let size = kit.images().size(image).expect("a loaded image has a size");
    assert_eq!(size, chain.size());
    assert!(size.0.max(size.1) <= logo::DIAL_TEXTURE_SIDE, "dial size {size:?}");
    let source = kit.images().source_size(image).expect("and its picture's size");
    assert_eq!(source, chain.source_size(), "the dial file's size, for the layout");
    assert_eq!(
        kit.images().mip_count(image) as usize,
        chain.len(),
        "every level down to 1 x 1"
    );

    let zone = Rect::from_center_size(vec2(0.0, 0.0), vec2(600.0, 200.0));
    let style = LogoStyle::new(kit.font_choice(None).wide);
    let shown = Logo {
        image: Some(image),
        brand_name: "Porsche".into(),
        custom_name: "TJX".into(),
        loading: false,
        zone: LogoZone::Brand,
    };
    let mut used = Rect::from_center_size(vec2(0.0, 0.0), Vec2::ZERO);
    let img = render_named(&mut kit, &ctx, "brand_logo", |p| {
        used = logo::draw(p, zone, &shown, &style);
    });
    assert_eq!(used, logo::fit(zone, source), "the image path, not the wordmark");
    let lit = (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| img.pixel(x, y).is_some_and(|px| px[3] > 128))
        .count();
    assert!(lit > 500, "the logo puts pixels on screen ({lit})");
}

/// A PNG of 64 x 32 px, its left half `left` and its right half `right` (sRGB, opaque).
fn two_colours(left: [u8; 3], right: [u8; 3]) -> Vec<u8> {
    let mut texels = Vec::new();
    for i in 0..64 * 32 {
        let [r, g, b] = if i % 64 < 32 { left } else { right };
        texels.extend([r, g, b, 255]);
    }
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 64, 32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&texels).expect("the texels");
    writer.finish().expect("the end");
    bytes
}

/// A picture that keeps its own colour (TJX's pearl logo) takes from the ink it stands in for
/// only its light, never its colour: three times the ink's, at most 0.75 (Lead · Design,
/// 2026-12-22: any darker the pearl turns to silver, any lighter it beats the figures). So it
/// goes down with its ink, and a dark ink (the shadow of an engraved logo) stays dark at the
/// opacity it has. Any other picture is painted with the ink.
#[test]
fn a_picture_in_its_own_colour_takes_only_the_light_of_the_ink() {
    let (ctx, mut kit) = setup();
    let (pink, blue) = ([250, 200, 222], [198, 220, 250]);
    let chain = decode_png_mips(&two_colours(pink, blue), u32::MAX).expect("the picture decodes");
    let mut upload = |chain: &MipChain| {
        kit.images_mut()
            .upload_mips(&ctx.device, &ctx.queue, chain, "two colours")
            .expect("the picture uploads")
    };
    let theirs = upload(&chain);
    let ours = upload(&chain.clone().in_own_colour());
    assert!(kit.images().keeps_colour(ours) && !kit.images().keeps_colour(theirs));
    let zone = Rect::from_center_size(Vec2::ZERO, vec2(400.0, 200.0));
    // The linear light of the two halves and the opacity, for a picture painted with `ink`. The
    // target holds encoded colour times opacity, so the opacity comes out before the decoding.
    let mut painted = |image, ink: Color| {
        let img = render(&mut kit, &ctx, |p| {
            p.fill(&Shape::rect(zone), ImagePaint::new(image, zone).tint(ink));
        });
        [-100.0, 100.0].map(|x| {
            let [r, g, b, a] = at(&img, vec2(x, 0.0)).map(|v| f32::from(v) / 255.0);
            ([r, g, b].map(|v| srgb_to_linear((v / a.max(1e-3)).min(1.0))), a)
        })
    };
    let own = [pink, blue].map(|c| c.map(|v| srgb_to_linear(f32::from(v) / 255.0)));
    let mut check = |ink: Color, light: f32, alpha: f32| {
        for (half, colour) in painted(ours, ink).iter().zip(own) {
            assert!((half.1 - alpha).abs() < 0.01, "{ink}: opacity {} for {alpha}", half.1);
            for (seen, texel) in half.0.iter().zip(colour) {
                let want = texel * light;
                assert!((seen - want).abs() < 0.02, "{ink}: {seen} for {want} ({:?})", half.0);
            }
        }
    };
    check(Color::WHITE, 0.75, 1.0);
    check(Color::linear(0.19, 0.19, 0.19, 1.0), 0.57, 1.0);
    check(Color::linear(0.05, 0.05, 0.05, 1.0), 0.15, 1.0);
    // An orange as light as the 0.19 grey: the same picture.
    let orange = Color::linear(1.0, 0.25, 0.0, 1.0);
    check(orange.intensity(0.19 / orange.luminance()), 0.57, 1.0);
    // An ink that is dim by its opacity (the labels' white at 0.47): what the picture may not
    // have in light it gets in opacity, so on the overlay's clear pixels, where the desktop blends
    // the encoded colour, it still shows three times what a maker's logo shows there.
    check(Color::WHITE.with_alpha(0.5), 0.75, 0.934);
    check(Color::linear(0.1, 0.1, 0.1, 0.5), 0.3, 0.5);
    check(Color::BLACK.with_alpha(0.8), 0.0, 0.8);
    // A maker's logo is painted with the ink: no blue in an orange.
    for (light, _) in painted(theirs, orange) {
        assert!(light[0] > 0.5 && light[2] < 0.01, "the ink's colour: {light:?}");
    }
}

/// A dash can hold TJX's logo to less light than 0.75 (`LogoStyle::own_light`): one with a
/// Face light does in Dark, where every still part stays at 0.195 or under. A car's logo has its
/// ink there, whatever that field says. The light is the one on screen: an ink that is dim by its
/// opacity (the labels') gives the same as an opaque grey that shows as much.
#[test]
fn a_dash_can_hold_a_logo_in_its_own_colour_to_less_light() {
    let (ctx, mut kit) = setup();
    let white = decode_png_mips(&two_colours([255; 3], [255; 3]), u32::MAX).expect("the picture decodes");
    let mut upload = |chain: &MipChain| {
        kit.images_mut()
            .upload_mips(&ctx.device, &ctx.queue, chain, "white")
            .expect("the picture uploads")
    };
    let theirs = upload(&white);
    let ours = upload(&white.clone().in_own_colour());
    let zone = Rect::from_center_size(Vec2::ZERO, vec2(400.0, 200.0));
    let base = LogoStyle::new(kit.font_choice(None).wide);
    let grey = |light: f32| Color::linear(light, light, light, 1.0);
    let label = Color::WHITE.with_alpha(0.47);
    let mut light = |image, ink: Color, own_light: f32| {
        let logo = Logo {
            image: Some(image),
            ..Logo::default()
        };
        let style = LogoStyle {
            tint: ink,
            own_light,
            ..base
        };
        let img = render(&mut kit, &ctx, |p| {
            logo::draw(p, zone, &logo, &style);
        });
        srgb_to_linear(f32::from(at(&img, Vec2::ZERO)[1]) / 255.0)
    };
    for (image, ink, own_light, want) in [
        (ours, grey(0.19), base.own_light, 0.57),
        (ours, grey(0.19), 0.195, 0.195),
        (ours, grey(0.02), 0.195, 0.06),
        (theirs, grey(0.6), 0.195, 0.6),
        (theirs, label, base.own_light, 0.187),
        (ours, label, base.own_light, 0.561),
        (ours, label, 0.195, 0.195),
    ] {
        let seen = light(image, ink, own_light);
        assert!(
            (seen - want).abs() < 0.012,
            "ink {ink}, at most {own_light}: {seen} for {want}"
        );
    }
    assert_eq!(base.own_light, 0.75);
}

/// The logo zone in each `LogoZone`: Brand draws the dial alone; Name draws the custom name and
/// never the dial; Both draws the dial in the top part of the zone and the name on a line under
/// it, all inside the zone. An empty custom name falls back to the brand in Name and Both, and a
/// loading logo draws nothing in any of them. Set `FH6_KIT_DUMP` to see the renders.
#[test]
fn the_logo_zone_draws_the_brand_the_name_or_both() {
    let (ctx, mut kit) = setup();
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let index = LogoIndex::load(&assets).expect("assets/logos/logos.json");
    let cars = CarDatabase::load(assets.join("car_brands/car_brands.json")).expect("car_brands.json");
    let porsche = index.car_brand(&cars, 3667).logo.expect("the GT3 has a brand logo");
    let image = index
        .load_dial(kit.images_mut(), &ctx.device, &ctx.queue, porsche)
        .expect("the dial loads");
    let source = kit.images().source_size(image).expect("its picture's size");
    let style = LogoStyle::new(kit.font_choice(None).wide);
    let logo_in = |zone: LogoZone, custom: &str| Logo {
        image: Some(image),
        brand_name: "Porsche".into(),
        custom_name: custom.into(),
        loading: false,
        zone,
    };
    // Liquid Glass's wide 240 x 48 zone and a squarer one, in local units.
    for (w, h) in [(480.0_f32, 96.0_f32), (300.0, 200.0)] {
        let zone = Rect::from_center_size(vec2(0.0, 0.0), vec2(w, h));
        let mut drawn = |name: &str, logo: &Logo| {
            let mut used = Rect::from_center_size(vec2(0.0, 0.0), Vec2::ZERO);
            let img = render_named(&mut kit, &ctx, &format!("logo_zone_{name}_{w}"), |p| {
                used = logo::draw(p, zone, logo, &style);
            });
            (used, img)
        };
        let (brand, brand_img) = drawn("brand", &logo_in(LogoZone::Brand, "TJX"));
        assert_eq!(brand, logo::fit(zone, source), "{w}x{h} Brand: the dial alone");

        let (name, name_img) = drawn("name", &logo_in(LogoZone::Name, "TJX"));
        assert_ne!(name, brand, "{w}x{h} Name: the wordmark, not the dial");
        assert!(
            name.width() > 0.0 && name_img.covered() > 50,
            "{w}x{h} Name: the name shows"
        );
        assert!(name_img.pixels != brand_img.pixels);
        // The host's form of Name (`with_zone` empties the brand) draws the same.
        let (_, hosted) = drawn("name_hosted", &logo_in(LogoZone::Name, "TJX").with_zone(LogoZone::Name));
        assert!(
            hosted.pixels == name_img.pixels,
            "{w}x{h}: the hosted Name draws the same"
        );

        let (both, both_img) = drawn("both", &logo_in(LogoZone::Both, "TJX"));
        let (dial, line) = logo::fit_both(zone, source);
        assert!(
            both.min.y <= dial.min.y + 0.5 && both.max.y >= line.min.y,
            "{w}x{h} Both: the dial over the name line ({both:?})"
        );
        assert!(
            both.min.x >= zone.min.x - 0.5 && both.max.x <= zone.max.x + 0.5,
            "{w}x{h} Both: inside the zone"
        );
        assert!(both.max.y <= zone.max.y + 0.5, "{w}x{h} Both: inside the zone");
        assert!(
            dial.height() <= brand.height() + 1e-3,
            "{w}x{h} Both: the dial makes room"
        );
        assert!(both_img.covered() > brand_img.covered() / 2);

        // A long name still fits the line.
        let (long, _) = drawn("both_long", &logo_in(LogoZone::Both, "Night Shift Racing Club"));
        assert!(long.max.x <= zone.max.x + 0.5 && long.min.x >= zone.min.x - 0.5);

        // No custom name: Name and Both show the brand as Brand does.
        for zone_mode in [LogoZone::Name, LogoZone::Both] {
            let (used, img) = drawn("empty_name", &logo_in(zone_mode, "  "));
            assert_eq!(used, brand, "{w}x{h} {zone_mode} with no name: the brand");
            assert!(img.pixels == brand_img.pixels);
        }
        // Loading: nothing in any mode.
        for zone_mode in [LogoZone::Brand, LogoZone::Name, LogoZone::Both] {
            let loading = Logo {
                loading: true,
                image: None,
                ..logo_in(zone_mode, "TJX")
            };
            let (_, img) = drawn("loading", &loading);
            assert_eq!(img.covered(), 0, "{w}x{h} {zone_mode}: nothing while loading");
        }
    }
}

/// A dial uploaded from 512 px down, a slice at a time, draws within 1 of 255 per channel of its
/// full 1024 px chain uploaded a level at a time: the kit picks the mip level from the drawn size, so
/// the dropped level is never sampled, and the zone is laid out by the dial file's size, so a
/// dial with an odd side keeps its shape. Checked in Liquid Glass's 240 x 48 zone at user scale
/// 1.0 and 1.4 (the widest use) and PorscheAnalog's 160 x 20 zone, in 4K pixels; in a 500 px
/// zone, which samples the largest levels (the ones that go up in several slices); and in two
/// very small zones, which sample the smallest. The dials are a wordmark, a roundel, the widest
/// wordmark, one with an odd height (1024 x 95), one whose largest level takes four slices
/// (1024 x 411) and a tall one with an odd width (955 x 1024).
#[test]
fn a_dial_from_512_px_down_draws_the_same_pixels_as_the_full_chain() {
    let (ctx, mut kit) = setup();
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let index = LogoIndex::load(&assets).expect("assets/logos/logos.json");
    let style = LogoStyle::new(kit.font_choice(None).wide);
    for key in ["PORSCHE", "BMW", "BAC", "HENNESSEY", "BMW_M", "ABARTH"] {
        let brand = index
            .resolve(key, "")
            .unwrap_or_else(|| panic!("{key} is in the index"));
        let path = index.dial_path(brand).expect("a dial path");
        let bytes = std::fs::read(&path).expect("the dial file");
        let full = kit
            .images_mut()
            .load_png(&ctx.device, &ctx.queue, &bytes, key)
            .expect("the full chain");
        let capped = index
            .load_dial(kit.images_mut(), &ctx.device, &ctx.queue, brand)
            .expect("the 512 px chain");
        assert_eq!(
            kit.images().mip_count(full),
            kit.images().mip_count(capped) + 1,
            "{key}: only the 1024 px level is dropped"
        );
        assert_eq!(
            kit.images().source_size(capped),
            kit.images().size(full),
            "{key}: laid out by the dial file's size"
        );
        // Zone sizes in 4K pixels; the test layout draws half a pixel per local unit.
        for (w, h) in [
            (240.0_f32, 48.0_f32),
            (336.0, 67.2),
            (160.0, 20.0),
            (500.0, 500.0),
            (40.0, 8.0),
            (10.0, 2.0),
        ] {
            let zone = Rect::from_center_size(vec2(0.0, 0.0), vec2(w * 2.0, h * 2.0));
            let only = |image| Logo {
                image: Some(image),
                ..Logo::default()
            };
            let (a_logo, b_logo) = (only(full), only(capped));
            let a = render_named(&mut kit, &ctx, &format!("dial_full_{key}_{w}"), |p| {
                logo::draw(p, zone, &a_logo, &style);
            });
            let b = render_named(&mut kit, &ctx, &format!("dial_512_{key}_{w}"), |p| {
                logo::draw(p, zone, &b_logo, &style);
            });
            let worst = a
                .pixels
                .iter()
                .zip(&b.pixels)
                .map(|(x, y)| x.abs_diff(*y))
                .max()
                .unwrap_or(0);
            assert!(worst <= 1, "{key} in a {w}x{h} zone: a channel differs by {worst}");
            // The two smallest zones are a few pixels of logo, and only there for their levels.
            if w >= 100.0 {
                assert!(a.covered() > 20, "{key} in a {w}x{h} zone puts pixels on screen");
            }
        }
    }
}

/// The live path, as the app runs it: `CarLogo` asks the worker thread for the car's dial, the
/// zone is empty until it is in (the names are set, marked loading, and draw nothing), and the upload is spread over the frames that poll it, each
/// frame's writes submitted before the next. The dial that shows is the same picture as one
/// decoded and uploaded at once.
#[test]
fn a_cars_logo_loads_on_the_worker_and_uploads_over_frames() {
    let (ctx, mut kit) = setup();
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let index = LogoIndex::load(&assets).expect("assets/logos/logos.json");
    let cars = CarDatabase::load(assets.join("car_brands/car_brands.json")).expect("car_brands.json");
    let style = LogoStyle::new(kit.font_choice(None).wide);
    let zone = Rect::from_center_size(vec2(0.0, 0.0), vec2(1000.0, 1000.0));
    let mut logo = CarLogo::start(&index);
    // A 2015 BMW i8 (a square dial, the largest upload), a 2025 BMW M4 CS (an odd height) and a
    // 2017 Abarth 124 Spider (a tall dial, whose rows are not a multiple of 256 bytes).
    for ordinal in [2133, 4122, 2740] {
        let brand = index.car_brand(&cars, ordinal);
        let id = brand.logo.expect("a branded car");
        let name = brand.name.clone();
        let before = kit.images().len();
        logo.show(Some(brand), "TJX", LogoZone::Brand);
        assert!(logo.busy(), "{name}: the dial is on its way");
        // The worker is decoding. This thread does the same work before it polls, so that the
        // polls counted below are the upload's and not the wait for the decode.
        let chain = index.decode_dial(id).expect("the dial decodes");
        let waiting = Logo {
            image: None,
            brand_name: name.clone(),
            custom_name: "TJX".into(),
            loading: true,
            zone: LogoZone::Brand,
        };
        assert_eq!(*logo.logo(), waiting, "{name}: the names, marked loading");
        // With the names set and the dial on its way, the zone draws nothing: not the name
        // first and the dial a moment later.
        let empty = render_named(&mut kit, &ctx, &format!("car_logo_loading_{ordinal}"), |p| {
            logo::draw(p, zone, &waiting, &style);
        });
        assert_eq!(empty.covered(), 0, "{name}: nothing in the zone while the dial loads");
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let mut polls = 0;
        while logo.busy() && std::time::Instant::now() < until {
            assert_eq!(*logo.logo(), waiting, "{name}: the zone is empty until the dial is in");
            assert_eq!(kit.images().len(), before, "{name}: and no image is in the store");
            logo.poll(kit.images_mut(), &ctx.device, &ctx.queue);
            // The frame ends: what this poll wrote goes to the device before the next poll.
            ctx.queue.submit(None);
            polls += 1;
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(!logo.busy(), "{name}: loaded within 30 s");
        // No machine copies a megabyte in the 0.05 ms a poll has, so the largest dial always
        // takes more than one frame.
        if chain.byte_len() > 1024 * 1024 {
            assert!(polls > 1, "{name}: the whole dial went up in one poll");
        }
        let live = logo.logo().clone();
        let image = live.image.expect("the dial shows");
        assert_eq!(
            (live.brand_name.as_str(), live.custom_name.as_str()),
            (name.as_str(), "TJX")
        );
        assert_eq!(kit.images().len(), before + 1, "{name}: one image");
        let at_once = index
            .load_dial(kit.images_mut(), &ctx.device, &ctx.queue, id)
            .expect("the dial loads at once");
        assert_eq!(kit.images().size(image), kit.images().size(at_once));
        assert_eq!(kit.images().source_size(image), kit.images().source_size(at_once));
        assert_eq!(kit.images().mip_count(image), kit.images().mip_count(at_once));
        let reference = Logo {
            image: Some(at_once),
            ..Logo::default()
        };
        let a = render_named(&mut kit, &ctx, &format!("car_logo_live_{ordinal}"), |p| {
            logo::draw(p, zone, &live, &style);
        });
        let b = render_named(&mut kit, &ctx, &format!("car_logo_at_once_{ordinal}"), |p| {
            logo::draw(p, zone, &reference, &style);
        });
        assert!(
            a.pixels == b.pixels,
            "{name}: the same pixels as the dial uploaded at once"
        );
        assert!(a.covered() > 500, "{name} puts pixels on screen");
        // The next car of the brand has it at once, with no new image.
        logo.show(Some(index.car_brand(&cars, ordinal)), "TJX", LogoZone::Brand);
        assert_eq!(logo.logo().image, Some(image));
        assert!(!logo.busy());
    }
}

/// Glyphs whose contours overlap (variable faces keep them) render without a notch, seam or
/// interior line through the real text shader, in the ways the dashes draw them: plain fill, an
/// outer keyline (a bolder copy under a black one), inner keylines that put the edge one and
/// nearly two texels inside the outline (where hidden edges would show), and glow. Each style is
/// a column; each overlap face a row: Exo 2 800 (KineticLiquidMetal's gear) and 500, Unbounded
/// 600 and Jost 500, then Russo One (a static face, no overlaps) as the control. Cap 120 px, about 2.7 screen pixels per atlas texel, like a 4K hero gear.
/// With `FH6_KIT_DUMP` set the sheet is saved as `overlap_glyphs.png` for the visual review
/// (2026-12-01; the hidden-edge cracks were fixed by `a4e03309`). The test stores no image: it
/// checks that every cell is inked, so it runs on any adapter.
///
/// Known limit of negative synthetic weights, not an overlap defect: at the 1.8-texel inset
/// (weight -0.9) Exo 2 500's "4" shows a grey wedge in the thin arm of its bar right of the
/// stem, because the arm is thinner than two insets and closes up. A union of the contours
/// draws the same wedge. No dash uses a negative weight (2026-12-01).
#[test]
fn overlap_glyphs_render_clean_in_fill_keyline_and_glow() {
    const SW: u32 = 1760;
    const SH: u32 = 1180;
    let (ctx, mut kit) = setup();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    kit.fonts_mut().load_dir(&dir).expect("font pack");
    let faces: Vec<_> = [
        ("Exo 2", 800),
        ("Exo 2", 500),
        ("Unbounded", 600),
        ("Jost", 500),
        ("Russo One", 400),
    ]
    .into_iter()
    .map(|(family, weight)| {
        let id = kit
            .fonts()
            .find(family, weight, false)
            .unwrap_or_else(|| panic!("{family} {weight} in the pack"));
        kit.fonts_mut().ensure_preloaded(id);
        id
    })
    .collect();
    let amber = Color::rgb_u32(0xFFB020);
    let draw = |p: &mut Painter<'_>| {
        for (row, &font) in faces.iter().enumerate() {
            let y = 130.0 + row as f32 * 220.0;
            let at = |col: usize| vec2(180.0 + col as f32 * 350.0, y);
            let style = |weight: f32, color: Color| {
                let mut s = TextStyle::new(font, 120.0).paint(color);
                s.weight = weight;
                s
            };
            p.text(at(0), "4A", &style(0.0, Color::WHITE));
            p.text(at(1), "4A", &style(0.6, amber));
            p.text(at(1), "4A", &style(0.0, Color::BLACK));
            p.text(at(2), "4A", &style(0.0, Color::WHITE));
            p.text(at(2), "4A", &style(-0.5, Color::BLACK));
            p.text(at(3), "4A", &style(0.0, Color::WHITE));
            p.text(at(3), "4A", &style(-0.9, Color::BLACK));
            p.layer(LayerOptions::bloom(), |p| {
                p.text(at(4), "4A", &style(0.0, Color::WHITE));
            });
        }
    };
    let layout = Layout::centered(vec2(0.0, 0.0), 1.0, (SW, SH));
    let mut img = None;
    // Twice: the first frame queues any glyph not yet in the atlas.
    for _ in 0..2 {
        {
            let mut p = kit.begin_frame(&layout);
            p.fill(
                &Shape::rect(Rect::from_xywh(0.0, 0.0, SW as f32, SH as f32)),
                Color::BLACK,
            );
            draw(&mut p);
        }
        let target = Offscreen::new(&ctx.device, SW, SH);
        let mut encoder = ctx.device.create_command_encoder(&Default::default());
        let stats = kit.render(
            &ctx.device,
            &ctx.queue,
            &mut encoder,
            target.view(),
            OFFSCREEN_FORMAT,
            (SW, SH),
            1.0,
        );
        target.copy_out(&mut encoder);
        ctx.queue.submit(Some(encoder.finish()));
        img = Some(target.read(&ctx.device).expect("readback"));
        assert!(!ctx.has_failed(), "wgpu reported a validation error");
        assert_eq!(stats.dropped, 0);
    }
    let img = img.expect("rendered");
    if let Ok(dir) = std::env::var("FH6_KIT_DUMP") {
        img.over([0, 0, 0])
            .save_png(&std::path::Path::new(&dir).join("overlap_glyphs.png"))
            .expect("dump");
    }
    // Every cell is inked: its centre row crosses lit pixels.
    for row in 0..5 {
        for col in 0..5 {
            let (cx, cy) = (180 + col * 350, 130 + row * 220);
            let lit = (cx - 140..cx + 140)
                .filter(|&x| img.pixel(x, cy).is_some_and(|p| p[0].max(p[1]) > 128))
                .count();
            assert!(lit > 10, "cell row {row} column {col} is inked: {lit}");
        }
    }
}
