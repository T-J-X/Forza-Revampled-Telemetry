//! GPU tests of [`fh6_kit::Painter::ribbon`]: a strip of an image along a path meets itself without
//! a seam, is foreshortened by its depths, has soft sides and never draws anything wild.
#![cfg(not(target_arch = "wasm32"))]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test helpers: a GPU setup or readback that fails should stop the test with its message"
)]

use fh6_gpu::GpuContext;

use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{
    vec2, BlendMode, Color, ImageId, Kit, LayerOptions, Layout, Painter, Rect, RibbonNode, Shape, Tokens, Vec2,
};

const W: u32 = 320;
const H: u32 = 200;

fn setup() -> (GpuContext, Kit) {
    let ctx = GpuContext::headless().expect("a DX12 adapter or WARP");
    let kit = Kit::new(&ctx.device, &ctx.queue, Tokens::default()).expect("kit");
    (ctx, kit)
}

/// Draws a frame whose local units are its pixels, with (0, 0) at the top left.
fn render(kit: &mut Kit, ctx: &GpuContext, draw: impl FnOnce(&mut Painter<'_>)) -> RgbaImage {
    let layout = Layout::centered(vec2(0.0, 0.0), 1.0, (W, H));
    draw(&mut kit.begin_frame(&layout));
    let target = Offscreen::new(&ctx.device, W, H);
    let mut encoder = ctx.device.create_command_encoder(&Default::default());
    kit.render(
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
    img
}

/// An image of `w` x `h` texels, each what `texel` says (straight sRGB).
fn image(kit: &mut Kit, ctx: &GpuContext, w: u32, h: u32, texel: impl Fn(u32, u32) -> [u8; 4]) -> ImageId {
    let rgba: Vec<u8> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .flat_map(|(x, y)| texel(x, y))
        .collect();
    kit.images_mut()
        .upload_rgba8(&ctx.device, &ctx.queue, w, h, &rgba, "ribbon test")
}

/// A flat cross-section that reads the image's middle column from top to bottom.
fn node(a: Vec2, b: Vec2, tint: Color) -> RibbonNode {
    RibbonNode {
        ends: [a, b],
        depth: [1.0; 2],
        uv: [vec2(0.5, 0.0), vec2(0.5, 1.0)],
        tint,
    }
}

/// Light alone: a colour that covers nothing.
fn light(v: f32) -> Color {
    Color {
        r: v,
        g: v,
        b: v,
        a: 0.0,
    }
}

fn alpha(img: &RgbaImage, x: u32, y: u32) -> f32 {
    f32::from(img.pixel(x, y).expect("inside")[3]) / 255.0
}

/// Cross-sections 30 pixels long along a bend, `n` of them, tilted against its direction.
fn bend(n: usize, tint: Color) -> Vec<RibbonNode> {
    (0..n)
        .map(|i| {
            let a = 0.35 + i as f32 / (n - 1) as f32 * 2.3;
            let out = vec2(-(a + 0.3).cos(), -(a + 0.3).sin());
            let mid = vec2(160.0, 170.0) + vec2(-a.cos(), -a.sin()) * 110.0;
            node(mid - out * 15.3, mid + out * 14.9, tint)
        })
        .collect()
}

#[test]
fn a_strip_cut_in_two_is_the_same_picture_as_the_whole() {
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    for (what, blend, tint) in [
        ("paint", BlendMode::Normal, Color::linear(0.6, 0.4, 0.2, 0.5)),
        ("light in the normal blend", BlendMode::Normal, light(0.3)),
        ("light", BlendMode::Add, light(0.3)),
        ("screen", BlendMode::Screen, Color::linear(0.6, 0.4, 0.2, 0.5)),
    ] {
        let nodes = bend(17, tint);
        let whole = render(&mut kit, &ctx, |p| {
            p.set_blend(blend);
            p.ribbon(white, nodes.iter().copied());
        });
        assert_eq!(kit.scene().draw_count(), 1);
        let lit = whole.pixel(160, 60).expect("inside");
        assert!(lit[0] > 60, "{what}: the bend is drawn, got {lit:?}");
        let cut = render(&mut kit, &ctx, |p| {
            p.set_blend(blend);
            p.ribbon(white, nodes[..=5].iter().copied());
            p.ribbon(white, nodes[5..=11].iter().copied());
            p.ribbon(white, nodes[11..].iter().copied());
        });
        assert!(whole == cut, "{what}: the cuts show");
        assert_eq!(
            kit.scene().draw_count(),
            1,
            "{what}: one image and one blend are one draw"
        );
    }
}

#[test]
fn neighbours_share_an_edge_without_a_gap_or_a_double_line() {
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    for (what, blend, tint) in [
        ("paint", BlendMode::Normal, Color::linear(1.0, 1.0, 1.0, 0.5)),
        ("light", BlendMode::Add, light(0.25)),
    ] {
        // Slanted cross-sections at uneven places, so that the shared edges run between pixels.
        let img = render(&mut kit, &ctx, |p| {
            p.set_blend(blend);
            let xs = [20.3, 41.7, 63.2, 90.9, 118.1, 150.6, 151.2, 190.4, 260.8];
            p.ribbon(
                white,
                xs.map(|x| node(vec2(x + 17.4, 60.2), vec2(x - 11.8, 140.7), tint)),
            );
        });
        let want = img.pixel(100, 100).expect("inside");
        assert!(want[0] > 80, "{what}: {want:?}");
        for y in 63..138 {
            // The strip's slanted ends stay outside x = 45 .. 240.
            for x in 45..240 {
                assert_eq!(img.pixel(x, y), Some(want), "{what} at {x}, {y}");
            }
        }
    }
}

#[test]
fn a_strip_is_foreshortened_by_its_depths() {
    let (ctx, mut kit) = setup();
    // White up to the middle, black after it, along and then across.
    let along = image(
        &mut kit,
        &ctx,
        256,
        4,
        |x, _| if x < 128 { [255; 4] } else { [0, 0, 0, 255] },
    );
    let across = image(
        &mut kit,
        &ctx,
        4,
        256,
        |_, y| if y < 128 { [255; 4] } else { [0, 0, 0, 255] },
    );
    // From 20 at depth 1 to 180 at depth 3 the image's middle lies at 3/4 of the way.
    let img = render(&mut kit, &ctx, |p| {
        p.ribbon(
            along,
            [(20.0, 1.0, 0.0), (180.0, 3.0, 1.0)].map(|(y, d, u)| RibbonNode {
                ends: [vec2(40.0, y), vec2(120.0, y)],
                depth: [d; 2],
                uv: [vec2(u, 0.0), vec2(u, 1.0)],
                tint: Color::WHITE,
            }),
        );
        p.ribbon(
            across,
            [200.0, 300.0].map(|x| RibbonNode {
                ends: [vec2(x, 20.0), vec2(x, 180.0)],
                depth: [1.0, 3.0],
                uv: [vec2(0.5, 0.0), vec2(0.5, 1.0)],
                tint: Color::WHITE,
            }),
        );
    });
    for x in [80, 250] {
        let edge = (20..180)
            .find(|&y| img.pixel(x, y).expect("inside")[0] < 128)
            .expect("a border");
        assert!(
            (139..=141).contains(&edge),
            "the middle at {x} lies at {edge}, not at 140"
        );
    }
    assert_eq!(kit.scene().draw_count(), 2, "another image is another draw");
}

#[test]
fn its_sides_are_soft_and_its_area_is_right() {
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    let img = render(&mut kit, &ctx, |p| {
        p.ribbon(
            white,
            [20.0, 300.0].map(|x| node(vec2(x, 50.25), vec2(x, 90.5), Color::WHITE)),
        );
    });
    for (y, want) in [(49, 0.0), (50, 0.75), (51, 1.0), (89, 1.0), (90, 0.5), (91, 0.0)] {
        let got = alpha(&img, 100, y);
        assert!((got - want).abs() < 0.02, "row {y}: {got}, want {want}");
    }
    // Cross-sections at 35 degrees to the strip: the ramp stays one pixel, so the area is that of
    // the outline.
    let img = render(&mut kit, &ctx, |p| {
        p.ribbon(
            white,
            [40.0, 220.0].map(|x| node(vec2(x, 50.0), vec2(x + 57.0, 90.0), Color::WHITE)),
        );
    });
    let area: f32 = (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .map(|(x, y)| alpha(&img, x, y))
        .sum();
    assert!((area - 7200.0).abs() < 40.0, "area {area}, want 180 x 40");
}

#[test]
fn a_bend_seen_from_low_down_has_no_hole() {
    // There the two sides of a piece part by more than a right angle although nothing folds: the
    // outer one runs to the left while the inner one runs down.
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    let [from, to] = [vec2(190.0, 60.0), vec2(250.0, 150.0)];
    let outer = vec2(-80.0, 16.0);
    let mut apart = 0;
    for step in 0..48 {
        let inner = Vec2::from_angle(step as f32 * 7.5_f32.to_radians()) * 24.0;
        let corners = [from, from + outer, to + inner, to];
        let turns: [f32; 4] = std::array::from_fn(|i| {
            let [a, b, c] = [0, 1, 2].map(|k| corners[(i + k) % 4]);
            (b - a).cross(c - b)
        });
        if !turns.iter().all(|t| t * turns[0] > 0.0) {
            continue;
        }
        apart += usize::from(outer.dot(inner) < 0.0);
        let img = render(&mut kit, &ctx, |p| {
            p.ribbon(
                white,
                [
                    node(from, to, Color::WHITE),
                    node(from + outer, to + inner, Color::WHITE),
                ],
            );
        });
        let area: f32 = (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .map(|(x, y)| alpha(&img, x, y))
            .sum();
        let want = (0..4)
            .map(|i| corners[i].cross(corners[(i + 1) % 4]))
            .sum::<f32>()
            .abs()
            * 0.5;
        assert!((area - want).abs() < 0.02 * want, "{inner:?}: {area} px, want {want}");
    }
    assert!(apart > 2, "{apart} of them part by more than a right angle");
}

#[test]
fn a_strip_thinner_than_a_pixel_keeps_its_light() {
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    for wide in [0.1_f32, 0.3, 0.6, 1.0, 1.5] {
        let img = render(&mut kit, &ctx, |p| {
            // It climbs three pixels on its way, so it is seen at every place between two rows.
            p.ribbon(
                white,
                [(10.0, 100.0), (310.0, 103.0)].map(|(x, y)| node(vec2(x, y), vec2(x, y + wide), Color::WHITE)),
            );
        });
        let sums: Vec<f32> = (20..300).map(|x| (90..115).map(|y| alpha(&img, x, y)).sum()).collect();
        let mean = sums.iter().sum::<f32>() / sums.len() as f32;
        assert!((mean - wide).abs() < 0.04, "{wide} px wide: {mean} px of light");
        let (lo, hi) = sums.iter().fold((9.0_f32, 0.0_f32), |(l, h), &s| (l.min(s), h.max(s)));
        assert!(hi - lo < 0.25, "{wide} px wide: it flickers from {lo} to {hi}");
    }
}

#[test]
fn a_strip_that_turns_folds_or_ends_behind_the_eye_draws_nothing_wild() {
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    let deep = |a: Vec2, b: Vec2, d: [f32; 2]| RibbonNode {
        depth: d,
        ..node(a, b, Color::WHITE)
    };
    let nan = f32::NAN;
    let strips: [(&str, Vec<RibbonNode>); 6] = [
        (
            "a hairpin whose cross-sections cross",
            (0..12)
                .map(|i| {
                    let a = i as f32 * 0.3;
                    let to = vec2(a.cos(), a.sin());
                    node(
                        vec2(150.0, 100.0) - to * 8.0,
                        vec2(150.0, 100.0) + to * 40.0,
                        Color::WHITE,
                    )
                })
                .collect(),
        ),
        (
            "ends that change sides",
            vec![
                node(vec2(100.0, 60.0), vec2(100.0, 140.0), Color::WHITE),
                node(vec2(190.0, 140.0), vec2(190.0, 60.0), Color::WHITE),
            ],
        ),
        (
            "a cross-section with no length",
            vec![
                node(vec2(100.0, 60.0), vec2(100.0, 140.0), Color::WHITE),
                node(vec2(190.0, 100.0), vec2(190.0, 100.0), Color::WHITE),
            ],
        ),
        (
            "the same cross-section twice",
            vec![
                node(vec2(100.0, 60.0), vec2(100.0, 140.0), Color::WHITE),
                node(vec2(100.0, 60.0), vec2(100.0, 140.0), Color::WHITE),
                node(vec2(190.0, 60.0), vec2(190.0, 140.0), Color::WHITE),
            ],
        ),
        (
            "an end behind the eye",
            vec![
                deep(vec2(100.0, 60.0), vec2(100.0, 140.0), [4.0, 5.0]),
                deep(vec2(190.0, 60.0), vec2(190.0, 140.0), [0.02, 3.0]),
                deep(vec2(-9.0e4, 3.0e5), vec2(8.0e5, -2.0e5), [-0.01, 1.0]),
            ],
        ),
        (
            "numbers that are none",
            vec![
                node(vec2(100.0, 60.0), vec2(100.0, 140.0), Color::WHITE),
                node(vec2(190.0, 60.0), vec2(190.0, 140.0), Color::WHITE),
                node(vec2(nan, 60.0), vec2(250.0, f32::INFINITY), Color::WHITE),
            ],
        ),
    ];
    for (what, nodes) in strips {
        let img = render(&mut kit, &ctx, |p| p.ribbon(white, nodes.iter().copied()));
        let mut lit = 0;
        for (x, y) in (0..H).flat_map(|y| (0..W).map(move |x| (x, y))) {
            if alpha(&img, x, y) > 0.0 {
                lit += 1;
                assert!(
                    (98..=192).contains(&x) && (58..=142).contains(&y),
                    "{what}: light at {x}, {y}"
                );
            }
        }
        assert!(lit > 500, "{what}: only {lit} pixels are drawn");
        assert_eq!(kit.scene().non_finite_count(), 0, "{what}");
    }
}

#[test]
fn a_ribbon_takes_its_place_among_the_shapes() {
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    let band = |y: f32, tint: Color| [20.0, 300.0].map(|x| node(vec2(x, y), vec2(x, y + 40.0), tint));
    let img = render(&mut kit, &ctx, |p| {
        p.fill(
            &Shape::rect(Rect::from_xywh(40.0, 20.0, 100.0, 160.0)),
            Color::rgb_u32(0xFF0000),
        );
        p.ribbon(white, band(60.0, Color::rgb_u32(0x00FF00)));
        p.fill(
            &Shape::rect(Rect::from_xywh(80.0, 20.0, 30.0, 160.0)),
            Color::rgb_u32(0x0000FF),
        );
        p.ribbon(white, band(120.0, Color::rgb_u32(0x00FF00)));
    });
    for (x, y, want) in [
        (60, 30, [255, 0, 0, 255]),
        (60, 80, [0, 255, 0, 255]),
        (95, 80, [0, 0, 255, 255]),
        (95, 140, [0, 255, 0, 255]),
        (200, 100, [0, 0, 0, 0]),
    ] {
        assert_eq!(img.pixel(x, y), Some(want), "at {x}, {y}");
    }
    assert_eq!(kit.scene().draw_count(), 4);
}

#[test]
fn clip_opacity_straight_alpha_and_bloom_apply() {
    let (ctx, mut kit) = setup();
    let half = image(&mut kit, &ctx, 4, 4, |_, _| [255, 255, 255, 128]);
    let band = |tint: Color| [20.0, 300.0].map(|x| node(vec2(x, 60.0), vec2(x, 140.0), tint));
    let img = render(&mut kit, &ctx, |p| {
        p.set_opacity(0.5);
        p.clip(Rect::from_xywh(100.0, 80.0, 60.0, 200.0), 0.0);
        p.ribbon(half, band(Color::WHITE));
    });
    assert!((alpha(&img, 130, 100) - 0.25).abs() < 0.01, "{}", alpha(&img, 130, 100));
    for (x, y) in [(90, 100), (170, 100), (130, 70)] {
        assert_eq!(alpha(&img, x, y), 0.0, "outside the clip at {x}, {y}");
    }
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    let plain = render(&mut kit, &ctx, |p| p.ribbon(white, band(Color::WHITE)));
    let glowing = render(&mut kit, &ctx, |p| {
        p.layer(LayerOptions::bloom(), |p| p.ribbon(white, band(Color::WHITE)));
    });
    assert_eq!(plain.pixel(160, 50).expect("inside")[0], 0);
    assert!(
        glowing.pixel(160, 50).expect("inside")[0] > 8,
        "no bloom beside the strip"
    );
}

#[test]
fn a_full_list_draws_what_fits() {
    let (ctx, mut kit) = setup();
    let white = image(&mut kit, &ctx, 4, 4, |_, _| [255; 4]);
    let strip =
        |y: f32| (0..100).map(move |i| node(vec2(i as f32 * 3.0, y), vec2(i as f32 * 3.0, y + 30.0), Color::WHITE));
    let before = kit.scene().capacities();
    let img = render(&mut kit, &ctx, |p| {
        for i in 0..400 {
            p.ribbon(white, strip((i % 5) as f32 * 35.0));
        }
    });
    assert_eq!(alpha(&img, 150, 15), 1.0, "the first ones are drawn");
    assert!(kit.scene().dropped() > 0, "and the rest is counted");
    assert_eq!(kit.scene().capacities(), before, "the arena does not grow");
}
