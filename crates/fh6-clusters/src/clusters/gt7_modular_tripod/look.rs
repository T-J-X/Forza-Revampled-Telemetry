//! The dash's colours: GT7's own five (sampled off its meter, `RESEARCH.md` §9) as the default
//! palette, the driver's palette when one is picked, and every grey as a share of GT7's white.
use crate::common::face_light::{self, FaceLight};
use fh6_kit::{Color, Palette, PaletteSource, Tokens};

/// GT7's ink, best-lap green, page blue and alert red-pink. The alert is lifted from the sampled
/// `#E0405A` to clear 3:1 at the glance gate.
const GT7: [u32; 4] = [0xF2_F1_EC, 0x2E_A0_43, 0x2E_8B_DA, 0xFF_50_68];

/// Relative luminance of the print on black, as the board carries it: 2.5:1 or better at the
/// glance gate, on the recreation terms (constant levels that never follow the revs, at most
/// 0.75). The driver's Face light takes it down ([`face_light::print`]).
/// The dials' and the boost gauge's numerals, E and F.
const NUMERAL: f32 = 0.70;
/// Units, titles, the odometer, icons and the logo.
const SCALE: f32 = 0.45;
const MAJOR: f32 = 0.366;
const MINOR: f32 = 0.109;
/// The text on the LAP page's tags.
const TAG_TEXT: f32 = 0.69;
/// The rings' fill: GT7's white, at the most the recreation terms give a large part.
const FILL: f32 = 0.75;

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
/// The LAP page's cells and its tags.
pub(super) const CELL: f32 = 0.0048;
pub(super) const TAG: f32 = 0.0168;

/// The colours of one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Look {
    /// The bars and the dots, and the figures.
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
    face: FaceLight,
    /// The white the greys are shares of, and its light.
    white: Color,
    light: f32,
}

impl Look {
    /// The look of `palette` with the still print at the driver's Face light.
    pub fn new(tokens: &Tokens, palette: &Palette, face: FaceLight) -> Self {
        let own = Palette::new(tokens, GT7.map(Color::rgb_u32), palette.source);
        let pal = match palette.source {
            // GT7's meter does not take the car's colours; the driver's own do replace it.
            PaletteSource::Factory | PaletteSource::Family => own,
            PaletteSource::Custom | PaletteSource::Random(_) => *palette,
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
            face,
            white,
            light: white.luminance().max(0.05),
        }
    }

    /// The white at relative luminance `level`.
    pub fn grey(&self, level: f32) -> Color {
        self.white.intensity(level / self.light)
    }

    /// Print that shows at `real` in the Real face light.
    fn print(&self, real: f32) -> Color {
        self.grey(face_light::print(self.face, real))
    }

    /// The numerals on the scales.
    pub fn numeral(&self) -> Color {
        self.print(NUMERAL)
    }

    /// The units, titles, icons and the logo.
    pub fn scale(&self) -> Color {
        self.print(SCALE)
    }

    /// The major and the minor ticks.
    pub fn major(&self) -> Color {
        self.print(MAJOR)
    }

    pub fn minor(&self) -> Color {
        self.print(MINOR)
    }

    /// The quiet print.
    pub fn label(&self) -> Color {
        self.print(LABEL)
    }

    /// The text on the LAP page's tags.
    pub fn tag_text(&self) -> Color {
        self.print(TAG_TEXT)
    }

    /// A coloured part that is always lit: at its own light in the Real face light.
    pub fn still(&self, color: Color) -> Color {
        let real = color.luminance();
        if real > 0.0 {
            color.intensity(face_light::print(self.face, real) / real)
        } else {
            color
        }
    }

    /// The rings' fill: the ink, held under the figures' light.
    pub fn fill(&self) -> Color {
        self.ink.intensity(FILL / self.ink.luminance().max(FILL))
    }

    /// `color` lifted `k` of the way to white.
    pub fn hot(&self, color: Color, k: f32) -> Color {
        color.lerp(self.white, k)
    }
}
