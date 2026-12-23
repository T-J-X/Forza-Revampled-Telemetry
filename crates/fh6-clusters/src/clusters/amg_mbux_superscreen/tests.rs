use super::geom::{Geom, CRESCENT_SAMPLES, RINGS, SKY_SAMPLES};
use super::hardware::crescent_polygon;
use super::*;
use fh6_kit::{GradientKind, LimiterStyle, Tokens};
use std::path::Path;

/// The repository's tokens (the AMG palette lives only there, not in `Tokens::default`).
fn tokens() -> Tokens {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/design_tokens.json");
    Tokens::load(&file).expect("data/design_tokens.json loads")
}

fn inside(outer: Rect, r: Rect) -> bool {
    outer.contains(r.min) && outer.contains(r.max)
}

fn circle_rect(c: Vec2, r: f32) -> Rect {
    Rect::from_center_size(c, Vec2::splat(r * 2.0))
}

#[test]
fn every_part_floats_inside_the_cockpit_envelope() {
    let t = Tokens::default();
    let env = t.layout.cockpit_envelope.inset(4.0);
    let g = Geom::COCKPIT;
    for side in [-1.0, 1.0] {
        for k in 0..=20 {
            let p = g.crescent_point(k as f32 / 20.0, 0.0, side);
            assert!(env.contains(p), "crescent at {p:?} leaves the envelope");
        }
        for t in [0.0, 1.0] {
            let a = g.band_angle(t, side);
            let p = g.tunnel + vec2(a.cos(), a.sin()) * (g.band_out + 4.0);
            assert!(env.contains(p), "band end {p:?} leaves the envelope");
        }
    }
    let zones = [
        g.assembly_rect,
        g.crescent_rect,
        g.widget_rect(g.g_widget, g.lens_margin),
        g.widget_rect(g.boost_widget, g.lens_margin),
        g.walls_rect,
        g.road_rect,
        g.dish_rect,
        circle_rect(g.gear, g.gear_cap * 0.6),
        circle_rect(g.speed, g.speed_cap * 0.5),
    ];
    for z in zones {
        assert!(inside(env, z), "{z:?} leaves the envelope");
    }
    // The widgets' titles above and their labels below stay inside too.
    for c in [g.g_widget, g.boost_widget] {
        assert!(c.y - g.widget_r - g.title_dy - g.label_cap > env.min.y);
        assert!(c.y + g.widget_r + 26.0 + g.unit_cap < env.max.y);
    }
    // The plates cover their parts: the left crescent (the right is its mirror), the walls and
    // the road.
    for k in 0..=20 {
        for inset in [0.0, 1.0] {
            assert!(g.crescent_rect.contains(g.crescent_point(k as f32 / 20.0, inset, -1.0)));
        }
    }
    assert!(g.crescent_glow_rect.contains(g.crescent_rect.min) && g.crescent_glow_rect.contains(g.crescent_rect.max));
    let (c, r) = g.ring(RINGS - 1);
    assert!(inside(g.walls_rect.expand(1.0), circle_rect(c, r)));
    assert!(g.road_rect.max.y >= g.floor_bottom && g.road_rect.max.x >= g.floor_bottom_half);
    assert!(inside(g.dish_rect.expand(1.0), circle_rect(g.g_widget, g.widget_r)));
}

#[test]
fn the_tunnel_bands_and_widgets_never_collide() {
    let g = Geom::COCKPIT;
    // The scale numerals (three digits at cap 22 are about 60 px wide, but the band runs nearly
    // upright, so a numeral spans about its cap height across the band) sit on the band, inside
    // the ticks (14 px majors, inward from the rim), as on the real display.
    assert!(g.scale_numeral_r - g.scale_cap > g.band_in);
    assert!(g.scale_numeral_r + g.scale_cap < g.band_out - 14.0);
    // The bands clear the crescents, and the widgets clear the bands.
    assert!(g.band_in > g.crescent_r + 6.0);
    for w in [g.g_widget, g.boost_widget] {
        assert!((w - g.tunnel).length() - g.widget_r > g.band_out + 20.0, "{w:?}");
    }
    // The rings grow from the far one by the horizon to just inside the crescents, spreading
    // further apart towards the driver (perspective).
    let (c0, r0) = g.ring(0);
    assert!((c0 - g.ring_far).length() < 2.0 && r0 > g.ring_far_r && r0 < g.ring_far_r + 4.0);
    for k in 1..RINGS {
        assert!(g.ring(k).1 > g.ring(k - 1).1);
    }
    for k in 2..RINGS {
        assert!(g.ring(k).1 - g.ring(k - 1).1 > g.ring(k - 1).1 - g.ring(k - 2).1);
    }
    let (c1, r1) = g.ring(RINGS - 1);
    assert!((c1 - g.tunnel).length() < 1e-3);
    assert!(r1 < g.crescent_r - g.crescent_w);
    // The far ring straddles the horizon and the road starts there.
    assert!(g.horizon > g.ring_far.y - r0 && g.horizon < g.ring_far.y + r0);
    assert!(g.floor()[0].y == g.horizon && g.floor_bottom > g.rpm.y + g.rpm_cap);
    // The sky plate's turn covers the window above the horizon.
    assert!(g.sky.max.y == g.horizon && g.sky.min.y < g.tunnel.y - r1 - 10.0);
    assert!(g.sky.width() > 2.0 * r1 + 40.0);
    // The rpm sits on the road under the horizon; the speed and its unit stay inside the tube.
    assert!(g.rpm.y - g.rpm_cap * 0.5 > g.horizon + 40.0);
    let (c, r) = g.ring(RINGS - 1);
    assert!((g.speed - c).length() + g.speed_cap < r + 20.0);
    // Three leaning digits end inside the rings with their upper corner, at 420 km/h too.
    let mut fonts = fh6_kit::Fonts::new().expect("embedded font");
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    fonts.load_dir(&dir).expect("assets/fonts");
    let face = fonts
        .find(NUMERAL_FAMILY, NUMERAL_WEIGHT, false)
        .expect("the speed's face");
    fonts.ensure_preloaded(face);
    let digits = TextStyle::new(face, g.speed_cap).set_figures();
    let half = (0..=420)
        .map(|v| fonts.set_width(v, &digits) - 0.5 * fonts.set_room(v, &digits))
        .fold(0.0, f32::max);
    let corner = vec2(
        half + g.speed_cap * 0.5 * NUMERAL_SLANT,
        g.speed.y - g.speed_cap * 0.5 - c.y,
    );
    assert!(corner.length() < r - 3.0, "the speed's corner at {}", corner.length());
    // The road logo lies on the road below the rpm unit.
    assert!(g.logo_far > g.rpm_unit.y + 10.0 && g.logo_near < g.floor_bottom && g.logo_lat < 1.0);
}

#[test]
fn the_sky_window_is_the_tunnel_above_the_horizon_and_leans_about_it() {
    let g = Geom::COCKPIT;
    let (c, r) = g.ring(RINGS - 1);
    let pivot = g.horizon_pivot();
    for tilt in [0.0_f32, 0.08, -0.14] {
        let mut pts = [Vec2::ZERO; SKY_SAMPLES];
        assert_eq!(g.sky_window(tilt, &mut pts), SKY_SAMPLES);
        for p in pts {
            // Leaned back onto the screen, every point is on the circle, on or above the horizon.
            let screen = pivot + (p - pivot).rotate(tilt);
            assert!(((screen - c).length() - r).abs() < 0.05, "{screen:?}");
            assert!(p.y <= g.horizon + 0.05, "{p:?}");
            assert!(p.x.is_finite() && p.y.is_finite());
        }
        // The window's ends sit on the horizon, and it passes over the top of the circle.
        assert!((pts[0].y - g.horizon).abs() < 0.05 && (pts[SKY_SAMPLES - 1].y - g.horizon).abs() < 0.05);
        let top = pts.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        assert!(top < g.horizon - r * 0.8);
    }
}

#[test]
fn the_crescents_are_lunes_with_pointed_tips() {
    let g = Geom::COCKPIT;
    let bottom = g.crescent_point(0.0, 0.0, -1.0);
    let top = g.crescent_point(1.0, 0.0, -1.0);
    assert!(bottom.y > top.y, "t runs upwards");
    assert!(bottom.x < 0.0 && top.x < 0.0, "the left crescent is on the left");
    assert!(
        g.crescent_width(0.0) < 0.5 && g.crescent_width(1.0) < 0.5,
        "pointed tips"
    );
    assert!(
        (g.crescent_width(0.5) - g.crescent_w).abs() < 0.5,
        "{}",
        g.crescent_width(0.5)
    );
    // The inner edge is one circular arc: every inner point is the same distance from the lune's
    // inner centre.
    let (d, r_in) = g.lune();
    let centre = g.tunnel + vec2(d, 0.0);
    for k in 1..20 {
        let q = g.crescent_point(k as f32 / 20.0, 1.0, -1.0);
        assert!(((q - centre).length() - r_in).abs() < 0.5, "{q:?}");
    }
    // The right crescent mirrors the left one.
    for t in [0.0, 0.3, 0.7, 1.0] {
        let l = g.crescent_point(t, 0.5, -1.0);
        let r = g.crescent_point(t, 0.5, 1.0);
        assert!((l.x + r.x).abs() < 1e-3 && (l.y - r.y).abs() < 1e-3);
    }
    let mut pts = [Vec2::ZERO; CRESCENT_SAMPLES * 2];
    assert_eq!(crescent_polygon(&g, 1.0, &mut pts), CRESCENT_SAMPLES * 2);
    assert!(pts.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
}

#[test]
fn the_dash_follows_the_global_weather_setting() {
    use fh6_core::config::AppConfig;
    let mut cfg = AppConfig::default();
    let theme = fh6_core::theme::ClusterTheme::AmgMbuxSuperscreen;
    assert_eq!(crate::weather::mode(&cfg, theme), Some(weather::WeatherMode::Auto));
    cfg.weather = weather::WeatherMode::Rain;
    assert_eq!(crate::weather::mode(&cfg, theme), Some(weather::WeatherMode::Rain));
}

#[test]
fn the_default_palette_is_the_amg_red_and_only_the_shift_is_white() {
    let pal = own_palette(&tokens());
    let [r, g, b, _] = pal.primary.to_srgb8();
    assert!(r > 200 && g < 40 && b < 60, "primary {r} {g} {b}");
    let [r, g, b, _] = pal.shift.to_srgb8();
    assert!(r > 240 && g > 240 && b > 240, "shift {r} {g} {b}");
}

#[test]
fn the_scales_grow_by_whole_steps_and_ignore_bad_values() {
    assert_eq!(grown(TORQUE_FULL, 100.0), TORQUE_FULL);
    assert_eq!(grown(TORQUE_FULL, TORQUE_FULL * 0.96), TORQUE_FULL + SCALE_STEP);
    assert_eq!(grown(POWER_FULL, POWER_FULL * 1.5), POWER_FULL + 2.0 * SCALE_STEP);
    assert_eq!(grown(SCALE_STEP, f32::NAN), SCALE_STEP);
    assert_eq!(grown(SCALE_STEP, f32::INFINITY), SCALE_STEP);
    // Bounded even for a huge value.
    assert!(grown(SCALE_STEP, 1e12) <= SCALE_STEP * 65.0);
}

#[test]
fn the_units_follow_the_users_choice() {
    assert_eq!(speed_unit(SpeedUnit::Kmh), "km/h");
    assert_eq!(speed_unit(SpeedUnit::Mph), "mph");
    assert_eq!(power_unit(PowerUnit::Kw), "kW");
    assert_eq!(torque_unit(PowerUnit::Kw), "Nm");
    assert_eq!(power_unit(PowerUnit::Hp), "hp");
    assert_eq!(torque_unit(PowerUnit::Hp), "lb-ft");
}

#[test]
fn static_parts_stay_under_the_static_light_cap() {
    let pal = own_palette(&tokens());
    let c = static_ink(pal.roles.ink, STATIC_LUMA);
    let [r, g, b, _] = c.to_srgb8();
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let luma = 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
    assert!(luma <= 0.20 + 0.01, "static ink luma {luma}");
}

#[test]
fn the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold() {
    let lights = |dash: &AmgMbuxSuperscreen, pal: &Palette| -> Vec<Option<Color>> { vec![dash.lamps.white(pal)] };
    let theme = fh6_core::ClusterTheme::AmgMbuxSuperscreen;
    crate::no_gpu::assert_follows_the_limiter_style(theme, AmgMbuxSuperscreen::new, lights);
    // The near rings, the crescents' edges and the strip are on one switch: red for as long as the
    // cells burn, through every bounce.
    crate::no_gpu::assert_strip_on_the_limiter(
        theme,
        AmgMbuxSuperscreen::new,
        |dash| dash.lamps,
        |dash, pal| dash.drive.late().then(|| dash.cue(pal)),
    );
    crate::no_gpu::assert_rev_light_stays_through_a_bounce(theme, AmgMbuxSuperscreen::new, |d| d.drive.fill);
}

/// The shift or limiter look, the cells' light, the hold and the first hot ring on each frame of the
/// bounce sequence.
fn bounce_frames() -> Vec<(bool, bool, bool, f32)> {
    let mut frames = Vec::new();
    crate::no_gpu::drive_bounce(
        fh6_core::ClusterTheme::AmgMbuxSuperscreen,
        AmgMbuxSuperscreen::new,
        LimiterStyle::Strobe,
        |_, dash, _| {
            let d = &dash.drive;
            frames.push((d.late(), dash.lamps.light() > 0.0, d.held, dash.hot_from()));
        },
    );
    frames
}

#[test]
fn the_near_rings_hold_from_the_shift_point_through_a_bounce() {
    // Lead Design, 2026-12-22: steady from the shift point on, also while the engine bounces off
    // its limiter; only the cells follow the limiter itself.
    let frames = bounce_frames();
    let first = frames.iter().position(|f| f.0).expect("the shift point is crossed");
    assert!(
        !frames[first].1 && !frames[first].2,
        "the shift point, under the limiter"
    );
    // 4th gear: from the shift point to the end of the 8% bounce.
    assert!(frames[first..102].iter().all(|f| f.0), "the shift look drops");
    assert!(frames[12..102].iter().all(|f| f.2), "the road and the underline drop");
    let switches = frames[12..102].windows(2).filter(|w| w[0].1 != w[1].1).count();
    assert!(switches >= 18, "the cells follow the bounce: {switches}");
    // The revs fall in the same gear: gone by the first stage, and no pale ring is left over.
    assert!(!frames[137].0 && !frames[137].2);
    // The top gear: nothing at the shift point (RL17), then the limiter look, held.
    let top = 138 + frames[138..].iter().position(|f| f.0).expect("the limiter is reached");
    assert!(frames[top].1, "the top gear shows only the limiter");
    assert!(frames[top..].iter().all(|f| f.0 && f.2));
}

#[test]
fn a_car_that_shifts_far_under_its_limiter_shows_the_pale_rings_too() {
    let mut dash = None;
    crate::no_gpu::drive_bounce(
        fh6_core::ClusterTheme::AmgMbuxSuperscreen,
        AmgMbuxSuperscreen::new,
        LimiterStyle::Strobe,
        |i, d, _| {
            if i == 0 {
                dash = Some(d.clone());
            }
        },
    );
    let mut dash = dash.expect("one frame");
    // The learned table and the driver's profile both go down to 80% of the limiter and less.
    for fill in [0.55, 0.80, 0.90, 0.944, 1.0] {
        dash.drive.fill = fill;
        dash.drive.shift = true;
        assert_eq!(dash.drive.heat(), 1.0, "{fill}: full strength at the shift point");
        let rings = fill * RINGS as f32 - dash.hot_from();
        assert!(rings >= 2.0 - 1e-3, "{fill}: {rings} pale rings");
        dash.drive.shift = false;
        assert_eq!(dash.hot_from(), 9.0, "{fill}: the red zone below the shift point");
    }
    assert!(dash.drive.heat() > 0.99, "the heat builds under the shift point");
}

#[test]
fn the_shift_is_white_and_the_limiter_is_red_and_holds() {
    // The board of 2026-12-22 (limiter-style/board/superscreen): the same parts, two colours.
    let mut looks = Vec::new();
    crate::no_gpu::drive_bounce(
        fh6_core::ClusterTheme::AmgMbuxSuperscreen,
        AmgMbuxSuperscreen::new,
        LimiterStyle::Strobe,
        |_, dash, pal| {
            looks.push((
                dash.drive.late(),
                dash.drive.held,
                dash.drive.pale(),
                dash.cue(pal),
                *pal,
            ))
        },
    );
    let first = looks.iter().position(|l| l.0).expect("the shift point is crossed");
    let (_, held, pale, cue, pal) = looks[first];
    assert!(!held && pale, "the shift point comes first");
    assert_eq!(cue, pal.shift_lamp().intensity(EDGE_LIGHT));
    for (i, (_, held, pale, cue, pal)) in looks.iter().enumerate().take(102).skip(12) {
        assert!(*held && !*pale, "frame {i}: the limiter look holds");
        assert_eq!(*cue, pal.roles.warning.intensity(EDGE_LIGHT), "frame {i}");
    }
}

#[test]
fn a_cell_burns_inside_the_gap_and_its_42_px() {
    let g = Geom::COCKPIT;
    let heart = CELL.reach();
    assert!(g.cell_bed.x <= 42.0 && g.cell_bed.y <= 42.0, "{:?}", g.cell_bed);
    assert!(heart.x <= g.cell_bed.x && heart.y <= g.cell_bed.y, "{heart:?}");
    let (_, r) = g.lune();
    let (d, _) = g.lune();
    for side in [-1.0_f32, 1.0] {
        let at = g.cell(side);
        assert_eq!(at.y, g.tunnel.y);
        // The bed has round ends: it is as wide as this between them, and nowhere wider.
        let (half, straight) = (0.5 * g.cell_bed.x, 0.5 * (g.cell_bed.y - g.cell_bed.x));
        for dy in [-straight, 0.0, straight] {
            let x = (at.x - g.tunnel.x).abs();
            let (inner, outer) = (x - half, x + half);
            // The tube ends before the bed, and the crescent's line of light starts after it.
            let (_, tube) = g.ring(RINGS - 1);
            assert!(inner >= (tube * tube - dy * dy).sqrt(), "{inner} at {dy}");
            let line = r - EDGE_W * 0.75;
            assert!(outer <= (line * line - dy * dy).sqrt() - d + 0.05, "{outer} at {dy}");
        }
    }
}

#[test]
fn a_dark_shift_colour_is_lifted_over_the_build_up() {
    // The driver's own palette may have a shift colour darker than its build-up (RL11).
    let mut seen = 0;
    crate::no_gpu::drive_bounce(
        fh6_core::ClusterTheme::AmgMbuxSuperscreen,
        AmgMbuxSuperscreen::new,
        LimiterStyle::Strobe,
        |_, dash, pal| {
            if !dash.drive.pale() {
                return;
            }
            let mut dark = *pal;
            dark.shift = pal.shift.intensity(0.02);
            assert_eq!(dash.cue(&dark), dark.shift_lamp().intensity(EDGE_LIGHT));
            assert!(dash.cue(&dark).luminance() > 10.0 * dark.shift.luminance());
            seen += 1;
        },
    );
    assert!(seen > 0, "no shift frame was seen");
}

#[test]
fn the_cells_start_lit_when_the_dash_comes_back_on_the_limiter() {
    let lights = |gap: Option<u32>| {
        let mut frames = Vec::new();
        crate::no_gpu::drive_held_with_a_gap(
            fh6_core::ClusterTheme::AmgMbuxSuperscreen,
            AmgMbuxSuperscreen::new,
            LimiterStyle::Strobe,
            gap,
            |_, dash, _| frames.push((dash.drive.held, dash.lamps.light())),
        );
        frames
    };
    let plain = lights(None);
    let dark = plain
        .iter()
        .position(|f| f.0 && f.1 == 0.0)
        .expect("the strobe is dark");
    let back = lights(Some(dark as u32));
    assert_eq!(plain[..dark], back[..dark]);
    assert_eq!(back[dark], (true, 1.0), "frame {dark} after a pause");
}

#[test]
fn the_red_dots_and_their_ground_stay_in_the_gap() {
    let g = Geom::COCKPIT;
    let (d, r) = g.lune();
    let (_, tube) = g.ring(RINGS - 1);
    // The ground ends where the gap closes: no corner of it lies on a crescent or on the tube.
    for i in 0..GAP_SLABS {
        for q in g.gap_slab(i, 0.5) {
            let outer = (q + vec2(d, 0.0)).length();
            assert!(outer <= r - 3.0, "slab {i}: {q:?} is {outer} of {r} on the crescent");
            assert!(q.length() >= tube + 1.0, "slab {i}: {q:?} is on the tube");
        }
    }
    let (mut most, mut faint) = (0, 0);
    let rows = gap_rows(&g);
    assert_eq!(rows[0].dy, 0.0);
    assert!(
        rows.last().is_some_and(|r| r.dy > 0.9 * g.gap_top()),
        "the rows reach the end"
    );
    for row in &rows {
        let (near, far) = g.gap(row.dy);
        let (from, to) = row.ends();
        assert!(
            from >= near - 1e-3 && to <= far + 1e-3,
            "{row:?} leaves {near} to {far}"
        );
        most = most.max(row.count);
        // Every dot has the light of its own angle: full at 9 and 3 o'clock, nothing at the end.
        for side in [-1.0_f32, 1.0] {
            let paint = row.paint(g.tunnel, side, Color::WHITE);
            let GradientKind::Linear { start, end } = paint.kind else {
                panic!("a row fades along its length");
            };
            for j in 0..row.count {
                let x = row.x + j as f32 * GAP_PITCH;
                let at = g.tunnel.x + side * x;
                let light = paint.sample((at - start.x) / (end.x - start.x)).a;
                let from_side = row.dy.atan2(x).to_degrees();
                let asked = (from_side / 58.0 * 90.0).to_radians().cos().powi(2);
                assert!((light - asked).abs() < 0.01, "{row:?}, {x}: {light}, asked {asked}");
                if from_side > 56.0 {
                    assert!(light < 0.006, "{row:?}, {x}: {light} at the end");
                    faint += 1;
                }
            }
        }
    }
    assert!(faint >= 10, "{faint} dots at the ends");
    assert!((4..=16).contains(&most), "{most} dots in the longest row");
}
