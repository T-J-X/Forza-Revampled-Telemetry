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

fn inside(r: Rect) -> bool {
    r.min.x >= ENVELOPE.min.x && r.min.y >= ENVELOPE.min.y && r.max.x <= ENVELOPE.max.x && r.max.y <= ENVELOPE.max.y
}

#[test]
fn every_piece_stays_inside_the_cockpit_envelope() {
    let g = COCKPIT;
    // The scale's numerals sit on the arc's 270°, not below the dish: its lowest point is at the
    // arc's ends (7:30 and 4:30).
    for a in [g.arc_start, g.arc_start + g.arc_sweep] {
        let low = g.numeral(a, 2).y + g.scale_cap * 0.5;
        assert!(low <= ENVELOPE.max.y, "scale reaches y {low}");
    }
    assert!(g.dish.y + g.band_r + g.band_w * 0.5 <= ENVELOPE.max.y, "band");
    assert!(inside(g.logo));
    assert!(g.response.y + g.label_cap <= ENVELOPE.max.y);
}

#[test]
fn the_readouts_sit_in_their_windows_and_the_gear_on_the_black_middle() {
    let g = COCKPIT;
    // The gear's widest ("10") and its cap stay on the black middle, inside the brim.
    // v20 (G23): with the change's entry too, the dash's share of the glyph's 1.12 of its size and
    // 24 px off its place (`common::hero_gear`), so no frame of a change puts the numeral over the waves.
    for gear in [Gear::Forward(10), Gear::Neutral, Gear::Reverse, Gear::Forward(8)] {
        let mut glyph = HeroGear::new(&Tokens::default());
        glyph.snap(Gear::Forward(1));
        glyph.update(gear, 0.0, 0.0);
        let (slide, size) = glyph.entry();
        assert!(slide.abs() > 20.0 && size > 1.1, "the shared entry: {slide} px, {size}");
        let share = entry_share(gear);
        let label = gear.label();
        let half = vec2(gear_width(label), g.gear_cap) * 0.5;
        assert!(half.length() < g.still_r, "gear {label} reaches {}", half.length());
        let grown = 1.0 + (size - 1.0) * share;
        let entering = vec2(half.x * grown, half.y * grown + slide.abs() * share);
        assert!(
            entering.length() < g.still_r,
            "gear {label} entering reaches {}",
            entering.length()
        );
    }
    // The speed's three cells and its unit, and the rpm's five cells and the response line, fit
    // their pod windows.
    let right = hardware::side_rect(hardware::WINDOW, 1.0);
    let left = hardware::side_rect(hardware::WINDOW, -1.0);
    // The unit is right-aligned at the speed's x; the digits end `UNIT_GAP` left of the
    // widest unit, "KM/H" (3.85 caps of Exo 2 at 400, 4.0 at 600).
    assert!(g.speed.x < right.max.x, "the unit's right edge");
    assert!(
        g.speed.x - 4.0 * UNIT_CAP - UNIT_GAP - speed_width() > right.min.x,
        "speed's left edge with km/h"
    );
    assert!(g.speed.y - g.speed_cap * 0.5 > right.min.y && g.speed.y + g.speed_cap * 0.5 < right.max.y);
    // The rpm line in both layouts, measured in the faces it is set in: the digits end `UNIT_GAP`
    // left of "RPM", so the label counts too (it did not until board r12, and the fifth digit of a
    // 12,000 rpm car stood on the pod's frame).
    let (fonts, digits, label) = exo2();
    let label = TextStyle {
        weight: PRINT_WEIGHT,
        ..TextStyle::new(label, UNIT_CAP)
    };
    for (x, cap, cells) in [(g.rpm.x, g.rpm_cap, 4.0), (RPM_FIVE.0, RPM_FIVE.1, 5.0)] {
        let cell = fonts.tabular_cell(&TextStyle::new(digits, cap));
        let edge = x - fonts.measure("RPM", &label).width - UNIT_GAP - cells * cell;
        assert!(edge > left.min.x + 6.0, "{cells} digits start at {edge}");
        assert!(x < left.max.x - 16.0, "{cells} digits: the unit's right edge");
        assert!(g.rpm.y - cap * 0.5 > left.min.y);
        assert!(
            g.rpm.y + cap * 0.5 < g.response.y - g.label_cap * 0.5,
            "rpm over the response line"
        );
    }
    assert!(g.response.x > left.min.x && g.response.y + g.label_cap * 0.5 < left.max.y);
    // The scale's numerals stay inside the plate's frame, the redline outside the ticks.
    assert!(g.dish.y - g.scale_r - g.scale_cap > hardware::FRAME.min.y);
    assert!(REDLINE_R - REDLINE_W.max(ZONE_W) * 0.5 > TICK_R.1 && REDLINE_R + REDLINE_W.max(ZONE_W) * 0.5 < g.scale_r);
}

#[test]
fn the_plate_geometry_matches_the_recipe() {
    // The recipe draws the plate the cluster lays its live parts over; its constants are kept in
    // step by hand, so read them from its source.
    let recipe = include_str!("../../../../../tools/asset-forge/src/recipes/faraday_mandala.rs");
    let has = |line: &str| assert!(recipe.contains(line), "the recipe lacks `{line}`");
    let f = hardware::FRAME;
    has(&format!(
        "pub const FRAME: [f32; 4] = [{:.1}, {:.1}, {:.1}, {:.1}];",
        f.min.x, f.min.y, f.max.x, f.max.y
    ));
    let b = hardware::BRIM_FRAME;
    has(&format!(
        "pub const BRIM_FRAME: [f32; 4] = [{:.1}, {:.1}, {:.1}, {:.1}];",
        b.min.x, b.min.y, b.max.x, b.max.y
    ));
    has(&format!(
        "pub const BRIM: (f32, f32) = ({:.1}, {:.1});",
        hardware::BRIM.0,
        hardware::BRIM.1
    ));
    has(&format!("pub const METAL_R: f32 = {:.1};", hardware::METAL_R));
    // Board r11 (v22): no crown of lamps in the plate.
    assert!(!recipe.contains("pub const LAMPS") && !recipe.contains("fn crown_outline"));
    let w = hardware::WINDOW;
    has(&format!(
        "pub const WINDOW: [f32; 4] = [{:.1}, {:.1}, {:.1}, {:.1}];",
        w[0], w[1], w[2], w[3]
    ));
    let p = hardware::POD;
    has(&format!(
        "pub const POD: [f32; 4] = [{:.1}, {:.1}, {:.1}, {:.1}];",
        p[0], p[1], p[2], p[3]
    ));
    let n = hardware::NECK;
    has(&format!(
        "pub const NECK: [f32; 4] = [{:.1}, {:.1}, {:.1}, {:.1}];",
        n[0], n[1], n[2], n[3]
    ));
}

#[test]
fn the_plate_frame_is_inside_the_envelope() {
    // The recipe's FRAME (tools/asset-forge/src/recipes/faraday_mandala.rs) is the same rect; its
    // own test keeps every part inside it.
    assert!(inside(hardware::FRAME));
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

/// Three tabular cells of Exo 2 (cell 615 units, cap 690, from `assets/fonts/exo-2/Exo2[wght].ttf`)
/// at the speed's cap: the widest the speed can be.
fn speed_width() -> f32 {
    3.0 * 615.0 / 690.0 * COCKPIT.speed_cap
}

/// The readouts' own faces, Exo 2 at 400 and 600, as the kit loads them (no GPU).
fn exo2() -> (fh6_kit::Fonts, FontId, FontId) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/exo-2/Exo2[wght].ttf");
    let bytes = std::fs::read(path).expect("Exo 2 is in git");
    let mut fonts = fh6_kit::Fonts::new().expect("the kit's embedded fonts load");
    let digits = fonts.load(bytes.clone(), Some(400)).expect("Exo 2 at 400");
    let label = fonts.load(bytes, Some(600)).expect("Exo 2 at 600");
    (fonts, digits, label)
}

#[test]
fn the_hood_layout_keeps_the_plate_inside_the_hood_envelope() {
    // `draw` translates then scales, so a local point lands at HOOD_SCALE · p + HOOD_OFFSET; the
    // hood envelope is y −220..180 (tokens).
    let f = hardware::FRAME;
    let top = f.min.y * HOOD_SCALE + HOOD_OFFSET.y;
    let bottom = f.max.y * HOOD_SCALE + HOOD_OFFSET.y;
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
fn the_orange_brightens_along_its_own_hue() {
    // Rule G: on the way to white an orange turns pink, past the alarm red, so it goes through peach.
    let pal = Palette::family(&Tokens::default(), FAMILY);
    let hue = pal.shift.to_oklch().h;
    let hot = Hot::of(&pal);
    for (c, luma) in [
        (hot.shift_core, SHIFT_CORE_LUMA),
        (hot.limit, LIMIT_LUMA),
        (hot.limit_core, LIMIT_CORE_LUMA),
    ] {
        assert!((c.luminance() - luma).abs() < 2e-3, "{c}: {} for {luma}", c.luminance());
        let off = Oklch::hue_distance(c.to_oklch().h, hue);
        assert!(off < 2.0, "{c} is {off} degrees off the orange");
    }
    // A colour already that bright stays as it is.
    assert_eq!(brighten(Color::WHITE, pal.roles.ink, 0.5), Color::WHITE);
}

#[test]
fn the_lit_band_holds_its_hue_from_wall_to_middle() {
    // Rule G again: the orange and its hot middle, mixed in light, are salmon half way between them.
    let d = Drive::new();
    for (state, rpm) in [
        ("cruise", 5200.0),
        ("build-up", 7600.0),
        ("shift", 8460.0),
        ("limiter", 8650.0),
    ] {
        let mut c = bare();
        for _ in 0..3 {
            d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        }
        let across = c.band_across();
        let hue = across[0].to_oklch().h;
        let mut before = 0.0;
        for i in 0..30_u8 {
            let (piece, t) = (usize::from(i / 10), f32::from(i % 10) / 10.0);
            let light = across[piece].lerp(across[piece + 1], t);
            let off = Oklch::hue_distance(light.to_oklch().h, hue);
            assert!(
                off < 2.5,
                "{state}, piece {piece}, {t} in: {light} is {off} degrees off"
            );
            assert!(
                light.luminance() > before,
                "{state}, piece {piece}, {t} in: the band dips"
            );
            before = light.luminance();
        }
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
fn an_arc_with_soft_ends_covers_its_sweep_once() {
    for (sweep, feather) in [(2.0_f32, 0.1_f32), (0.05, 0.1), (0.0, 0.1)] {
        let (ends, body) = feathered(1.0, sweep, feather);
        let mut pieces: Vec<(f32, f32)> = ends.iter().map(|&(a, w, _)| (a, w)).chain([body]).collect();
        pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut at = 1.0;
        for (a, w) in pieces {
            assert!((a - at).abs() < 1e-5 && w >= 0.0, "a gap at {at}: {a}, {w}");
            at = a + w;
        }
        assert!((at - 1.0 - sweep).abs() < 1e-5, "it ends at {at}");
        // Each end is darkest at its tip.
        assert!(ends[0].2 < ends[2].2 && ends[3].2 < ends[5].2);
        assert!((ends[3].0 + ends[3].1 - 1.0 - sweep).abs() < 1e-5);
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

    /// One frame at `rpm` in `gear`.
    fn step(&mut self, c: &mut FaradayMandala, rpm: f32, gear: u8) {
        let d = &self.drive;
        let packet = FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: 8700.0,
            engine_idle_rpm: 800.0,
            current_engine_rpm: rpm,
            gear,
            accel: 255,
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
    band: (Color, Color),
    lit: f32,
    metal: OpticalGlass,
    metal_dark: bool,
    inks_down: bool,
    digits: i64,
    response: f32,
}

fn look(c: &FaradayMandala) -> Look {
    Look {
        band: c.band_light(),
        lit: c.lit_sweep(&COCKPIT),
        metal: c.metal,
        metal_dark: c.metal_dark,
        inks_down: c.at_shift(),
        digits: c.rpm_shown,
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
fn a_numeral_that_would_land_on_a_neck_is_left_out() {
    let g = &COCKPIT;
    // An 8,700 rpm car: the "7" would land on the right neck, the "4" sits over the black.
    let at = |rpm: f32| g.numeral(g.arc_start + g.arc_sweep * (rpm / 8700.0), 1) - g.dish;
    assert!(numeral_on_neck(at(7000.0), 1, g.scale_cap));
    assert!(!numeral_on_neck(at(4000.0), 1, g.scale_cap));
    // At most two numerals are lost on these limiters: the scale still reads.
    for max in [4500.0_f32, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0] {
        let step = if max > 12_000.0 { 2.0 } else { 1.0 };
        let lost = (0..=MAX_NUMERALS)
            .map(|n| n as f32 * step * 1000.0)
            .take_while(|&r| r <= max + 1.0)
            .filter(|&r| {
                let cells = if r >= 10_000.0 { 2 } else { 1 };
                let at = g.numeral(g.arc_start + g.arc_sweep * (r / max), cells);
                numeral_on_neck(at - g.dish, cells, g.scale_cap)
            })
            .count();
        assert!(lost <= 2, "{max}: {lost} numerals lost");
    }
}

#[test]
fn the_legend_sits_under_the_0_inside_the_envelope_and_off_the_pods() {
    let g = &COCKPIT;
    let at = g.numeral(g.arc_start, 1) + vec2(0.0, LEGEND_DROP);
    // "×1000" is 3.9 caps of Exo 2.
    let legend = Rect::from_center_size(at, vec2(3.9 * g.scale_cap, g.scale_cap));
    assert!(inside(legend), "legend at {legend:?}");
    assert!(g.scale_cap >= 17.7, "the legend's cap");
    for sx in [-1.0, 1.0] {
        assert!(hardware::side_rect(hardware::POD, sx).intersect(&legend).is_empty());
    }
}

#[test]
fn the_band_is_steady_at_the_shift_point_and_only_its_end_strobes_on_the_limiter() {
    let (mut c, d) = (bare(), Drive::new());
    let pal = c.palette;
    // Over the shift rpm (8,439) but under the limiter (8,570): the band in the steady shift
    // colour, its end never strobing (RL5).
    for i in 0..30 {
        d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
        assert!(c.at_shift() && !c.sig.on_limiter, "frame {i}");
        assert_eq!(
            (c.band_light().0, c.metal_light().0),
            (at_luminance(pal.shift, 1.0), pal.shift),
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
fn the_strobe_is_a_short_white_end_of_the_band() {
    // Ruling A: the strobe is a segment of the band at the limiter end, at most 42 px tall (RL13),
    // lit white (no saturated red), and the limiter band itself is white-hot, apart from the shift
    // by more than hue (RL19).
    let g = COCKPIT;
    let end = g.arc_start + g.arc_sweep;
    let a0 = end - deg(STROBE_DEG);
    let (r0, r1) = (g.band_r - g.band_w * 0.5, g.band_r + g.band_w * 0.5);
    let ys = [r0, r1]
        .into_iter()
        .flat_map(|r| (0..=16).map(move |k| r * (a0 + (end - a0) * k as f32 / 16.0).sin()));
    let (lo, hi) = ys.fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    assert!(hi - lo <= 42.0, "the strobe stands {} px tall", hi - lo);
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
    let (shift, _) = c.band_light();
    d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
    assert!(c.sig.on_limiter);
    let (hot, core) = c.band_light();
    assert!(
        hot.luminance() > shift.luminance() + 0.2,
        "white-hot is brighter than the shift"
    );
    let (r, g, b) = hot.straight_rgb();
    assert!(
        b > 0.4 * r && g > 0.5 * r && core.luminance() > 0.85,
        "the limiter band is near white, not red: {r} {g} {b}"
    );
    assert!(core.luminance() >= hot.luminance());
}

#[test]
fn the_scale_marks_leave_the_necks_clear() {
    let gap = neck_gap(REDLINE_R);
    let away = |a: f32| [0.0, PI, TAU].into_iter().all(|c| (a - c).abs() >= gap - 1e-4);
    // The arc from 7 o'clock round to past 3 o'clock crosses both necks.
    let start = 0.75 * PI;
    let pieces: Vec<(f32, f32)> = clear_of_necks(start, 1.5 * PI, REDLINE_R).collect();
    assert_eq!(pieces.len(), 3, "{pieces:?}");
    for (a, s) in pieces {
        for k in 0..=20 {
            assert!(away(a + s * k as f32 / 20.0), "a mark at {a} + {s} lies on a neck");
        }
    }
    assert!(on_neck(0.0, TICK_R.1) && on_neck(PI, TICK_R.1) && !on_neck(0.5 * PI, TICK_R.1));
}

#[test]
fn the_figure_zone_is_the_metal() {
    let c = bare();
    let Some(zone) = c.figure_zone(&Layout::centered(Vec2::ZERO, 1.0, (3840, 2160))) else {
        panic!("the dash names its figure");
    };
    assert_eq!(zone.width(), 2.0 * hardware::METAL_R);
}

#[test]
fn the_shift_band_is_the_brightest_the_band_shows_before_the_limiter() {
    // RL11: the shift band's body and middle are at least as bright as any build-up band's.
    let (mut c, d) = (bare(), Drive::new());
    // The colours are the ones `draw_band` paints (`band_light`), not a copy of its formula.
    let mut most = [0.0_f32; 2];
    let mut rpm = 5000.0;
    let mut built = false;
    while rpm < 8430.0 {
        d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        assert!(!c.at_shift(), "{rpm} rpm is under the shift point");
        if c.lights.level() > 0.0 {
            built = true;
            let (body, hot) = c.band_light();
            most[0] = most[0].max(body.luminance());
            most[1] = most[1].max(hot.luminance());
        }
        rpm += 50.0;
    }
    assert!(built, "no build-up frame");
    d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
    assert!(c.at_shift() && !c.sig.on_limiter);
    let (body, hot) = c.band_light();
    assert!(
        body.luminance() >= most[0],
        "body {} under the build-up's {}",
        body.luminance(),
        most[0]
    );
    assert!(
        hot.luminance() >= most[1],
        "middle {} under the build-up's {}",
        hot.luminance(),
        most[1]
    );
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
        // Held on the limiter, the band shows the limiter's white-hot shift colour and the metal
        // mirrors it: neither keeps a build-up colour (RL6).
        for i in 0..24 {
            let sig = Signals {
                shift_rpm: shift,
                shift_fraction: 8650.0 / shift,
                ..revs(8650.0)
            };
            d.step(&mut c, &sig, 1.0 / 60.0);
            assert!(c.sig.on_limiter, "shift point {pct}, frame {i}");
            assert_eq!(
                c.band_light(),
                (c.hot.limit, c.hot.limit_core),
                "shift point {pct}, frame {i}: band"
            );
            let (metal, _, _) = c.metal_light();
            assert!(
                Oklch::hue_distance(metal.to_oklch().h, c.palette.shift.to_oklch().h) < 2.0,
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
fn the_rpm_readout_shows_the_packet_to_the_unit_and_holds_through_the_bounce() {
    let (mut c, d) = (bare(), Drive::new());
    // A pull: every frame shows the packet's rpm, not a held value 30 rpm low.
    for rpm in [5000.0_f32, 5137.0, 5274.0, 5411.0] {
        d.step(&mut c, &revs(rpm), 1.0 / 60.0);
        assert_eq!(c.rpm_shown, rpm as i64, "pull at {rpm}");
    }
    // The limiter bounce (about 50 rpm a frame) leaves the digits still.
    for _ in 0..30 {
        d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
    }
    let held = c.rpm_shown;
    for i in 0..60 {
        let r = if i % 2 == 0 { 8690.0 } else { 8640.0 };
        d.step(&mut c, &revs(r), 1.0 / 60.0);
        assert_eq!(c.rpm_shown, held, "frame {i}: the rpm digits moved on the bounce");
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
fn the_band_holds_under_the_shift_through_the_stages_and_leads_from_the_shift() {
    let (mut c, d) = (bare(), Drive::new());
    let pal = c.palette;
    d.step(&mut c, &revs(3000.0), 1.0 / 60.0);
    assert_eq!(c.lights.level(), 0.0);
    let (cruise, _) = c.band_light();
    assert!(
        (cruise.luminance() - BAND_LUMA).abs() < 1e-3,
        "cruise: the band at its own light"
    );
    d.step(&mut c, &revs(7800.0), 1.0 / 60.0);
    assert!(c.lights.level() > 0.0 && !c.at_shift());
    let (build, _) = c.band_light();
    assert!(
        build.luminance() < pal.shift.luminance(),
        "build-up under the shift colour"
    );
    d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
    let (shift, hot) = c.band_light();
    assert!(shift.luminance() > build.luminance() && hot.luminance() >= SHIFT_CORE_LUMA - 1e-3);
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
    assert_eq!(c.metal_light(), (c.palette.shift, 1.0, metal::SHIFT_LEVEL));
    // The limiter's first frame gives the metal no more light than the shift did.
    d.step(&mut c, &revs(8650.0), 1.0 / 60.0);
    assert!(c.sig.on_limiter);
    let (hot, tint, level) = c.metal_light();
    assert_eq!((tint, level), (1.0, metal::SHIFT_LEVEL));
    assert!(hot.luminance() <= c.palette.shift.luminance() + 1e-4);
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
    let (rest, _) = c.band_light();
    assert!(
        (rest.luminance() - BAND_LUMA).abs() < 1e-3,
        "the band did not return to its own light"
    );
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
        let crests = (c.k - k).abs() * hardware::METAL_R / TAU / dt;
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
        (c.k - k).abs() * hardware::METAL_R / TAU / dt <= CREST_RATE_HZ * 1.0001,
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
    let crests = (calm.k - k).abs() * hardware::METAL_R / TAU / dt;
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
fn no_scale_numeral_touches_a_mark_a_pod_or_the_logo_on_any_car() {
    // Board r13b: until v26 the "8" of an 8,700 rpm car touched the stage zone and the "11" of a
    // 12,000 rpm car lay on it, because every numeral was centred on one radius. Stage 4 of v26 asks
    // for 10 px between any two parts.
    let g = &COCKPIT;
    let marks = REDLINE_R + REDLINE_W.max(ZONE_W) * 0.5;
    for max in (4_000..=20_000).step_by(100) {
        let step = if max > 12_000 { 2 } else { 1 };
        for n in (0..=max / 1000).step_by(step) {
            let cells = if n >= 10 { 2 } else { 1 };
            let at = g.numeral(g.arc_start + g.arc_sweep * (n * 1000) as f32 / max as f32, cells);
            let ink = Rect::from_center_size(at, numeral_ink(cells, g.scale_cap));
            // The point of the ink nearest the dish's middle.
            let near = vec2(
                g.dish.x.clamp(ink.min.x, ink.max.x),
                g.dish.y.clamp(ink.min.y, ink.max.y),
            );
            let gap = (near - g.dish).length() - marks;
            assert!(
                gap >= NUMERAL_GAP - 0.01,
                "limiter {max}: the {n} comes within {gap} px of the marks"
            );
            assert!(
                inside(ink) && ink.min.y > hardware::FRAME.min.y,
                "limiter {max}: the {n} at {ink:?}"
            );
            if numeral_on_neck(at - g.dish, cells, g.scale_cap) {
                continue;
            }
            let clear = ink.expand(NUMERAL_GAP);
            assert!(
                clear.intersect(&g.logo).is_empty(),
                "limiter {max}: the {n} at the logo"
            );
            for part in [hardware::POD, hardware::NECK] {
                for sx in [-1.0, 1.0] {
                    assert!(
                        hardware::side_rect(part, sx).intersect(&clear).is_empty(),
                        "limiter {max}: the {n} within {NUMERAL_GAP} px of {part:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_metal_ends_under_the_opaque_middle_of_the_brim() {
    // Stage 4 of v26: single lit pixels of the metal stood along the inner side of the brim, whose
    // edge is anti-aliased from R 93 to 95 and from 96 to 98.
    let (inner, outer) = hardware::BRIM;
    let middle = 0.5 * (inner + outer);
    assert!(METAL_EDGE.0 >= inner + 1.0 && METAL_EDGE.0 < middle);
    assert!(METAL_EDGE.1 > middle && METAL_EDGE.1 <= outer - 0.5);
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
fn the_build_up_band_stands_out_yet_stays_under_the_shift_band() {
    // Gate round 11, GF4: through the stages the band's middle is bright enough to stand 3:1 at
    // the glance, and both its body and its middle stay under the shift band's (RL11).
    let (mut c, d) = (bare(), Drive::new());
    d.step(&mut c, &revs(7800.0), 1.0 / 60.0);
    assert!(c.lights.level() > 0.0 && !c.at_shift());
    let (build, build_hot) = c.band_light();
    d.step(&mut c, &revs(8500.0), 1.0 / 60.0);
    let (shift, shift_hot) = c.band_light();
    assert!(
        build_hot.luminance() >= 0.4,
        "build-up middle {}",
        build_hot.luminance()
    );
    assert!(build.luminance() < shift.luminance() && build_hot.luminance() < shift_hot.luminance());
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
    assert_eq!(c.lights.level(), 0.0, "no stages without a shift cue");
    d.step(&mut c, &cue_off(8700.0), 1.0 / 60.0);
    assert!(c.sig.on_limiter && c.strobe_light() > 0.0, "the limiter still strobes");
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
