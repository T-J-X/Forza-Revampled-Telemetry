//! What is silk-screened on the six sheets (board r6): ticks, coloured bands, figures and words. The
//! dash prints it itself, because it changes with the car, and no rendered plate holds any of it. The
//! white is one constant level; only the rev counter's band has a lamp behind it.
//!
//! The figures are the car's own, as a font (`figures.ttf`, traced from its dial by the recipe); the words
//! beside them are Barlow Condensed.
use super::scale::{Face, Zone, BAND_FROM, FIGURE, LONG, SHORT, TICKS_END};
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Cap, Color, FontId, FontRole, Painter, Shape, SpeedUnit, StackStr, TextStyle, TickRing, Vec2};
use std::fmt::Write as _;

/// The car's figures.
const FONT: &str = "clusters/hakosuka_s20/figures.ttf";
/// Where the dials stand, round the anchor: the rev counter, the speedometer, and the small ones, AMP over
/// OIL and TEMP over FUEL.
pub(super) const TACH: Vec2 = vec2(-310.0, -20.0);
pub(super) const SPEEDO: Vec2 = vec2(310.0, -20.0);
pub(super) const SMALL: [Vec2; 4] = [
    vec2(-640.0, -106.0),
    vec2(-640.0, 66.0),
    vec2(640.0, -106.0),
    vec2(640.0, 66.0),
];
/// Pivot of a small pointer under the centre of its dial, where its ticks end, and how far apart they
/// stand (degrees).
pub(super) const PIVOT: f32 = 48.0;
pub(super) const REACH: f32 = 60.0;
const APART: f32 = 23.0;

/// How light the white print is (linear luminance), and with the option Face light on Dark.
pub(super) const LEVEL: f32 = 0.45;
pub(super) const DARK: f32 = 0.195;
/// White print at level 1, and the colours of the band with its lamp out, at [`LEVEL`].
const WHITE: [f32; 3] = [1.012, 1.0, 0.965];
const YELLOW: [f32; 3] = [0.449, 0.300, 0.0059];
const RED: [f32; 3] = [0.297, 0.0109, 0.0138];
/// The names on the small dials' raised plates.
const NAME: [f32; 3] = [0.663, 0.443, 0.0087];
/// The band with its lamp full on. Past the limiter the lamp ends, and only its spill is left.
const YELLOW_LIT: [f32; 3] = [0.93, 0.69, 0.012];
const RED_LIT: [f32; 3] = [1.0, 0.082, 0.034];
const RED_SPILL: [f32; 3] = [0.54, 0.044, 0.021];
/// Edge that keeps a tick apart from the band it runs through: how dark, and how much wider (px).
const EDGE: ([f32; 3], f32) = ([0.006; 3], 2.4);

/// How much heavier than the car's the strokes are (px), so that they read at the glance.
const MORE: f32 = 0.8;
/// Extra space after the 1 of a pair, as on the car (em).
const PAIR: f32 = 0.07;

/// Words under the pivots: how far under, and how high (px).
const X100: (f32, f32) = (53.9, 14.96);
const RPM: (f32, f32) = (86.9, 18.48);
const MPH: (f32, f32) = (83.6, 17.27);
const KMH: (f32, f32) = (83.6, 18.15);
const LAMP_NAMES: (f32, f32) = (116.05, 12.4);

const SIGNS: [[&str; 3]; 4] = [["-", "0", "+"], ["0", "3", "6"], ["50", "90", "130"], ["E", "½", "F"]];
const NAMES: [&str; 4] = ["AMP", "OIL", "TEMP", "FUEL"];

/// The print's type.
#[derive(Debug, Clone, Copy)]
pub(super) struct Print {
    figures: FontId,
    regular: FontId,
    semi: FontId,
    bold: FontId,
}

impl Print {
    /// Loads the car's figures. Without the file they are set in Barlow Condensed.
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let own = setup.assets.and_then(|a| std::fs::read(a.join(FONT)).ok());
        let own = own.and_then(|bytes| setup.fonts.load(bytes, None).ok());
        let dial = setup.fonts.role(FontRole::Dial);
        let barlow = |weight| setup.fonts.find("Barlow Condensed", weight, false).unwrap_or(dial);
        let (regular, semi, bold) = (barlow(400), barlow(600), barlow(700));
        let figures = own.unwrap_or(regular);
        setup.fonts.preload_text(figures, "0123456789RNXPMH");
        setup.fonts.preload_text(regular, "Km/h");
        setup.fonts.preload_text(semi, "BRAKEMCHGOILTFUP");
        setup.fonts.preload_text(bold, "E½F");
        Self {
            figures,
            regular,
            semi,
            bold,
        }
    }

    /// The font of the car's figures.
    pub fn figures(&self) -> FontId {
        self.figures
    }

    /// The rev counter's sheet. `lamp` is how far the lamp behind its band burns, 0 to 1.
    pub fn tach(&self, p: &mut Painter<'_>, face: &Face, zone: Option<&Zone>, lamp: f32, level: f32) {
        if let Some(zone) = zone {
            band(p, TACH, zone, lamp, level);
        }
        ticks(p, TACH, face, zone, level);
        self.scale(p, TACH, face, level);
        let white = light(WHITE, level);
        for (text, (y, cap), more) in [("X100", X100, 0.9 * MORE), ("RPM", RPM, MORE)] {
            self.own(p, TACH + vec2(0.0, y), text, cap, more, white);
        }
        for (text, x) in [("BRAKE", -34.1), ("BEAM", 34.1)] {
            p.text(
                TACH + vec2(x, LAMP_NAMES.0),
                text,
                &TextStyle::new(self.semi, LAMP_NAMES.1).paint(white),
            );
        }
    }

    /// The speedometer's sheet. Its band has no lamp.
    pub fn speedo(&self, p: &mut Painter<'_>, face: &Face, unit: SpeedUnit, level: f32) {
        let (zone, white) = (Zone::speed(face, unit), light(WHITE, level));
        band(p, SPEEDO, &zone, 0.0, level);
        ticks(p, SPEEDO, face, Some(&zone), level);
        // The car has a thin second line beside the 0.
        let out = Vec2::from_angle(face.angle(0.0));
        let beside = SPEEDO + vec2(-out.y, out.x) * 6.38;
        p.fill(&line(beside, out, [94.93, TICKS_END], 2.39), white);
        self.scale(p, SPEEDO, face, level);
        match unit {
            SpeedUnit::Mph => self.own(p, SPEEDO + vec2(0.0, MPH.0), "MPH", MPH.1, MORE, white),
            SpeedUnit::Kmh => {
                let style = TextStyle::new(self.regular, KMH.1).tracking(0.023).paint(white);
                p.text(SPEEDO + vec2(0.0, KMH.0), "Km/h", &style);
            }
        }
        let style = TextStyle::new(self.semi, LAMP_NAMES.1).paint(white);
        p.text(SPEEDO + vec2(0.0, LAMP_NAMES.0), "CHG", &style);
    }

    /// The four small sheets: three ticks each, and what they say.
    pub fn small(&self, p: &mut Painter<'_>, level: f32) {
        let white = light(WHITE, level);
        for (centre, signs) in SMALL.into_iter().zip(SIGNS) {
            let pivot = centre + vec2(0.0, PIVOT);
            for (sign, side) in signs.into_iter().zip([-1.0, 0.0, 1.0]) {
                let end = side != 0.0;
                let out = Vec2::from_angle(small_angle(side));
                let (from, wide) = if end { (0.74, 3.6) } else { (0.78, 2.4) };
                p.fill(&line(pivot, out, [from * REACH, REACH], wide), white);
                let far = REACH + if end { 14.0 } else { 12.5 };
                let at = pivot + Vec2::from_angle(small_angle(1.14 * side)) * far;
                match sign {
                    "-" | "+" => {
                        p.fill(&line(at, vec2(1.0, 0.0), [-6.5, 6.5], 3.8), white);
                        if sign == "+" {
                            p.fill(&line(at, vec2(0.0, 1.0), [-6.5, 6.5], 3.8), white);
                        }
                    }
                    _ if sign.bytes().all(|b| b.is_ascii_digit()) => self.own(p, at, sign, 17.5, 1.0, white),
                    _ => {
                        let cap = if end { 18.2 } else { 19.6 };
                        p.text(at, sign, &TextStyle::new(self.bold, cap).paint(white));
                    }
                }
            }
        }
    }

    /// The names on the raised plates of the small dials. The pointers go under them.
    pub fn names(&self, p: &mut Painter<'_>, level: f32) {
        let style = TextStyle::new(self.semi, 15.0)
            .tracking(0.037)
            .paint(light(NAME, level / LEVEL));
        for (centre, name) in SMALL.into_iter().zip(NAMES) {
            p.text(centre + vec2(0.0, 36.5), name, &style);
        }
    }

    /// The figures of a large dial, each on its own spot.
    fn scale(&self, p: &mut Painter<'_>, centre: Vec2, face: &Face, level: f32) {
        for (value, angle, far) in face.figures() {
            let mut text = StackStr::<4>::new();
            // Three digits at most: they fit.
            let _ = write!(text, "{value}");
            let at = centre + Vec2::from_angle(angle) * far;
            self.own(p, at, text.as_str(), FIGURE, MORE, light(WHITE, level));
        }
    }

    /// `text` in the car's figures, `cap` px high and centred on `at`, every stroke `more` px heavier than
    /// the car's.
    pub fn own(&self, p: &mut Painter<'_>, at: Vec2, text: &str, cap: f32, more: f32, color: Color) {
        let pair = text.len() == 2 && text.starts_with('1');
        let style = TextStyle {
            weight: stroke(more, cap),
            ..TextStyle::new(self.figures, cap)
        };
        p.text(at, text, &style.tracking(if pair { PAIR } else { 0.0 }).paint(color));
    }
}

/// The kit's weight that makes the strokes of a figure `cap` px high `more` px heavier: a weight of 1 moves
/// the outline by 2 of 64 texels to the em, and a figure is 0.70 em high.
pub(super) fn stroke(more: f32, cap: f32) -> f32 {
    11.2 * more / cap.max(1.0)
}

/// Angle of a small dial's pointer: `side` -1 on its first tick, 1 on its last.
pub(super) fn small_angle(side: f32) -> f32 {
    (APART * side - 90.0).to_radians()
}

/// Print of a colour at `level`.
fn light(rgb: [f32; 3], level: f32) -> Color {
    let [r, g, b] = rgb.map(|v| v * level);
    Color::linear(r, g, b, 1.0)
}

/// The band's colour with its lamp `lamp` of the way up.
fn heated(rest: [f32; 3], lit: [f32; 3], lamp: f32, level: f32) -> Color {
    let rest = rest.map(|v| v * level / LEVEL);
    let at = |i: usize| rest[i] + (lit[i] - rest[i]) * lamp;
    Color::linear(at(0), at(1), at(2), 1.0)
}

/// A line from `span[0]` to `span[1]` px out from `at`.
fn line(at: Vec2, out: Vec2, span: [f32; 2], width: f32) -> Shape<'static> {
    Shape::Line {
        a: at + out * span[0],
        b: at + out * span[1],
        width_a: width,
        width_b: width,
        cap: Cap::Butt,
    }
}

/// The coloured band of a large dial, red first: each colour begins a hair under the one before it, so that
/// no dark line stands between two.
fn band(p: &mut Painter<'_>, centre: Vec2, zone: &Zone, lamp: f32, level: f32) {
    const UNDER: f32 = 0.01;
    let mut piece = |from: f32, to: f32, color: Color| {
        if to > from {
            let shape = Shape::Arc {
                center: centre,
                radius: 0.5 * (BAND_FROM + TICKS_END),
                thickness: TICKS_END - BAND_FROM,
                start: from,
                sweep: to - from,
                cap: Cap::Butt,
            };
            p.fill(&shape, color);
        }
    };
    piece(zone.limit - UNDER, zone.end, heated(RED, RED_SPILL, lamp, level));
    piece(zone.red - UNDER, zone.limit, heated(RED, RED_LIT, lamp, level));
    piece(zone.yellow, zone.red, heated(YELLOW, YELLOW_LIT, lamp, level));
}

/// The ticks of a large dial. Those in the band have a dark edge.
fn ticks(p: &mut Painter<'_>, centre: Vec2, face: &Face, zone: Option<&Zone>, level: f32) {
    let start = face.angle(0.0);
    let sweep = face.angle(face.top) - start;
    if let Some(zone) = zone {
        for (angle, long) in face.marks().filter(|m| m.0 >= zone.yellow - 1e-4) {
            let [from, wide] = if long { LONG } else { SHORT };
            let shape = line(centre, Vec2::from_angle(angle), [from, TICKS_END], wide + EDGE.1);
            p.fill(&shape, light(EDGE.0, 1.0));
        }
    }
    let ring = TickRing {
        center: centre,
        radius: TICKS_END,
        start,
        sweep,
        count: face.marks().count() as u32,
        length: TICKS_END - SHORT[0],
        width: SHORT[1],
        major_every: 2,
        major_length: TICKS_END - LONG[0],
        major_width: LONG[1],
    };
    p.fill(&Shape::Ticks(ring), light(WHITE, level));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: [f32; 3]) -> f32 {
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    #[test]
    fn the_print_has_the_levels_of_the_board() {
        assert!((LEVEL * luminance(WHITE) - 0.45).abs() < 0.005);
        assert!((luminance(YELLOW) - 0.30).abs() < 0.015);
        assert!((luminance(RED) - 0.07).abs() < 0.005);
        // Only print and lamps may go this high, and nothing printed goes past the shared 0.75.
        for lit in [YELLOW_LIT, RED_LIT, RED_SPILL, NAME] {
            assert!(luminance(lit) < 0.75, "{lit:?}");
        }
        // The lamp is told by its light, not only by its colour.
        for (rest, lit) in [(YELLOW, YELLOW_LIT), (RED, RED_LIT)] {
            assert!(luminance(lit) > 2.0 * luminance(rest), "{lit:?}");
        }
    }

    #[test]
    fn the_signs_of_a_small_dial_stand_clear_of_its_ticks_and_on_its_sheet() {
        for side in [-1.0, 0.0, 1.0] {
            let far = REACH + if side == 0.0 { 12.5 } else { 14.0 };
            let sign = vec2(0.0, PIVOT) + Vec2::from_angle(small_angle(1.14 * side)) * far;
            let tick = vec2(0.0, PIVOT) + Vec2::from_angle(small_angle(side)) * REACH;
            assert!(sign.y + 0.5 * 17.5 < tick.y, "{side}: {sign:?} over {tick:?}");
            // The sheet of a small dial is 55 px wide round its centre.
            assert!(sign.length() < 55.0, "{side}: {sign:?}");
        }
    }

    #[test]
    fn the_words_stand_between_the_counters_and_the_edge_of_the_sheet() {
        let [x100, rpm, mph, kmh, lamps] =
            [X100, RPM, MPH, KMH, LAMP_NAMES].map(|(y, cap)| [y - 0.5 * cap, y + 0.5 * cap]);
        assert!(x100[1] < rpm[0] && rpm[1] < lamps[0] && mph[1] < lamps[0] && kmh[1] < lamps[0]);
        // The odometer's window ends 62.7 px under the pivot; the sheet's radius is 172.
        assert!(mph[0] > 62.7 && kmh[0] > 62.7 && lamps[1] < 0.9 * 172.0);
    }
}
