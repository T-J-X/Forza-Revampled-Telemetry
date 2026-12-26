//! The light of this dash as numbers: its colours at a wanted luminance, and its run through the
//! two scales. No `Painter` here, so the caps are tested without a GPU.
//!
//! Every colour keeps the hue of one of the palette's colours and takes a share of its chroma, so
//! a custom palette changes the hues and never the order of the lights. Levels are relative
//! luminances as the driver sees them, read off board R8.2.
//!
//! What stands still for long and is over the house level follows the driver's Face light: the
//! lit floors, the white marks and the labels. The live light is the same in all three choices.
use super::geom::{Band, Dial, SCALE_START, SCALE_SWEEP};
use super::motion::Stage;
use crate::common::face_light;
use fh6_core::FaceLight;
use fh6_kit::color::{linear_to_srgb, srgb_to_linear, Oklch};
use fh6_kit::{deg, Color, Gradient, Palette, Vec2};

/// Where the rendered body of a dial lets all the light under it through stands for this many times
/// the median of its lit floor (`LIGHT_WHITE` of the recipe), so that light is drawn this much
/// brighter.
pub(super) const LIGHT_WHITE: f32 = 1.10;
/// What a flat face of sapphire lets through. All the light lies under the glass, so it is drawn
/// this much brighter to be seen at its level.
const CRYSTAL: f32 = 0.92;
/// The hue of the display's own light, a cool white: the scales, their print and the labels keep it
/// whatever the brand of the car. Only the rings, the bar and the light under a cool tyre take the
/// driver's colour.
const DISPLAY_HUE: u32 = 0x38_BD_F8;
/// How far a colour's hue keeps from an alarm's to be told from it (degrees; the kit's palettes keep
/// the same distance).
const ALARM_HUES: f32 = 25.0;
/// The light starts in the dark here, at the scale's end, runs round through the foot of the dial
/// and past the 0, and ends in a clean cut at its front. All the way it rises by even steps of the
/// display's own encoding, as measured on three of Apple's pictures of the real display (0 mph,
/// 60 mph, 4,400 rpm; `RESEARCH.md` section 10).
pub(super) const LIGHT_START: f32 = SCALE_START + SCALE_SWEEP - 360.0;
/// The front at its brightest: at rest and in cruise, and from the shift's first frame on. The
/// build-up lifts it to 0.55 at most (RL12, RL18; Lead · Design, 2026-12-22 and 23).
const FRONT: [f32; 2] = [0.50, 0.75];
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

/// The shift zone of a rev scale: from the shift point to the limiter (degrees).
pub(super) type Zone = (f32, f32);

/// `of`'s hue with `share` of its chroma, at luminance 1. A channel of it may lie over 1.
fn hue(of: Color, share: f32) -> Color {
    hue_at(0.75, of.to_oklch(), share)
}

/// The [`hue`] of `of`, taken at lightness `l`. Black has none and stands for white.
fn hue_at(l: f32, of: Oklch, share: f32) -> Color {
    let (r, g, b) = Oklch::new(l, of.c * share, of.h).to_linear_rgb_clipped();
    let c = Color::linear(r, g, b, 1.0);
    let light = c.luminance();
    if light > 1e-4 {
        c.intensity(1.0 / light)
    } else {
        Color::WHITE
    }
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

/// A live light in the driver's own colour, with `share` of its chroma, at relative luminance `y` or
/// as bright as that colour gets without turning pale: in a red brand's car the light is red, not
/// pink. It never falls so low that it is less than 3:1 over the black glass at a glance.
fn accent(of: Color, share: f32, y: f32) -> Color {
    let of = of.to_oklch();
    // At the colour's own lightness: a full red has no lighter step that is as red.
    let hue = hue_at(of.l, of, share);
    let fullest = 1.0 / hue.r.max(hue.g).max(hue.b).max(1.0);
    level_of(hue, y.min((1.15 * fullest).max(0.16)))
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

/// One light in the bar: all of it, and what the line along its middle adds to that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rod {
    pub all: Color,
    pub line: Color,
}

impl Rod {
    /// A light that is `middle` along its middle and falls off as `edge` does.
    fn new(edge: Color, middle: Color) -> Self {
        let more = |of: f32, to: f32| (to - of).max(0.0);
        Self {
            all: edge,
            line: Color::linear(
                more(edge.r, middle.r),
                more(edge.g, middle.g),
                more(edge.b, middle.b),
                1.0,
            ),
        }
    }

    /// The light between this one and `to`.
    pub fn lerp(self, to: Self, t: f32) -> Self {
        Self {
            all: self.all.lerp(to.all, t),
            line: self.line.lerp(to.line, t),
        }
    }
}

/// The colours of the island's light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct IslandInks {
    /// At rest: the light guide, hardly lit, and a cool grey on every car. In a red brand's colour it
    /// would read as a warning lamp; that colour comes with the build-up.
    pub rest: Rod,
    /// The build-up, at its two fronts and in the middle, and the light in the glass round a front.
    pub build: [Rod; 2],
    pub halo: Color,
    /// From the shift point on, and the light in the glass round it.
    pub shift: Rod,
    pub glow: Color,
    /// On the limiter: the two side bars, and the piece between them while dark and while lit.
    pub side: Rod,
    pub dark: Rod,
    pub hot: Rod,
}

/// Every colour of the dash, worked out once per palette and Face light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Inks {
    /// The two ends of the light, in the display's encoding: the smoked floor and the front, that at
    /// rest and at full power.
    rise: [[f32; 3]; 3],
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
    /// A value at the foot of a dial, where the rim's shadow lies over it.
    pub foot: Color,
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

/// The light under a tyre that is not hot: the driver's own colour, or white where that colour could
/// be taken for the hot tyre's or for an alarm. In the game `primary` is the car brand's colour, and
/// many a brand is red.
fn calm(pal: &Palette) -> Color {
    let hue = pal.primary.to_oklch().h;
    let clear = |of: Color| Oklch::hue_distance(hue, of.to_oklch().h) >= ALARM_HUES;
    if clear(pal.roles.caution) && clear(pal.roles.warning) {
        pal.primary
    } else {
        pal.roles.ink
    }
}

impl Inks {
    pub fn new(pal: &Palette, face: FaceLight) -> Self {
        let (own, violet, amber) = (pal.primary, pal.shift, pal.roles.caution);
        let still = |real: f32| face_light::print(face, real);
        // Seen at `y` through the crystal.
        let tone = |of: Color, share: f32, y: f32| tone(of, share, (y / CRYSTAL).min(1.0));
        let accent = |of: Color, share: f32, y: f32| accent(of, share, (y / CRYSTAL).min(1.0));
        let cool = Color::rgb_u32(DISPLAY_HUE);
        let grey = |y: f32| tone(cool, 0.045, y);
        // The front's level is that of its brightest spot, where the rendered picture is white.
        let front = |y: f32| self::tone(cool, 0.05, still(y) / LIGHT_WHITE);
        let rise = [self::tone(cool, 0.61, TRACK), front(FRONT[0]), front(FRONT[1])];
        let mark_lit = Color::rgb_u32(0x04_07_0A);
        Self {
            rise: rise.map(|c| [c.r, c.g, c.b].map(linear_to_srgb)),
            lit_zone: hue(violet, 0.96).lerp(hue(violet, 0.13), 0.28),
            track: tone(cool, 0.61, TRACK),
            zone: tone(violet, 0.96, 1.0),
            mark_lit,
            // 0.45 on the board.
            fine_lit: mark_lit.fade(1.0 - seen(0.55)),
            // Bright enough to read at a glance through the crystal's gleam and the rim's shadow.
            mark: [grey(still(0.70)), tone(cool, 0.11, 0.12)],
            mark_zone: [0.48, 0.24].map(|y| tone(violet, 0.82, still(y))),
            figure: pal.roles.ink,
            foot: Color::WHITE,
            label: grey(still(0.34)),
            label_lit: grey(still(0.75)),
            hot: tone(amber, 0.85, 0.52),
            ring: [accent(own, 1.0, 0.030), accent(own, 1.0, 0.45)],
            ring_shift: tone(violet, 0.90, 0.50),
            fuel_track: grey(0.0035),
            pool: calm(pal),
            pool_hot: amber,
            island: IslandInks {
                rest: Rod::new(tone(cool, 0.10, 0.050), tone(cool, 0.08, 0.115)),
                build: [
                    Rod::new(accent(own, 0.87, 0.52), accent(own, 0.12, 0.92)),
                    Rod::new(accent(own, 1.0, 0.13), accent(own, 0.92, 0.24)),
                ],
                halo: own,
                shift: Rod::new(tone(violet, 0.80, 0.55), Color::WHITE),
                glow: violet,
                side: Rod::new(tone(violet, 1.0, 0.27), tone(violet, 0.72, 0.46)),
                dark: Rod::new(tone(violet, 0.98, 0.012), tone(violet, 0.98, 0.020)),
                hot: Rod::new(tone(violet, 0.05, 0.95), Color::WHITE),
            },
        }
    }

    /// The light of the ring's blocks on the limiter, each lit over `share` of its turn: brighter
    /// towards their outer edge, and in all a little less than the closed ring gives at the shift point.
    pub fn blocks(&self, center: Vec2, shift: Band, blocks: Band, share: f32) -> Gradient {
        let level = shift.r * shift.width / (blocks.r * blocks.width * share);
        let (inner, outer) = (blocks.r - 0.5 * blocks.width, blocks.r + 0.5 * blocks.width);
        let ink = |k: f32| self.ring_shift.intensity((k * level).min(1.0));
        Gradient::radial(center, outer)
            .stop(inner / outer, ink(0.72))
            .stop(1.0, ink(1.24))
    }

    /// The light that the full bar gives to the glass round it.
    pub fn shift_glow(&self) -> Color {
        self.island.glow.fade(0.45)
    }

    /// What the light adds to the smoked floor, `up` its rise: 0 is the floor, 1 the front at `power`
    /// (0 in cruise, 1 from the shift point on).
    fn light_at(&self, up: f32, power: f32) -> Color {
        let [floor, rest, full] = self.rise;
        let [r, g, b] = [0, 1, 2].map(|i| {
            let front = rest[i] + (full[i] - rest[i]) * power;
            let lit = srgb_to_linear(floor[i] + (front - floor[i]) * up);
            (lit - srgb_to_linear(floor[i])).max(0.0)
        });
        Color::linear(r, g, b, 1.0)
    }

    /// The light in a scale, from [`LIGHT_START`] round to `front`; `in_zone` is the same light
    /// inside the shift zone. It goes on top of the floor.
    pub fn lit(&self, center: Vec2, front: f32, power: f32, in_zone: bool) -> Gradient {
        let top = level((front - SCALE_START) / SCALE_SWEEP);
        let mut round = Round::new(center, LIGHT_START, front);
        for d in STOPS {
            let c = self.light_at(d * top, power).intensity(LIGHT_WHITE / CRYSTAL);
            let c = if in_zone {
                level_of(self.lit_zone, c.luminance())
            } else {
                c
            };
            round = round.at(LIGHT_START + (front - LIGHT_START) * d, c);
        }
        round.paint
    }

    /// The smoked floor of a dial's channel, a little brighter at its inner edge.
    pub fn floor(&self, center: Vec2, dial: &Dial) -> Gradient {
        let c = self.track.intensity(LIGHT_WHITE);
        let (inner, outer) = dial.level_floor();
        Gradient::radial(center, dial.body)
            .stop(inner / dial.body, c.intensity(1.15))
            .stop(outer / dial.body, c.intensity(0.70))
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
    use super::super::motion::BUILD_POWER;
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
    /// `share` of the scale and at `power`. The rendered picture is at its median there.
    fn seen_light(inks: &Inks, (share, power): (f32, f32), angle: f32) -> f32 {
        let front = SCALE_START + SCALE_SWEEP * share;
        let g = inks.lit(Vec2::ZERO, front, power, false);
        at(&g, (LIGHT_START, front), angle).luminance() * CRYSTAL / LIGHT_WHITE + TRACK
    }

    const STEP: f32 = 1.0 / 255.0;
    /// Every power of the light, from cruise to the shift point.
    const POWERS: [f32; 3] = [0.0, BUILD_POWER, 1.0];

    /// The palette of every car in the game, as its factory colours have it.
    fn factory_palettes() -> Vec<(i32, Palette)> {
        let tokens = Tokens::default();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json");
        let cars = fh6_core::CarDatabase::load(path).expect("car_brands.json loads");
        cars.cars()
            .map(|(car, _)| (car, Palette::for_car(&tokens, &cars, car, "liquidGlass")))
            .collect()
    }

    #[test]
    fn the_rings_keep_the_brand_s_hue_and_read_at_a_glance() {
        let own = palette();
        let inks = Inks::new(&own, FaceLight::Real);
        let board = tone(own.primary, 1.0, 0.45 / CRYSTAL);
        let near = |a: f32, b: f32| (a - b).abs() < 0.004;
        let ring = inks.ring[1];
        assert!(
            near(ring.r, board.r) && near(ring.g, board.g) && near(ring.b, board.b),
            "{ring:?}, not {board:?}"
        );
        let black = Palette::custom(&Tokens::default(), Color::BLACK, Color::WHITE, Color::WHITE, None);
        assert!(
            Inks::new(&black, FaceLight::Real).ring[1].luminance() > 0.1,
            "a black palette has a light too"
        );
        for (car, pal) in factory_palettes() {
            let ring = Inks::new(&pal, FaceLight::Real).ring[1];
            assert!((ring.luminance() + 0.05) / 0.053 >= 3.0, "car {car}: {ring:?}");
            let (seen, brand) = (ring.to_oklch(), pal.primary.to_oklch());
            if brand.c > 0.1 {
                assert!(
                    Oklch::hue_distance(seen.h, brand.h) < 12.0,
                    "car {car}: {seen:?} of {brand:?}"
                );
                assert!(seen.c > 0.7 * brand.c, "car {car} turns pale: {seen:?} of {brand:?}");
            }
        }
    }

    #[test]
    fn the_scales_keep_the_display_s_own_light_whatever_the_brand() {
        let scale = |pal: &Palette| {
            let i = Inks::new(pal, FaceLight::Real);
            (
                i.rise,
                i.track,
                i.mark,
                i.mark_lit,
                i.fine_lit,
                i.label,
                i.label_lit,
                i.figure,
                i.fuel_track,
            )
        };
        let board = scale(&palette());
        for (car, pal) in factory_palettes() {
            assert!(scale(&pal) == board, "car {car}");
        }
    }

    #[test]
    fn the_bar_rests_in_the_same_grey_on_every_car() {
        let rest = |pal: &Palette| Inks::new(pal, FaceLight::Real).island.rest;
        let grey = rest(&palette());
        assert!(
            grey.all.to_oklch().c < 0.03 && grey.line.to_oklch().c < 0.03,
            "{grey:?}"
        );
        assert!(factory_palettes().iter().all(|(_, pal)| rest(pal) == grey));
    }

    #[test]
    fn a_cool_tyre_never_shines_in_the_colour_of_a_hot_one_whatever_the_brand() {
        let mut own = 0;
        for (car, pal) in factory_palettes() {
            let pool = Inks::new(&pal, FaceLight::Real).pool.to_oklch();
            for alarm in [pal.roles.caution, pal.roles.warning] {
                let told = pool.c < 0.03 || Oklch::hue_distance(pool.h, alarm.to_oklch().h) >= ALARM_HUES;
                assert!(told, "car {car}: {pool:?}");
            }
            own += usize::from(calm(&pal) == pal.primary);
        }
        assert!(
            own > 100,
            "most brands that are neither red nor amber keep their colour: {own}"
        );
        assert!(calm(&palette()) == palette().primary);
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
    fn the_front_is_at_its_cap_where_the_picture_is_white_and_nothing_is_brighter() {
        // RL18: the live reading is at most at 0.50 at idle and in cruise.
        const { assert!(FRONT[0] <= 0.50 && FRONT[1] <= 0.75) };
        let inks = Inks::new(&palette(), FaceLight::Real);
        for (power, cap) in [(0.0, FRONT[0]), (1.0, FRONT[1])] {
            for share in [0.5, 0.75, 1.0] {
                let lit = |angle: f32| seen_light(&inks, (share, power), angle) * LIGHT_WHITE;
                let front = SCALE_START + SCALE_SWEEP * share;
                assert!((lit(front) - cap).abs() < 0.003, "{share}: {}", lit(front));
                let peak = (0..=100).map(|i| lit(LIGHT_START + (front - LIGHT_START) * i as f32 / 100.0));
                assert!(peak.fold(0.0, f32::max) <= cap + 0.003, "{share}");
            }
        }
        // RL12: the build-up leaves the full light to the shift's first frame.
        let last = seen_light(&inks, (0.95, BUILD_POWER), SCALE_START + SCALE_SWEEP * 0.95) * LIGHT_WHITE;
        assert!(
            last > FRONT[0] && last <= 0.55,
            "{last} in the last frame before the shift"
        );
    }

    #[test]
    fn the_light_only_gains_as_the_revs_build_up() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        for angle in [90.0, 180.0, 270.0, SCALE_START + 0.85 * SCALE_SWEEP] {
            let light = [0.0, 0.25, 0.5, 0.75, 1.0].map(|power| seen_light(&inks, (0.85, power), angle));
            assert!(light.windows(2).all(|l| l[1] > l[0]), "{angle}: {light:?}");
        }
    }

    #[test]
    fn the_rings_blocks_give_no_more_light_than_the_closed_ring() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        for d in [&COCKPIT.dial, &COMPACT.dial] {
            let share = 0.66;
            let g = inks.blocks(Vec2::ZERO, d.shift, d.limiter, share);
            let (inner, outer) = (d.limiter.r - 0.5 * d.limiter.width, d.limiter.r + 0.5 * d.limiter.width);
            let blocks: f32 = (0..100)
                .map(|i| inner + (outer - inner) * (i as f32 + 0.5) / 100.0)
                .map(|r| g.sample(r / outer).luminance() * core::f32::consts::TAU * r * share * d.limiter.width / 100.0)
                .sum();
            let ring = inks.ring_shift.luminance() * core::f32::consts::TAU * d.shift.r * d.shift.width;
            assert!((0.75..=1.0).contains(&(blocks / ring)), "{blocks} against {ring}");
            assert!(g.stops().iter().all(|s| s.color.r.max(s.color.g).max(s.color.b) <= 1.0));
        }
    }

    #[test]
    fn the_light_rises_by_even_steps_of_the_display_from_the_dark_to_its_front() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        let shares = [0.0, 0.05, 0.27, 0.6, 1.0];
        for (share, power) in shares.into_iter().flat_map(|s| POWERS.map(|p| (s, p))) {
            let front = SCALE_START + SCALE_SWEEP * share;
            let at = |d: f32| LIGHT_START + (front - LIGHT_START) * d;
            let value = |d: f32| linear_to_srgb(seen_light(&inks, (share, power), at(d)));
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
        let marks = [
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
        ];
        for (power, cap) in [(0.0, FRONT[0]), (1.0, FRONT[1])] {
            let [dark, front] = [TRACK, cap / LIGHT_WHITE].map(linear_to_srgb);
            for (share, angle, y) in marks {
                let ours = (linear_to_srgb(seen_light(&inks, (share, power), angle)) - dark) / (front - dark);
                let theirs = apple(y);
                assert!(
                    (ours - theirs).abs() < 0.07,
                    "{share} at {angle}: {ours} against {theirs}"
                );
            }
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
                let g = inks.lit(Vec2::ZERO, front, 0.0, in_zone);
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
        let guide = inks.island.rest;
        assert!(guide.all.luminance() + guide.line.luminance() < 0.20);
        for c in [inks.ring[0], inks.fuel_track] {
            assert!(c.luminance() < 0.20);
        }
    }

    #[test]
    fn the_face_light_turns_down_the_still_parts_and_never_the_live_ones() {
        let [real, dim, dark] = FaceLight::ALL.map(|f| Inks::new(&palette(), f));
        let still = |i: &Inks| {
            let front = POWERS.map(|p| seen_light(i, (1.0, p), SCALE_START + SCALE_SWEEP) * LIGHT_WHITE);
            let print = i.mark.iter().chain(&i.mark_zone).chain([&i.label, &i.label_lit]);
            let print = print.map(|c| c.luminance() * CRYSTAL);
            front.into_iter().chain(print).collect::<Vec<_>>()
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
            let live = |i: &Inks| {
                (
                    i.figure,
                    i.foot,
                    i.hot,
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
        // Printed scale: 2.5:1 (tokens, blur gate) for the white marks ahead of the light and for
        // the dark ones at its front. Further back the dark ones sink into the light, as on the
        // real display (Lead · Design, R8.2).
        let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        for face in FaceLight::ALL {
            let i = Inks::new(&palette(), face);
            let seen = |c: Color| c.luminance() * CRYSTAL;
            let front = seen_light(&i, (0.6, 0.0), SCALE_START + 0.6 * SCALE_SWEEP);
            let r = ratio(front, seen(i.mark_lit));
            assert!(r >= 2.5, "{face:?}: {r} at the front of the light");
            let r = ratio(seen(i.mark[0]), seen(i.track));
            assert!(r >= 2.5, "{face:?}: {r} on the dark floor");
            let r = ratio(front, seen(i.track));
            assert!(r >= 3.0, "{face:?}: the front of the light is an edge of {r}");
            // The label stands in the light of the foot, where that is brightest.
            let foot = seen_light(&i, (0.3, 0.0), 124.0);
            assert!(ratio(seen(i.label_lit), foot) >= 1.5, "{face:?}: {foot}");
        }
        let i = Inks::new(&palette(), FaceLight::Real);
        let foot = (0..=20)
            .map(|s| seen_light(&i, (0.05 * s as f32, 1.0), 124.0))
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
    fn the_smoked_floor_is_dark_and_brightest_at_its_inner_edge() {
        let inks = Inks::new(&palette(), FaceLight::Real);
        for d in [&COCKPIT.dial, &COMPACT.dial] {
            let g = inks.floor(Vec2::ZERO, d);
            let at = |r: f32| g.sample(r / d.body).luminance();
            let (near, far) = (at(d.floor.0), at(d.floor.1));
            assert!(near > far && far > 0.005 && near < 0.02, "{near} to {far}");
            // Under the lips, where the body still lets some light through, it stays level.
            assert_eq!((at(d.core), at(d.crystal)), (near, far));
        }
    }
}
