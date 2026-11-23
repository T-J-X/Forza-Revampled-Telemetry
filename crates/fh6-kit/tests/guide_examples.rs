//! Every example in `docs/kit/README.md`, compiled and rendered, so the guide cannot drift from
//! the code. Section numbers match the guide.
#![cfg(not(target_arch = "wasm32"))]

use fh6_gpu::GpuContext;
use fh6_kit::fluid::{Fluid, FluidConfig};
use fh6_kit::mesh::{MeshData, MeshDraw, MeshShading};
use fh6_kit::particles::{Emitter, EmitterConfig};
use fh6_kit::perspective::{Camera25, RoadCurve};
use fh6_kit::testing::RgbaImage;
use fh6_kit::testing::{Offscreen, OFFSCREEN_FORMAT};
use fh6_kit::{
    deg, vec2, Align, BlendMode, Blob, Cap, Cluster, Color, FrameInput, Glass, GlassLight, GlassOptics, Glow, Gradient,
    Hysteresis, ImagePaint, Kit, LayerOptions, Layout, Painter, Radii, Rect, SegmentedBar, Shadow, Shape, Signals,
    Smoothed, Spring, Stroke, TextStyle, TickRing, Tokens, VAlign, Vec2,
};

// 2. Shapes ------------------------------------------------------------------------------------
fn shapes(p: &mut Painter<'_>) {
    let pal = *p.palette();
    // Rounded rect, per-corner radii.
    let pod = Rect::from_xywh(-200.0, -60.0, 400.0, 120.0);
    p.fill(
        &Shape::round_rect(pod, Radii::new(24.0, 24.0, 8.0, 8.0)),
        pal.roles.ink_ghost,
    );
    // A 1 px specular rim, exactly one device pixel at any scale.
    p.stroke(
        &Shape::round_rect(pod, 24.0),
        pal.roles.rim_specular,
        Stroke::rim_px(1.0),
    );
    // Arc: tach track 135° -> 405°, round caps.
    p.fill(
        &Shape::arc(Vec2::ZERO, 260.0, 18.0, deg(135.0), deg(270.0), Cap::Round),
        pal.roles.ink_ghost,
    );
    // Tick ring: 37 ticks, every 4th major.
    p.fill(
        &Shape::Ticks(TickRing::new(Vec2::ZERO, 300.0, deg(135.0), deg(270.0), 37).major(4, 34.0, 5.0)),
        pal.roles.ink,
    );
    // Tapered needle (tokens: 14 px base, 3 px tip) and its hub.
    p.fill(
        &Shape::needle(Vec2::ZERO, deg(200.0), 240.0, 40.0, 14.0, 3.0),
        pal.primary_text,
    );
    p.fill(&Shape::circle(Vec2::ZERO, 24.0), pal.roles.ink_muted);
    // Polyline and polygon.
    let pts = [vec2(-300.0, 200.0), vec2(-200.0, 150.0), vec2(-100.0, 190.0)];
    p.fill(
        &Shape::Polyline {
            points: &pts,
            width: 6.0,
            closed: false,
        },
        pal.accent,
    );
    p.fill(&Shape::Polygon { points: &pts }, pal.secondary.with_alpha(0.3));
    // Chevron and a segmented LED bar lit to 6.5 of 12.
    p.fill(
        &Shape::Chevron {
            center: vec2(320.0, 0.0),
            size: vec2(40.0, 60.0),
            thickness: 8.0,
            angle: 0.0,
        },
        pal.accent,
    );
    p.fill(
        &Shape::Bar(SegmentedBar {
            rect: Rect::from_xywh(-300.0, 240.0, 600.0, 24.0),
            count: 12,
            gap: 6.0,
            lit: 6.5,
            radius: 4.0,
            unlit: pal.roles.ink_ghost,
            axis: fh6_kit::Axis::Horizontal,
        }),
        pal.roles.go,
    );
    // Glow and drop shadow from the same shape.
    let orb = Shape::circle(vec2(0.0, -200.0), 20.0);
    p.shadow(
        &orb,
        Shadow::new(vec2(4.0, 6.0), 8.0, pal.roles.oled_black.with_alpha(0.6)),
    );
    p.glow(&orb, pal.accent, Glow::new(16.0, 0.6));
    p.fill(&orb, pal.roles.ink);
}

// 3. Paint -------------------------------------------------------------------------------------
fn paints(p: &mut Painter<'_>, image: fh6_kit::ImageId) {
    let pal = *p.palette();
    let r = Rect::from_xywh(-300.0, -40.0, 600.0, 80.0);
    p.fill(
        &Shape::round_rect(r, 40.0),
        Gradient::linear(r.at(0.0, 0.5), r.at(1.0, 0.5))
            .stop(0.0, pal.roles.go)
            .stop(0.85, pal.roles.caution)
            .stop(1.0, pal.roles.warning),
    );
    p.fill(
        &Shape::circle(Vec2::ZERO, 120.0),
        Gradient::radial(Vec2::ZERO, 120.0)
            .stop(0.0, pal.roles.ink)
            .stop(1.0, pal.primary.with_alpha(0.0)),
    );
    p.fill(
        &Shape::ring(Vec2::ZERO, 200.0, 12.0),
        Gradient::conic(Vec2::ZERO, deg(-90.0))
            .stop(0.0, pal.primary)
            .stop(1.0, pal.accent),
    );
    let logo = Rect::from_xywh(-60.0, 100.0, 120.0, 60.0);
    p.fill(
        &Shape::round_rect(logo, 8.0),
        ImagePaint::new(image, logo).tint(pal.roles.ink),
    );
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        p.fill(&Shape::circle(vec2(150.0, 0.0), 60.0), pal.accent.with_alpha(0.3));
    });
}

// 4. Light and material ------------------------------------------------------------------------
fn light(p: &mut Painter<'_>) {
    let pal = *p.palette();
    let tokens_glass = p.tokens().glass(pal.glass_tint);
    // Something behind the glass to lens.
    p.fill(&Shape::circle(vec2(-150.0, 0.0), 200.0), pal.primary.with_alpha(0.5));
    // Glass: draw it first in a backdrop layer.
    p.layer(LayerOptions::glass(18.0), |p| {
        p.fill(
            &Shape::round_rect(Rect::from_xywh(-400.0, -150.0, 800.0, 300.0), 64.0),
            Glass { ..tokens_glass },
        );
    });
    // Bloom is earned: only glance ranks 1–3 go in a bloom layer.
    p.layer(LayerOptions::bloom(), |p| {
        p.fill(
            &Shape::arc(Vec2::ZERO, 120.0, 16.0, deg(135.0), deg(200.0), Cap::Round),
            pal.primary,
        );
    });
    // A blurred UI layer.
    p.layer(LayerOptions::blurred(12.0), |p| {
        p.fill(&Shape::rect(Rect::from_xywh(250.0, 50.0, 80.0, 80.0)), pal.secondary);
    });
}

// 4b. Liquid Glass optics ----------------------------------------------------------------------
fn liquid_glass_optics(p: &mut Painter<'_>, light: &GlassLight, neck: f32) {
    let pal = *p.palette();
    // The cluster's own layers under the glass: the glass lenses them (draw them first).
    p.fill(
        &Shape::round_rect(Rect::from_xywh(-380.0, -40.0, 760.0, 80.0), 40.0),
        Gradient::linear(vec2(-380.0, 0.0), vec2(380.0, 0.0))
            .stop(0.0, pal.primary)
            .stop(1.0, pal.accent),
    );
    // A capsule and a droplet merged by a liquid neck (animate `neck` to pinch it off).
    let parts = [
        Blob::squircle(vec2(-60.0, 0.0), vec2(700.0, 220.0), 5.0),
        Blob::circle(vec2(360.0, 0.0), 70.0).smooth(neck),
        Blob::circle(vec2(-60.0, 0.0), 60.0).subtract().smooth(24.0),
    ];
    let glass = light.apply(p.tokens().liquid_glass(pal.glass_tint));
    p.layer(LayerOptions::glass(18.0), |p| {
        p.fill(&Shape::merge(&parts), glass);
    });
}

// 5. Text --------------------------------------------------------------------------------------
fn text(p: &mut Painter<'_>, speed: i64) {
    let pal = *p.palette();
    let ts = p.tokens().type_scale;
    let display = p.fonts().role(fh6_kit::FontRole::Display);
    let label_font = p.fonts().role(fh6_kit::FontRole::Text);
    // Hero gear: cap height from the tokens, centred on the cap middle.
    p.text(
        vec2(0.0, -60.0),
        "4",
        &TextStyle::new(display, ts.gear_compact).paint(pal.roles.ink),
    );
    // Tabular speed, 3 fixed cells, ghost 8s.
    let speed_style = TextStyle::new(display, ts.speed_compact).paint(pal.roles.ink).tabular();
    p.number(
        vec2(0.0, 90.0),
        speed,
        3,
        &speed_style,
        Some(pal.roles.ink_ghost.into()),
    );
    // Micro-label: tracked caps in the label ink.
    let label = TextStyle::new(label_font, ts.micro_label)
        .paint(pal.roles.ink_label)
        .tracking(ts.label_tracking)
        .align(Align::Center, VAlign::CapTop);
    p.text(vec2(0.0, 150.0), "MPH", &label);
}

// 6. Animation ---------------------------------------------------------------------------------
struct Needle {
    spring: Spring,
    g: Smoothed<f32>,
    shown_speed: Hysteresis,
}

impl Needle {
    fn new(tokens: &Tokens) -> Self {
        Self {
            spring: Spring::new(tokens.springs.needle, 0.0),
            g: Smoothed::new(0.0, 0.06),
            shown_speed: Hysteresis::new(0.0, 0.6),
        }
    }
    fn update(&mut self, rpm: f32, rpm_rate: f32, g_lat: f32, speed: f32, dt: f32) -> i64 {
        self.spring.update_tracking(rpm, rpm_rate, dt);
        self.g.update(g_lat, dt);
        self.shown_speed.update(speed)
    }
}

// 7. Effects -----------------------------------------------------------------------------------
fn effects(p: &mut Painter<'_>, emitter: &mut Emitter, dye: fh6_kit::ImageId, dt: f32) {
    let pal = *p.palette();
    emitter.update(dt, vec2(0.0, 100.0));
    emitter.draw(p, Some(6.0));
    let plate = Rect::from_xywh(-300.0, -200.0, 600.0, 200.0);
    p.fill(&Shape::round_rect(plate, 32.0), ImagePaint::new(dye, plate));
    // 2.5D road under the speed: the ADAS camera and the curvature model.
    let cam = Camera25::adas(900.0, 900.0, 0.0, 120.0);
    let road = RoadCurve::from_motion(0.3, 30.0, 0.05);
    let mut edge = [Vec2::ZERO; 18];
    for offset in [-1.8, 1.8] {
        let n = road.project_line(&cam, offset, 1.8, 44.0, &mut edge);
        p.fill(
            &Shape::Polyline {
                points: &edge[..n],
                width: 3.0,
                closed: false,
            },
            pal.roles.hairline,
        );
    }
    let _ = fh6_kit::noise::curl2(0.3, 0.7, 0.0);
}

// 8. Cluster contract --------------------------------------------------------------------------
struct MyCluster {
    rpm: Spring,
    frac: f32,
}

impl Cluster for MyCluster {
    fn update(&mut self, input: &FrameInput<'_>) {
        let s = input.signals;
        self.frac = self
            .rpm
            .update_tracking(s.rpm_fraction, s.rpm_rate / s.max_rpm.max(1.0), input.dt);
    }
    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = *p.palette();
        p.layer(LayerOptions::bloom(), |p| {
            p.fill(
                &Shape::arc(Vec2::ZERO, 260.0, 20.0, deg(135.0), deg(270.0 * self.frac), Cap::Round),
                pal.primary,
            );
        });
    }
    fn animating(&self) -> bool {
        !self.rpm.settled(self.frac, 1e-4)
    }
}

#[test]
fn guide_examples_render() {
    let ctx = GpuContext::headless().expect("a DX12 adapter or WARP");
    let mut kit = Kit::new(&ctx.device, &ctx.queue, Tokens::default()).expect("kit");
    let logo_png = {
        let mut bytes = Vec::new();
        let mut enc = png::Encoder::new(&mut bytes, 2, 2);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().expect("png header");
        w.write_image_data(&[255; 16]).expect("png data");
        drop(w);
        bytes
    };
    let image = kit
        .images_mut()
        .load_png(&ctx.device, &ctx.queue, &logo_png, "logo")
        .expect("png");
    let fluid = Fluid::new(&ctx.device, 128, 64, FluidConfig::default());
    let dye = kit
        .images_mut()
        .register_view(&ctx.device, fluid.dye_view(), fluid.size());
    let mut emitter = Emitter::new(256).with_config(EmitterConfig::default());
    let car = kit.upload_mesh(&ctx.device, &ctx.queue, &MeshData::car_proxy(4.6, 1.9, 1.3));
    let tokens = kit.tokens().clone();
    let mut needle = Needle::new(&tokens);
    let shown = needle.update(6000.0, 3000.0, 0.4, 118.2, 1.0 / 60.0);
    let mut cluster = MyCluster {
        rpm: Spring::new(tokens.springs.ribbon, 0.0),
        frac: 0.0,
    };
    let _ = &mut cluster;

    let target = Offscreen::new(&ctx.device, 1920, 1080);
    let layout = Layout::centered(vec2(960.0, 540.0), 0.8, (1920, 1080));
    let mut glass_light = GlassLight::new(&tokens);
    glass_light.update(
        &Signals {
            g_lat: 0.8,
            steer: 0.3,
            ..Signals::default()
        },
        1.0 / 60.0,
    );
    for section in 0..7 {
        {
            let mut p = kit.begin_frame(&layout);
            match section {
                0 => shapes(&mut p),
                1 => paints(&mut p, image),
                2 => light(&mut p),
                6 => liquid_glass_optics(&mut p, &glass_light, 40.0),
                3 => text(&mut p, shown),
                4 => effects(&mut p, &mut emitter, dye, 1.0 / 60.0),
                _ => {
                    let cam = Camera25::adas(900.0, 900.0, 0.0, 0.0);
                    let viewport = Rect::from_xywh(-400.0, -200.0, 800.0, 400.0);
                    p.mesh(&MeshDraw {
                        mesh: car,
                        model: fh6_kit::math::Mat4::translation(fh6_kit::math::vec3(0.0, 0.0, 3.2)),
                        view_proj: cam.view_proj(&viewport),
                        eye: cam.eye,
                        viewport,
                        color: p.palette().primary,
                        rim: Color::WHITE.with_alpha(0.6),
                        light: fh6_kit::math::vec3(0.3, 1.0, -0.4),
                        shading: MeshShading::Matcap,
                    });
                    cluster.draw(&mut p, &layout);
                }
            }
        }
        let mut encoder = ctx.device.create_command_encoder(&Default::default());
        let stats = kit.render(
            &ctx.device,
            &ctx.queue,
            &mut encoder,
            target.view(),
            OFFSCREEN_FORMAT,
            (1920, 1080),
            1.0,
        );
        target.copy_out(&mut encoder);
        ctx.queue.submit(Some(encoder.finish()));
        let img = target.read(&ctx.device).expect("readback");
        assert!(!ctx.has_failed(), "section {section}: wgpu error");
        assert_eq!(stats.dropped, 0, "section {section}");
        assert!(img.covered() > 100, "section {section} drew something");
    }
}

/// Renders `draw` at 1 px per local unit into a 1024 x 512 target (local (0, 0) at pixel
/// (512, 256)).
fn render_local(ctx: &GpuContext, kit: &mut Kit, draw: impl FnOnce(&mut Painter<'_>)) -> RgbaImage {
    let target = Offscreen::new(&ctx.device, 1024, 512);
    let layout = Layout::centered(vec2(512.0, 256.0), 1.0, (1024, 512));
    {
        let mut p = kit.begin_frame(&layout);
        draw(&mut p);
    }
    let mut encoder = ctx.device.create_command_encoder(&Default::default());
    kit.render(
        &ctx.device,
        &ctx.queue,
        &mut encoder,
        target.view(),
        OFFSCREEN_FORMAT,
        (1024, 512),
        1.0,
    );
    target.copy_out(&mut encoder);
    ctx.queue.submit(Some(encoder.finish()));
    let img = target.read(&ctx.device).expect("readback");
    assert!(!ctx.has_failed(), "wgpu error");
    img
}

/// The pixel at local `(x, y)` as `[r, g, b]` 0..255 (premultiplied, i.e. over black).
fn px(img: &RgbaImage, x: i32, y: i32) -> [f32; 3] {
    let p = img.pixel((512 + x) as u32, (256 + y) as u32).unwrap_or([0; 4]);
    [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]
}

fn lum(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// Linear-light luminance (0..1) of an sRGB-encoded pixel.
fn lum_linear(c: [f32; 3]) -> f32 {
    let lin = |v: f32| {
        let v = v / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

/// Glass with optics and nothing else that varies with position (white rims, no sheen).
fn plain_optics(optics: GlassOptics) -> Glass {
    Glass {
        rim_top: Color::WHITE.with_alpha(0.9),
        rim_mid: Color::WHITE.with_alpha(0.9),
        rim_bottom: Color::WHITE.with_alpha(0.9),
        inner_rim: Color::WHITE.with_alpha(0.0),
        sheen: 0.0,
        frost: 0.0,
        frost_noise: 0.0,
        ..Glass::default()
    }
    .with_optics(optics)
}

#[test]
fn liquid_glass_optics_measure() {
    let ctx = GpuContext::headless().expect("a DX12 adapter or WARP");
    let mut kit = Kit::new(&ctx.device, &ctx.queue, Tokens::default()).expect("kit");
    let white = Color::WHITE;

    // 1. Smooth union: two circles 20 px apart join over a neck at k = 60, not at k = 0.
    for (k, joined) in [(60.0, true), (0.0, false)] {
        let parts = [
            Blob::circle(vec2(-110.0, 0.0), 100.0),
            Blob::circle(vec2(110.0, 0.0), 100.0).smooth(k),
        ];
        let img = render_local(&ctx, &mut kit, |p| p.fill(&Shape::merge(&parts), white));
        let mid = px(&img, 0, 0)[0];
        assert_eq!(mid > 200.0, joined, "k {k}: neck pixel {mid}");
        assert!(px(&img, -110, 0)[0] > 250.0 && px(&img, 0, 60)[0] < 5.0);
    }
    // Smooth subtraction carves a hole.
    let carved = [
        Blob::round_rect(Rect::from_xywh(-200.0, -100.0, 400.0, 200.0), 30.0),
        Blob::circle(Vec2::ZERO, 50.0).subtract().smooth(20.0),
    ];
    let img = render_local(&ctx, &mut kit, |p| p.fill(&Shape::merge(&carved), white));
    assert!(px(&img, 0, 0)[0] < 5.0 && px(&img, 120, 0)[0] > 250.0);

    // 2. Lensing of our own layers: a red slab inside the glass is pulled out to the rim.
    let plate = Rect::from_xywh(-400.0, -120.0, 800.0, 240.0);
    let slab = Rect::from_xywh(-384.0, -104.0, 768.0, 208.0);
    let red = Color::rgb_u32(0xFF2020);
    let optics = GlassOptics {
        adaptive: 0.0,
        specular: 0.0,
        fresnel_tint: Color::TRANSPARENT,
        dispersion: 0.0,
        ..GlassOptics::default()
    };
    let lensed = |kit: &mut Kit, with: Option<GlassOptics>| {
        render_local(&ctx, kit, |p| {
            p.fill(&Shape::rect(slab), red);
            let g = match with {
                Some(o) => plain_optics(o),
                None => Glass {
                    lens: 0.0,
                    frost: 0.0,
                    frost_noise: 0.0,
                    ..Glass::default()
                },
            };
            p.layer(LayerOptions::glass(12.0), |p| {
                p.fill(&Shape::round_rect(plate, 60.0), g)
            });
        })
    };
    let flat = lensed(&mut kit, None);
    let lens = lensed(&mut kit, Some(optics));
    // 8 px inside the left edge: black under flat glass, red through the lens.
    assert!(px(&flat, -392, 0)[0] < 60.0, "flat {:?}", px(&flat, -392, 0));
    assert!(px(&lens, -392, 0)[0] > 120.0, "lensed {:?}", px(&lens, -392, 0));
    // The flat middle is not displaced.
    let (a, b) = (px(&flat, 0, 0), px(&lens, 0, 0));
    assert!((a[0] - b[0]).abs() < 6.0, "{a:?} vs {b:?}");
    assert!(
        optics.displacement(8.0, 1.52) > 8.0,
        "edge-weighted shift reaches the slab"
    );
    assert!(optics.displacement(34.0, 1.52).abs() < 1e-3, "no shift on the flat");

    // 3. Dispersion: across the slab's edge seen through the bevel, red and blue separate.
    let mut fringe = |dispersion: f32| {
        let o = GlassOptics { dispersion, ..optics };
        let img = render_local(&ctx, &mut kit, |p| {
            p.fill(&Shape::rect(slab), white);
            p.layer(LayerOptions::glass(12.0), |p| {
                p.fill(&Shape::round_rect(plate, 60.0), plain_optics(o));
            });
        });
        (1..30)
            .map(|i| {
                let c = px(&img, -400 + i, 0);
                (c[0] - c[2]).abs()
            })
            .fold(0.0_f32, f32::max)
    };
    let (none, full) = (fringe(0.0), fringe(1.0));
    assert!(none < 4.0, "no dispersion: {none}");
    assert!(full > 20.0, "dispersion fringes at the rim: {full}");

    // 4. Rim by azimuth: light from the top (-90°): the top rim is lit, the bottom <= 8%.
    let o = GlassOptics {
        adaptive: 0.0,
        specular: 0.0,
        ..GlassOptics::default()
    };
    let rim_img = render_local(&ctx, &mut kit, |p| {
        // Dim enough that the lit rim does not clip at 8 bits, so the ratio is measurable.
        let g = Glass {
            light_angle: deg(-90.0),
            fresnel: 0.3,
            rim_top: Color::WHITE.with_alpha(0.45),
            rim_mid: Color::WHITE.with_alpha(0.45),
            rim_bottom: Color::WHITE.with_alpha(0.45),
            ..plain_optics(o)
        };
        p.layer(LayerOptions::glass(12.0), |p| {
            p.fill(&Shape::round_rect(plate, 60.0), g)
        });
    });
    // Light above the tint, in linear light (what the rim weight scales).
    let excess = |y0: i32, dir: i32| {
        let base = lum_linear(px(&rim_img, 0, y0 + 60 * dir));
        (0..6)
            .map(|i| lum_linear(px(&rim_img, 0, y0 + i * dir)) - base)
            .fold(0.0_f32, f32::max)
    };
    let (top, bottom) = (excess(-120, 1), excess(119, -1));
    assert!(top > 0.2 && top < 0.98, "lit rim {top} (linear, unclipped)");
    assert!(bottom <= 0.08 * top + 0.004, "rim opposite the light {bottom} vs {top}");
    assert!((o.rim_weight(deg(-90.0), deg(-90.0)) - 1.0).abs() < 1e-6);
    assert!((o.rim_weight(deg(-90.0 + 34.0), deg(-90.0)) - 1.0).abs() < 1e-6);
    assert!(o.rim_weight(deg(90.0), deg(-90.0)) <= 0.08);

    // 5. The specular follows the light: the brightest bevel pixel faces it.
    let mut spec_side = |angle: f32| {
        let o = GlassOptics {
            adaptive: 0.0,
            fresnel_tint: Color::TRANSPARENT,
            rim_floor: 0.0,
            ..GlassOptics::default()
        };
        let img = render_local(&ctx, &mut kit, |p| {
            let g = Glass {
                light_angle: angle,
                fresnel: 0.0,
                rim_mid: Color::TRANSPARENT,
                rim_bottom: Color::TRANSPARENT,
                rim_top: Color::WHITE,
                ..plain_optics(o)
            };
            p.layer(LayerOptions::glass(12.0), |p| {
                p.fill(&Shape::circle(Vec2::ZERO, 200.0), g)
            });
        });
        let side = |sign: i32| (150..196).map(|x| lum(px(&img, sign * x, 0))).fold(0.0_f32, f32::max);
        (side(-1), side(1))
    };
    let (l, r) = spec_side(deg(180.0));
    assert!(l > r + 30.0, "light from the left: {l} vs {r}");
    let (l, r) = spec_side(0.0);
    assert!(r > l + 30.0, "light from the right: {l} vs {r}");

    // 6. Adaptive tint: over bright content the glass smokes the middle down; over black the
    //    tint lifts.
    let mut middle = |adaptive: f32, under: Color| {
        let o = GlassOptics {
            adaptive,
            specular: 0.0,
            ..GlassOptics::default()
        };
        let img = render_local(&ctx, &mut kit, |p| {
            p.fill(&Shape::rect(Rect::from_xywh(-500.0, -200.0, 1000.0, 400.0)), under);
            p.layer(LayerOptions::glass(12.0), |p| {
                p.fill(&Shape::round_rect(plate, 60.0), plain_optics(o));
            });
        });
        lum(px(&img, 0, 0))
    };
    let (off, on) = (middle(0.0, white), middle(1.0, white));
    assert!(on < off * 0.7, "smoke over bright content: {on} vs {off}");
    let (off, on) = (middle(0.0, Color::BLACK), middle(1.0, Color::BLACK));
    assert!(on > off, "the tint lifts over black: {on} vs {off}");
}
