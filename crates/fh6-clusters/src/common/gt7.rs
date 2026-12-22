//! What Gran Turismo 7's dashes share (`Gt7CockpitPro`, `Gt7HoodPro`).
use fh6_kit::Color;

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
