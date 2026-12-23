//! The palette engine: factory (brand colours by car ordinal), custom (user hex values) and
//! random (seeded, harmonious, OLED-safe), mapped onto the token colour roles.
//!
//! Clusters never use a hex value: they read `palette.primary`, `palette.roles.warning`, and so
//! on. Text and thin lines use the text-safe variants (`*_text`), lifted to >= 7:1 on black.
use crate::color::{Color, Oklab, Oklch};
use crate::tokens::{Roles, Tokens};
use fh6_core::cars::DEFAULT_BRAND_KEY;
use fh6_core::{AppConfig, BrandPalette, CarDatabase, ColorMode};

/// Where the palette came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteSource {
    /// Brand colours of the current car.
    Factory,
    /// User-chosen colours.
    Custom,
    /// A seeded harmonious roll.
    Random(u64),
    /// The cluster family's default palette.
    Family,
}

/// The four brand roles plus the fixed and derived roles, ready to draw with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// Hero accents, tach fill, needle, ego-car tint.
    pub primary: Color,
    /// Trim, logo-zone ring, secondary arcs.
    pub secondary: Color,
    /// Leading edges, meniscus orb, active segment.
    pub accent: Color,
    /// Limiter strobe and the final shift stage.
    pub shift: Color,
    /// `primary` lifted for text and thin lines on black.
    pub primary_text: Color,
    /// `accent` lifted for text and thin lines on black.
    pub accent_text: Color,
    /// `mix(primary, #0A1220, 0.72)`, opaque (apply the glass tint alpha when used).
    pub glass_tint: Color,
    /// Fixed roles from the tokens.
    pub roles: Roles,
    /// Rev-stage starts as fractions of the shift rpm: go, caution, warning.
    pub stages: [f32; 3],
    /// Where the palette came from.
    pub source: PaletteSource,
}

impl Palette {
    /// A palette from the four brand roles.
    #[must_use]
    pub fn new(tokens: &Tokens, colors: [Color; 4], source: PaletteSource) -> Self {
        let [primary, secondary, accent, shift] = colors.map(|c| c.with_alpha(1.0));
        let glass_tint = primary.lerp(Color::rgb_u32(0x0A1220), 0.72).with_alpha(1.0);
        Self {
            primary,
            secondary,
            accent,
            shift,
            primary_text: primary.text_safe(),
            accent_text: accent.text_safe(),
            glass_tint,
            roles: tokens.roles,
            stages: [
                tokens.rev_stages.stage1,
                tokens.rev_stages.stage2,
                tokens.rev_stages.stage3,
            ],
            source,
        }
    }

    /// The family default palette (tokens `paletteModes.familyDefaults`), or the modern digital
    /// one for an unknown family.
    #[must_use]
    pub fn family(tokens: &Tokens, family: &str) -> Self {
        let colors = tokens
            .family(family)
            .or_else(|| tokens.family("modernDigital"))
            .map_or([Color::WHITE; 4], |f| f.colors);
        Self::new(tokens, colors, PaletteSource::Family)
    }

    /// A factory palette from a brand entry of `car_brands.json`. Unparseable hex values fall
    /// back to the family default role by role.
    #[must_use]
    pub fn factory(tokens: &Tokens, brand: &BrandPalette, family: &str) -> Self {
        let base = Self::family(tokens, family);
        let pick = |hex: &str, fallback: Color| Color::from_hex_or(hex, fallback);
        Self::new(
            tokens,
            [
                pick(&brand.primary_hex, base.primary),
                pick(&brand.secondary_hex, base.secondary),
                pick(&brand.accent_hex, base.accent),
                pick(&brand.shift_flash_hex, base.shift),
            ],
            PaletteSource::Factory,
        )
    }

    /// The factory palette for car `ordinal`: its brand, then `DEFAULT`, then the family.
    #[must_use]
    pub fn for_car(tokens: &Tokens, cars: &CarDatabase, ordinal: i32, family: &str) -> Self {
        cars.car_palette(ordinal)
            .or_else(|| cars.brand_palette(DEFAULT_BRAND_KEY))
            .map_or_else(|| Self::family(tokens, family), |b| Self::factory(tokens, b, family))
    }

    /// A custom palette. Without a secondary, it is the primary rotated -30 degrees at
    /// lightness - 0.12 (tokens `paletteModes.custom`).
    #[must_use]
    pub fn custom(tokens: &Tokens, primary: Color, accent: Color, shift: Color, secondary: Option<Color>) -> Self {
        let secondary = secondary.unwrap_or_else(|| {
            let p = primary.to_oklch();
            Color::from_oklch(Oklch::new(p.l - 0.12, p.c, p.h - 30.0))
        });
        Self::new(tokens, [primary, secondary, accent, shift], PaletteSource::Custom)
    }

    /// A seeded random palette in OKLCH (tokens `paletteModes.random`): primary L 0.66..0.80,
    /// C 0.14..0.24, never within 25 degrees of the warning hue; accent at +30/-30/+150/180
    /// degrees; secondary the low-chroma complement; shift the most distinct of white, accent,
    /// `#7C5CFF` and `#00E5FF` from the warning colour, at least 60 degrees from the primary.
    #[must_use]
    pub fn random(tokens: &Tokens, seed: u64) -> Self {
        let mut rng = SplitMix64(seed);
        let warning_hue = tokens.roles.warning.to_oklch().h;
        let mut hue = rng.range(0.0, 360.0);
        for _ in 0..64 {
            if Oklch::hue_distance(hue, warning_hue) >= 25.0 {
                break;
            }
            hue = rng.range(0.0, 360.0);
        }
        if Oklch::hue_distance(hue, warning_hue) < 25.0 {
            hue = (warning_hue + 180.0).rem_euclid(360.0);
        }
        let primary = Color::from_oklch(Oklch::new(rng.range(0.66, 0.80), rng.range(0.14, 0.24), hue));
        let offsets = [30.0, -30.0, 150.0, 180.0];
        let accent_h = hue + offsets[(rng.next() % 4) as usize];
        let accent = Color::from_oklch(Oklch::new(rng.range(0.78, 0.90), rng.range(0.12, 0.20), accent_h));
        let secondary = Color::from_oklch(Oklch::new(rng.range(0.55, 0.70), rng.range(0.04, 0.10), hue + 180.0));
        let candidates = [Color::WHITE, accent, Color::rgb_u32(0x7C5CFF), Color::rgb_u32(0x00E5FF)];
        let warn_lab = lab(tokens.roles.warning);
        let shift = candidates
            .into_iter()
            .filter(|c| {
                let lc = c.to_oklch();
                lc.c < 0.03 || Oklch::hue_distance(lc.h, hue) >= 60.0
            })
            .max_by(|a, b| distance(lab(*a), warn_lab).total_cmp(&distance(lab(*b), warn_lab)))
            .unwrap_or(Color::WHITE);
        Self::new(tokens, [primary, secondary, accent, shift], PaletteSource::Random(seed))
    }

    /// The palette `config` asks for: [`ColorMode::Custom`] uses the hex values,
    /// [`ColorMode::Random`] a seed (`PaletteSeed`, else the car ordinal), [`ColorMode::Brand`]
    /// the palette of `CustomBrandKey`, and [`ColorMode::AutoBrand`] (or `Brand` with the
    /// `DEFAULT` key) the factory palette for `car_ordinal`.
    #[must_use]
    pub fn from_config(
        tokens: &Tokens,
        config: &AppConfig,
        cars: &CarDatabase,
        car_ordinal: i32,
        family: &str,
    ) -> Self {
        match config.color_mode {
            ColorMode::Custom => {
                let base = Self::family(tokens, family);
                let primary = Color::from_hex_or(&config.primary_hex, base.primary);
                let accent = Color::from_hex_or(&config.accent_hex, base.accent);
                let shift = Color::from_hex_or(&config.shift_flash_hex, base.shift);
                let secondary = Color::from_hex(&config.secondary_hex).ok();
                Self::custom(tokens, primary, accent, shift, secondary)
            }
            ColorMode::Random => {
                let seed = config.palette_seed.unwrap_or(car_ordinal.unsigned_abs().into());
                Self::random(tokens, seed)
            }
            ColorMode::Brand if !config.custom_brand_key.trim().eq_ignore_ascii_case(DEFAULT_BRAND_KEY) => cars
                .brand_palette(&config.custom_brand_key)
                .map_or_else(|| Self::family(tokens, family), |b| Self::factory(tokens, b, family)),
            ColorMode::Brand | ColorMode::AutoBrand => Self::for_car(tokens, cars, car_ordinal, family),
        }
    }

    /// The brightest build-up stage's relative luminance (go, caution, warning).
    #[must_use]
    pub fn brightest_stage_luminance(&self) -> f32 {
        let r = &self.roles;
        r.go.luminance().max(r.caution.luminance()).max(r.warning.luminance())
    }

    /// The shift colour as a lit lamp (rev-limiter spec S5, RL11): `shift` with its core lifted
    /// toward `ink`, in linear light, just far enough that it is at least as bright as the
    /// brightest build-up stage and at least 7:1 on black. A shift colour that already is keeps
    /// its value. The shift moment never gets darker than the stage before it.
    ///
    /// Opt-in: the plain `shift` role is unchanged, so a dash moves to the lamp in its own thread
    /// (and its goldens change there). [`crate::Signals`]-split components use it.
    #[must_use]
    pub fn shift_lamp(&self) -> Color {
        let target = self.lamp_luminance();
        let ink = self.roles.ink.with_alpha(1.0);
        let (ls, li) = (self.shift.luminance(), ink.luminance());
        if ls >= target || li <= ls {
            return self.shift;
        }
        // Luminance is linear in the mix (opaque colours, linear light); a hair over the target
        // so rounding never lands under it.
        let k = ((target - ls) / (li - ls) + 1e-4).clamp(0.0, 1.0);
        self.shift.lerp(ink, k)
    }

    /// [`Palette::shift_lamp`] along the shift colour's own hue (rule G, Lead · Design,
    /// 2026-12-22): just as bright, but lifted in OKLCH lightness, and paler only where the screen
    /// has no stronger colour left. Mixed with the ink an orange shift turns pink and passes the
    /// alarm red on the way; here `#FF5A1F` becomes a light orange, `#FFB59F`.
    ///
    /// Opt-in, for a warm shift colour; the shipped dashes keep the lamp they have. It searches, so
    /// take it once a frame and not once a lamp.
    #[must_use]
    pub fn shift_lamp_in_hue(&self) -> Color {
        let target = self.lamp_luminance();
        if self.shift.luminance() >= target {
            return self.shift;
        }
        let own = self.shift.to_oklch();
        let lifted = |l: f32| Color::from_oklch(Oklch { l, ..own });
        // The luminance grows with the lightness: twelve halvings end a hair over the target.
        let (mut lo, mut hi) = (own.l, 1.0_f32);
        for _ in 0..12 {
            let mid = 0.5 * (lo + hi);
            if lifted(mid).luminance() < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lifted(hi)
    }

    /// The least luminance of a lit shift lamp: the brightest build-up stage, or 7:1 on black.
    fn lamp_luminance(&self) -> f32 {
        // (L + 0.05) / 0.05 = 7.
        const SEVEN_TO_ONE: f32 = 0.30;
        self.brightest_stage_luminance().max(SEVEN_TO_ONE)
    }

    /// The palette with the shift colour of `family` in place of the car brand's: 18 of the 37
    /// brands of `car_brands.json` flash white, which reads as the limiter's own light, or red,
    /// which reads as an alarm. The brand keeps its primary, secondary and accent. A colour the
    /// driver chose ([`PaletteSource::Custom`]) and a random roll stay as they are.
    ///
    /// Opt-in: a dash calls it on its frame's palette, and one that copies real hardware keeps the
    /// colour in its photo. [`Palette::with_distinct_shift`] is no way to it: that one may pick
    /// white.
    #[must_use]
    pub fn with_family_shift(mut self, tokens: &Tokens, family: &str) -> Self {
        if self.source == PaletteSource::Factory {
            self.shift = Self::family(tokens, family).shift;
        }
        self
    }

    /// The palette with a shift colour at least 60° of hue from `primary` (tokens
    /// `revStages.shift.note`: the palette validator), picked as [`Palette::random`] picks one:
    /// the candidate (white, accent, `#7C5CFF`, `#00E5FF`) farthest from the warning colour among
    /// those 60° or more from the primary (a near-grey counts as distinct). A palette that already
    /// meets the rule is returned as is.
    ///
    /// Opt-in (spec S5): the adasHud family default (shift 25.8° from primary) fails the rule
    /// today, and changing the family colour would change shipped goldens, so a dash takes this
    /// in its own thread.
    #[must_use]
    pub fn with_distinct_shift(mut self) -> Self {
        let hue = self.primary.to_oklch().h;
        let distinct = |c: Color| {
            let lc = c.to_oklch();
            lc.c < 0.03 || Oklch::hue_distance(lc.h, hue) >= 60.0
        };
        if distinct(self.shift) {
            return self;
        }
        let warn_lab = lab(self.roles.warning);
        let candidates = [
            Color::WHITE,
            self.accent,
            Color::rgb_u32(0x7C5CFF),
            Color::rgb_u32(0x00E5FF),
        ];
        self.shift = candidates
            .into_iter()
            .filter(|c| distinct(*c))
            .max_by(|a, b| distance(lab(*a), warn_lab).total_cmp(&distance(lab(*b), warn_lab)))
            .unwrap_or(Color::WHITE);
        self
    }

    /// The colour of a lit shift light at `fraction` of the shift rpm (tokens rev stages:
    /// go, caution, warning, then the palette's shift colour at 1.0).
    #[must_use]
    pub fn rev_stage(&self, fraction: f32) -> Color {
        if fraction >= 1.0 {
            self.shift
        } else if fraction >= self.stages[2] {
            self.roles.warning
        } else if fraction >= self.stages[1] {
            self.roles.caution
        } else {
            self.roles.go
        }
    }
}

fn lab(c: Color) -> Oklab {
    let (r, g, b) = c.straight_rgb();
    Oklab::from_linear_rgb(r, g, b)
}

fn distance(a: Oklab, b: Oklab) -> f32 {
    ((a.l - b.l).powi(2) + (a.a - b.a).powi(2) + (a.b - b.b).powi(2)).sqrt()
}

/// SplitMix64: a tiny deterministic generator for palette rolls.
#[derive(Debug, Clone, Copy)]
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        let u = (self.next() >> 40) as f32 / (1u64 << 24) as f32;
        lo + (hi - lo) * u
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens() -> Tokens {
        Tokens::default()
    }

    #[test]
    fn random_is_seeded_and_harmonious() {
        let t = tokens();
        let a = Palette::random(&t, 42);
        let b = Palette::random(&t, 42);
        assert_eq!(a, b, "same seed, same palette");
        let warn = t.roles.warning.to_oklch().h;
        for seed in 0..500 {
            let p = Palette::random(&t, seed);
            let pc = p.primary.to_oklch();
            assert!(
                Oklch::hue_distance(pc.h, warn) >= 24.5,
                "seed {seed}: primary too close to warning"
            );
            assert!(
                (0.6..=0.85).contains(&pc.l),
                "seed {seed}: OLED-safe lightness {}",
                pc.l
            );
            let sc = p.shift.to_oklch();
            assert!(
                sc.c < 0.03 || Oklch::hue_distance(sc.h, pc.h) >= 59.0,
                "seed {seed}: shift distinct"
            );
            assert!(p.primary_text.contrast_on_black() >= 7.0, "seed {seed}");
        }
    }

    #[test]
    fn factory_parses_brand_and_falls_back() {
        let t = tokens();
        let brand = BrandPalette {
            display_name: "Test".into(),
            primary_hex: "#D40000".into(),
            secondary_hex: "not a colour".into(),
            accent_hex: "#FF2800".into(),
            shift_flash_hex: "#FFFFFF".into(),
        };
        let p = Palette::factory(&t, &brand, "liquidGlass");
        assert_eq!(p.primary.to_string(), "#D40000");
        assert_eq!(p.secondary, Palette::family(&t, "liquidGlass").secondary);
        assert_eq!(p.source, PaletteSource::Factory);
    }

    #[test]
    fn custom_derives_secondary() {
        let t = tokens();
        let p = Palette::custom(&t, Color::rgb_u32(0x38BDF8), Color::WHITE, Color::WHITE, None);
        let (pl, sl) = (p.primary.to_oklch(), p.secondary.to_oklch());
        assert!((pl.l - sl.l - 0.12).abs() < 0.03);
        assert!((Oklch::hue_distance(pl.h, sl.h) - 30.0).abs() < 3.0);
    }

    #[test]
    fn rev_stages_follow_tokens() {
        let p = Palette::family(&tokens(), "raceDash");
        assert_eq!(p.rev_stage(0.8), p.roles.go);
        assert_eq!(p.rev_stage(0.9), p.roles.caution);
        assert_eq!(p.rev_stage(0.95), p.roles.warning);
        assert_eq!(p.rev_stage(1.0), p.shift);
    }

    fn repo_tokens() -> Tokens {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/design_tokens.json");
        Tokens::load(&path).expect("data/design_tokens.json loads")
    }

    /// Every palette a dash can be drawn with: the family defaults (repo tokens and built-in),
    /// every brand of `car_brands.json` on every family, custom and random palettes.
    fn every_palette() -> Vec<(String, Palette)> {
        let mut out = Vec::new();
        for t in [repo_tokens(), tokens()] {
            for fam in &t.family_defaults {
                out.push((format!("family {}", fam.family), Palette::family(&t, &fam.family)));
            }
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json");
            let cars = CarDatabase::load(&path).expect("assets/car_brands/car_brands.json loads");
            let mut seen = std::collections::HashSet::new();
            for (ordinal, _) in cars.cars() {
                let Some(b) = cars.car_palette(ordinal) else {
                    continue;
                };
                if !seen.insert((b.primary_hex.clone(), b.accent_hex.clone(), b.shift_flash_hex.clone())) {
                    continue;
                }
                for fam in &t.family_defaults {
                    out.push((
                        format!("brand of car {ordinal} on {}", fam.family),
                        Palette::factory(&t, b, &fam.family),
                    ));
                }
            }
            for seed in 0..200 {
                out.push((format!("random {seed}"), Palette::random(&t, seed)));
            }
            out.push((
                "custom dark shift".into(),
                Palette::custom(
                    &t,
                    Color::rgb_u32(0x38BDF8),
                    Color::WHITE,
                    Color::rgb_u32(0x200040),
                    None,
                ),
            ));
        }
        out
    }

    #[test]
    fn the_shift_lamp_is_never_darker_than_the_build_up_on_any_palette() {
        // Spec S5 / RL11, one check per palette: the lifted shift is at least as bright as the
        // brightest build-up stage, and at least 7:1 on black.
        for (name, p) in every_palette() {
            let lamp = p.shift_lamp();
            assert!(
                lamp.luminance() >= p.brightest_stage_luminance() - 1e-5,
                "{name}: shift lamp {} under the build-up {}",
                lamp.luminance(),
                p.brightest_stage_luminance()
            );
            assert!(
                lamp.contrast_on_black() >= 7.0 - 1e-3,
                "{name}: {}",
                lamp.contrast_on_black()
            );
            assert!((lamp.to_srgb8()[3]) == 255, "{name}: opaque");
            if p.shift.luminance() >= p.brightest_stage_luminance() && p.shift.contrast_on_black() >= 7.0 {
                assert_eq!(lamp, p.shift, "{name}: a bright shift keeps its value");
            }
        }
    }

    #[test]
    fn the_shift_lamp_in_its_own_hue_is_as_bright_and_never_leans_to_another_colour() {
        // Rule G (Lead · Design, 2026-12-22): an orange shift stays orange when it is lifted.
        for (name, p) in every_palette() {
            let (lamp, own) = (p.shift_lamp_in_hue(), p.shift.to_oklch());
            assert!(
                lamp.luminance() >= p.brightest_stage_luminance() - 1e-5,
                "{name}: {} under the build-up {}",
                lamp.luminance(),
                p.brightest_stage_luminance()
            );
            assert!(lamp.contrast_on_black() >= 7.0 - 1e-3, "{name}");
            // A grey has no hue to keep.
            let turn = Oklch::hue_distance(lamp.to_oklch().h, own.h);
            assert!(own.c < 0.03 || turn < 1.0, "{name}: the hue turns by {turn}");
        }
        let mut p = every_palette().remove(0).1;
        p.shift = Color::from_hex("#FF5A1F").expect("valid");
        let red = p.roles.warning.to_oklch().h;
        let off = |c: Color| Oklch::hue_distance(c.to_oklch().h, red);
        assert!(off(p.shift_lamp()) < 3.0, "mixed with the ink it reaches the alarm red");
        assert!(off(p.shift_lamp_in_hue()) > 10.0, "in its own hue it stays orange");
    }

    #[test]
    fn known_gap_plain_shift_roles_darker_than_the_build_up() {
        // KNOWN GAP (rev-limiter spec S5), documented, not fixed here: on these family defaults
        // the plain `shift` role is dimmer than the go / caution build-up, so a dash that lights
        // `shift` at the shift point gets darker there. Changing the family colours would change
        // shipped goldens, so each dash opts into `Palette::shift_lamp` in its own thread. When a
        // family colour is fixed, take it off this list.
        let t = repo_tokens();
        let mut dim: Vec<&str> = t
            .family_defaults
            .iter()
            .filter(|f| {
                let p = Palette::family(&t, &f.family);
                p.shift.luminance() < p.brightest_stage_luminance()
            })
            .map(|f| f.family.as_str())
            .collect();
        dim.sort_unstable();
        assert_eq!(
            dim,
            [
                "adasHud",
                "fluidGenerative",
                "liquidGlass",
                "modernDigital",
                "raceDash",
                "sciFi"
            ]
        );
    }

    #[test]
    fn known_gap_adas_hud_shift_hue_and_the_opt_in_fix() {
        // KNOWN GAP (spec S5): adasHud's shift is about 26° from its primary, under the 60° the
        // tokens' validator asks. `with_distinct_shift` is the opt-in fix; the family colour is
        // unchanged so TeslaAdas's goldens are too.
        let t = repo_tokens();
        let p = Palette::family(&t, "adasHud");
        let gap = Oklch::hue_distance(p.shift.to_oklch().h, p.primary.to_oklch().h);
        assert!(gap < 60.0 && gap > 20.0, "documented gap: {gap}");
        for (name, p) in every_palette() {
            let fixed = p.with_distinct_shift();
            let sc = fixed.shift.to_oklch();
            assert!(
                sc.c < 0.03 || Oklch::hue_distance(sc.h, fixed.primary.to_oklch().h) >= 60.0,
                "{name}"
            );
            assert_eq!(fixed.primary, p.primary, "{name}: only the shift changes");
        }
    }

    #[test]
    fn the_family_shift_replaces_every_brands_flash_and_nothing_else() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json");
        let text = std::fs::read_to_string(&path).expect("assets/car_brands/car_brands.json reads");
        let json: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).expect("valid JSON");
        let brands: Vec<&String> = json["BrandPalettes"].as_object().expect("the brands").keys().collect();
        assert!(brands.len() >= 37, "{} brands", brands.len());
        let cars = CarDatabase::load(&path).expect("assets/car_brands/car_brands.json loads");
        let t = repo_tokens();
        for fam in &t.family_defaults {
            let family = Palette::family(&t, &fam.family);
            for brand in &brands {
                let own = Palette::factory(&t, cars.brand_palette(brand).expect("a brand"), &fam.family);
                let want = Palette {
                    shift: family.shift,
                    ..own
                };
                let got = own.with_family_shift(&t, &fam.family);
                assert_eq!(got, want, "{brand} on {}", fam.family);
            }
        }
        // The driver's own colour and a random roll are nobody's brand.
        let shift = Color::rgb_u32(0xFF8800);
        let custom = Palette::custom(&t, Color::rgb_u32(0x38BDF8), Color::WHITE, shift, None);
        for p in [custom, Palette::random(&t, 7), Palette::family(&t, "raceDash")] {
            assert_eq!(p.with_family_shift(&t, "liquidGlass"), p);
        }
    }

    #[test]
    fn known_gap_sci_fi_shift_contrast_and_the_lamp() {
        // KNOWN GAP (spec S5): Sci-Fi's shift #FF2E97 is about 6.1:1 on black, under the tokens'
        // 7:1. The lamp is the opt-in fix.
        let t = repo_tokens();
        let p = Palette::family(&t, "sciFi");
        let raw = p.shift.contrast_on_black();
        assert!(raw < 7.0 && raw > 5.5, "documented gap: {raw}");
        assert!(p.shift_lamp().contrast_on_black() >= 7.0);
    }

    #[test]
    fn repo_car_brands_load_by_ordinal() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json");
        let cars = CarDatabase::load(&path).expect("assets/car_brands/car_brands.json loads");
        let t = tokens();
        // 3595 is in the shipped database; 1 is not, and falls back to the DEFAULT brand.
        assert!(cars.car(3595).is_some() && cars.car(1).is_none());
        // The colours tell a hit (Ferrari) from the fallback (DEFAULT); the source cannot.
        for (ordinal, primary) in [(3595, "#D40000"), (1, "#00E5FF")] {
            let p = Palette::for_car(&t, &cars, ordinal, "modernDigital");
            assert_eq!(p.source, PaletteSource::Factory, "car {ordinal}");
            assert_eq!(p.primary.to_string(), primary, "car {ordinal}");
        }
    }

    #[test]
    fn from_config_follows_every_colour_mode() {
        let cars = CarDatabase::from_json_str(
            r##"{"BrandPalettes":{
                    "FERRARI":{"PrimaryHex":"#D40000"},
                    "PORSCHE":{"PrimaryHex":"#D5001C"},
                    "DEFAULT":{"PrimaryHex":"#00E5FF"}},
                "Cars":{"3595":{"BrandKey":"FERRARI"}}}"##,
        )
        .expect("valid");
        let t = tokens();
        let family = "modernDigital";
        let with = |color_mode: ColorMode, brand: &str, seed: Option<u64>| AppConfig {
            color_mode,
            custom_brand_key: brand.into(),
            palette_seed: seed,
            ..AppConfig::default()
        };
        let pick = |cfg: &AppConfig| Palette::from_config(&t, cfg, &cars, 3595, family);
        let primary = |p: Palette| p.primary.to_string();

        let auto = pick(&with(ColorMode::AutoBrand, "DEFAULT", None));
        assert_eq!(
            (auto.source, primary(auto).as_str()),
            (PaletteSource::Factory, "#D40000")
        );
        let brand = pick(&with(ColorMode::Brand, " porsche ", None));
        assert_eq!(
            (brand.source, primary(brand).as_str()),
            (PaletteSource::Factory, "#D5001C")
        );
        // Brand with the DEFAULT key means the car's own brand.
        assert_eq!(pick(&with(ColorMode::Brand, " default ", None)), auto);
        // A brand the database does not have falls back to the family palette.
        assert_eq!(
            pick(&with(ColorMode::Brand, "nosuch", None)),
            Palette::family(&t, family)
        );
        assert_eq!(
            pick(&with(ColorMode::Random, "DEFAULT", None)).source,
            PaletteSource::Random(3595)
        );
        assert_eq!(
            pick(&with(ColorMode::Random, "DEFAULT", Some(7))).source,
            PaletteSource::Random(7)
        );
        assert_eq!(
            pick(&with(ColorMode::Custom, "DEFAULT", None)).source,
            PaletteSource::Custom
        );
    }
}
