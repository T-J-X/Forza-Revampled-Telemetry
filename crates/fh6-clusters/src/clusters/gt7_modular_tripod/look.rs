//! The dash's colours: GT7's own five (sampled off its meter, `RESEARCH.md` §9) as the default
//! palette, the driver's palette when one is picked, and every grey as a share of the ink's
//! light, so a change of ink takes the whole print with it.
use fh6_core::AppConfig;
use fh6_kit::{Color, Palette, PaletteSource, Tokens};

/// GT7's ink, best-lap green, page blue and alert red-pink. The alert is lifted from the sampled
/// `#E0405A` to clear 3:1 at the glance gate.
const GT7: [u32; 4] = [0xF2_F1_EC, 0x2E_A0_43, 0x2E_8B_DA, 0xFF_50_68];

/// The config key of the printed scales' level: `Real` (default), `Dim` or `Dark`.
pub(super) const FACE_KEY: &str = "Gt7ModularTripodFaceLight";

/// Relative luminance of the print on black: constant levels that never follow the revs (the
/// recreation rule: at most 0.75).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Print {
    /// The dials' and the boost gauge's numerals, E and F.
    numeral: f32,
    /// Units, titles, the odometer, icons and the logo.
    scale: f32,
    major: f32,
    minor: f32,
}
/// GT7's printed white as the board carries it: 2.5:1 or better at the glance gate.
const REAL: Print = Print {
    numeral: 0.70,
    scale: 0.45,
    major: 0.366,
    minor: 0.109,
};
/// The house cap for static print.
const DIM: Print = Print {
    numeral: 0.20,
    scale: 0.18,
    major: 0.093,
    minor: 0.050,
};
/// For a dark room.
const DARK: Print = Print {
    numeral: 0.10,
    scale: 0.09,
    major: 0.050,
    minor: 0.028,
};

/// Levels of the parts that are not print (relative luminance on black).
/// The page buttons' arrows, the current page dot and a quiet lamp's pictogram.
pub(super) const LABEL: f32 = 0.181;
/// The limiter mark at rest and the brackets round the pedal bars.
pub(super) const MARK: f32 = 0.114;
pub(super) const BRACKET: f32 = 0.0437;
/// The other page dots, the G-G rings and the crosshairs.
pub(super) const DOT: f32 = 0.0243;
pub(super) const CROSS: f32 = 0.0152;
/// The hairline inside the ring, the beds under the live arcs and bars, the kerb rings at rest.
pub(super) const HAIRLINE: f32 = 0.0123;
pub(super) const BED: f32 = 0.0138;
pub(super) const ARC_BED: f32 = 0.0203;
pub(super) const KERB_REST: f32 = 0.0177;
/// The fuel arc's fill: a slow value, kept with the print.
pub(super) const FUEL_FILL: f32 = 0.194;
/// The LAP page's cells, its tags and their text.
pub(super) const CELL: f32 = 0.0048;
pub(super) const TAG: f32 = 0.0168;
pub(super) const TAG_TEXT: f32 = 0.69;

/// The colours of one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Look {
    /// The rings' fill, bars and dots, and the figures.
    pub ink: Color,
    pub figures: Color,
    /// GT7's alert: the lit strip, the ring from the alert on, an engaged lamp.
    pub shift: Color,
    /// The suggested-gear box.
    pub warning: Color,
    /// The pages' accent and the best lap.
    pub accent: Color,
    pub best: Color,
    pub black: Color,
    print: Print,
    /// The white the greys are shares of, and its light.
    white: Color,
    light: f32,
}

impl Look {
    /// The look of `palette` under the driver's options.
    pub fn new(tokens: &Tokens, palette: &Palette, cfg: &AppConfig) -> Self {
        let own = Palette::new(tokens, GT7.map(Color::rgb_u32), palette.source);
        let pal = match palette.source {
            // GT7's meter does not take the car's colours; the driver's own do replace it.
            PaletteSource::Factory | PaletteSource::Family => own,
            PaletteSource::Custom | PaletteSource::Random(_) => *palette,
        };
        let face = cfg.extra.get(FACE_KEY).and_then(|v| v.as_str()).map(str::trim);
        let print = match face {
            Some(v) if v.eq_ignore_ascii_case("dim") => DIM,
            Some(v) if v.eq_ignore_ascii_case("dark") => DARK,
            _ => REAL,
        };
        // The greys come off GT7's own white whatever the driver picks for the rings.
        let white = own.primary;
        Self {
            ink: pal.primary,
            figures: pal.primary_text,
            shift: pal.shift,
            warning: pal.roles.warning,
            accent: pal.accent,
            best: pal.secondary,
            black: pal.roles.oled_black,
            print,
            white,
            light: white.luminance().max(0.05),
        }
    }

    /// The white at relative luminance `level`.
    pub fn grey(&self, level: f32) -> Color {
        self.white.intensity(level / self.light)
    }

    /// The numerals on the scales.
    pub fn numeral(&self) -> Color {
        self.grey(self.print.numeral)
    }

    /// The units, titles, icons and the logo.
    pub fn scale(&self) -> Color {
        self.grey(self.print.scale)
    }

    /// The major and the minor ticks.
    pub fn major(&self) -> Color {
        self.grey(self.print.major)
    }

    pub fn minor(&self) -> Color {
        self.grey(self.print.minor)
    }

    /// The quiet print: never brighter than the units.
    pub fn label(&self) -> Color {
        self.grey(LABEL.min(self.print.scale))
    }

    /// `color` lifted `k` of the way to white.
    pub fn hot(&self, color: Color, k: f32) -> Color {
        color.lerp(self.white, k)
    }
}
