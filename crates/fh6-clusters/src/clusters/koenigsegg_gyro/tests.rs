use super::motion::TILT_MAX;
use super::*;
use fh6_core::ClusterTheme;

#[test]
fn the_turned_frame_stays_inside_the_envelope() {
    let [ex, ey, ew, eh] = geom::ENVELOPE;
    // The body's corners and the narrower post's, as the board draws them (with 5 px of rim).
    let (bx, by0, by1) = (W * 0.56 + 5.0, -H * 0.5 - 0.09 * W - 5.0, H * 0.5 + 0.04 * W + 5.0);
    let (px, py) = (W * 0.125 + 5.0, H * 0.5 + 0.07 * W + 5.0);
    // The hub's chord ends, where its segment reaches lowest and widest.
    let (hx, hy) = (geom::HUB_HALF, geom::HUB_BOT);
    let body = [
        [-bx, by0],
        [bx, by0],
        [-bx, by1],
        [bx, by1],
        [-px, py],
        [px, py],
        [-hx, hy],
        [hx, hy],
    ];
    for deg in [-TILT_MAX, TILT_MAX] {
        let (s, co) = deg.to_radians().sin_cos();
        for [x, y] in body {
            let (rx, ry) = (C.x + x * co - y * s, C.y + x * s + y * co);
            assert!(rx > ex && rx < ex + ew && ry > ey && ry < ey + eh, "{rx} {ry}");
        }
    }
}

#[test]
fn the_fallback_hub_runs_from_its_arc_top_to_its_chord() {
    let hub = hub_outline();
    let top = hub.iter().map(|q| q.y - C.y).fold(f32::MAX, f32::min);
    let ends = [hub[0], hub[16]];
    assert!((top - geom::HUB_TOP).abs() < 0.5, "{top}");
    for q in ends {
        assert!((q.y - C.y - geom::HUB_BOT).abs() < 0.5, "{q:?}");
        assert!(((q.x - C.x).abs() - geom::HUB_HALF).abs() < 0.5, "{q:?}");
    }
}

#[test]
fn padded_digits_keep_the_leading_zeros() {
    let mut b = [0u8; 5];
    assert_eq!(padded(0, 4, &mut b), "0000");
    assert_eq!(padded(8250, 4, &mut b), "8250");
    assert_eq!(padded(12_345, 4, &mut b), "12345");
    assert_eq!(padded(7, 3, &mut b), "007");
}

#[test]
fn only_the_arrows_follow_the_limiter_style() {
    crate::no_gpu::assert_follows_the_limiter_style(ClusterTheme::KoenigseggGyro, KoenigseggGyro::new, |dash, pal| {
        vec![Some(dash.arrow_light(pal))]
    });
}

/// The shift is the brightest moment: while the limiter look holds no lit cell is above 0.50, and
/// that light is the same on all its frames, in every style.
#[test]
fn the_rings_lit_cells_calm_down_on_the_limiter() {
    for style in fh6_kit::LimiterStyle::ALL {
        let (mut calm, mut full) = (0, 0);
        crate::no_gpu::drive_held(
            ClusterTheme::KoenigseggGyro,
            KoenigseggGyro::new,
            style,
            |i, dash, _| {
                let held = dash.sig.limiter_held;
                *(if held { &mut calm } else { &mut full }) += 1;
                for color in [dash.palette.roles.ink, dash.palette.accent] {
                    let light = dash.cell_light(color).luminance();
                    let want = if held { CALM } else { color.luminance() };
                    assert!((light - want).abs() < 0.01, "{style}, frame {i}: {light}, not {want}");
                }
            },
        );
        assert!(
            calm >= 27 && full >= 27,
            "{style}: {calm} frames on the limiter, {full} off it"
        );
    }
}
