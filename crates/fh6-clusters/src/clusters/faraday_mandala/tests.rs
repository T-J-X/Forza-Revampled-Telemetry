//! Unit tests of the layout and the dash's own state (no GPU): the physics has its own in
//! `physics.rs`, and the renders are checked by the golden harness and `dash_gates`.
use super::*;
use crate::review::{DriveContext, Driver};
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::LIMITER_HOLD_S;

/// The cockpit envelope (local px): x −720..720, y −320..240.
const ENVELOPE: Rect = Rect {
    min: Vec2 { x: -720.0, y: -320.0 },
    max: Vec2 { x: 720.0, y: 240.0 },
};

#[test]
fn the_onset_has_a_two_percent_guard() {
    // Rises only above 7% throttle, falls flat only at or below 5%: feathering between does not
    // flicker the surface (RESEARCH.md §7, the 2% design guard).
    assert!(!stands(false, 0.0));
    assert!(!stands(false, 0.06));
    assert!(!stands(false, ONSET_ON));
    assert!(stands(false, 0.08));
    assert!(stands(true, 0.06));
    assert!(stands(true, 0.051));
    assert!(!stands(true, ONSET_OFF));
    assert!(!stands(true, f32::NAN));
    let mut was = false;
    for t in [0.08, 0.06, 0.055, 0.06, 0.052] {
        was = stands(was, t);
        assert!(was, "feathering at {t} must hold the waves");
    }
}

/// Whether `r`, round the dish's middle, lies in the envelope, which is round the cockpit anchor.
fn inside(r: Rect) -> bool {
    let up = vec2(0.0, -hardware::RISE);
    let (min, max) = (r.min + up, r.max + up);
    min.x >= ENVELOPE.min.x && min.y >= ENVELOPE.min.y && max.x <= ENVELOPE.max.x && max.y <= ENVELOPE.max.y
}

#[test]
fn every_piece_stays_inside_the_cockpit_envelope() {
    let g = COCKPIT;
    assert!(inside(hardware::FRAME), "the plate's frame");
    for sx in [-1.0, 1.0] {
        assert!(inside(hardware::side_rect(hardware::POD, sx)), "a side display");
    }
    // The body's round top and its flat foot.
    let body = Rect::from_points(
        vec2(-hardware::BODY_R, -hardware::BODY_R),
        vec2(hardware::BODY_R, hardware::FOOT),
    );
    assert!(inside(body) && inside(g.logo));
}

#[test]
fn the_readouts_sit_in_their_windows_and_the_gear_on_the_black_middle() {
    let g = COCKPIT;
    // The gear's widest ("10") and its cap stay on the black middle, inside the brim.
    // Lead Design now requires a new gear whole and still on its first frame (TASK.md, item 3).
    // Keep v20 (G23)'s previous 24 px / 1.12 entry as an additional envelope stress case.
    for gear in [Gear::Forward(10), Gear::Neutral, Gear::Reverse, Gear::Forward(8)] {
        let mut glyph = HeroGear::new(&Tokens::default());
        glyph.snap(Gear::Forward(1));
        glyph.update(gear, 0.0, 0.0);
        let (slide, size) = glyph.entry();
        assert_eq!(
            (slide, size),
            (0.0, 1.0),
            "the shared first frame must be whole and still"
        );
        assert_eq!(glyph.gear(), gear);
        let share = entry_share(gear);
        let label = gear.label();
        let half = vec2(gear_width(label), g.gear_cap) * 0.5;
        assert!(half.length() < g.still_r, "gear {label} reaches {}", half.length());
        for (slide, size) in [(slide, size), (24.0, 1.12)] {
            let grown = 1.0 + (size - 1.0) * share;
            let entering = vec2(half.x * grown, half.y * grown + slide.abs() * share);
            assert!(
                entering.length() < g.still_r,
                "gear {label} entering reaches {} (slide {slide}, scale {size})",
                entering.length()
            );
        }
    }
    // Every line of digits and unit stands in the middle of its window with air on either side, measured in
    // the faces it is set in: the speed in both units, the rpm of a car with four digits and with five.
    let (fonts, digits, label, _) = faces();
    let label = TextStyle {
        weight: PRINT_WEIGHT,
        ..TextStyle::new(label, UNIT_CAP)
    };
    let half = vec2(hardware::WINDOW[1], hardware::WINDOW[2]) * 0.5;
    for (unit, cap, cells) in [
        ("MPH", g.speed_cap, 3.0),
        ("KM/H", g.speed_cap, 3.0),
        ("RPM", g.rpm_cap, 4.0),
        ("RPM", RPM_FIVE_CAP, 5.0),
    ] {
        let cell = fonts.tabular_cell(&TextStyle::new(digits, cap));
        let line = Line::new(cells * cell, cap, fonts.measure(unit, &label).width);
        let air = (line.start + half.x, half.x - line.end);
        assert!(
            air.0 >= 8.0 && air.1 >= WINDOW_AIR,
            "{unit}, {cells} digits: air {air:?}"
        );
        assert!(
            (air.0 - air.1).abs() < 8.0,
            "{unit}, {cells} digits: off the middle, {air:?}"
        );
        // The unit keeps the least cap of a live dash (V8).
        assert!(line.unit * UNIT_CAP >= 17.7, "{unit} at cap {}", line.unit * UNIT_CAP);
        assert!(
            0.5 * cap + 10.0 < half.y,
            "{unit}: digits of cap {cap} in a window of {half:?}"
        );
    }
    assert_eq!((g.speed.x, g.rpm.x), (hardware::WINDOW[0], -hardware::WINDOW[0]));
    // With the response line the rpm moves up, and the two keep apart inside the window.
    let top = g.rpm.y - RESPONSE_LIFT - 0.5 * g.rpm_cap;
    let under = g.rpm.y - RESPONSE_LIFT + 0.5 * g.rpm_cap;
    assert!(top > -half.y + 10.0 && g.response.y + 0.5 * g.label_cap < half.y - 10.0);
    assert!(
        g.response.y - 0.5 * g.label_cap - under >= 8.0,
        "rpm over the response line"
    );
    assert!(g.response.x > -hardware::WINDOW[0] - half.x + 12.0);
}

#[test]
fn the_plate_geometry_matches_the_recipe() {
    // The recipe draws the plate the cluster lays its live parts over; its constants are kept in
    // step by hand, so read them from its source.
    let recipe = include_str!("../../../../../tools/asset-forge/src/recipes/faraday_mandala.rs");
    let cast = include_str!("../../../../../tools/asset-forge/src/recipes/faraday_mandala/cast.rs");
    let turned = include_str!("../../../../../tools/asset-forge/src/recipes/faraday_mandala/turned.rs");
    let has = |source: &str, line: String| assert!(source.contains(&line), "the recipe lacks `{line}`");
    let f = hardware::FRAME;
    has(
        recipe,
        format!(
            "pub const FRAME: [f32; 4] = [{:.1}, {:.1}, {:.1}, {:.1}];",
            f.min.x, f.min.y, f.max.x, f.max.y
        ),
    );
    has(recipe, format!("pub const RISE: f32 = {:.1};", hardware::RISE));
    has(
        recipe,
        format!("pub const SHADE_HALF: f32 = {:.1};", hardware::SHADE_HALF),
    );
    let p = hardware::POD;
    has(
        recipe,
        format!(
            "pub const POD: [f32; 4] = [{:.1}, {:.1}, {:.1}, {:.1}];",
            p[0], p[1], p[2], p[3]
        ),
    );
    // The window is the housing's opening, one wall in from its outline.
    let wall = 0.5 * (p[1] - hardware::WINDOW[1]);
    has(turned, format!("const HOUSING_W: f32 = {wall:.1};"));
    assert_eq!(
        hardware::WINDOW,
        [p[0], p[1] - 2.0 * wall, p[2] - 2.0 * wall, p[3] - wall]
    );
    has(cast, format!("const R_OUT: f32 = {:.1};", hardware::BODY_R));
    has(cast, format!("const FOOT: f32 = {:.1};", hardware::FOOT));
    has(cast, format!("const PLATE_R: f32 = {:.1};", hardware::PLATE_R));
    let track = hardware::TRACK;
    has(
        cast,
        format!("const TRACK: (f32, f32) = ({:.1}, {:.1});", track.0, track.1),
    );
    has(turned, format!("const BEZEL: (f32, f32) = ({:.1}, ", hardware::DISH.1));
    has(
        turned,
        format!(
            "const COLLAR: (f32, f32) = ({:.1}, {:.1});",
            hardware::GLASS_R,
            hardware::DISH.0
        ),
    );
    for (name, tube) in [
        ("ARC", hardware::ARC),
        ("THIN", hardware::THIN),
        ("ZONE", hardware::ZONE),
    ] {
        let at = turned.find(&format!("const {name}: Tube = Tube {{"));
        let body = at.map_or("", |at| turned[at..].split('}').next().unwrap_or(""));
        for (field, value) in [("axis", tube.axis), ("glass", tube.glass), ("core", tube.core)] {
            assert!(
                body.contains(&format!("{field}: {value:?},")),
                "{name}: {field} {value}"
            );
        }
    }
    // The recipe's scale starts where the arc does.
    has(
        turned,
        format!("const SCALE_FROM: f32 = {:.1};", COCKPIT.arc_start.to_degrees()),
    );
    has(
        turned,
        format!("const SCALE_SWEEP: f32 = {:.1};", COCKPIT.arc_sweep.to_degrees()),
    );
}

#[test]
fn the_metals_edges_lie_under_the_plate() {
    // Its outer edge under the bezel's roll, its inner one under the collar: no edge of it ever shows.
    assert!(COCKPIT.metal_r >= hardware::DISH.1 + 1.0 && COCKPIT.metal_r < hardware::SHADE_HALF);
    const { assert!(hardware::DISH.0 > hardware::GLASS_R) };
    const { assert!(THIN.axis + THIN.glass < hardware::DISH.0) };
    // The arc's tube lies between the bezel and the scale's track.
    const { assert!(ARC.axis - ARC.glass > hardware::DISH.1) };
    const { assert!(ARC.axis + ARC.glass < hardware::TRACK.0) };
}

/// Advance widths (font units of 1000, cap height 688) of Saira Condensed Bold's digits, read from
/// `assets/fonts/saira-condensed/SairaCondensed-Bold.ttf` (`hmtx`), the gear's face.
fn gear_width(text: &str) -> f32 {
    let units: f32 = text
        .chars()
        .map(|c| match c {
            '0' => 477.0,
            '1' => 310.0,
            '8' => 487.0,
            'N' => 523.0,
            'R' => 494.0,
            _ => 487.0,
        })
        .sum();
    units / 688.0 * COCKPIT.gear_cap
}

/// The readouts' own faces as the kit loads them (no GPU): Exo 2 at 400 and 600, and Saira Condensed at 700.
fn faces() -> (fh6_kit::Fonts, FontId, FontId, FontId) {
    let read = |file: &str| {
        let path = format!("{}/../../assets/fonts/{file}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(path).expect("the faces are in git")
    };
    let mut fonts = fh6_kit::Fonts::new().expect("the kit's embedded fonts load");
    let exo = read("exo-2/Exo2[wght].ttf");
    let digits = fonts.load(exo.clone(), Some(400)).expect("Exo 2 at 400");
    let label = fonts.load(exo, Some(600)).expect("Exo 2 at 600");
    let narrow = read("saira-condensed/SairaCondensed-Bold.ttf");
    let narrow = fonts.load(narrow, None).expect("Saira Condensed at 700");
    (fonts, digits, label, narrow)
}

#[test]
fn the_hood_layout_keeps_the_plate_inside_the_hood_envelope() {
    // `draw` translates then scales, so a local point lands at HOOD_SCALE · p + HOOD_OFFSET; the
    // hood envelope is y −220..180 (tokens).
    let f = hardware::FRAME;
    let top = (f.min.y - hardware::RISE) * HOOD_SCALE + HOOD_OFFSET.y;
    let bottom = (f.max.y - hardware::RISE) * HOOD_SCALE + HOOD_OFFSET.y;
    assert!(top >= -220.0, "top {top}");
    assert!(bottom <= 180.0, "bottom {bottom}");
}

/// The surface a gear change shows, as the complex factor every wave carries: its sign times
/// e^(i slip). Its size is the waves' height share; a jump in it is a cut.
fn surface(c: &GearChange) -> (f32, f32) {
    let (s, co) = c.slip().sin_cos();
    (c.sign() * co, c.sign() * s)
}

fn step_of(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

#[test]
fn a_gear_change_slips_half_a_wave_then_regrows_without_a_cut() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(3), dt, true, false);
    assert_eq!((c.sign(), c.slip()), (1.0, 0.0));
    assert!(c.front(203.0).is_none());
    c.update(Gear::Forward(4), dt, false, false);
    // The slip starts; the pattern is still whole (no regrowth yet), so nothing is cut.
    assert!(c.slip() > 0.0 && c.front(203.0).is_none());
    let mut last = surface(&c);
    let mut regrew_at = None;
    for frame in 0..60 {
        c.update(Gear::Forward(4), dt, false, false);
        let now = surface(&c);
        assert!(step_of(last, now) < 0.7, "the surface jumps at frame {frame}");
        last = now;
        if regrew_at.is_none() && c.front(203.0).is_some() {
            regrew_at = Some(frame);
            // The regrowth starts at the slip's midpoint, a quarter wave in.
            assert!(
                (c.slip() - 0.5 * PI).abs() < 0.7,
                "regrowth starts at slip {}",
                c.slip()
            );
        }
    }
    assert!(regrew_at.is_some());
    assert_eq!((c.sign(), c.slip()), (-1.0, 0.0));
    assert!(!c.running());
}

#[test]
fn a_gear_change_turns_the_drawn_surface_upside_down() {
    // F5 of the research notes: half a response period later a Faraday surface is its own negative, crests
    // where the troughs were. The dash's gear change is that half period, read off the waves it draws.
    let (mut c, d) = (bare(), Drive::new());
    let third = revs(5_000.0);
    let fourth = Signals {
        gear: Gear::Forward(4),
        ..third
    };
    let mut drive = |sig: &Signals, frames: usize| {
        for _ in 0..frames {
            d.step(&mut c, sig, 1.0 / 60.0);
        }
        c.metal.standing
    };
    let before = drive(&third, 240);
    let half_way = drive(&fourth, 3);
    let after = drive(&fourth, 240);
    let heights = |w: &fh6_kit::StandingWaves| -> Vec<f32> {
        (0..400)
            .map(|i| {
                let (s, co) = (2.4 * i as f32).sin_cos();
                w.sample(COCKPIT.dish + vec2(co, s) * (100.0 + 0.25 * i as f32)).height
            })
            .collect()
    };
    let (before, half_way, after) = (heights(&before), heights(&half_way), heights(&after));
    let crest = before.iter().fold(0.0_f32, |m, h| m.max(h.abs()));
    assert!(crest > 0.1, "no waves at 5,000 rpm: {crest}");
    let furthest =
        |a: &[f32], b: &[f32], sign: f32| a.iter().zip(b).fold(0.0_f32, |m, (a, b)| m.max((a - sign * b).abs()));
    assert!(
        furthest(&after, &before, -1.0) < 0.01 * crest,
        "the new gear's surface is not the old one's negative"
    );
    // On the way it is neither.
    assert!(furthest(&half_way, &before, 1.0) > 0.2 * crest);
    assert!(furthest(&half_way, &before, -1.0) > 0.2 * crest);
}

#[test]
fn the_dish_never_goes_dark_through_a_gear_change() {
    // The v16 render showed frames 43–46 flat: the regrowth started outside the rim, and the flip
    // scaled the waves' height through 0. Now the height stays whole (the phase slips) and the
    // rim band stands from the regrowth's first frame.
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    let metal_r = 203.0;
    c.update(Gear::Forward(3), dt, true, false);
    c.update(Gear::Forward(4), dt, false, false);
    let mut frames = 0;
    while c.running() && frames < 120 {
        let (p, q) = surface(&c);
        assert!(
            ((p * p + q * q).sqrt() - 1.0).abs() < 1e-5,
            "frame {frames}: the waves lose height"
        );
        let shown = c.front(metal_r).map_or(1.0, |r| 1.0 - (r / metal_r).powi(2));
        assert!(shown >= 0.65, "frame {frames} after the change shows {shown}");
        c.update(Gear::Forward(4), dt, false, false);
        frames += 1;
    }
    assert!(!c.running(), "the change ends");
    // The regrowth's first frame already has most of the dish standing.
    let mut d = GearChange::new();
    d.update(Gear::Forward(3), dt, true, false);
    d.update(Gear::Forward(4), dt, false, false);
    while d.front(metal_r).is_none() {
        d.update(Gear::Forward(4), dt, false, false);
    }
    assert!(d.front(metal_r).is_some_and(|r| r <= 0.6 * metal_r));
}

#[test]
fn a_change_out_of_neutral_does_not_flip() {
    let mut c = GearChange::new();
    c.update(Gear::Neutral, 1.0 / 60.0, true, false);
    c.update(Gear::Forward(1), 1.0 / 60.0, false, false);
    assert!(!c.running(), "no pattern stands in neutral, so nothing flips");
    c.update(Gear::Forward(2), 1.0 / 60.0, false, false);
    assert!(c.running(), "a change between gears flips");
}

#[test]
fn a_resume_replays_no_gear_change() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(5), dt, true, false);
    // Hidden, then shown again in another gear after a 0.1 s frame: a resume.
    c.update(Gear::Forward(3), 0.1, 0.1 >= RESUME_DT, false);
    assert!(!c.running());
    assert_eq!((c.front(203.0), c.light()), (None, 1.0));
}

#[test]
fn a_second_change_during_the_flip_does_not_jump_the_surface() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(3), dt, true, false);
    c.update(Gear::Forward(4), dt, false, false);
    c.update(Gear::Forward(4), dt, false, false);
    let before = surface(&c);
    c.update(Gear::Forward(5), dt, false, false);
    assert!(step_of(before, surface(&c)) < 0.7);
}

#[test]
fn zero_dt_frames_do_not_restart_the_flip() {
    let mut c = GearChange::new();
    c.update(Gear::Forward(3), 1.0 / 60.0, true, false);
    c.update(Gear::Forward(4), 1.0 / 60.0, false, false);
    let s = surface(&c);
    for _ in 0..10 {
        c.update(Gear::Forward(4), 0.0, false, false);
    }
    assert_eq!(surface(&c), s);
}

#[test]
fn under_reduced_flash_the_phase_does_not_slip_and_the_sign_holds() {
    let mut c = GearChange::new();
    let dt = 1.0 / 60.0;
    c.update(Gear::Forward(3), dt, true, true);
    c.update(Gear::Forward(4), dt, false, true);
    let mut regrew = false;
    for _ in 0..60 {
        c.update(Gear::Forward(4), dt, false, true);
        assert_eq!((c.sign(), c.slip()), (1.0, 0.0));
        regrew |= c.front(203.0).is_some();
    }
    assert!(regrew, "the regrowth still marks the change");
    assert!(!c.running());
}

#[test]
fn the_orange_brightens_through_peach() {
    // Rule G: on the way to white an orange turns pink, past the alarm red, so it goes through peach.
    let pal = Palette::family(&Tokens::default(), FAMILY);
    let hue = pal.shift.to_oklch().h;
    let tubes = Tubes::of(&pal);
    let top = brighten(pal.shift, pal.roles.ink, SHIFT_TOP, TOP_TURN);
    for (c, luma, turn) in [(top, SHIFT_TOP, TOP_TURN), (tubes.thin_shift, THIN_SHIFT, THIN_TURN)] {
        assert!((c.luminance() - luma).abs() < 2e-3, "{c}: {} for {luma}", c.luminance());
        let off = c.to_oklch().h - hue;
        assert!((off - turn).abs() < 2.0, "{c} is turned by {off} degrees, not {turn}");
    }
    // The top's light lies over a red that is already full, so the tube shows it a little brighter.
    let drawn = tubes.shift.hot();
    let (red, green, blue) = drawn.straight_rgb();
    assert!(red == 1.0 && (green, blue) == (top.g, top.b) && drawn.luminance() < SHIFT_TOP + 0.02);
    // A colour already that bright stays as it is.
    assert_eq!(brighten(Color::WHITE, pal.roles.ink, 0.5, 0.0), Color::WHITE);
}

#[test]
fn the_lit_tube_holds_its_hue_from_its_side_to_its_top() {
    // Rule G again: the orange and a white middle, mixed in light, are salmon half way between them.
    let mut palettes = brands();
    palettes.push(("the family".into(), Palette::family(&Tokens::default(), FAMILY)));
    for (name, given) in palettes {
        let tubes = Tubes::of(&own_palette(&given, &Tokens::default()));
        for (state, light) in [("rest", tubes.rest), ("build-up", tubes.build), ("shift", tubes.shift)] {
            let hue = light.body.to_oklch();
            // Mixed in light, a colour turns a little on its way to its hot top, a saturated blue (Lexus) by up
            // to 7 degrees. The orange never turns back towards the alarm red, and it has gone to peach (less
            // than half its colour) before it has turned by 6.
            let mut before = 0.0;
            for i in 0..=10_u8 {
                let k = f32::from(i) / 10.0;
                let c = light.body.lerp(light.hot(), k);
                let (off, now) = (Oklch::hue_distance(c.to_oklch().h, hue.h), c.to_oklch());
                let held = if state == "shift" {
                    now.h > hue.h - 2.0 && (off < 6.0 || now.c < 0.45 * hue.c)
                } else {
                    hue.c < GREY_CHROMA || off < 7.5
                };
                assert!(held, "{name}, {state}, {k} of the way: {c} is {off} degrees off");
                assert!(c.luminance() > before, "{name}, {state}: the tube dips at {k}");
                before = c.luminance();
            }
        }
    }
}

#[test]
fn the_print_takes_the_tubes_colour_and_keeps_its_own_light() {
    let mut palettes = brands();
    palettes.push(("the family".into(), Palette::family(&Tokens::default(), FAMILY)));
    for (name, given) in palettes {
        let pal = own_palette(&given, &Tokens::default());
        let t = Tubes::of(&pal);
        for (state, print, light) in [
            ("up to the shift", t.print_lit, pal.primary),
            ("shift", t.print_shift, pal.shift),
        ] {
            for (part, own, lit, share) in [
                ("tick", t.print.tick, print.tick, TICK_TINT),
                ("figure", t.print.figure, print.figure, FIGURE_TINT),
            ] {
                let (seen, light) = (lit.to_oklch(), light.to_oklch());
                assert!(
                    (lit.luminance() - own.luminance()).abs() < 2e-3,
                    "{name}, {state}: the {part} goes from {} to {}",
                    own.luminance(),
                    lit.luminance()
                );
                assert!(seen.c <= share * light.c + 0.01, "{name}, {state}, {part}: {lit}");
                if state == "shift" {
                    // Rule G: an orange, never mauve or pink.
                    assert!((38.0..=42.0).contains(&seen.h), "{name}, {part}: hue {}", seen.h);
                    assert!(seen.c > 0.9 * share * light.c, "{name}, {part}: chroma {}", seen.c);
                }
            }
        }
        // White light shows on the ticks as light, and on the figures not at all: they keep to the cap.
        let (white, own) = (t.print_limit, t.print);
        assert!(white.tick.luminance() > 1.6 * own.tick.luminance() && white.tick.to_oklch().c < GREY_CHROMA);
        assert_eq!(white.figure, own.figure);
    }
}

/// Every brand's colours as the dash gets them, by name.
pub(super) fn brands() -> Vec<(String, Palette)> {
    let t = Tokens::default();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json");
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("the brands are in git")).expect("valid JSON");
    let cars = fh6_core::CarDatabase::load(&path).expect("the brands load");
    let names = json["BrandPalettes"].as_object().expect("the brands").keys();
    names
        .map(|name| {
            let brand = cars.brand_palette(name).expect("a brand");
            (name.clone(), Palette::factory(&t, brand, FAMILY))
        })
        .collect()
}

#[test]
fn every_brand_keeps_the_family_shift_and_builds_up_in_another_hue() {
    // Rules F and G. The brand keeps its secondary and accent, and its primary when that is far
    // enough from the shift orange.
    let t = Tokens::default();
    let family = Palette::family(&t, FAMILY);
    let mut gave_way = Vec::new();
    for (name, given) in brands() {
        let own = own_palette(&given, &t);
        assert_eq!(own.shift, family.shift, "{name}");
        assert_eq!((own.secondary, own.accent), (given.secondary, given.accent), "{name}");
        let primary = own.primary.to_oklch();
        assert!(
            primary.c < GREY_CHROMA || Oklch::hue_distance(primary.h, own.shift.to_oklch().h) >= HUE_APART_DEG,
            "{name} builds up in {}",
            own.primary
        );
        if own.primary != given.primary {
            assert_eq!(own.primary, family.primary, "{name}");
            gave_way.push(name);
        }
    }
    assert!(gave_way.iter().any(|n| n == "PORSCHE"), "{gave_way:?}");
    // The driver's own colours stay.
    let orange = Color::rgb_u32(0xFF_6A_00);
    let custom = Palette::custom(&t, orange, Color::WHITE, orange, None);
    assert_eq!(own_palette(&custom, &t), custom);
}

#[test]
fn a_lit_stretch_is_covered_once_and_carries_its_own_light() {
    for (sweep, fade) in [(2.0_f32, 0.1_f32), (0.03, 0.1), (0.05, 0.1)] {
        let pieces: Vec<ArcPiece> = lit_pieces(1.0, sweep, fade, 6).collect();
        let (mut at, mut light) = (1.0, 0.0);
        for (i, &(start, step, share)) in pieces.iter().enumerate() {
            assert!(
                (start - at).abs() < 1e-5 && step >= 0.0,
                "a gap at {at}: {start}, {step}"
            );
            assert!(
                i == 0 || share < pieces[i - 1].2,
                "the light falls all the way to the head's end"
            );
            at = start + step;
            light += step * share;
        }
        // The head stands in the middle of the fade, so the stretch gives the light of its own length.
        assert!((light - sweep).abs() < 1e-5, "{sweep}: the light of {light}");
    }
}

#[test]
fn light_weights_follow_the_virtual_light() {
    let rest = hardware::light_weights(deg(-135.0));
    assert_eq!(rest, [1.0, 0.0, 0.0]);
    let left = hardware::light_weights(deg(-160.0));
    assert!((left[1] - 1.0).abs() < 1e-5 && left[2] == 0.0);
    let right = hardware::light_weights(deg(-110.0));
    assert!((right[2] - 1.0).abs() < 1e-5 && right[1] == 0.0);
    assert_eq!(hardware::light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    // Under a third of the swing the rest render shows alone; past two thirds the swing render
    // has taken over, so two highlights never show at a partial weight there.
    assert_eq!(hardware::light_weights(deg(-135.0 - 25.0 * 0.3))[1], 0.0);
    assert_eq!(hardware::light_weights(deg(-135.0 + 25.0 * 0.7))[2], 1.0);
}

#[test]
fn the_rev_arc_runs_from_zero_to_max() {
    let mut s = Signals {
        max_rpm: 8700.0,
        ..Signals::default()
    };
    assert_eq!(FaradayMandala::arc_fraction(&s, 0.0), 0.0);
    assert!((FaradayMandala::arc_fraction(&s, 4350.0) - 0.5).abs() < 1e-6);
    assert_eq!(FaradayMandala::arc_fraction(&s, 12_000.0), 1.0);
    s.max_rpm = 0.0;
    assert_eq!(FaradayMandala::arc_fraction(&s, 3000.0), 0.0);
    // 7:30 to 4:30 clockwise.
    assert!((COCKPIT.arc_start.to_degrees() - 135.0).abs() < 1e-4);
    assert!((COCKPIT.arc_sweep.to_degrees() - 270.0).abs() < 1e-4);
}

/// What `update` reads besides the signals, built once per test (no GPU; the fonts are the
/// kit's embedded fallback, loaded once).
pub(super) struct Drive {
    tokens: Tokens,
    pub(super) palette: Palette,
    telemetry: FH6TelemetryData,
    config: fh6_core::AppConfig,
    logo: Logo,
    fonts: fh6_kit::FontChoice,
    limiter_style: LimiterStyle,
}

impl Drive {
    pub(super) fn new() -> Self {
        let tokens = Tokens::default();
        let palette = Palette::family(&tokens, "fluidGenerative");
        let fonts = fh6_kit::Fonts::new().ok();
        let id = |r: FontRole| fonts.as_ref().map(|f| f.role(r));
        let (Some(display), Some(text), Some(wide)) = (id(FontRole::Display), id(FontRole::Text), id(FontRole::Wide))
        else {
            panic!("the kit's embedded fonts load");
        };
        Self {
            tokens,
            palette,
            telemetry: FH6TelemetryData::default(),
            config: fh6_core::AppConfig::default(),
            logo: Logo::default(),
            fonts: fh6_kit::FontChoice { display, text, wide },
            limiter_style: LimiterStyle::Strobe,
        }
    }

    /// One frame of `update` with `sig`.
    pub(super) fn step(&self, c: &mut FaradayMandala, sig: &Signals, dt: f32) {
        c.update(&FrameInput {
            telemetry: &self.telemetry,
            signals: sig,
            dt,
            t: 0.0,
            config: &self.config,
            palette: &self.palette,
            tokens: &self.tokens,
            fonts: self.fonts,
            logo: &self.logo,
            view: View::Cockpit,
            limiter_style: self.limiter_style,
            reduced_flash: self.limiter_style.reduced_flash(),
        });
    }
}

/// The review car on the road: packets through the host's own smoother ([`Driver`]), so the limiter
/// state and its hold are the kit's, not a test's. Flat out, at `hz` frames a second.
struct Road {
    drive: Drive,
    driver: Driver,
    dt: f32,
}

impl Road {
    fn new(limiter_style: LimiterStyle, hz: f32) -> Self {
        Self {
            drive: Drive {
                limiter_style,
                ..Drive::new()
            },
            driver: Driver::new(),
            dt: 1.0 / hz,
        }
    }

    /// One frame at `rpm` in `gear` with the throttle open.
    fn step(&mut self, c: &mut FaradayMandala, rpm: f32, gear: u8) {
        self.pedal(c, rpm, gear, u8::MAX);
    }

    /// One frame at `rpm` in `gear` with the throttle at `accel` of 255.
    fn pedal(&mut self, c: &mut FaradayMandala, rpm: f32, gear: u8, accel: u8) {
        let d = &self.drive;
        let packet = FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: 8700.0,
            engine_idle_rpm: 800.0,
            current_engine_rpm: rpm,
            gear,
            accel,
            ..FH6TelemetryData::default()
        };
        let ctx = DriveContext {
            config: &d.config,
            palette: &d.palette,
            tokens: &d.tokens,
            fonts: d.fonts,
            logo: &d.logo,
            view: View::Cockpit,
            limiter_style: d.limiter_style,
        };
        self.driver.step(c, &packet, &ctx, self.dt);
    }

    /// `seconds` in 3rd, bouncing off the limiter eight times a second: 40% of each cycle at
    /// 8,690 rpm, the rest `drop` under it. `each` looks at the dash after every frame.
    fn bounce(
        &mut self,
        c: &mut FaradayMandala,
        seconds: f32,
        drop: f32,
        mut each: impl FnMut(usize, &FaradayMandala),
    ) {
        for i in 0..(seconds / self.dt) as usize {
            let cut = (i as f32 * self.dt * 8.0).fract() >= 0.4;
            self.step(c, 8690.0 * if cut { 1.0 - drop } else { 1.0 }, 3);
            each(i, c);
        }
    }
}

/// Everything the drawing reads that revs can move, but the strobe's stretch.
#[derive(Debug, PartialEq)]
struct Look {
    rpm: i64,
    arc: TubeLight,
    thin: Option<Color>,
    lit: f32,
    metal: OpticalGlass,
    metal_dark: bool,
    inks_down: bool,
    response: f32,
}

fn look(c: &FaradayMandala) -> Look {
    Look {
        rpm: c.rpm_shown,
        arc: c.arc_light(),
        thin: c.thin_light(),
        lit: c.lit_sweep(&COCKPIT),
        metal: c.metal,
        metal_dark: c.metal_dark,
        inks_down: c.at_shift(),
        response: c.hz_held,
    }
}

/// The dash without its plates or a GPU.
pub(super) fn bare() -> FaradayMandala {
    let t = Tokens::default();
    let fonts = fh6_kit::Fonts::new().ok();
    let Some(f) = fonts.as_ref().map(|f| f.role(FontRole::Display)) else {
        panic!("the kit's embedded fonts load");
    };
    let faces = Faces {
        gear: f,
        speed: f,
        label: f,
        narrow: f,
        wide: f,
        role_display: f,
    };
    FaradayMandala::with(&t, faces, hardware::Hardware::none(), None)
}

/// The review car's revs (2021 911 GT3: idle 800, shift 8,439, max 8,700) at `rpm`, flat out in 3rd.
pub(super) fn revs(rpm: f32) -> Signals {
    let on_limiter = rpm >= fh6_kit::LIMITER_IN_PCT * 8700.0;
    Signals {
        rpm,
        idle_rpm: 800.0,
        max_rpm: 8700.0,
        shift_rpm: 8439.0,
        limiter_rpm: 8700.0,
        on_limiter,
        limiter_held: on_limiter,
        shift_fraction: rpm / 8439.0,
        throttle: 1.0,
        gear: Gear::Forward(3),
        ..Signals::default()
    }
}

#[test]
fn the_limiter_bounce_holds_the_readouts_and_the_band() {
    let (mut c, d) = (bare(), Drive::new());
    for _ in 0..30 {
        d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
    }
    // A 30 rpm bounce, inside the 60 rpm backlash (`REV_BAND`).
    let (rpm, hz) = (c.rpm_held, c.hz_held);
    for i in 0..60 {
        let r = if i % 2 == 0 { 8680.0 } else { 8650.0 };
        d.step(&mut c, &revs(r), 1.0 / 60.0);
        assert_eq!(c.rpm_held, rpm, "frame {i}: the held rpm moved");
        assert_eq!(c.hz_held, hz, "frame {i}: the response moved");
        assert!(c.at_shift(), "frame {i}: the band left the shift colour");
    }
}

#[test]
fn the_band_turns_on_the_shift_latch_frame() {
    let (mut c, d) = (bare(), Drive::new());
    for rpm in [7000.0, 7800.0, 8400.0] {
        d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        assert!(!c.at_shift() && !c.lights.over_shift(), "{rpm}");
    }
    d.step(&mut c, &revs(8445.0), 1.0 / 60.0);
    assert!(
        c.at_shift() && c.lights.over_shift(),
        "the band turns on the kit's shift latch frame"
    );
}

#[test]
fn an_idle_dash_settles_and_stops_animating() {
    let (mut c, d) = (bare(), Drive::new());
    let idle = Signals {
        throttle: 0.0,
        gear: Gear::Neutral,
        shift_fraction: 800.0 / 8439.0,
        ..revs(800.0)
    };
    for _ in 0..240 {
        d.step(&mut c, &idle, 1.0 / 60.0);
    }
    assert!(!c.animating(), "idle for 4 s and still animating");
    assert!(c.waves.flat() && c.metal_dark);
}

#[test]
fn a_resume_snaps_the_surface_and_replays_nothing() {
    let (mut c, d) = (bare(), Drive::new());
    for _ in 0..30 {
        d.step(&mut c, &revs(6000.0), 1.0 / 60.0);
    }
    // Hidden, then shown again after a frame at the host's 0.1 s cap, in 4th at other revs.
    let back = Signals {
        gear: Gear::Forward(4),
        ..revs(4500.0)
    };
    d.step(&mut c, &back, 0.1);
    assert_eq!(c.rpm_held, 4500.0, "the held rpm snaps");
    assert!(!c.change.running(), "no gear change replays");
    assert!(c.waves.settled() && !c.waves.flat(), "the surface snaps to its height");
}

#[test]
fn the_static_ink_stays_under_the_cap() {
    let c = static_ink(Color::linear(1.0, 1.0, 1.0, 1.0));
    assert!(c.luminance() <= STATIC_LUMA + 1e-4);
    let dim = Color::linear(0.01, 0.01, 0.01, 1.0);
    assert_eq!(static_ink(dim), dim);
}

#[test]
fn no_thousand_goes_without_a_mark_on_any_car() {
    // Panel of 2026-12-22, point 1: on a car over 12,000 rpm the odd thousands had neither a figure nor a tick.
    for max in [
        4_500.0_f32,
        7_000.0,
        7_050.0,
        8_700.0,
        9_500.0,
        12_000.0,
        18_000.0,
        20_500.0,
    ] {
        let all: Vec<Mark> = marks(max).collect();
        let step = f32::from(scale_step(max));
        assert_eq!(
            all[0],
            Mark {
                rpm: 0.0,
                figure: Some("0")
            }
        );
        for thousand in 0..=(max / 1000.0) as u16 {
            let rpm = 1000.0 * f32::from(thousand);
            assert!(all.iter().any(|m| m.rpm == rpm), "{max}: nothing at {rpm}");
        }
        for (i, mark) in all.iter().enumerate() {
            assert_eq!(mark.rpm, 500.0 * step * i as f32, "{max}: even steps");
            assert!(mark.rpm <= max + 1.0);
            let figure = (i % 2 == 0).then(|| format!("{}", mark.rpm / 1000.0));
            assert_eq!(
                mark.figure.map(String::from),
                figure,
                "{max}: the figure at {}",
                mark.rpm
            );
        }
        // The red zone runs from the shift to the arc's end, the car's limiter.
        let sig = Signals {
            max_rpm: max,
            limiter_rpm: max,
            shift_rpm: 0.97 * max,
            ..Signals::default()
        };
        assert!((FaradayMandala::arc_fraction(&sig, sig.shift_rpm) - 0.97).abs() < 1e-5);
        assert_eq!(FaradayMandala::arc_fraction(&sig, max), 1.0);
    }
}

#[test]
fn the_legend_stands_on_the_plates_end_clear_of_the_0_and_the_edge() {
    let g = &COCKPIT;
    let (fonts, _, label, _) = faces();
    let style = TextStyle {
        weight: LEGEND_WEIGHT,
        ..TextStyle::new(label, LEGEND_CAP)
    };
    let legend = Rect::from_center_size(LEGEND_AT, vec2(fonts.measure(LEGEND, &style).width, LEGEND_CAP));
    let zero = Rect::from_center_size(g.figure(g.arc_start), vec2(0.8 * g.scale_cap, g.scale_cap));
    assert!(
        zero.expand(8.0).intersect(&legend).is_empty(),
        "{zero:?} and {legend:?}"
    );
    // The plate's flat end stands at y 239.5 (`cast.rs`, `PLATE_FOOT`).
    assert!(239.5 - legend.max.y >= 10.0 && inside(legend), "legend at {legend:?}");
}

#[test]
fn the_band_is_steady_at_the_shift_point_and_only_its_end_strobes_on_the_limiter() {
    let (mut c, d) = (bare(), Drive::new());
    // Over the shift rpm (8,439) but under the limiter (8,570): the arc in the steady shift
    // colour, its end never strobing (RL5), and the thin tube lit in it, for the two seconds of RL7.
    for i in 0..120 {
        d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
        assert!(c.at_shift() && !c.sig.on_limiter, "frame {i}");
        assert_eq!(
            (c.arc_light(), c.thin_light(), c.metal_light().0),
            (c.tubes.shift, Some(c.tubes.thin_shift), c.palette.shift),
            "frame {i}"
        );
        assert_eq!(c.strobe_light(), 0.0, "frame {i}: the strobe ran at the shift point");
        assert!(!c.limiter_look(), "frame {i}: the limiter look came before the limiter");
    }
    // On the limiter: lit on its first frame (RL9), then dark frames come (RL13).
    d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
    assert!(c.sig.on_limiter && c.strobe_light() == 1.0, "the strobe starts lit");
    let mut dark = false;
    for _ in 0..12 {
        d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
        dark |= c.strobe_light() == 0.0;
    }
    assert!(dark, "the band's end does not strobe on the limiter");
}

#[test]
fn the_strobe_is_a_short_white_end_of_the_arc() {
    // Ruling A: the strobe is a stretch of the arc at the limiter end, at most 42 px either way with the
    // tube's round end (RL13), lit white (no saturated red). The limiter's arc is white too, apart from the
    // shift by more than hue (RL19): the liquid goes black, and its light with it (RL11).
    let g = COCKPIT;
    let end = g.arc_start + g.arc_sweep;
    let from = end - deg(STROBE_DEG);
    let to = end + ARC.glass / ARC.axis;
    let points: Vec<Vec2> = [ARC.axis - ARC.glass, ARC.axis + ARC.glass]
        .into_iter()
        .flat_map(|r| (0..=16).map(move |k| Vec2::polar(Vec2::ZERO, r, from + (to - from) * k as f32 / 16.0)))
        .collect();
    let span = |axis: fn(&Vec2) -> f32| {
        let (lo, hi) = points
            .iter()
            .map(axis)
            .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
        hi - lo
    };
    let (wide, tall) = (span(|p| p.x), span(|p| p.y));
    assert!(wide <= 42.0 && tall <= 42.0, "the strobe stands {wide} by {tall} px");
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
    assert!(c.sig.on_limiter);
    let limit = c.arc_light();
    for colour in [limit.body, limit.hot(), c.tubes.strobe.hot(), c.tubes.thin_limit] {
        let (r, g, b) = colour.straight_rgb();
        assert!(b > 0.9 * r && g > 0.9 * r, "white, not warm: {r} {g} {b}");
    }
    let strobe = c.tubes.strobe;
    assert!(
        strobe.hot().luminance() > 0.85 && strobe.body.luminance() > limit.body.luminance(),
        "the strobe's lit half leads"
    );
}

#[test]
fn the_zones_are_two_rods_from_the_first_stage_to_the_limiter() {
    let g = COCKPIT;
    let end = ZONE.glass / ZONE.axis;
    // The ends of the glass itself.
    let ends = |rod: Rod| (rod.start - end, rod.start + rod.sweep + end);
    for (limiter, shift) in [
        (8_700.0_f32, 8_439.0_f32),
        (8_700.0, 8_500.0),
        (7_000.0, 6_930.0),
        (18_000.0, 14_400.0),
        (4_500.0, 4_480.0),
    ] {
        let mut c = bare();
        c.sig = Signals {
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm: shift,
            ..revs(2_000.0)
        };
        let at = |rpm: f32| g.arc_start + g.arc_sweep * rpm / limiter;
        let [Some((amber, _)), Some((red, _))] = c.zones(&g) else {
            panic!("{shift} of {limiter}: a rod is missing");
        };
        let ((a0, a1), (r0, r1)) = (ends(amber), ends(red));
        assert!(a0 >= at(shift * c.palette.stages[0]) && a1 < r0 && r1 <= at(limiter));
        // Apart by the gap, and the red one as thick as it is short.
        assert!(((r0 - a1) * ZONE.axis - ROD_GAP).abs() < 0.01, "{shift} of {limiter}");
        assert!((r1 - r0) * ZONE.axis >= 2.0 * ZONE.glass - 0.01);
        assert!(amber.covers(at(0.97 * shift)) && !amber.covers(at(0.5 * limiter)));
        // Top gear has no shift, so no amber (RL17).
        c.sig.no_shift_cue = true;
        assert!(matches!(c.zones(&g), [None, Some(_)]));
        // A car that shifts on its limiter has no red.
        c.sig.shift_rpm = limiter;
        assert_eq!(c.zones(&g)[1], None);
    }
    // They lie in the track, and the dark rods' colour and shine stay under the static cap.
    let track = hardware::TRACK;
    assert!(ZONE.axis - ZONE.glass > track.0 && ZONE.axis + ZONE.glass < track.1);
    const { assert!(ZONE_TINT <= 0.2 && ZONE_LIGHT.0 < 0.287 && ZONE_LIGHT.1 < SHIFT_TOP) };
}

#[test]
fn no_tick_crosses_a_zones_glass_and_every_mark_stays_readable() {
    // Orchestrator · Abstract, 2026-12-22 22:30 UTC: "the ticks end beside the tube, none crosses the glass".
    let (g, mut c) = (COCKPIT, bare());
    let mut beside = 0;
    for limiter in (4_500..=20_500).step_by(250) {
        let limiter = limiter as f32;
        for share in [0.90, 0.97, 0.985] {
            c.sig = Signals {
                max_rpm: limiter,
                limiter_rpm: limiter,
                shift_rpm: share * limiter,
                ..revs(2_000.0)
            };
            let zones = c.zones(&g);
            for mark in marks(limiter) {
                let a = g.arc_start + g.arc_sweep * (mark.rpm / limiter);
                let on_rod = zones.iter().flatten().any(|(rod, _)| rod.covers(a));
                let Some(tick) = tick(&mark, mark.figure.is_some(), on_rod) else {
                    assert!(on_rod && mark.figure.is_some(), "{limiter}: {} has no mark", mark.rpm);
                    continue;
                };
                assert!(tick.outer - tick.inner >= 7.0 && tick.width >= 2.0);
                beside += usize::from(on_rod);
                for (rod, _) in zones.iter().flatten() {
                    // The nearest point of the glass: its axis, or the end of its axis, and its own radius.
                    let along = a.clamp(rod.start, rod.start + rod.sweep);
                    let axis = Vec2::polar(g.dish, ZONE.axis, along);
                    for r in [tick.inner, tick.outer] {
                        let gap = (Vec2::polar(g.dish, r, a) - axis).length() - ZONE.glass;
                        assert!(
                            gap >= 0.5 * tick.width,
                            "{limiter}: the tick at {} on the glass",
                            mark.rpm
                        );
                    }
                }
            }
        }
    }
    assert!(beside > 50, "ticks beside a rod: {beside}");
    // The hood view draws no figures, so there each mark on a rod has its tick.
    let mark = Mark {
        rpm: 8_000.0,
        figure: Some("8"),
    };
    assert!(tick(&mark, false, true).is_some() && tick(&mark, true, true).is_none());
    const { assert!(ROD_TICK.0 > hardware::TRACK.1 && ROD_TICK.1 < hardware::PLATE_R) };
}

#[test]
fn the_rods_light_up_with_the_revs_and_in_top_gear_on_the_limiter_alone() {
    let g = COCKPIT;
    let alight = |c: &FaradayMandala| {
        let head = c.zones_head(&g);
        c.zones(&g).map(|zone| {
            zone.map_or(0.0, |(rod, _)| {
                ((head - rod.start) / rod.sweep.max(1e-3)).clamp(0.0, 1.0)
            })
        })
    };
    let run = |rpm: f32, top: bool| {
        let mut c = bare();
        let d = Drive::new();
        for _ in 0..30 {
            let sig = Signals {
                no_shift_cue: top,
                ..revs(rpm)
            };
            d.step(&mut c, &sig, 1.0 / 60.0);
        }
        alight(&c)
    };
    assert_eq!(run(5_000.0, false), [0.0, 0.0], "dark under the first stage");
    let [amber, red] = run(8_000.0, false);
    assert!(amber > 0.2 && amber < 1.0 && red == 0.0, "{amber}, {red}");
    assert_eq!(run(8_700.0, false), [1.0, 1.0], "both on the limiter");
    // RL17: no build-up and no shift cue in top gear; the limiter still shows.
    assert_eq!(run(8_500.0, true), [0.0, 0.0]);
    assert_eq!(run(8_700.0, true), [0.0, 1.0]);
}

#[test]
fn the_figure_zone_is_the_metal() {
    let c = bare();
    let Some(zone) = c.figure_zone(&Layout::centered(Vec2::ZERO, 1.0, (3840, 2160))) else {
        panic!("the dash names its figure");
    };
    assert_eq!(zone.width(), 2.0 * hardware::DISH.1);
    assert!(
        (zone.center().y + hardware::RISE).abs() < 1e-3,
        "round the dish's middle"
    );
}

#[test]
fn the_arc_never_gets_darker_on_the_way_up() {
    // RL11 and the gate of 2026-12-22: at rest the arc's top is at most half of white, and neither its body
    // nor its top ever steps down from idle to the shift, whatever the brand.
    let mut d = Drive::new();
    for (name, palette) in brands() {
        d.palette = palette;
        let mut c = bare();
        let (mut before, mut built) = ((0.0, 0.0), false);
        for rpm in (900..=8500).step_by(100) {
            d.step(&mut c, &revs(rpm as f32), 1.0 / 60.0);
            let light = c.arc_light();
            let now = (light.body.luminance(), light.hot().luminance());
            if c.lights.level() > 0.0 {
                built = true;
            } else {
                assert!(now.1 <= 0.5, "{name}: the resting arc's top at {}", now.1);
            }
            assert!(
                now.0 >= before.0 - 1e-4 && now.1 >= before.1 - 1e-4,
                "{name}, {rpm} rpm: from {before:?} to {now:?}"
            );
            // The thin tube stays dark until the shift.
            assert_eq!(c.thin_light().is_some(), c.at_shift(), "{name}, {rpm} rpm");
            before = now;
        }
        assert!(built && c.at_shift(), "{name}");
    }
}

#[test]
fn the_limiter_implies_the_shift_at_every_osd_shift_point() {
    // RL6: at OSD shift points of 0.80, 0.97 and 1.00 of the limiter, the limiter state is always
    // also the shift state.
    for pct in [0.80_f32, 0.97, 1.00] {
        let (mut c, d) = (bare(), Drive::new());
        let shift = fh6_kit::effective_shift_rpm(8700.0, pct);
        for rpm in [8000.0_f32, 8560.0, 8580.0, 8690.0, 8640.0, 8690.0] {
            let sig = Signals {
                shift_rpm: shift,
                shift_fraction: rpm / shift,
                ..revs(rpm)
            };
            d.step(&mut c, &sig, 1.0 / 60.0);
            assert!(!c.sig.on_limiter || c.at_shift(), "shift point {pct}, {rpm} rpm");
        }
        // Held on the limiter, both tubes and the metal show the limiter's white: none keeps a build-up
        // colour (RL6).
        for i in 0..24 {
            let sig = Signals {
                shift_rpm: shift,
                shift_fraction: 8650.0 / shift,
                ..revs(8650.0)
            };
            d.step(&mut c, &sig, 1.0 / 60.0);
            assert!(c.sig.on_limiter, "shift point {pct}, frame {i}");
            assert_eq!(
                (c.arc_light(), c.thin_light()),
                (c.tubes.limit, Some(c.tubes.thin_limit)),
                "shift point {pct}, frame {i}"
            );
            let (metal, _, _) = c.metal_light();
            assert!(
                metal.to_oklch().c < GREY_CHROMA,
                "shift point {pct}, frame {i}: metal in {metal}"
            );
        }
    }
}

#[test]
fn under_reduced_flash_the_limiter_breathes_and_never_goes_dark() {
    let (mut c, mut d) = (bare(), Drive::new());
    d.limiter_style = LimiterStyle::Breath;
    let mut alphas = Vec::new();
    for i in 0..60 {
        d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
        assert!(c.sig.on_limiter);
        let light = c.strobe_light();
        assert!(light > 0.0, "frame {i}: the band's end went dark under reduced flash");
        alphas.push(light);
    }
    // A breath, not a strobe: no frame-to-frame jump, and it does move over the second.
    let (lo, hi) = alphas
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &a| (lo.min(a), hi.max(a)));
    assert!(hi - lo > 0.1, "the breath does not move ({lo}..{hi})");
    assert!(alphas.windows(2).all(|w| (w[1] - w[0]).abs() < 0.2), "the breath jumps");
}

#[test]
fn the_rpm_digits_keep_up_in_a_pull_and_stand_still_from_the_shift_on() {
    let (mut c, d) = (bare(), Drive::new());
    // A slow pull, 55 rpm a frame: every frame up to the shift shows the packet's own rpm. With the wide
    // band it read up to 99 rpm low (panel of 2026-12-22).
    let mut rpm = 5000.0;
    while rpm < 8430.0 {
        d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        assert_eq!(c.rpm_shown, rpm as i64, "pull at {rpm}");
        rpm += 55.0;
    }
    // Revs held at the shift point leave the digits still.
    let wobble = |i: u32| revs(if i.is_multiple_of(2) { 8470.0 } else { 8530.0 });
    for i in 0..30 {
        d.step(&mut c, &wobble(i), 1.0 / 60.0);
    }
    let held = c.rpm_shown;
    for i in 0..60 {
        d.step(&mut c, &wobble(i), 1.0 / 60.0);
        assert_eq!(c.rpm_shown, held, "frame {i}: the digits moved");
    }
}

#[test]
fn the_rpm_digits_rest_on_the_limiters_peak_and_let_go_on_a_lift() {
    // RL13, the note on rev figures: under power a bounce would turn the last places over up to 30 times a
    // second, so the digits rest on the highest rpm the engine reached there, as the arc does.
    crate::no_gpu::assert_rev_light_stays_through_a_bounce(
        fh6_core::ClusterTheme::FaradayMandala,
        FaradayMandala::new,
        |dash| dash.rpm_shown as f32 / 9000.0,
    );
    for hz in [60.0, 120.0] {
        for drop in [0.03, 0.05, 0.08] {
            let on_limiter = || {
                let (mut c, mut road) = (bare(), Road::new(LimiterStyle::Strobe, hz));
                road.step(&mut c, 8690.0, 3);
                road.bounce(&mut c, 1.0, drop, |i, c| {
                    assert_eq!(c.rpm_shown, 8690, "{hz} Hz, {drop}, frame {i}");
                });
                (c, road)
            };
            let low = 8690.0 * (1.0 - drop);
            let truth = low.round() as i64;
            // The lift's own frame shows the engine's rpm, though the limiter look still holds.
            let (mut c, mut road) = on_limiter();
            road.pedal(&mut c, low, 3, 0);
            assert!(c.limiter_look(), "{hz} Hz, {drop}: the look ended with the lift");
            assert_eq!(c.rpm_shown, truth, "{hz} Hz, {drop}: the lift");
            // So does the frame on which the hold ends with the throttle open.
            let (mut c, mut road) = on_limiter();
            for i in 0..hz as usize {
                road.step(&mut c, low, 3);
                let want = if c.sig.limiter_held { 8690 } else { truth };
                assert_eq!(c.rpm_shown, want, "{hz} Hz, {drop}, frame {i} after the bounce");
            }
            assert!(!c.sig.limiter_held, "{hz} Hz, {drop}: the hold never ended");
        }
    }
}

#[test]
fn the_five_digit_rpm_layout_belongs_to_the_car() {
    // Board r12: a car whose limiter or engine max is 10,000 rpm or more has five cells from idle
    // on, so nothing moves when the revs pass 10,000; any other car keeps four.
    let high = |rpm: f32| Signals {
        max_rpm: 12_000.0,
        limiter_rpm: 12_000.0,
        shift_rpm: 11_640.0,
        on_limiter: false,
        limiter_held: false,
        ..revs(rpm)
    };
    let (mut c, d) = (bare(), Drive::new());
    for rpm in [900.0, 9_990.0, 10_010.0, 11_500.0, 2_000.0] {
        d.step(&mut c, &high(rpm), 1.0 / 60.0);
        assert!(c.five_digit_rpm(), "a 12,000 rpm car at {rpm}");
    }
    // The learned cut under 10,000 with the engine's max at it: still the one layout.
    let learned = Signals {
        max_rpm: 10_000.0,
        limiter_rpm: 9_700.0,
        ..revs(5_000.0)
    };
    d.step(&mut c, &learned, 1.0 / 60.0);
    assert!(c.five_digit_rpm(), "an engine max of 10,000");
    let (mut c, d) = (bare(), Drive::new());
    for rpm in [900.0, 5_000.0, 8_700.0] {
        d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        assert!(!c.five_digit_rpm(), "an 8,700 rpm car at {rpm}");
    }
    // An over-rev past 10,000 (a missed downshift) takes it, so the fifth digit has its cell.
    d.step(&mut c, &revs(10_240.0), 1.0 / 60.0);
    assert!(c.rpm_shown >= FIVE_DIGITS && c.five_digit_rpm());
}

#[test]
fn the_arc_holds_under_the_shift_through_the_stages_and_leads_from_the_shift() {
    let (mut c, d) = (bare(), Drive::new());
    let pal = c.palette;
    d.step(&mut c, &revs(3000.0), 1.0 / 60.0);
    assert_eq!(c.lights.level(), 0.0);
    let cruise = c.arc_light();
    assert!(
        (cruise.body.luminance() - REST_LIGHT.0).abs() < 1e-3 && (cruise.hot().luminance() - REST_LIGHT.1).abs() < 2e-3
    );
    d.step(&mut c, &revs(7800.0), 1.0 / 60.0);
    assert!(c.lights.level() > 0.0 && !c.at_shift());
    let build = c.arc_light();
    assert!(
        build.body.luminance() < pal.shift.luminance(),
        "build-up under the shift colour"
    );
    d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
    let shift = c.arc_light();
    assert!(shift.body.luminance() > build.body.luminance() && shift.hot().luminance() > build.hot().luminance());
    assert_eq!(shift.body, pal.shift);
}

#[test]
fn the_metal_takes_the_bands_colour_and_all_of_it_from_the_shift() {
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(3000.0), 1.0 / 60.0);
    assert_eq!(c.metal_light(), (c.palette.primary, LAMP_TINT, 1.0));
    // In the twelve-fold pattern, which holds through the build-up, the band leads the metal.
    d.step(&mut c, &revs(7800.0), 1.0 / 60.0);
    let (colour, tint, build) = c.metal_light();
    assert_eq!((colour, tint), (c.palette.primary, LAMP_TINT));
    assert!(build < 0.75, "the metal keeps {build} of its light");
    d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
    let shift = c.palette.shift;
    assert_eq!(c.metal_light(), (shift, 1.0, metal::SHIFT_LEVEL));
    // The limiter's first frame gives the metal no more light than the shift did.
    d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
    assert!(c.sig.on_limiter);
    let (hot, tint, level) = c.metal_light();
    assert_eq!((tint, level), (1.0, metal::SHIFT_LEVEL));
    assert!((hot.luminance() - shift.luminance()).abs() < 1e-3 && hot.to_oklch().c < GREY_CHROMA);
}

#[test]
fn after_a_build_up_the_band_and_the_readouts_return_to_rest() {
    // v17g panel, U1: the shared release stalled at a subnormal, so the stage stayed lit,
    // the band at the build-up level and the speed stepped down for the rest of the session.
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(7800.0), 1.0 / 60.0);
    assert!(c.lights.level() > 0.0);
    d.step(&mut c, &revs(3000.0), 1.0 / 60.0);
    assert_eq!(c.lights.level(), 0.0, "a zero release drops the stage on the frame");
    assert_eq!(c.arc_light(), c.tubes.rest, "the arc did not return to its own light");
    assert!(!c.at_shift());
}

#[test]
fn the_shift_holds_until_the_rpm_falls_the_hysteresis_under_the_shift_point() {
    // v17g panel, U2: revs hovering at the shift point must not switch the ring every frame.
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(8450.0), 1.0 / 60.0);
    assert!(c.at_shift());
    for i in 0..30 {
        let rpm = if i % 2 == 0 { 8420.0 } else { 8455.0 };
        d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        assert!(
            c.at_shift(),
            "frame {i} at {rpm}: the shift dropped inside the hysteresis"
        );
    }
    d.step(&mut c, &revs(8300.0), 1.0 / 60.0);
    assert!(!c.at_shift(), "120 rpm under the shift point the shift releases");
}

#[test]
fn the_rpm_digits_hold_through_the_held_shift_wobble() {
    // v17g panel, Q3: the review's held shift wobbles 60 rpm peak to peak; the digits stay still.
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
    let held = c.rpm_shown;
    for i in 0..60 {
        let r = if i % 2 == 0 { 8470.0 } else { 8530.0 };
        d.step(&mut c, &revs(r), 1.0 / 60.0);
        assert_eq!(c.rpm_shown, held, "frame {i}: the rpm digits turned over");
    }
}

#[test]
fn a_pull_moves_no_crest_past_the_rim_faster_than_the_crest_rate() {
    // DGM7 (gate round 1): a crest crossing a point is a flash there, so the wavenumber slews.
    let (mut c, d) = (bare(), Drive::new());
    let dt = 1.0 / 60.0;
    d.step(&mut c, &revs(2000.0), dt);
    let mut k = c.k;
    assert!(k > 0.0);
    let mut moved = false;
    for i in 0..120 {
        let rpm = (2000.0 + 600.0 * i as f32).min(7600.0);
        d.step(&mut c, &revs(rpm), dt);
        let crests = (c.k - k).abs() * hardware::DISH.1 / TAU / dt;
        assert!(
            crests <= CREST_RATE_HZ * 1.0001,
            "frame {i}: {crests} crests a second at the rim"
        );
        moved |= c.k != k;
        k = c.k;
    }
    assert!(moved, "the surface never followed the pull");
    // Held at one rpm, it reaches that rpm's wavenumber and stays.
    for _ in 0..600 {
        d.step(&mut c, &revs(7600.0), dt);
    }
    let settled = c.k;
    d.step(&mut c, &revs(7600.0), dt);
    assert_eq!(c.k, settled);
    // v20 (G3): no snap at the shift point either; the slew holds through it.
    let k = c.k;
    d.step(&mut c, &revs(8500.0), dt);
    assert!(c.at_shift());
    assert!(
        (c.k - k).abs() * hardware::DISH.1 / TAU / dt <= CREST_RATE_HZ * 1.0001,
        "snapped at shift"
    );
    // Under reduced flash the slew runs at half the rate.
    let mut calm = bare();
    let quiet = Drive {
        limiter_style: LimiterStyle::Breath,
        ..Drive::new()
    };
    quiet.step(&mut calm, &revs(2000.0), dt);
    let k = calm.k;
    quiet.step(&mut calm, &revs(7600.0), dt);
    let crests = (calm.k - k).abs() * hardware::DISH.1 / TAU / dt;
    assert!(
        crests > 0.0 && crests <= 0.5 * CREST_RATE_HZ * 1.0001,
        "{crests} under reduced flash"
    );
}

#[test]
fn the_limiter_cuts_the_waves_to_a_flat_mirror_and_they_return_after_it() {
    // G2 and RL4: the limiter's still differs from the shift's. The cut stops the forcing, the
    // waves decay, and the bounce off the limiter keeps them down.
    let (mut c, mut road) = (bare(), Road::new(LimiterStyle::Strobe, 60.0));
    // 8,460 rpm: over the shift point (8,439), under the revs at which the limiter lets go.
    for _ in 0..120 {
        road.step(&mut c, 8460.0, 3);
    }
    assert!(c.at_shift() && !c.waves.flat(), "the shift still has its waves");
    let at_shift = c.waves.tilt(c.mix);
    let mut light = c.waves.light(c.mix);
    // 0.3 s on the limiter, bouncing off it every other frame.
    for i in 0..18 {
        road.step(&mut c, if i % 2 == 0 { 8650.0 } else { 8400.0 }, 3);
        assert!(
            c.waves.light(c.mix) < light,
            "frame {i}: the cut starts on the limiter's first frame and goes on"
        );
        light = c.waves.light(c.mix);
    }
    let tilt = c.waves.tilt(c.mix);
    assert!(
        tilt < 0.05 * at_shift && light < 1e-3,
        "the waves did not decay: {tilt} of {at_shift}, light {light}"
    );
    // Off the limiter the kit holds the limiter look for LIMITER_HOLD_S, then the waves regrow. The
    // bounce's last frame was already off it.
    let mut back = None;
    for i in 1..60 {
        road.step(&mut c, 8460.0, 3);
        if back.is_none() && c.waves.light(c.mix) > light {
            back = Some(i);
        }
    }
    let hold = (LIMITER_HOLD_S / road.dt).round() as usize;
    let back = back.unwrap_or(usize::MAX);
    assert!((hold - 1..=hold + 1).contains(&back), "regrew at frame {back}");
    assert!(c.waves.tilt(c.mix) > 0.5 * at_shift, "the waves did not return");
}

#[test]
fn a_deep_limiter_bounce_moves_only_the_strobe() {
    // The note under RL13: an engine that bounces 3% or more leaves the limiter state eight times a
    // second. Everything but the strobe's stretch keeps the limiter look: nothing large flashes.
    for (hz, drop) in [(60.0, 0.03), (60.0, 0.05), (60.0, 0.08), (120.0, 0.05), (144.0, 0.08)] {
        let (mut c, mut road) = (bare(), Road::new(LimiterStyle::Strobe, hz));
        for _ in 0..(1.5 * hz) as usize {
            road.step(&mut c, 8690.0, 3);
        }
        let still = look(&c);
        assert!(still.metal_dark, "{hz} Hz: the metal lies flat on the limiter");
        let (mut states, mut lights) = (Vec::new(), Vec::new());
        road.bounce(&mut c, 2.0, drop, |i, c| {
            assert_eq!(look(c), still, "{hz} Hz, {drop}, frame {i}: more than the strobe moved");
            let light = c.strobe_light();
            assert!(
                c.sig.on_limiter || light == 0.0,
                "{hz} Hz, {drop}, frame {i}: a strobe off the limiter"
            );
            states.push(c.sig.on_limiter);
            lights.push(light);
        });
        let switches = states.windows(2).filter(|w| w[0] != w[1]).count();
        assert!(
            switches >= 28,
            "{hz} Hz, {drop}: the limiter state switched {switches} times"
        );
        assert!(
            lights.contains(&1.0) && lights.contains(&0.0),
            "{hz} Hz, {drop}: the band's end does not strobe through the bounce"
        );
    }
}

#[test]
fn a_deep_bounce_cannot_flash_the_breath_or_the_steady_light() {
    // RL14 and the Steady style: neither has a dark phase, so a bounce must not give them one.
    for style in [LimiterStyle::Breath, LimiterStyle::Steady] {
        let (mut c, mut road) = (bare(), Road::new(style, 60.0));
        for _ in 0..90 {
            road.step(&mut c, 8690.0, 3);
        }
        let still = look(&c);
        let mut last = c.strobe_light();
        road.bounce(&mut c, 2.0, 0.05, |i, c| {
            assert_eq!(look(c), still, "{style}, frame {i}");
            let light = c.strobe_light();
            assert!(light > 0.0, "{style}, frame {i}: the band's end went dark");
            assert!((light - last).abs() < 0.2, "{style}, frame {i}: the light jumped");
            assert!(style == LimiterStyle::Breath || light == 1.0, "frame {i}: Steady moved");
            last = light;
        });
    }
}

#[test]
fn the_band_and_the_waves_stay_at_the_peak_of_a_bounce_and_follow_a_lift() {
    crate::no_gpu::assert_rev_light_stays_through_a_bounce(
        fh6_core::ClusterTheme::FaradayMandala,
        FaradayMandala::new,
        |dash| FaradayMandala::arc_fraction(&dash.sig, dash.rpm_held),
    );
}

#[test]
fn an_upshift_ends_the_limiter_look_on_its_frame() {
    // RL10. From a bounce, off the limiter while its look still holds: the upshift's own frame shows
    // the new gear's revs, in the build-up light, with the pull standing.
    for hz in [60.0, 120.0] {
        let (mut c, mut road) = (bare(), Road::new(LimiterStyle::Strobe, hz));
        for _ in 0..hz as usize {
            road.step(&mut c, 8690.0, 3);
        }
        let limiter = look(&c);
        road.step(&mut c, 8250.0, 3);
        assert!(!c.sig.on_limiter, "{hz} Hz: off the limiter");
        assert_eq!(look(&c), limiter, "{hz} Hz: the look holds in the limiter's gear");
        road.step(&mut c, 7510.0, 4);
        assert!(
            !c.limiter_look() && !c.at_shift(),
            "{hz} Hz: the look outlived the upshift"
        );
        assert_eq!(c.metal_light().0, c.palette.primary, "{hz} Hz");
        assert_eq!(c.rpm_shown, 7510, "{hz} Hz: the digits follow at once");
        let rpm = c.lit_sweep(&COCKPIT) / COCKPIT.arc_sweep * 8700.0;
        assert!((rpm - 7510.0).abs() <= REV_BAND, "{hz} Hz: the band shows {rpm} rpm");
        assert!(!c.waves.flat(), "{hz} Hz: the pull stands on the upshift's frame");
        assert_eq!(c.strobe_light(), 0.0, "{hz} Hz");
    }
}

#[test]
fn a_resume_on_the_limiter_shows_that_cars_revs() {
    // The digits stay at the peak while the limiter look holds, but a frame after a gap (another
    // car, a restart) shows its own revs, also when it lands on a lower limiter.
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(8690.0), 1.0 / 60.0);
    let other = Signals {
        rpm: 6980.0,
        limiter_rpm: 7000.0,
        max_rpm: 7000.0,
        shift_rpm: 6790.0,
        ..revs(8690.0)
    };
    d.step(&mut c, &other, RESUME_DT);
    assert!(c.limiter_look());
    assert_eq!((c.rpm_shown, c.rpm_held), (6980, 6980.0));
}

#[test]
fn an_upshift_off_the_limiter_ends_the_cut_and_the_pull_stands_at_once() {
    // v21 (the verification runs on 79272e39 and a8137658): the cut held through the upshift, so
    // the pull in 4th drew a flat mirror. Off the limiter in a new gear the cut ends; the waves
    // stand within the growth time (0.12 s). The same-gear bounce still holds (the test above).
    let (mut c, mut road) = (bare(), Road::new(LimiterStyle::Strobe, 60.0));
    for _ in 0..120 {
        road.step(&mut c, 8460.0, 3);
    }
    let at_shift = c.waves.tilt(c.mix);
    for i in 0..12 {
        road.step(&mut c, if i % 2 == 0 { 8650.0 } else { 8540.0 }, 3);
    }
    assert!(
        c.limiter_look() && c.waves.tilt(c.mix) < 0.5 * at_shift,
        "the limiter cut the waves"
    );
    // The upshift to 4th as the review sequence draws it: the gear changes on a frame still on
    // the limiter (8,600 rpm), then the revs fall through 7,510 to 6,420.
    road.step(&mut c, 8600.0, 4);
    assert!(
        c.sig.on_limiter && c.limiter_look(),
        "the shift frame is still on the limiter"
    );
    road.step(&mut c, 7510.0, 4);
    assert!(!c.limiter_look(), "off the limiter in 4th the cut did not end");
    assert!(!c.waves.flat(), "the pull in 4th has no waves");
    for i in 0..8 {
        road.step(&mut c, 6420.0 + 20.0 * i as f32, 4);
    }
    let (now, mut settled) = (c.waves.tilt(c.mix), c.waves);
    settled.update(Some(physics::drive(1.0)), 1.0, 0.0, true);
    assert!(
        now > 0.9 * settled.tilt(c.mix),
        "the pull in 4th is not standing after 0.13 s: {now} of {}",
        settled.tilt(c.mix)
    );
}

#[test]
fn the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold() {
    crate::no_gpu::assert_follows_the_limiter_style(
        fh6_core::ClusterTheme::FaradayMandala,
        FaradayMandala::new,
        |dash, pal| {
            let light = dash.strobe_light();
            vec![(light > 0.0).then(|| pal.roles.ink.intensity(light))]
        },
    );
}

#[test]
fn a_car_with_no_range_above_idle_leaves_the_surface_flat() {
    let (mut c, d) = (bare(), Drive::new());
    let flat = Signals {
        max_rpm: 800.0,
        ..revs(800.0)
    };
    d.step(&mut c, &flat, 1.0 / 60.0);
    assert_eq!(c.k, 0.0);
    // The zoom is solved once per car: a second frame of the same car reuses it.
    d.step(&mut c, &revs(4000.0), 1.0 / 60.0);
    let zoom = c.zoom;
    d.step(&mut c, &revs(5000.0), 1.0 / 60.0);
    assert_eq!(c.zoom, zoom);
    assert!(c.k > 0.0);
}

#[test]
fn every_figure_of_the_scale_stands_on_the_plate_on_any_car() {
    // Board r14: the figures stand in a plate 34 px wide between the track with its ticks and zones and the
    // body's lip, at every angle, one digit or two.
    let g = &COCKPIT;
    let (fonts, _, label, narrow) = faces();
    let most = |max: f32| marks(max).filter(|m| m.figure.is_some()).count();
    assert!(most(12_000.0) == 13 && most(20_500.0) == 11);
    for max in (4_000..=20_500).step_by(100) {
        let max = max as f32;
        let (font, cap) = figure_cap(max).map_or((label, g.scale_cap), |cap| (narrow, cap));
        assert!(cap >= 17.7, "the least cap of a live dash (V8)");
        for mark in marks(max) {
            let Some(figure) = mark.figure else { continue };
            // The ink, inside its advance by the bearings of its first and last digit (about 0.05 of the cap
            // each); a round digit leaves the corners of its box, a "1" or a "7" does not.
            let wide = fonts.measure(figure, &TextStyle::new(font, cap)).width - 0.1 * cap;
            let at = g.figure(g.arc_start + g.arc_sweep * (mark.rpm / max));
            let ink = Rect::from_center_size(at, vec2(wide, cap));
            let near = vec2(0.0_f32.clamp(ink.min.x, ink.max.x), 0.0_f32.clamp(ink.min.y, ink.max.y)).length();
            let far = vec2(
                ink.min.x.abs().max(ink.max.x.abs()),
                ink.min.y.abs().max(ink.max.y.abs()),
            )
            .length();
            assert!(
                near >= hardware::TRACK.1,
                "limiter {max}: the {figure} reaches in to {near}"
            );
            assert!(
                far <= hardware::PLATE_R,
                "limiter {max}: the {figure} reaches out to {far}"
            );
            assert!(
                ink.expand(10.0).intersect(&g.logo).is_empty(),
                "limiter {max}: the {figure} at the logo"
            );
        }
    }
}

#[test]
fn the_metal_holds_still_while_the_shift_is_held_and_slews_on_after_it() {
    // Gate round 11, GF1 (RL5): a fast pull reaches the shift point before the shown wavenumber
    // has caught up; from the shift point it holds, so no contour sweeps the dish under the held
    // shift, and it slews on once the rpm falls back under the shift point.
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(6500.0), 1.0 / 60.0);
    for i in 0..12 {
        d.step(&mut c, &revs(6500.0 + 2000.0 * (i + 1) as f32 / 12.0), 1.0 / 60.0);
    }
    assert!(c.at_shift());
    let held = c.k;
    for (i, rpm) in [8470.0_f32, 8530.0].into_iter().cycle().take(30).enumerate() {
        d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        assert!(c.at_shift(), "frame {i}");
        assert_eq!(
            c.k.to_bits(),
            held.to_bits(),
            "frame {i}: the metal moved under the held shift"
        );
    }
    for _ in 0..3 {
        d.step(&mut c, &revs(7000.0), 1.0 / 60.0);
    }
    assert!(!c.at_shift());
    assert_ne!(c.k.to_bits(), held.to_bits(), "off the shift the wavenumber slews on");
}

#[test]
fn the_build_up_arc_stands_out() {
    // Gate round 11, GF4: through the stages the arc's top is bright enough to stand 3:1 at the glance.
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(7800.0), 1.0 / 60.0);
    assert!(c.lights.level() > 0.0 && !c.at_shift());
    let top = c.arc_light().hot().luminance();
    assert!(top >= 0.4, "the build-up's top at {top}");
}

#[test]
fn a_flat_unlit_metal_is_a_black_fill_and_waves_bring_the_glass_back() {
    // Gate round 11, GF3: with the throttle shut the metal settles flat and its key lamp goes out,
    // and then it is drawn as a black fill (no glass layer, no mirror mip chain); under load the
    // waves bring the optical metal back.
    let (mut c, d) = (bare(), Drive::new());
    let parked = Signals {
        throttle: 0.0,
        ..revs(800.0)
    };
    for _ in 0..600 {
        d.step(&mut c, &parked, 1.0 / 60.0);
    }
    assert!(c.metal_dark, "a settled, parked metal is drawn as a black fill");
    for _ in 0..60 {
        d.step(&mut c, &revs(5000.0), 1.0 / 60.0);
    }
    assert!(!c.metal_dark, "waves under load draw the optical metal");
}

#[test]
fn the_arc_tops_out_at_the_cars_own_limiter() {
    // Car-aware revs (8cf4f0a3): the band, its ticks, the numerals and the redline's end run to
    // `limiter_rpm`, not the engine's max; with no limiter the engine's max stands in.
    let sig = Signals {
        limiter_rpm: 8000.0,
        shift_rpm: 7760.0,
        ..revs(8000.0)
    };
    assert_eq!(FaradayMandala::scale_top(&sig), 8000.0);
    assert_eq!(FaradayMandala::arc_fraction(&sig, 8000.0), 1.0);
    assert!((FaradayMandala::arc_fraction(&sig, 4000.0) - 0.5).abs() < 1e-6);
    let none = Signals {
        limiter_rpm: 0.0,
        ..revs(4350.0)
    };
    assert_eq!(FaradayMandala::scale_top(&none), 8700.0);
    assert!((FaradayMandala::arc_fraction(&none, 4350.0) - 0.5).abs() < 1e-6);
}

#[test]
fn with_no_shift_cue_the_band_never_takes_the_shift_yet_the_limiter_strobes() {
    // RL17 (car-aware revs): in top gear, or on a car with no shift cue, no stage and no shift
    // colour, but the limiter still turns the band white-hot and strobes its end.
    let (mut c, d) = (bare(), Drive::new());
    let cue_off = |rpm: f32| Signals {
        no_shift_cue: true,
        top_gear: true,
        ..revs(rpm)
    };
    for _ in 0..20 {
        d.step(&mut c, &cue_off(8500.0), 1.0 / 60.0);
    }
    assert!(!c.at_shift(), "no shift colour without a shift cue");
    assert_eq!(c.thin_light(), None, "the thin tube waits for the limiter");
    assert_eq!(c.lights.level(), 0.0, "no stages without a shift cue");
    d.step(&mut c, &cue_off(8700.0), 1.0 / 60.0);
    assert!(c.sig.on_limiter && c.strobe_light() > 0.0, "the limiter still strobes");
    assert_eq!(c.thin_light(), Some(c.tubes.thin_limit));
}

#[test]
fn a_dash_under_a_steady_g_settles_too() {
    // Panel of 2026-12-22, point 4: the lean was held against level, so any steady G kept a still dash
    // animating.
    let (mut c, d) = (bare(), Drive::new());
    let pull = Signals {
        g_long: 0.5,
        ..revs(5000.0)
    };
    for _ in 0..600 {
        d.step(&mut c, &pull, 1.0 / 60.0);
    }
    assert!(c.lean.value().abs() > 1e-3, "the metal leans");
    assert!(!c.animating(), "a steady 0.5 g settles");
    // Parked on a slope: the metal is dark, so its lean moves nothing.
    let parked = Signals {
        throttle: 0.0,
        g_long: 0.1,
        gear: Gear::Neutral,
        ..revs(800.0)
    };
    for _ in 0..240 {
        d.step(&mut c, &parked, 1.0 / 60.0);
    }
    assert!(c.metal_dark && !c.animating());
}

#[test]
fn a_cut_below_the_engines_max_holds_and_strobes_on_the_cars_own_limiter() {
    // Car-aware revs: a car whose cut is 8,000 rpm against an EngineMaxRpm of 8,700. The shared
    // latch (`on_limiter`, 0.985 of `limiter_rpm`) starts the limiter look and the strobe there;
    // the band fills the whole arc at the car's own limiter.
    let (mut c, d) = (bare(), Drive::new());
    let car = |rpm: f32| Signals {
        limiter_rpm: 8000.0,
        shift_rpm: 7760.0,
        shift_fraction: rpm / 7760.0,
        on_limiter: rpm >= fh6_kit::LIMITER_IN_PCT * 8000.0,
        limiter_held: rpm >= fh6_kit::LIMITER_IN_PCT * 8000.0,
        ..revs(rpm)
    };
    for i in 0..30 {
        d.step(&mut c, &car(7000.0 + 30.0 * i as f32), 1.0 / 60.0);
    }
    d.step(&mut c, &car(7990.0), 1.0 / 60.0);
    assert!(
        c.sig.on_limiter,
        "the limiter at the car's cut, 700 rpm under the engine's max"
    );
    let light = c.waves.light(c.mix);
    d.step(&mut c, &car(7990.0), 1.0 / 60.0);
    assert!(c.waves.light(c.mix) < light, "the cut starts on the car's own limiter");
    assert!(c.strobe_light() > 0.0, "the strobe starts on the car's own limiter");
    assert_eq!(FaradayMandala::arc_fraction(&c.sig, 8000.0), 1.0);
}
