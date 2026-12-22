//! The light of this dash as numbers: its colours at a wanted luminance, and its run through the
//! two scales. No `Painter` here, so the caps are tested without a GPU.
//!
//! Every colour keeps the hue of one of the palette's colours and takes a share of its chroma, so
//! a custom palette changes the hues and never the order of the lights. Levels are relative
//! luminances as the driver sees them, read off board R8.2.
//!
//! What stands still for long and is over the house level follows the driver's Face light: the
//! lit floors, the white marks and the labels. The live light is the same in all three choices.
use super::geom::{Dial, SCALE_START, SCALE_SWEEP};
use super::motion::Stage;
use crate::common::face_light;
use fh6_core::FaceLight;
use fh6_kit::color::{linear_to_srgb, srgb_to_linear, Oklch};
use fh6_kit::{deg, vec2, Color, Gradient, Palette, Vec2};

/// White in the rendered picture of the scale's light (`light_speed.png`, `light_compact.png`)
/// stands for this many times the median of its lit floor (`LIGHT_WHITE` of the recipe), so the
/// light under it is drawn this much brighter.
pub(super) const LIGHT_WHITE: f32 = 1.10;
/// What a flat face of sapphire lets through. All the light lies under the glass, so it is drawn
/// this much brighter to be seen at its level.
const CRYSTAL: f32 = 0.92;
/// The light starts in the dark here, at the scale's end, runs round through the foot of the dial
/// and past the 0, and ends in a clean cut at its front. All the way it rises by even steps of the
/// display's own encoding, as measured on three of Apple's pictures of the real display (0 mph,
/// 60 mph, 4,400 rpm; `RESEARCH.md` section 10).
pub(super) const LIGHT_START: f32 = SCALE_START + SCALE_SWEEP - 360.0;
/// The front at its brightest (Lead · Design, board R8: "0.75 at most").
const FRONT: f32 = 0.75;
/// How far up its rise the light gets with the value at 0, and the share of the scale from which
/// on it gets all the way.
const LEVEL_AT_ZERO: f32 = 0.20;
const LEVEL_FULL_AT: f32 = 0.50;
/// Where the light has its colour stops: 0 at its start, 1 at the front. Between them the paint
/// mixes in linear light, so they stand closer in the dark half; no point of the rise is off by
/// more than 1.3 of the display's 255 steps.
const STOPS: [f32; 8] = [0.0, 0.06, 0.17, 0.30, 0.45, 0.61, 0.80, 1.0];
/// The smoked floor without light, and the violet of the shift zone ahead of the light: at rest,
/// in the build-up, from the shift point on.
const TRACK: f32 = 0.0105;
const ZONE: [f32; 3] = [0.034, 0.046, 0.075];
/// Half the soft edge of a mark's colour change (degrees): one pixel at the ticks.
pub(super) const MARK_EDGE: f32 = 0.15;
/// The marks' paint runs from just before the first mark to just behind the last (degrees).
const MARKS: (f32, f32) = (SCALE_START - 2.0, SCALE_START + SCALE_SWEEP + 2.0);
/// A mark that stands on the end of the shift zone belongs to it (degrees).
const ZONE_EDGE: f32 = 0.5;

/// What the smoked floor of a dial mirrors, the same on every rendered picture and under every
/// position of the light, as the picture of the channel lets it through.
const FLOOR_SHEEN: [f32; 3] = [0.00133, 0.00177, 0.00214];

/// The shift zone of a rev scale: from the shift point to the limiter (degrees).
pub(super) type Zone = (f32, f32);

/// `of`'s hue with `share` of its chroma, at luminance 1. A channel of it may lie over 1.
fn hue(of: Color, share: f32) -> Color {
    let of = of.to_oklch();
    let (r, g, b) = Oklch::new(0.75, of.c * share, of.h).to_linear_rgb_clipped();
    let c = Color::linear(r, g, b, 1.0);
    c.intensity(1.0 / c.luminance().max(1e-6))
}

/// A [`hue`] at relative luminance `y`. Where a channel would clip and turn the hue, it takes in
/// as much grey of the same luminance.
fn level_of(hue: Color, y: f32) -> Color {
    let c = hue.intensity(y);
    let top = c.r.max(c.g).max(c.b);
    if top > 1.0 && y < 1.0 {
        c.lerp(Color::linear(y, y, y, 1.0), (top - 1.0) / (top - y))
    } else {
        c
    }
}

/// `of`'s hue with `share` of its chroma at relative luminance `y`.
fn tone(of: Color, share: f32, y: f32) -> Color {
    level_of(hue(of, share), y)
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

/// How far up its rise the light gets with its front at `share` of the scale.
fn level(share: f32) -> f32 {
    let left = 1.0 - (share / LEVEL_FULL_AT).clamp(0.0, 1.0);
    1.0 - (1.0 - LEVEL_AT_ZERO) * left * left
}

/// A conic gradient written in scale angles (degrees). It starts ahead of its first stop, so the
/// anti-aliased edge of the arc it fills never wraps round to the last one.
#[derive(Debug, Clone, Copy)]
struct Round {
    paint: Gradient,
    from: f32,
}

impl Round {
    /// How far ahead of its first stop a gradient over `sweep` degrees starts: at most half of
    /// what is left of the circle, so its last stop never passes the start again.
    fn lead(sweep: f32) -> f32 {
        (0.5 * (360.0 - sweep)).clamp(0.0, 6.0)
    }

    fn new(center: Vec2, first: f32, last: f32) -> Self {
        let from = first - Self::lead(last - first);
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

/// The colour of a mark at `angle` that reaches `half` to each side, out of the three of
/// [`Inks::marks`], or `None` where the paint changes within it.
pub(super) fn mark_at(
    angle: f32,
    half: f32,
    front: Option<f32>,
    zone: Option<Zone>,
    [lit, plain, in_zone]: [Color; 3],
) -> Option<Color> {
    let near = |edge: f32| (angle - edge).abs() <= half;
    let front = front.unwrap_or(MARKS.0);
    let zone = zone.map(|(from, to)| (from - ZONE_EDGE, to + ZONE_EDGE));
    // Behind the front only the front itself changes the colour.
    let ahead = zone.is_some_and(|(from, to)| (near(from) && from > front) || (near(to) && to > front));
    if near(front) || ahead {
        return None;
    }
    Some(match zone {
        _ if angle < front => lit,
        Some((from, to)) if angle > from && angle < to => in_zone,
        _ => plain,
    })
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
    /// The two ends of the light, in the display's encoding: the smoked floor and the front.
    rise: [[f32; 3]; 2],
    /// The violet the light turns to inside the shift zone, at luminance 1.
    lit_zone: Color,
    track: Color,
    /// The zone's violet at luminance 1.
    zone: Color,
    /// Marks on the lit floor, and the fine ticks there.
    pub mark_lit: Color,
    pub fine_lit: Color,
    /// Marks ahead of the light: the white ones (the numerals and the long ticks) and the faint
    /// ones, and the same two in the shift zone.
    pub mark: [Color; 2],
    pub mark_zone: [Color; 2],
    /// Figures, labels, and a value that asks for care.
    pub figure: Color,
    pub label: Color,
    /// A label on the lit foot of a dial.
    pub label_lit: Color,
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
        let still = |real: f32| face_light::print(face, real);
        // Seen at `y` through the crystal.
        let tone = |of: Color, share: f32, y: f32| tone(of, share, (y / CRYSTAL).min(1.0));
        let grey = |y: f32| tone(blue, 0.045, y);
        // The front's level is that of its brightest spot, where the rendered picture is white.
        let rise = [
            self::tone(blue, 0.61, TRACK),
            self::tone(blue, 0.05, still(FRONT) / LIGHT_WHITE),
        ];
        let mark_lit = Color::rgb_u32(0x04_07_0A);
        Self {
            rise: rise.map(|c| [c.r, c.g, c.b].map(linear_to_srgb)),
            lit_zone: hue(violet, 0.96).lerp(hue(violet, 0.13), 0.28),
            track: tone(blue, 0.61, TRACK),
            zone: tone(violet, 0.96, 1.0),
            mark_lit,
            // 0.45 on the board.
            fine_lit: mark_lit.fade(1.0 - seen(0.55)),
            mark: [grey(still(0.58)), tone(blue, 0.11, 0.12)],
            mark_zone: [0.48, 0.24].map(|y| tone(violet, 0.82, still(y))),
            figure: pal.roles.ink,
            label: grey(still(0.34)),
            label_lit: grey(still(0.75)),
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

    /// What the light adds to the smoked floor, `up` its rise: 0 is the floor, 1 the front.
    fn light_at(&self, up: f32) -> Color {
        let [floor, front] = self.rise;
        let [r, g, b] = [0, 1, 2].map(|i| {
            let lit = srgb_to_linear(floor[i] + (front[i] - floor[i]) * up);
            (lit - srgb_to_linear(floor[i])).max(0.0)
        });
        Color::linear(r, g, b, 1.0)
    }

    /// The light in a scale, from [`LIGHT_START`] round to `front`; `in_zone` is the same light
    /// inside the shift zone. It goes on top of the floor.
    pub fn lit(&self, center: Vec2, front: f32, in_zone: bool) -> Gradient {
        let top = level((front - SCALE_START) / SCALE_SWEEP);
        let mut round = Round::new(center, LIGHT_START, front);
        for d in STOPS {
            let c = self.light_at(d * top).intensity(LIGHT_WHITE / CRYSTAL);
            let c = if in_zone {
                level_of(self.lit_zone, c.luminance())
            } else {
                c
            };
            round = round.at(LIGHT_START + (front - LIGHT_START) * d, c);
        }
        round.paint
    }

    /// The black body of a dial and the smoked floor in it, a little brighter at the inner edge of
    /// the channel. One paint for both, because a second fill over a whole dial costs as much
    /// again. The floor fills the band from `inner` to `outer`; the picture of the channel is
    /// black at both of its ends. On its level part lies the [`FLOOR_SHEEN`] of the rendered metal,
    /// as strong as `sheen`.
    pub fn body(&self, center: Vec2, dial: &Dial, (inner, outer): (f32, f32), sheen: f32) -> Gradient {
        let c = self.track.intensity(LIGHT_WHITE);
        let (near, far) = (c.intensity(1.15), c.intensity(0.70));
        let (from, to) = dial.level_floor();
        let with_sheen = |c: Color| Color {
            r: c.r + FLOOR_SHEEN[0] * sheen,
            g: c.g + FLOOR_SHEEN[1] * sheen,
            b: c.b + FLOOR_SHEEN[2] * sheen,
            a: c.a,
        };
        [
            (inner - 0.5, Color::BLACK),
            (inner + 0.5, near),
            (from - 0.5, near),
            (from + 0.5, with_sheen(near)),
            (to - 0.5, with_sheen(far)),
            (to + 0.5, far),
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
        Round::new(center, zone.0, zone.1)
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
        let front = front.unwrap_or(MARKS.0);
        let mut round = Round::new(center, MARKS.0, MARKS.1);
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
            Some((from, to)) if angle >= from - ZONE_EDGE && angle <= to + ZONE_EDGE => self.mark_zone[0],
            _ => self.mark[0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::carplay_island::geom::{COCKPIT, COMPACT};
    use fh6_kit::Tokens;

    fn palette() -> Palette {
        Palette::family(&Tokens::default(), "liquidGlass")
    }

    /// The colour of a gradient from `first` to `last` at `angle`.
    fn at(g: &Gradient, (first, last): (f32, f32), angle: f32) -> Color {
        g.sample((angle - first + Round::lead(last - first)) / 360.0)
    }

    /// The light in a scale at `angle` as the driver sees it, floor included, with its front at
    /// `share` of the scale. The rendered picture is at its median there.
    fn seen_light(inks: &Inks, share: f32, angle: f32) -> f32 {
        let front = SCALE_START + SCALE_SWEEP * share;
        let g = inks.lit(Vec2::ZERO, front, false);
        at(&g, (LIGHT_START, front), angle).luminance() * CRYSTAL / LIGHT_WHITE + TRACK
    }

    const STEP: f32 = 1.0 / 255.0;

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
    fn the_front_is_at_its_cap_where_the_picture_is_white_and_nothing_is_brighter() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        for share in [0.5, 0.75, 1.0] {
            let lit = |angle: f32| seen_light(&inks, share, angle) * LIGHT_WHITE;
            let front = SCALE_START + SCALE_SWEEP * share;
            assert!((lit(front) - FRONT).abs() < 0.003, "{share}: {}", lit(front));
            let peak = (0..=100).map(|i| lit(LIGHT_START + (front - LIGHT_START) * i as f32 / 100.0));
            assert!(peak.fold(0.0, f32::max) <= FRONT + 0.003, "{share}");
        }
    }

    #[test]
    fn the_light_rises_by_even_steps_of_the_display_from_the_dark_to_its_front() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        for share in [0.0, 0.05, 0.27, 0.6, 1.0] {
            let front = SCALE_START + SCALE_SWEEP * share;
            let value = |d: f32| linear_to_srgb(seen_light(&inks, share, LIGHT_START + (front - LIGHT_START) * d));
            let (dark, bright) = (value(0.0), value(1.0));
            assert!(
                (dark - linear_to_srgb(TRACK)).abs() < STEP,
                "{share}: it starts in the dark"
            );
            assert!(bright > dark + 0.1, "{share}: the foot glows even at 0");
            let mut last = dark;
            for i in 0..=200 {
                let d = i as f32 / 200.0;
                let off = value(d) - (dark + (bright - dark) * d);
                assert!(off.abs() < 1.6 * STEP, "{share}, {d}: {} steps off", off / STEP);
                assert!(value(d) >= last - 1e-4, "{share}, {d}: never darker towards the front");
                last = value(d);
            }
        }
    }

    #[test]
    fn the_light_rises_as_on_three_pictures_of_the_real_display() {
        // Relative luminance round the dial, measured on Apple's pictures (RESEARCH.md section 10):
        // the share of the scale, the angle, the light. The unlit floor is at .0092, its brightest
        // front at .982; ours ends at the cap, so the two are compared by their share of the rise.
        let apple = |y: f32| {
            let [dark, front] = [0.0092, 0.982].map(linear_to_srgb);
            (linear_to_srgb(y) - dark) / (front - dark)
        };
        let inks = Inks::new(&palette(), FaceLight::Real);
        let [dark, front] = [TRACK, FRONT / LIGHT_WHITE].map(linear_to_srgb);
        for (share, angle, y) in [
            (0.0, 90.0, 0.028),
            (0.0, 130.0, 0.054),
            (0.273, 90.0, 0.111),
            (0.273, 135.0, 0.263),
            (0.273, 195.0, 0.615),
            (0.565, 90.0, 0.057),
            (0.565, 135.0, 0.154),
            (0.565, 180.0, 0.314),
            (0.565, 225.0, 0.546),
            (0.565, 255.0, 0.749),
            (0.565, 285.0, 0.982),
        ] {
            let ours = (linear_to_srgb(seen_light(&inks, share, angle)) - dark) / (front - dark);
            let theirs = apple(y);
            assert!(
                (ours - theirs).abs() < 0.07,
                "{share} at {angle}: {ours} against {theirs}"
            );
        }
    }

    #[test]
    fn the_light_never_wraps_round_and_ends_where_the_marks_change() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        let zone = (SCALE_START + 230.0, SCALE_START + 252.0);
        let [lit, plain, violet] = [Color::BLACK, Color::WHITE, Color::rgb_u32(0x00_FF_00)];
        for i in 0..=261 {
            let front = SCALE_START + i as f32;
            for in_zone in [false, true] {
                let g = inks.lit(Vec2::ZERO, front, in_zone);
                let offsets: Vec<f32> = g.stops().iter().map(|s| s.offset).collect();
                assert!(offsets.windows(2).all(|o| o[0] < o[1]), "{i}: {offsets:?}");
                assert!(offsets[0] >= 0.0 && offsets[7] <= 1.0 + 1e-5, "{i}: {offsets:?}");
                let [start, end] = [LIGHT_START, front].map(|a| at(&g, (LIGHT_START, front), a).luminance());
                assert!(start < 1e-4 && end > 0.02, "{i}: {start} to {end}");
            }
            // The numerals and the ticks change on the same angle, half a pixel to each side.
            for zone in [None, Some(zone)] {
                let g = inks.marks(Vec2::ZERO, Some(front), zone, [lit, plain, violet]);
                let see = |angle: f32| at(&g, MARKS, angle);
                assert_eq!(see(front - MARK_EDGE - 0.01), lit, "{i}, {zone:?}");
                assert_ne!(see(front + MARK_EDGE + 0.01), lit, "{i}, {zone:?}");
            }
        }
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
            let front = seen_light(i, 1.0, SCALE_START + SCALE_SWEEP) * LIGHT_WHITE;
            let print = i.mark.iter().chain(&i.mark_zone).chain([&i.label, &i.label_lit]);
            let print = print.map(|c| c.luminance() * CRYSTAL);
            core::iter::once(front).chain(print).collect::<Vec<_>>()
        };
        let (r, m, d) = (still(&real), still(&dim), still(&dark));
        for (i, ((r, m), d)) in r.iter().zip(&m).zip(&d).enumerate() {
            assert!(*d <= face_light::STILL_DARK + 0.003 && *d > 0.0, "part {i}: {d}");
            if *r > face_light::STILL_DARK + 0.002 {
                assert!(r > m && m > d, "part {i}: {r} {m} {d}");
            } else {
                assert!((r - m).abs() < 0.002 && (r - d).abs() < 0.002, "part {i}: {r} {m} {d}");
            }
        }
        for i in [&dim, &dark] {
            let live = |i: &Inks| (i.figure, i.hot, i.ring, i.ring_shift, i.pool, i.pool_hot, i.island);
            assert_eq!(live(i), live(&real));
        }
    }

    #[test]
    fn the_scale_reads_in_every_face_light() {
        // Printed scale: 2.5:1 (tokens, blur gate) for the white marks ahead of the light and for
        // the dark ones at its front. Further back the dark ones sink into the light, as on the
        // real display (Lead · Design, R8.2).
        let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        for face in FaceLight::ALL {
            let i = Inks::new(&palette(), face);
            let seen = |c: Color| c.luminance() * CRYSTAL;
            let front = seen_light(&i, 0.6, SCALE_START + 0.6 * SCALE_SWEEP);
            let r = ratio(front, seen(i.mark_lit));
            assert!(r >= 2.5, "{face:?}: {r} at the front of the light");
            let r = ratio(seen(i.mark[0]), seen(i.track));
            assert!(r >= 2.5, "{face:?}: {r} on the dark floor");
            let r = ratio(front, seen(i.track));
            assert!(r >= 3.0, "{face:?}: the front of the light is an edge of {r}");
            // The label stands in the light of the foot, where that is brightest.
            let foot = seen_light(&i, 0.3, 124.0);
            assert!(ratio(seen(i.label_lit), foot) >= 1.5, "{face:?}: {foot}");
        }
        let i = Inks::new(&palette(), FaceLight::Real);
        let foot = (0..=20)
            .map(|s| seen_light(&i, 0.05 * s as f32, 124.0))
            .fold(0.0, f32::max);
        let r = ratio(i.label_lit.luminance() * CRYSTAL, foot);
        assert!(r >= 2.5, "a label in the lit foot: {r}");
    }

    #[test]
    fn marks_change_at_the_front_and_only_the_zone_is_violet() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        let [lit, plain, violet] = [Color::BLACK, Color::WHITE, Color::rgb_u32(0x00_FF_00)];
        let colors = [lit, plain, violet];
        let zone = (SCALE_START + 230.0, SCALE_START + 252.0);
        let see = |front: Option<f32>, angle: f32| {
            let g = inks.marks(Vec2::ZERO, front.map(|f| SCALE_START + f), Some(zone), colors);
            at(&g, MARKS, SCALE_START + angle)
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
        assert_eq!(inks.numeral_at(zone.0 + 5.0, Some(zone)), inks.mark_zone[0]);
        assert_eq!(inks.numeral_at(zone.1 + 5.0, Some(zone)), inks.mark[0]);
        assert_eq!(inks.numeral_at(zone.0 + 5.0, None), inks.mark[0]);
    }

    #[test]
    fn a_plain_mark_has_the_colour_of_the_paint_all_over_it() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        let colors = [Color::BLACK, Color::WHITE, Color::rgb_u32(0x00_FF_00)];
        let zone = (SCALE_START + 230.0, SCALE_START + 252.0);
        let half = 0.8;
        let mut crossed = 0;
        for front in [
            None,
            Some(0.4),
            Some(100.0),
            Some(229.7),
            Some(240.0),
            Some(252.4),
            Some(261.0),
        ] {
            let front = front.map(|f| SCALE_START + f);
            for zone in [None, Some(zone)] {
                let g = inks.marks(Vec2::ZERO, front, zone, colors);
                for i in 0..=522 {
                    let angle = SCALE_START + 0.5 * i as f32;
                    let Some(ink) = mark_at(angle, half, front, zone, colors) else {
                        crossed += 1;
                        continue;
                    };
                    for side in [-half + MARK_EDGE, 0.0, half - MARK_EDGE] {
                        let got = at(&g, MARKS, angle + side);
                        let far = [got.r - ink.r, got.g - ink.g, got.b - ink.b]
                            .into_iter()
                            .fold(0.0_f32, |m, v| m.max(v.abs()));
                        assert!(far < 1e-3, "front {front:?}, mark at {angle}: {got:?} not {ink:?}");
                    }
                }
            }
        }
        // Three marks or so at each change of colour.
        assert!((20..=90).contains(&crossed), "{crossed}");
    }

    #[test]
    fn the_body_is_black_but_for_the_smoked_floor() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        for d in [&COCKPIT.dial, &COMPACT.dial] {
            // With the rendered channel the light fills more than the floor, without it just that.
            for (band, sheen) in [((d.core, d.crystal.r + 6.0), 1.0), (d.floor, 0.0)] {
                let g = inks.body(Vec2::ZERO, d, band, sheen);
                assert!(g.stops().windows(2).all(|s| s[0].offset <= s[1].offset), "{band:?}");
                let at = |r: f32| g.sample(r / d.body);
                assert!((0..=10).all(|i| at(i as f32).a == 1.0));
                assert_eq!(at(0.0).luminance(), 0.0);
                assert_eq!(at(band.0 - 1.0).luminance(), 0.0);
                assert_eq!(at(band.1 + 1.0).luminance(), 0.0);
                let (near, far) = (at(d.floor.0 + 1.0).luminance(), at(d.floor.1 - 1.0).luminance());
                assert!(near > far && far > 0.005 && near < 0.02, "{near} to {far}");
                // The sheen lies on the level floor and nowhere else.
                let (from, to) = d.level_floor();
                let step = [
                    at(from + 1.0).luminance() - at(from - 1.0).luminance(),
                    at(to - 1.0).luminance() - at(to + 1.0).luminance(),
                ];
                assert!(step.iter().all(|s| (s - 0.0017 * sheen).abs() < 3e-4), "{step:?}");
            }
        }
    }
}
