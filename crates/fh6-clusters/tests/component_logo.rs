//! How light a picture stands in a dash's logo zone, read back from the drawing. A maker's logo is
//! print: as light as the labels beside it. TJX's logo keeps its own colour and shows three times
//! that light, less where it would read stronger than a live figure (Lead · Design, 2026-12-22 and
//! 23). The goldens draw names there and no picture, so nothing else sees it.
#![cfg(not(target_arch = "wasm32"))]
#![allow(
    clippy::expect_used,
    reason = "test: a picture or a dash that is not there should stop the test with its name"
)]

mod support;

use fh6_clusters::common::label::{logo_zone_at, LogoPrint, LogoVariant};
use fh6_clusters::{registry, review::STATES};
use fh6_core::ClusterTheme;
use fh6_kit::color::srgb_to_linear;
use fh6_kit::images::decode_png_mips;
use fh6_kit::testing::RgbaImage;
use fh6_kit::{vec2, ImageId, Logo, Palette, Rect, Shape, Vec2, View};

/// A white picture twice as wide as high: as a maker's logo, and in its own colour as TJX's.
fn white(gpu: &mut support::Gpu) -> [ImageId; 2] {
    let picture = RgbaImage {
        width: 64,
        height: 32,
        pixels: vec![255; 64 * 32 * 4],
    };
    let bytes = std::fs::read(support::save_shot("white_logo", &picture)).expect("the picture reads");
    let chain = decode_png_mips(&bytes, u32::MAX).expect("the picture decodes");
    [chain.clone(), chain.in_own_colour()].map(|chain| {
        gpu.kit
            .images_mut()
            .upload_mips(&gpu.ctx.device, &gpu.ctx.queue, &chain, "white logo")
            .expect("the picture uploads")
    })
}

fn zone_with(image: ImageId) -> Logo {
    Logo {
        image: Some(image),
        ..Logo::default()
    }
}

/// The light of a pixel over black.
fn light([r, g, b, _]: [u8; 4]) -> f32 {
    let [r, g, b] = [r, g, b].map(|v| srgb_to_linear(f32::from(v) / 255.0));
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[test]
fn a_logo_print_shows_its_light_over_a_body_and_over_clear_pixels() {
    let mut gpu = support::gpu();
    let [theirs, ours] = white(&mut gpu);
    let pal = Palette::family(&gpu.tokens, "raceDash");
    let wide = gpu.kit.font_choice(None).wide;
    let ink = pal.roles.ink_label.with_alpha(1.0).luminance();
    let zone = Rect::from_center_size(Vec2::ZERO, vec2(400.0, 200.0));
    let layout = support::shot_layout();
    for over_body in [true, false] {
        for (image, print, want) in [(theirs, 0.19, 0.19 * ink), (ours, 0.19, 0.57 * ink), (ours, 0.5, 0.75)] {
            let logo = zone_with(image);
            let img = gpu.render(&layout, |p, _| {
                if over_body {
                    p.fill(&Shape::rect(zone), pal.roles.oled_black);
                }
                logo_zone_at(
                    p,
                    zone,
                    &logo,
                    wide,
                    LogoVariant::Full,
                    &pal,
                    LogoPrint::new(print, over_body),
                );
            });
            let middle = img.over([0, 0, 0]).pixel(support::W / 2, support::H / 2);
            let seen = light(middle.expect("inside the picture"));
            assert!(
                (seen - want).abs() < 0.012,
                "print {print}, over a body {over_body}: {seen} for {want}"
            );
        }
    }
}

/// Over the overlay's clear pixels, and TJX's logo in the cockpit over a dash blocker too. There an
/// ink that is dim by its opacity shows more light (a car's logo and the labels, 0.43 for 0.17), so
/// TJX's logo is opaque.
#[test]
fn a_logo_has_the_light_of_the_dash_s_print_and_tjx_s_the_same_over_a_dash_blocker() {
    let mut gpu = support::gpu();
    let [theirs, ours] = white(&mut gpu);
    let mut wrong = Vec::new();
    for (theme, view, own, car) in [
        (ClusterTheme::BoschDdu, View::Cockpit, 0.527, 0.176),
        (ClusterTheme::Gt7CockpitPro, View::Cockpit, 0.50, 0.174),
        (ClusterTheme::ValkyrieLmp1, View::Cockpit, 0.546, 0.204),
        (ClusterTheme::ValkyrieLmp1, View::Hood, 0.546, 0.204),
        (ClusterTheme::AmgMbuxSupersport, View::Cockpit, 0.50, 0.174),
        (ClusterTheme::LiquidGlass, View::Cockpit, 0.40, 0.19),
        (ClusterTheme::LiquidGlass, View::Hood, 0.40, 0.19),
        (ClusterTheme::TeslaAdas, View::Cockpit, 0.50, 0.174),
        (ClusterTheme::TeslaAdas, View::Hood, 0.571, 0.291),
        (ClusterTheme::Gt7HoodPro, View::Hood, 0.40, 0.19),
    ] {
        let entry = registry::entry(theme).expect("registered");
        for (who, image, blocker, want) in [
            ("a car's logo", theirs, false, car),
            ("TJX's logo", ours, false, own),
            ("TJX's logo over a blocker", ours, true, own),
        ] {
            if blocker && view != View::Cockpit {
                continue;
            }
            let [bare, img] = [Logo::default(), zone_with(image)]
                .map(|logo| gpu.render_cluster_with(entry, view, &STATES[1], &logo, blocker));
            let pixels = |img: &RgbaImage| {
                img.pixels
                    .chunks_exact(4)
                    .map(|p| [p[0], p[1], p[2], p[3]])
                    .collect::<Vec<_>>()
            };
            let mut lit: Vec<f32> = pixels(&img)
                .into_iter()
                .zip(pixels(&bare))
                .filter(|(a, b)| a != b)
                .map(|(a, _)| light(a))
                .collect();
            lit.sort_by(f32::total_cmp);
            let seen = lit.get(lit.len() / 2).copied().unwrap_or(0.0);
            if (seen - want).abs() > 0.03 {
                wrong.push(format!("{theme} {view:?}, {who}: {seen:.3} for {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
