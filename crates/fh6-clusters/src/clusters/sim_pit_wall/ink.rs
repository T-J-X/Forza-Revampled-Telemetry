//! The dash's colours and its type.
//!
//! The rev stages, the live figures and the print use the fixed roles. The engine's own trace (the
//! pipe at rest, the power curve) takes the palette's primary colour, but never a red, an amber or
//! a green: those say what the revs ask for, so a brand in one of them gets the family's blue.
use fh6_kit::color::{srgb_to_linear, Oklch};
use fh6_kit::{
    vec2, Align, Color, FontChoice, FontId, FontRole, Fonts, Painter, Palette, StackStr, TextStyle, Tokens, VAlign,
};
use std::fmt::Write as _;

/// The most light a still part may give off (relative luminance), for the panel's life.
pub(super) const STILL: f32 = 0.1975;
/// The most light a live rev part gives off before the build-up (rev-limiter spec, RL18).
const AT_REST: f32 = 0.50;
/// New ink gives off this share of the light of the pen that has just written it.
const NEW_INK: f32 = 0.47;
/// How much white the middle of the lit pipe takes on.
pub(super) const CORE_WHITE: f32 = 0.22;
/// The family whose own colours stand in for a brand that a rev stage already uses.
pub(super) const FAMILY: &str = "raceDash";
/// The trace keeps this far from the hue of every rev stage (degrees), and a colour with less
/// chroma than this has no hue to tell it by.
const HUE_GAP: f32 = 30.0;
const MIN_CHROMA: f32 = 0.05;

/// The trace's five speed bands from slow to fast. They are data, not brand: the same for every
/// car, close to one brightness, and told apart with every kind of colour vision.
const BANDS: [u32; 5] = [0x7498FF, 0x22B0CC, 0x38BB55, 0xB2A004, 0xDD8736];
/// The channel swatches of the report: side G, fore and aft G, speed, boost. Power has the
/// curve's colour.
const SIDE_G: u32 = 0x3BC45A;
const LONG_G: u32 = 0x22B8D0;
const SPEED: u32 = 0xC9CDD3;
const BOOST: u32 = 0x9A8CF0;

/// `color` with its light scaled down to `most` when it gives off more.
fn at_most(color: Color, most: f32) -> Color {
    let light = color.luminance();
    if light > most {
        color.intensity(most / light)
    } else {
        color
    }
}

/// The light of `color` at an opacity the board was drawn with. A picture editor blends encoded
/// values and the kit blends light, so half opacity on black is about a fifth of the light.
pub(super) fn faint(color: Color, opacity: f32) -> Color {
    color.intensity(srgb_to_linear(opacity))
}

/// [`faint`], but letting what lies under it show through as it does on the board.
pub(super) fn veil(color: Color, opacity: f32) -> Color {
    Color {
        a: opacity,
        ..faint(color, opacity)
    }
}

/// Black that darkens what lies under it as much as the board's black at `opacity`.
pub(super) fn shade(opacity: f32) -> Color {
    Color::BLACK.with_alpha(1.0 - srgb_to_linear(1.0 - opacity))
}

/// The colours of one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Inks {
    /// Live figures and marks, and the rev marks before the build-up.
    pub live: Color,
    pub live_at_rest: Color,
    /// Print: words, numerals, held maxima.
    pub print: Color,
    /// The rulers' lesser marks, the learned envelope, the axes, the g rings, the grid, and the
    /// dotted rules.
    pub tick: Color,
    pub axis: Color,
    pub ring: Color,
    pub grid: Color,
    pub rule: Color,
    pub black: Color,
    /// The engine's own trace, the learned curve, the same just after a pen at rest and at its
    /// full light has written it, and what the g-g diagram has just gained.
    pub trace: Color,
    pub curve: Color,
    pub new_ink: [Color; 2],
    pub gain: Color,
    pub go: Color,
    pub caution: Color,
    pub warning: Color,
    /// The limiter's segment, dark and lit, and the red zone while it waits.
    pub strobe: [Color; 2],
    pub red_zone: Color,
    /// The trace's speed bands, and the report's swatches in the order of its rows.
    pub bands: [Color; 5],
    pub channels: [Color; 7],
}

impl Inks {
    /// The colours for a palette.
    pub fn new(palette: &Palette, tokens: &Tokens) -> Self {
        let roles = &palette.roles;
        let live = roles.ink.with_alpha(1.0);
        let grey = |light: f32| live.intensity(light / live.luminance().max(0.1));
        let trace = own_trace(palette, tokens);
        let curve = at_most(trace, STILL);
        let live_at_rest = at_most(live, AT_REST);
        let of = Color::rgb_u32;
        Self {
            live,
            live_at_rest,
            print: grey(STILL),
            tick: grey(0.119),
            axis: grey(0.0685),
            ring: grey(0.034),
            grid: grey(0.0685),
            rule: grey(0.0103),
            black: roles.oled_black,
            // The pipe's middle is whiter than the trace, and it is the middle that is capped.
            trace: at_most(trace, (AT_REST - CORE_WHITE) / (1.0 - CORE_WHITE)),
            curve,
            new_ink: [live_at_rest, live].map(|pen| at_most(trace, NEW_INK * pen.luminance())),
            gain: trace.lerp(live, 0.37),
            go: roles.go,
            caution: roles.caution,
            warning: roles.warning,
            strobe: [roles.warning.intensity(0.055), roles.warning.lerp(Color::WHITE, 0.80)],
            red_zone: roles.warning.intensity(0.045),
            bands: BANDS.map(of),
            channels: [
                of(SIDE_G),
                of(SIDE_G),
                of(LONG_G),
                of(LONG_G),
                of(SPEED),
                curve,
                of(BOOST),
            ],
        }
    }

    /// The colour of a metal face that gives off `light`, for the parts drawn without the plate.
    pub fn metal(&self, light: f32) -> Color {
        self.live.intensity(light / self.live.luminance().max(0.1))
    }
}

/// The palette's primary colour, or the family's own where that hue already means a rev stage.
fn own_trace(palette: &Palette, tokens: &Tokens) -> Color {
    let roles = &palette.roles;
    let stages = [roles.go, roles.caution, roles.warning].map(|c| c.to_oklch().h);
    let free = |c: Color| {
        let own = c.to_oklch();
        own.c >= MIN_CHROMA && stages.iter().all(|&h| Oklch::hue_distance(own.h, h) >= HUE_GAP)
    };
    if free(palette.primary) {
        palette.primary_text
    } else {
        Palette::family(tokens, FAMILY).primary_text
    }
}

/// The text of a figure that is counted in its last digit: 142 with two decimals is `1.42`, and
/// a whole number has a comma at its thousands.
pub(super) fn digits(value: i64, decimals: u8) -> StackStr<16> {
    let mut out = StackStr::new();
    let sign = if value < 0 { "-" } else { "" };
    let value = value.unsigned_abs().min(999_999);
    // The longest of these has eight letters, so none is cut short.
    let _ = match decimals {
        0 if value < 1000 => write!(out, "{sign}{value}"),
        0 => write!(out, "{sign}{},{:03}", value / 1000, value % 1000),
        1 => write!(out, "{sign}{}.{}", value / 10, value % 10),
        _ => write!(out, "{sign}{}.{:02}", value / 100, value % 100),
    };
    out
}

/// The board gives a letter's size as its cap height, at this many em.
const BOARD_CAP_EM: f32 = 0.70;

/// Which face each kind of text is set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FaceIds {
    /// Numerals on the rulers and held maxima; live figures; the gear; the speed.
    numeral: FontId,
    live: FontId,
    gear: FontId,
    speed: FontId,
    /// Print and rows.
    print: FontId,
    row: FontId,
}

/// The dash's own faces, or those of a driver who has picked others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FaceChoice {
    own: FaceIds,
    /// The fonts the host hands out when the driver has picked none.
    host: [FontId; 2],
    now: FaceIds,
}

impl FaceChoice {
    /// Finds the dash's faces and makes their glyphs ready.
    pub fn new(fonts: &mut Fonts) -> Self {
        let host = [fonts.role(FontRole::Display), fonts.role(FontRole::Text)];
        let mut face = |family: &str, weight: u16, or: FontId| {
            let font = fonts.find(family, weight, false).unwrap_or(or);
            fonts.ensure_preloaded(font);
            font
        };
        let own = FaceIds {
            numeral: face("Saira Condensed", 900, host[0]),
            live: face("Saira Condensed", 700, host[0]),
            gear: face("Saira Condensed", 800, host[0]),
            speed: face("Saira Condensed", 600, host[0]),
            print: face("Titillium Web", 900, host[1]),
            row: face("Titillium Web", 700, host[1]),
        };
        Self { own, host, now: own }
    }

    /// Follows the driver's choice of fonts.
    pub fn choose(&mut self, choice: FontChoice) {
        let own = self.own;
        let picked = |now: FontId, host: FontId, own: FontId| if now == host { own } else { now };
        let figures = |own| picked(choice.display, self.host[0], own);
        let words = |own| picked(choice.text, self.host[1], own);
        self.now = FaceIds {
            numeral: figures(own.numeral),
            live: figures(own.live),
            gear: figures(own.gear),
            speed: figures(own.speed),
            print: words(own.print),
            row: words(own.row),
        };
    }

    /// The faces as they are drawn with.
    pub fn faces(&self, fonts: &Fonts) -> Faces {
        let face = |font| Face::new(fonts, font);
        Faces {
            numeral: face(self.now.numeral),
            live: face(self.now.live),
            gear: face(self.now.gear),
            speed: face(self.now.speed),
            print: face(self.now.print),
            row: face(self.now.row),
        }
    }
}

/// The dash's faces, measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Faces {
    pub numeral: Face,
    pub live: Face,
    pub gear: Face,
    pub speed: Face,
    pub print: Face,
    pub row: Face,
}

/// One face, set by the board's cap heights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Face {
    pub font: FontId,
    /// Cap height and digit cell (em).
    cap_em: f32,
    cell_em: f32,
}

impl Face {
    fn new(fonts: &Fonts, font: FontId) -> Self {
        let cap_em = fonts.cap_ratio(font).max(0.1);
        // Set at one em, a width is a share of the em. The widest digit is one of these.
        let one = TextStyle::new(font, cap_em);
        let cell_em = ["0", "4", "6", "8"]
            .iter()
            .map(|digit| fonts.measure(digit, &one).width)
            .fold(0.0, f32::max);
        Self { font, cap_em, cell_em }
    }

    /// The face's real cap height where the board says `cap`.
    pub fn cap(&self, cap: f32) -> f32 {
        cap / BOARD_CAP_EM * self.cap_em
    }

    /// `spacing` px between two letters at cap height `cap`, as the text style wants it (em).
    fn tracking(&self, spacing: f32, cap: f32) -> f32 {
        spacing * BOARD_CAP_EM / cap.max(1.0)
    }

    fn style(&self, cap: f32, ink: Color, align: Align) -> TextStyle {
        TextStyle::new(self.font, self.cap(cap))
            .paint(ink)
            .align(align, VAlign::Baseline)
    }

    /// The width of `text`.
    pub fn width(&self, p: &Painter<'_>, text: &str, cap: f32) -> f32 {
        p.measure(text, &self.style(cap, Color::WHITE, Align::Left)).width
    }

    /// Sets `text` on the baseline at `(x, y)`.
    pub fn text(&self, p: &mut Painter<'_>, [x, y]: [f32; 2], text: &str, cap: f32, ink: Color, align: Align) {
        p.text(vec2(x, y), text, &self.style(cap, ink, align));
    }

    /// The width of `text` with `spacing` px between its letters.
    pub fn spaced_width(&self, p: &Painter<'_>, text: &str, cap: f32, spacing: f32) -> f32 {
        let style = self.style(cap, Color::WHITE, Align::Left);
        p.measure(text, &style.tracking(self.tracking(spacing, cap))).width
    }

    /// Sets `text` from `(x, y)` to the right, with `spacing` px between its letters.
    pub fn spaced(&self, p: &mut Painter<'_>, [x, y]: [f32; 2], text: &str, [cap, spacing]: [f32; 2], ink: Color) {
        let style = self.style(cap, ink, Align::Left);
        p.text(vec2(x, y), text, &style.tracking(self.tracking(spacing, cap)));
    }

    /// Sets a figure on the baseline at `(x, y)`, every digit in a cell as wide as the widest
    /// one, so that nothing shifts when a digit changes. Points and commas keep their own width.
    pub fn figure(&self, p: &mut Painter<'_>, [x, y]: [f32; 2], text: &str, cap: f32, ink: Color, align: Align) {
        let style = self.style(cap, ink, Align::Center);
        let cell = self.cell_em * cap / BOARD_CAP_EM;
        let width = |p: &Painter<'_>, one: &str| {
            if one.bytes().all(|b| b.is_ascii_digit()) {
                cell
            } else {
                p.measure(one, &style).width
            }
        };
        let whole: f32 = letters(text).map(|one| width(p, one)).sum();
        let mut pen = match align {
            Align::Left => x,
            Align::Center => x - whole * 0.5,
            Align::Right => x - whole,
        };
        for one in letters(text) {
            let w = width(p, one);
            p.text(vec2(pen + w * 0.5, y), one, &style);
            pen += w;
        }
    }
}

/// The letters of `text`, one by one.
fn letters(text: &str) -> impl Iterator<Item = &str> {
    text.char_indices().map(|(at, c)| &text[at..at + c.len_utf8()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens() -> Tokens {
        Tokens::default()
    }

    fn with_primary(hex: u32) -> Palette {
        let tokens = tokens();
        let family = Palette::family(&tokens, FAMILY);
        Palette::custom(
            &tokens,
            Color::rgb_u32(hex),
            family.accent,
            family.shift,
            Some(family.secondary),
        )
    }

    #[test]
    fn still_parts_stay_under_the_panels_limit_on_any_palette() {
        for hex in [0x00B4FF, 0xFFFFFF, 0xD40000, 0xFFC107, 0x002B49, 0x76FF03] {
            let inks = Inks::new(&with_primary(hex), &tokens());
            for still in [
                inks.print, inks.tick, inks.axis, inks.ring, inks.grid, inks.rule, inks.curve,
            ] {
                assert!(still.luminance() <= STILL + 1.0e-3, "{hex:06X}: {still:?}");
            }
            assert!(inks.red_zone.luminance() < 0.02);
            // New ink stands out from the line, and stays under half of its pen's light.
            for (ink, pen) in inks.new_ink.iter().zip([inks.live_at_rest, inks.live]) {
                let (ink, line) = (ink.luminance(), inks.curve.luminance());
                assert!(
                    ink < 0.5 * pen.luminance() && ink >= line,
                    "{hex:06X}: {ink} over {line}"
                );
            }
            assert!(inks.new_ink[1].luminance() > 1.5 * inks.curve.luminance(), "{hex:06X}");
        }
    }

    #[test]
    fn the_pipe_at_rest_stays_under_the_rest_limit_at_its_brightest_line() {
        for hex in [0x00B4FF, 0x00E5FF, 0x78A2CC, 0x351CFF] {
            let inks = Inks::new(&with_primary(hex), &tokens());
            let core = inks.trace.lerp(Color::WHITE, CORE_WHITE);
            assert!(core.luminance() <= AT_REST + 1.0e-3, "{hex:06X}: {}", core.luminance());
            // It still reads: at least 4.5:1 on black.
            assert!(core.luminance() >= 0.175, "{hex:06X}: {}", core.luminance());
        }
        let inks = Inks::new(&with_primary(0x00B4FF), &tokens());
        assert!(inks.live_at_rest.luminance() <= AT_REST + 1.0e-3);
    }

    #[test]
    fn a_brand_in_a_stage_colour_does_not_colour_the_trace() {
        let tokens = tokens();
        let family = Palette::family(&tokens, FAMILY).primary_text;
        // Red, amber, yellow, green and white brands take the family's blue.
        for hex in [0xD40000, 0xFF8000, 0xFFC107, 0x005533, 0x76FF03, 0xFFFFFF] {
            assert_eq!(own_trace(&with_primary(hex), &tokens), family, "{hex:06X}");
        }
        // Blue, cyan and violet brands keep their own hue.
        for hex in [0x0066FF, 0x00D2FF, 0x7C5CFF] {
            let own = own_trace(&with_primary(hex), &tokens).to_oklch().h;
            let brand = Color::rgb_u32(hex).to_oklch().h;
            assert!(Oklch::hue_distance(own, brand) < 15.0, "{hex:06X}: {own} and {brand}");
        }
    }

    #[test]
    fn the_shift_is_brighter_than_every_stage_before_it_and_so_is_the_strobe() {
        let inks = Inks::new(&Palette::family(&tokens(), FAMILY), &tokens());
        let before = [inks.trace, inks.go, inks.caution, inks.warning].map(Color::luminance);
        for stage in before {
            assert!(inks.live.luminance() > stage);
            assert!(inks.strobe[1].luminance() > stage);
        }
        // The dark phase of the strobe is dark, and still red.
        assert!(inks.strobe[0].luminance() < 0.03);
    }

    #[test]
    fn a_faint_colour_is_as_light_as_on_the_board() {
        // White at 34% on black is the sRGB grey 0.34, which is 9.5% of the light.
        let c = faint(Color::WHITE, 0.34);
        assert!((c.luminance() - 0.0953).abs() < 0.002, "{}", c.luminance());
        assert_eq!(c.a, 1.0);
        let c = veil(Color::WHITE, 0.34);
        assert!((c.r - 0.0953).abs() < 0.002 && (c.a - 0.34).abs() < 1.0e-6);
    }

    #[test]
    fn a_shade_darkens_as_much_as_on_the_board() {
        // Black at 45% over a grey leaves 55% of its encoded value, about a quarter of its light.
        let left = 1.0 - shade(0.45).a;
        assert!((left - 0.264).abs() < 0.002, "{left}");
        assert_eq!(shade(0.0).a, 0.0);
    }

    #[test]
    fn figures_have_their_point_and_their_comma() {
        let text = |value, decimals| digits(value, decimals).as_str().to_owned();
        assert_eq!(text(0, 0), "0");
        assert_eq!(text(999, 0), "999");
        assert_eq!(text(1396, 0), "1,396");
        assert_eq!(text(12_040, 0), "12,040");
        assert_eq!(text(118, 1), "11.8");
        assert_eq!(text(5, 2), "0.05");
        assert_eq!(text(142, 2), "1.42");
        assert_eq!(text(-7, 1), "-0.7");
        assert_eq!(text(i64::MIN, 2), "-9999.99");
        assert_eq!(text(i64::MAX, 0), "999,999");
    }

    #[test]
    fn letters_come_one_by_one() {
        let all: Vec<&str> = letters("1,4×").collect();
        assert_eq!(all, ["1", ",", "4", "×"]);
    }
}
