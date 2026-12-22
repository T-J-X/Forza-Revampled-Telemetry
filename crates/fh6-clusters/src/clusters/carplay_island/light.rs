//! The light of this dash as numbers: its colours at a wanted luminance, and its run through the
//! two scales. No `Painter` here, so the caps are tested without a GPU.
//!
//! Every colour keeps the hue of one of the palette's colours and takes a share of its chroma, so
//! a custom palette changes the hues and never the order of the lights. Levels are relative
//! luminances as the driver sees them, read off board R8.1.
//!
//! What stands still for long and is over the house level follows the driver's Face light: the
//! lit floors, the white marks and the labels. The live light is the same in all three choices.
use super::geom::{Dial, SCALE_START};
use super::motion::Stage;
use crate::common::face_light;
use fh6_core::FaceLight;
use fh6_kit::color::Oklch;
use fh6_kit::{deg, vec2, Color, Gradient, Palette, Vec2};

/// White in the rendered picture of the scale's light (`light_speed.png`, `light_compact.png`)
/// stands for this many times the median of its lit floor (`LIGHT_WHITE` of the recipe), so the
/// light under it is drawn this much brighter.
pub(super) const LIGHT_WHITE: f32 = 1.10;
/// What a flat face of sapphire lets through. All the light lies under the glass, so it is drawn
/// this much brighter to be seen at its level.
const CRYSTAL: f32 = 0.92;
/// The front of the light never passes this (Lead · Design, board R8: "0.75 at most").
const FRONT_CAP: f32 = 0.75;
/// The fine line that ends the light, on top of the floor under it.
const LINE: f32 = 0.05;
/// The lit floor at its front and at the start of the scale.
const EDGE: f32 = (FRONT_CAP - LINE) / LIGHT_WHITE;
const TAIL: f32 = 0.092;
/// The smoked floor without light, and the violet of the shift zone ahead of the light: at rest,
/// in the build-up, from the shift point on.
const TRACK: f32 = 0.0105;
const ZONE: [f32; 3] = [0.034, 0.046, 0.075];
/// The light that runs ahead of its front in the floor, and how far it reaches (degrees).
const BLEED: f32 = 0.050;
const BLEED_DECAY: f32 = 2.4;
/// The light fades in over the first degrees of the scale, and out over these behind its start.
const FADE_IN: f32 = 12.0;
pub(super) const TAIL_SWEEP: f32 = 38.0;
pub(super) const BLEED_SWEEP: f32 = 8.0;
/// Where the run of the light has its colour stops: 0 at the scale's start, 1 at the front.
const STOPS: [f32; 8] = [0.0, 0.30, 0.52, 0.68, 0.80, 0.89, 0.95, 1.0];
/// Half the soft edge of a mark's colour change (degrees): one pixel at the ticks.
const MARK_EDGE: f32 = 0.15;
/// A mark that stands on the end of the shift zone belongs to it (degrees).
const ZONE_EDGE: f32 = 0.5;

/// The shift zone of a rev scale: from the shift point to the limiter (degrees).
pub(super) type Zone = (f32, f32);

/// `of`'s hue with `share` of its chroma at relative luminance `y`.
fn tone(of: Color, share: f32, y: f32) -> Color {
    let hue = of.to_oklch();
    let (r, g, b) = Oklch::new(0.75, hue.c * share, hue.h).to_linear_rgb_clipped();
    let unit = Color::linear(r, g, b, 1.0);
    let c = unit.intensity(y / unit.luminance().max(1e-6));
    let top = c.r.max(c.g).max(c.b);
    if top > 1.0 && y < 1.0 {
        // A channel would clip and turn the hue: mix in as much grey of the same luminance.
        c.lerp(Color::linear(y, y, y, 1.0), (top - 1.0) / (top - y))
    } else {
        c
    }
}

/// The share of its light that a layer keeps over black at `alpha` on the board: a design tool
/// mixes in the display's own encoding, the kit in linear light.
fn seen(alpha: f32) -> f32 {
    alpha.clamp(0.0, 1.0).powf(2.2)
}

/// A soft pool of light round the origin: `ink` at `peak` in the middle (the board's alpha),
/// nothing at `radius`.
pub(super) fn glow(ink: Color, peak: f32, radius: f32) -> Gradient {
    [
        (0.0, 1.0),
        (0.12, 0.82),
        (0.25, 0.62),
        (0.45, 0.32),
        (0.70, 0.175),
        (1.0, 0.0),
    ]
    .into_iter()
    .fold(Gradient::radial(Vec2::ZERO, radius), |g, (at, share)| {
        g.stop(at, ink.fade(seen(peak * share)))
    })
}

fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The luminance of the lit floor at `d` of the way from the scale's start to the front.
fn run(d: f32) -> f32 {
    let d = d.clamp(0.0, 1.0);
    TAIL + (EDGE - TAIL) * (0.62 * d.powf(1.35) + 0.38 * d.powi(5))
}

/// How strong the light is with its front at `front` (degrees): 0 at the scale's start.
pub(super) fn strength(front: f32) -> f32 {
    smoothstep((front - SCALE_START) / FADE_IN)
}

/// A conic gradient written in scale angles (degrees). It starts ahead of its first stop, so the
/// anti-aliased edge of the arc it fills never wraps round to the last one.
#[derive(Debug, Clone, Copy)]
struct Round {
    paint: Gradient,
    from: f32,
}

impl Round {
    const LEAD: f32 = 6.0;

    fn new(center: Vec2, first: f32) -> Self {
        let from = first - Self::LEAD;
        Self {
            paint: Gradient::conic(center, deg(from)),
            from,
        }
    }

    fn at(self, angle: f32, color: Color) -> Self {
        Self {
            paint: self.paint.stop((angle - self.from) / 360.0, color),
            ..self
        }
    }

    /// A change of colour at `angle`, one pixel soft.
    fn change(self, angle: f32, before: Color, after: Color) -> Self {
        self.at(angle - MARK_EDGE, before).at(angle + MARK_EDGE, after)
    }
}

/// The colours of the island's light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct IslandInks {
    /// At rest: the unlit light guide and the glint on its upper edge.
    pub rest: Color,
    pub glint: Color,
    /// The build-up: the bar and its core, at the ends and in the middle.
    pub build: [Color; 2],
    pub build_core: [Color; 2],
    pub halo: Color,
    /// From the shift point on: the bar, its core and the light round it.
    pub shift: Color,
    pub shift_core: Color,
    pub glow: Color,
    /// On the limiter: the two side bars and their cores, and the piece between them when dark.
    pub side: Color,
    pub side_core: Color,
    pub dark: Color,
}

/// Every colour of the dash, worked out once per palette and Face light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Inks {
    /// The lit floor at [`STOPS`], and the same inside the shift zone.
    run: [Color; STOPS.len()],
    run_zone: [Color; STOPS.len()],
    /// The line at the front, and the same inside the zone.
    pub line: [Color; 2],
    bleed: Color,
    track: Color,
    /// The zone's violet at luminance 1.
    zone: Color,
    /// Marks on the lit floor, and the fine ticks there.
    pub mark_lit: Color,
    pub fine_lit: Color,
    /// Marks ahead of the light: the ticks at the numerals, the others, the numerals, and what
    /// stands in the zone.
    pub major: Color,
    pub minor: Color,
    pub numeral: Color,
    pub mark_zone: Color,
    pub numeral_zone: Color,
    /// Figures, labels, and a value that asks for care.
    pub figure: Color,
    pub label: Color,
    pub hot: Color,
    /// The ring round a figure: unlit, up to the value, and closed at the shift point.
    pub ring: [Color; 2],
    pub ring_shift: Color,
    pub fuel_track: Color,
    /// The light under a tyre: normal and hot, at the middle.
    pub pool: Color,
    pub pool_hot: Color,
    pub island: IslandInks,
}

impl Inks {
    pub fn new(pal: &Palette, face: FaceLight) -> Self {
        let (blue, violet, amber) = (pal.primary, pal.shift, pal.roles.caution);
        // The level a still part shows at. The floor's is that of its brightest spot, where the
        // rendered picture is white.
        let still = |real: f32| face_light::print(face, real);
        let floor = |d: f32| still(LIGHT_WHITE * run(d)) / LIGHT_WHITE;
        // Seen at `y` through the crystal.
        let tone = |of: Color, share: f32, y: f32| tone(of, share, (y / CRYSTAL).min(1.0));
        let grey = |y: f32| tone(blue, 0.045, y);
        // The brighter the light, the whiter it is.
        let lit = |y: f32| {
            let k = ((y.max(0.008) / 0.008).ln() / 100.0_f32.ln()).clamp(0.0, 1.0);
            tone(blue, 0.54 + (0.115 - 0.54) * k, y)
        };
        let lit_zone = |y: f32| tone(violet, 0.96, y).lerp(tone(violet, 0.13, y), 0.28);
        let mark_lit = Color::rgb_u32(0x04_07_0A);
        Self {
            run: STOPS.map(|d| lit(floor(d))),
            run_zone: STOPS.map(|d| lit_zone(floor(d))),
            line: [tone(blue, 0.09, LINE), tone(violet, 0.30, LINE)],
            bleed: lit(BLEED),
            track: tone(blue, 0.61, TRACK),
            zone: tone(violet, 0.96, 1.0),
            mark_lit,
            // 0.45 on the board.
            fine_lit: mark_lit.fade(1.0 - seen(0.55)),
            major: grey(still(0.32)),
            minor: tone(blue, 0.11, 0.12),
            numeral: grey(still(0.48)),
            mark_zone: tone(violet, 0.90, still(0.32)),
            numeral_zone: tone(violet, 0.74, still(0.48)),
            figure: pal.roles.ink,
            label: grey(still(0.34)),
            hot: tone(amber, 0.85, 0.52),
            ring: [tone(blue, 1.0, 0.030), tone(blue, 1.0, 0.45)],
            ring_shift: tone(violet, 0.90, 0.50),
            fuel_track: grey(0.0035),
            pool: blue,
            pool_hot: amber,
            island: IslandInks {
                rest: tone(blue, 0.82, 0.036),
                glint: tone(blue, 0.37, 0.085),
                build: [tone(blue, 0.87, 0.52), tone(blue, 1.0, 0.10)],
                build_core: [tone(blue, 0.17, 0.90), tone(blue, 0.92, 0.20)],
                halo: blue,
                shift: tone(violet, 0.68, 0.62),
                shift_core: Color::WHITE,
                glow: violet,
                side: tone(violet, 1.0, 0.25),
                side_core: tone(violet, 0.72, 0.40),
                dark: tone(violet, 0.98, 0.015),
            },
        }
    }

    /// The glow round the full bar at `y`, reaching `reach` px above and below it.
    pub fn shift_glow(&self, y: f32, reach: f32) -> Gradient {
        let at = |share: f32| self.island.glow.fade(seen(0.62 * share));
        Gradient::linear(vec2(0.0, y - reach), vec2(0.0, y + reach))
            .stop(0.0, at(0.0))
            .stop(0.25, at(0.5))
            .stop(0.5, at(1.0))
            .stop(0.75, at(0.5))
            .stop(1.0, at(0.0))
    }

    /// The light from the scale's start to `front`.
    pub fn lit(&self, center: Vec2, front: f32, in_zone: bool) -> Gradient {
        let colors = if in_zone { &self.run_zone } else { &self.run };
        let mut round = Round::new(center, SCALE_START);
        for (d, c) in STOPS.iter().zip(colors) {
            round = round.at(SCALE_START + (front - SCALE_START) * d, c.intensity(LIGHT_WHITE));
        }
        round.paint
    }

    /// The light that runs out behind the scale's start, over [`TAIL_SWEEP`].
    pub fn tail(&self, center: Vec2) -> Gradient {
        let from = SCALE_START - TAIL_SWEEP;
        let mut round = Round::new(center, from);
        for i in 0..=5 {
            let d = i as f32 / 5.0;
            let c = self.run[0].intensity(LIGHT_WHITE * smoothstep(d));
            round = round.at(from + TAIL_SWEEP * d, c);
        }
        round.paint
    }

    /// The light in the floor ahead of `front`, over [`BLEED_SWEEP`].
    pub fn bleed(&self, center: Vec2, front: f32) -> Gradient {
        let mut round = Round::new(center, front);
        for ahead in [0.0, 1.0, 2.0, 3.5, 5.5] {
            let c = self.bleed.intensity(LIGHT_WHITE * (-ahead / BLEED_DECAY).exp());
            round = round.at(front + ahead, c);
        }
        round.at(front + BLEED_SWEEP, self.bleed.intensity(0.0)).paint
    }

    /// The black body of a dial and the smoked floor in it, a little brighter at the inner edge of
    /// the channel. One paint for both, because a second fill over a whole dial costs as much
    /// again. The floor fills the band from `inner` to `outer`; the picture of the channel is
    /// black at both of its ends.
    pub fn body(&self, center: Vec2, dial: &Dial, (inner, outer): (f32, f32)) -> Gradient {
        let c = self.track.intensity(LIGHT_WHITE);
        let (near, far) = (c.intensity(1.15), c.intensity(0.70));
        [
            (inner - 0.5, Color::BLACK),
            (inner + 0.5, near),
            (dial.floor.0.max(inner + 0.5), near),
            (dial.floor.1.min(outer - 0.5), far),
            (outer - 0.5, far),
            (outer + 0.5, Color::BLACK),
        ]
        .into_iter()
        .fold(Gradient::radial(center, dial.body), |g, (r, ink)| {
            g.stop(r / dial.body, ink)
        })
    }

    /// The shift zone ahead of the light, brighter towards the limiter.
    pub fn zone(&self, center: Vec2, zone: Zone, stage: Stage) -> Gradient {
        let y = match stage {
            Stage::Rest => ZONE[0],
            Stage::Build => ZONE[1],
            Stage::Shift | Stage::Limiter => ZONE[2],
        };
        let c = self.zone.intensity(LIGHT_WHITE * y);
        Round::new(center, zone.0)
            .at(zone.0, c.intensity(0.62))
            .at(zone.1, c.intensity(1.17))
            .paint
    }

    /// The paint of marks on a scale: `lit` where the light is, `plain` ahead of it and
    /// `in_zone` between the shift point and the limiter.
    pub fn marks(
        &self,
        center: Vec2,
        front: Option<f32>,
        zone: Option<Zone>,
        [lit, plain, in_zone]: [Color; 3],
    ) -> Gradient {
        let front = front.unwrap_or(SCALE_START - 2.0);
        let mut round = Round::new(center, SCALE_START - 2.0);
        match zone.map(|(from, to)| (from - ZONE_EDGE, to + ZONE_EDGE)) {
            Some((from, to)) if front < from => {
                round = round
                    .change(front, lit, plain)
                    .change(from, plain, in_zone)
                    .change(to, in_zone, plain);
            }
            Some((_, to)) if front < to => {
                round = round.change(front, lit, in_zone).change(to, in_zone, plain);
            }
            _ => round = round.change(front, lit, plain),
        }
        round.paint
    }

    /// The colour of a numeral ahead of the light at `angle`.
    pub fn numeral_at(&self, angle: f32, zone: Option<Zone>) -> Color {
        match zone {
            Some((from, to)) if angle >= from - ZONE_EDGE && angle <= to + ZONE_EDGE => self.numeral_zone,
            _ => self.numeral,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::carplay_island::geom::{COCKPIT, COMPACT, SCALE_SWEEP};
    use fh6_kit::Tokens;

    fn palette() -> Palette {
        Palette::family(&Tokens::default(), "liquidGlass")
    }

    fn at(g: &Gradient, first: f32, angle: f32) -> Color {
        g.sample((angle - first + Round::LEAD) / 360.0)
    }

    #[test]
    fn a_tone_has_the_luminance_asked_for_and_fits_the_screen() {
        let pal = palette();
        for of in [
            pal.primary,
            pal.shift,
            pal.roles.caution,
            Color::rgb_u32(0xFF_00_00),
            Color::WHITE,
        ] {
            for share in [0.0, 0.1, 0.5, 1.0] {
                for y in [0.004, 0.03, 0.2, 0.5, 0.75, 0.95] {
                    let c = tone(of, share, y);
                    assert!((c.luminance() - y).abs() < 0.002, "{of:?} {share} {y}: {c:?}");
                    assert!(c.r.max(c.g).max(c.b) <= 1.0 + 1e-3, "{of:?} {share} {y}: {c:?}");
                }
            }
        }
    }

    #[test]
    fn the_front_never_passes_its_cap() {
        // White in the light picture is the most it lets through.
        let inks = Inks::new(&palette(), FaceLight::Real);
        let g = inks.lit(Vec2::ZERO, SCALE_START + SCALE_SWEEP, false);
        let peak = g.stops().iter().map(|s| s.color.luminance()).fold(0.0, f32::max);
        let seen = (peak + inks.line[0].luminance()) * CRYSTAL;
        assert!((seen - FRONT_CAP).abs() < 0.003, "bright, and at its cap: {seen}");
    }

    #[test]
    fn the_light_rises_to_its_front_and_follows_the_board_between_its_stops() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        let front = SCALE_START + 200.0;
        let g = inks.lit(Vec2::ZERO, front, false);
        let mut last = 0.0;
        for i in 0..=200 {
            let d = i as f32 / 200.0;
            let y = at(&g, SCALE_START, SCALE_START + 200.0 * d).luminance() * CRYSTAL / LIGHT_WHITE;
            assert!((y - run(d)).abs() < 0.008, "{y} against {} at {d}", run(d));
            assert!(y >= last - 1e-4, "never darker towards the front");
            last = y;
        }
    }

    #[test]
    fn the_pieces_of_the_light_meet_without_a_step() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        let front = SCALE_START + 100.0;
        let start = at(&inks.lit(Vec2::ZERO, front, false), SCALE_START, SCALE_START).luminance();
        let tail = inks.tail(Vec2::ZERO);
        let from = SCALE_START - TAIL_SWEEP;
        assert!((at(&tail, from, SCALE_START).luminance() - start).abs() < 1e-3);
        assert!(at(&tail, from, from).luminance() < 1e-4, "it ends in the dark");
        let bleed = inks.bleed(Vec2::ZERO, front);
        assert!(at(&bleed, front, front + BLEED_SWEEP).luminance() < 1e-4);
        assert_eq!(strength(SCALE_START), 0.0, "no light at zero");
        assert_eq!(strength(SCALE_START + 20.0), 1.0);
    }

    #[test]
    fn at_rest_no_rev_part_but_the_light_is_bright() {
        // RL18: 0.20 at most. Printed numerals and ticks follow the real display (R0, R8.1).
        let inks = Inks::new(&palette(), FaceLight::Real);
        let zone = (SCALE_START + 230.0, SCALE_START + 252.0);
        for stage in [Stage::Rest, Stage::Build, Stage::Shift, Stage::Limiter] {
            let g = inks.zone(Vec2::ZERO, zone, stage);
            for s in g.stops() {
                assert!(s.color.luminance() < 0.20, "{stage:?}");
            }
        }
        for c in [inks.ring[0], inks.island.rest, inks.island.glint, inks.fuel_track] {
            assert!(c.luminance() < 0.20);
        }
    }

    #[test]
    fn the_face_light_turns_down_the_still_parts_and_never_the_live_ones() {
        let [real, dim, dark] = FaceLight::ALL.map(|f| Inks::new(&palette(), f));
        let still = |i: &Inks| {
            let floors = i.run.iter().chain(&i.run_zone).map(|c| c.intensity(LIGHT_WHITE));
            let print = [i.major, i.minor, i.numeral, i.mark_zone, i.numeral_zone, i.label];
            floors.chain(print).map(|c| c.luminance() * CRYSTAL).collect::<Vec<_>>()
        };
        let (r, m, d) = (still(&real), still(&dim), still(&dark));
        for (i, ((r, m), d)) in r.iter().zip(&m).zip(&d).enumerate() {
            assert!(*d <= face_light::STILL_DARK + 0.002 && *d > 0.0, "part {i}: {d}");
            if *r > face_light::STILL_DARK + 0.002 {
                assert!(r > m && m > d, "part {i}: {r} {m} {d}");
            } else {
                assert!((r - m).abs() < 0.002 && (r - d).abs() < 0.002, "part {i}: {r} {m} {d}");
            }
        }
        for i in [&dim, &dark] {
            let live = |i: &Inks| {
                (
                    i.figure,
                    i.hot,
                    i.line,
                    i.ring,
                    i.ring_shift,
                    i.pool,
                    i.pool_hot,
                    i.island,
                )
            };
            assert_eq!(live(i), live(&real));
        }
    }

    #[test]
    fn the_scale_reads_in_every_face_light() {
        // Printed scale: 2.5:1 (tokens, blur gate), black marks where the light is and white ones
        // ahead of it.
        let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        for face in FaceLight::ALL {
            let i = Inks::new(&palette(), face);
            let seen = |c: Color| c.luminance() * CRYSTAL;
            for ground in i.run {
                let r = ratio(seen(ground), seen(i.mark_lit));
                assert!(r >= 2.5, "{face:?}: {r} on the lit floor");
            }
            for mark in [i.numeral, i.major] {
                let r = ratio(seen(mark), seen(i.track));
                assert!(r >= 2.5, "{face:?}: {r} on the dark floor");
            }
            let front = ratio(seen(i.run[STOPS.len() - 1]), seen(i.track));
            assert!(front >= 3.0, "{face:?}: the front of the light is an edge of {front}");
        }
    }

    #[test]
    fn marks_change_at_the_front_and_only_the_zone_is_violet() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        let [lit, plain, violet] = [Color::BLACK, Color::WHITE, Color::rgb_u32(0x00_FF_00)];
        let colors = [lit, plain, violet];
        let zone = (SCALE_START + 230.0, SCALE_START + 252.0);
        let first = SCALE_START - 2.0;
        let see = |front: Option<f32>, angle: f32| {
            let g = inks.marks(Vec2::ZERO, front.map(|f| SCALE_START + f), Some(zone), colors);
            at(&g, first, SCALE_START + angle)
        };
        for (front, angle, want) in [
            (Some(100.0), 99.0, lit),
            (Some(100.0), 101.0, plain),
            (Some(100.0), 229.0, plain),
            (Some(100.0), 231.0, violet),
            (Some(100.0), 252.0, violet),
            (Some(100.0), 254.0, plain),
            (Some(240.0), 235.0, lit),
            (Some(240.0), 245.0, violet),
            (Some(240.0), 258.0, plain),
            (Some(258.0), 245.0, lit),
            (Some(258.0), 260.0, plain),
            (None, 0.0, plain),
            (None, 240.0, violet),
        ] {
            assert_eq!(see(front, angle), want, "front {front:?}, mark at {angle}");
        }
        assert_eq!(inks.numeral_at(zone.0 + 5.0, Some(zone)), inks.numeral_zone);
        assert_eq!(inks.numeral_at(zone.1 + 5.0, Some(zone)), inks.numeral);
        assert_eq!(inks.numeral_at(zone.0 + 5.0, None), inks.numeral);
    }

    #[test]
    fn the_body_is_black_but_for_the_smoked_floor() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        for d in [&COCKPIT.dial, &COMPACT.dial] {
            // With the rendered channel the light fills more than the floor, without it just that.
            for band in [(d.core, d.body - 1.5), d.floor] {
                let g = inks.body(Vec2::ZERO, d, band);
                assert!(g.stops().windows(2).all(|s| s[0].offset <= s[1].offset), "{band:?}");
                let at = |r: f32| g.sample(r / d.body);
                assert!((0..=10).all(|i| at(i as f32).a == 1.0));
                assert_eq!(at(0.0).luminance(), 0.0);
                assert_eq!(at(band.0 - 1.0).luminance(), 0.0);
                assert_eq!(at(band.1 + 1.0).luminance(), 0.0);
                let (near, far) = (at(d.floor.0 + 1.0).luminance(), at(d.floor.1 - 1.0).luminance());
                assert!(near > far && far > 0.005 && near < 0.02, "{near} to {far}");
            }
        }
    }
}
