//! What Gran Turismo 7's dashes share (`Gt7CockpitPro`, `Gt7HoodPro`).
use super::label::{keyline_offset, Keyline};
use super::wide_digits::{self, WideStyle, GEAR_STROKE, SPEED_STROKE};
use fh6_kit::{Align, Color, FontId, Painter, TextStyle, VAlign, Vec2};

/// The lit run of GT7's rev strip near the top of the revs, `#C84F70` on its Bonnet View still
/// (`gt7_hood_pro/RESEARCH.md`, point 12).
const RED_PINK: [u8; 3] = [200, 79, 112];

/// GT7's red-pink at relative luminance `light`: the strip's run while the limiter holds, at 60% of
/// its light at the shift point (Lead · Design, 2026-12-22, ruling 277).
#[must_use]
pub fn red_pink(light: f32) -> Color {
    let [r, g, b] = RED_PINK;
    let pink = Color::srgb8(r, g, b, 255);
    pink.intensity(light / pink.luminance())
}

/// The dark edge round a figure: its colour, its width (px) and its rings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    /// Colour; each ring sets its own coverage.
    pub black: Color,
    /// Width of the hard ring.
    pub width: f32,
    /// One hard ring, or a soft one round it.
    pub rings: Keyline,
}

/// The speed and the gear of a GT7 dash: the game's own wide digits ([`wide_digits`]), or the
/// driver's display font when one is picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WideFigures(pub Option<FontId>);

impl WideFigures {
    /// Draws the whole number `value` with at most `cells` digits, its top right corner at `at`. A
    /// driver's font wider than the game's digits is set smaller, so it keeps their room.
    #[allow(
        clippy::too_many_arguments,
        reason = "the arguments of `Painter::number` and an edge"
    )]
    pub fn number(
        self,
        p: &mut Painter<'_>,
        at: Vec2,
        value: i64,
        cells: u8,
        cap: f32,
        ink: Color,
        edge: Option<Edge>,
    ) {
        let Some(font) = self.0 else {
            wide(ink, edge, |color, grow| {
                let style = WideStyle {
                    cap,
                    stroke: SPEED_STROKE,
                    grow,
                    color,
                };
                wide_digits::number(p, at, value, cells, &style);
            });
            return;
        };
        let mut style = TextStyle::new(font, cap)
            .set_figures()
            .align(Align::Right, VAlign::CapTop);
        let room = wide_digits::number_width(cells) * cap;
        let width = p.fonts().set_field(cells, &style);
        if width > room && width.is_finite() {
            style.cap = cap * room / width;
        }
        let at = at + Vec2::new(0.0, 0.5 * (cap - style.cap));
        copies(ink, edge, |color, d| {
            p.number(at + d, value, cells, &style.paint(color), None);
        });
    }

    /// The width of a gear's label at `cap`.
    #[must_use]
    pub fn width(self, p: &Painter<'_>, label: &str, cap: f32) -> f32 {
        let width = match self.0 {
            Some(font) => p.measure(label, &TextStyle::new(font, cap)).width,
            None => wide_digits::label_width(label).unwrap_or(0.0) * cap,
        };
        fh6_kit::math::finite_or(width, 0.0)
    }

    /// Draws a gear's label with its top left corner at `at`.
    pub fn label(self, p: &mut Painter<'_>, at: Vec2, label: &str, cap: f32, ink: Color, edge: Option<Edge>) {
        match self.0 {
            Some(font) => {
                let style = TextStyle::new(font, cap).align(Align::Left, VAlign::CapTop);
                copies(ink, edge, |color, d| {
                    p.text(at + d, label, &style.paint(color));
                });
            }
            None => wide(ink, edge, |color, grow| {
                let style = WideStyle {
                    cap,
                    stroke: GEAR_STROKE,
                    grow,
                    color,
                };
                wide_digits::label(p, at, label, &style);
            }),
        }
    }
}

/// Calls `draw` with the colour and growth of each ring of `edge`, the outermost first, then with
/// the ink.
fn wide(ink: Color, edge: Option<Edge>, mut draw: impl FnMut(Color, f32)) {
    if let Some(e) = edge {
        for &(_, k, alpha) in e.rings.rings() {
            draw(e.black.with_alpha(alpha), e.width * k);
        }
    }
    draw(ink, 0.0);
}

/// Calls `draw` with the colour and offset of each copy that makes the rings of `edge` round a
/// glyph, then with the ink.
fn copies(ink: Color, edge: Option<Edge>, mut draw: impl FnMut(Color, Vec2)) {
    if let Some(e) = edge {
        for &(n, k, alpha) in e.rings.rings() {
            for i in 0..n {
                draw(e.black.with_alpha(alpha), keyline_offset(i, n, e.width * k));
            }
        }
    }
    draw(ink, Vec2::ZERO);
}

/// How far (in sigma) the soft edge of a white lens reaches at strength 0.5: past it its light is
/// under 12 of 255, the flash audit's own floor.
#[cfg(test)]
pub(crate) const EDGE_REACH: f32 = 3.13;

/// What a GT7 dash shows of its rev strip on one frame: the shift state, the limiter look, the lit
/// run (count, body and head colour, hot core) and the gear its tile names.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RunState {
    pub over: bool,
    pub held: bool,
    pub lit: usize,
    pub colors: (Color, Color),
    pub core: Option<Color>,
    pub tile: Option<u8>,
}

/// GT7's run through an engine's bounces off its limiter (3, 5 and 8%, then 5% in the top gear;
/// [`crate::review::revs_bounce_frame`]), in all three limiter styles: from the first limiter frame of
/// each hold nothing of the run changes until the look lets go, in no phase and on no frame. The tile
/// names the next gear from the run's own shift frame on, not a frame before it, and in the top gear
/// it names none.
#[cfg(test)]
pub(crate) fn assert_the_run_rests_on_the_limiter<C: fh6_kit::Cluster>(
    theme: fh6_core::ClusterTheme,
    make: impl Fn(&mut fh6_kit::cluster::Setup<'_>) -> C,
    state: impl Fn(&C, &fh6_kit::Palette) -> RunState,
) {
    use crate::review::REVS_BOUNCE_PHASES;
    use fh6_core::LimiterStyle;
    // The top gear is in from the end of the falling revs on: its climb belongs to it.
    let top = REVS_BOUNCE_PHASES[3].end;
    for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
        let (mut first, mut last) = (None::<RunState>, None::<RunState>);
        let (mut rested, mut tiles) = ([0_u32; 5], 0_u32);
        crate::no_gpu::drive_bounce(theme, &make, style, |i, dash, pal| {
            let now = state(dash, pal);
            if now.held {
                let start = *first.get_or_insert(now);
                let run = |s: &RunState| (s.over, s.lit, s.colors, s.core);
                assert_eq!(
                    run(&now),
                    run(&start),
                    "{theme}: {style}, frame {i}: the run moves on the limiter"
                );
                if let Some(k) = REVS_BOUNCE_PHASES.iter().position(|p| (p.start..p.end).contains(&i)) {
                    rested[k] += 1;
                }
            } else {
                first = None;
            }
            if i >= top {
                assert_eq!(now.tile, None, "{theme}: {style}, frame {i}: a tile in the top gear");
            } else if let Some(before) = last {
                if now.over && !before.over {
                    assert!(
                        before.tile.is_none() && now.tile.is_some(),
                        "{theme}: {style}, frame {i}: the tile does not come with the run"
                    );
                    tiles += 1;
                }
            }
            last = Some(now);
        });
        for k in [0, 1, 2, 4] {
            let p = &REVS_BOUNCE_PHASES[k];
            assert!(
                rested[k] + 12 >= p.end - p.start,
                "{theme}: {style}: {} of {} frames held in {}",
                rested[k],
                p.end - p.start,
                p.name
            );
        }
        assert!(tiles > 0, "{theme}: {style}: the shift point was crossed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pink_has_the_light_it_is_asked_for_and_keeps_its_hue() {
        for light in [0.1, 0.214, 0.274] {
            let c = red_pink(light);
            assert!((c.luminance() - light).abs() < 1e-4, "{light}: {}", c.luminance());
            // Between GT7's red and white: red leads, and blue stays over green.
            assert!(c.r > c.b && c.b > c.g && c.r <= 1.0, "{light}: {c:?}");
        }
    }
}
