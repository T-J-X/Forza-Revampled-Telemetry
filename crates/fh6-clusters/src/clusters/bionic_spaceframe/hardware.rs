//! The printed casting: the Blender plate at three key-light azimuths
//! (`assets/clusters/bionic_spaceframe/plate_cockpit_k{0,1,2}.png`, recipe
//! `tools/asset-forge/src/recipes/bionic_spaceframe.rs`), cross-faded by the virtual light, and
//! the plain frame drawn when one of the files is missing.
use super::geom::{self as g, WindowPts};
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, BlendMode, Color, ImageId, ImagePaint, Painter, Rect, Shape, Stroke, Vec2};

/// The plate's keys (degrees, screen convention): the light at rest, then its swing to each side.
const KEYS: [f32; 3] = [-135.0, -160.0, -110.0];
/// Under this share a swing key adds nothing one can see.
const FADE_FLOOR: f32 = 1.0 / 512.0;

/// The plate, when all three keys load.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Casting {
    keys: Option<[ImageId; 3]>,
}

impl Casting {
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut key = |k: usize| {
            let dir = setup.assets?.join("clusters").join("bionic_spaceframe");
            let path = dir.join(format!("plate_cockpit_k{k}.png"));
            if !path.is_file() {
                return None;
            }
            setup
                .images
                .load_file(setup.device, setup.queue, &path, None)
                .inspect_err(|error| {
                    // The dash still draws, with the plain frame.
                    tracing::warn!(asset = %path.display(), %error, "a BionicSpaceframe asset did not load");
                })
                .ok()
        };
        let keys = match (key(0), key(1), key(2)) {
            (Some(rest), Some(left), Some(right)) => Some([rest, left, right]),
            _ => None,
        };
        Self { keys }
    }

    /// Draws the casting over `rect`, lit from `light` (radians). The keys' shares add up to one
    /// coverage, so an edge never thickens as the light swings: nothing of the dash lies under the
    /// plate, which makes adding their light exact.
    pub fn draw(&self, p: &mut Painter<'_>, rect: Rect, light: f32, windows: &[WindowPts; g::WINDOWS]) {
        let Some(keys) = self.keys else {
            return plain_frame(p, windows);
        };
        let (swing, share) = swing(light);
        p.scoped(|p| {
            p.set_opacity(1.0 - share);
            p.fill(&Shape::rect(rect), ImagePaint::new(keys[0], rect));
        });
        if share > 0.0 {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.set_opacity(share);
                p.fill(&Shape::rect(rect), ImagePaint::new(keys[swing], rect));
            });
        }
    }

    /// The rendered wells, lenses and plates are there: the live layer leaves theirs out.
    pub fn rendered(&self) -> bool {
        self.keys.is_some()
    }
}

/// The swing key that a light at `angle` (radians) leans to, and its share of the light.
fn swing(angle: f32) -> (usize, f32) {
    let off = angle.to_degrees() - KEYS[0];
    let k = if off < 0.0 { 1 } else { 2 };
    let share = off / (KEYS[k] - KEYS[0]);
    if share.is_finite() && share > FADE_FLOOR {
        (k, share.min(1.0))
    } else {
        (k, 0.0)
    }
}

/// The frame without its render: every member and part where the plate has it, in one flat dark
/// metal, so the dash reads the same.
fn plain_frame(p: &mut Painter<'_>, windows: &[WindowPts; g::WINDOWS]) {
    let metal = Color::srgb8(46, 48, 52, 255);
    let rim = Color::srgb8(78, 82, 88, 255);
    let well = Color::srgb8(8, 9, 11, 255);
    let line = Stroke::rim_px(1.0);

    let beam = Rect::from_points(vec2(-594.0, -314.0), vec2(594.0, -242.0));
    p.fill(&Shape::round_rect(beam, 12.0), metal);
    p.stroke(&Shape::round_rect(beam, 12.0), rim, line);
    for w in windows {
        p.fill(&Shape::Polygon { points: w }, well);
        p.stroke(&Shape::Polygon { points: w }, rim, line);
    }

    // The spirals of both families, out to the first crossings.
    for m in 0..8 {
        for sg in [1.0, -1.0] {
            let pts: [Vec2; 9] = core::array::from_fn(|k| g::spiral_point(m, sg, g::STEP * k as f32 / 8.0));
            p.fill(
                &Shape::Polyline {
                    points: &pts,
                    width: 13.0,
                    closed: false,
                },
                metal,
            );
        }
    }
    p.fill(&Shape::ring(Vec2::ZERO, g::HUB_R, g::HUB_W), metal);
    for c in [g::SPD, g::TIL] {
        p.stroke(
            &Shape::Polygon {
                points: &g::hexagon(c, 134.0),
            },
            metal,
            Stroke::new(14.0),
        );
    }
    for (i, pad) in g::PADS.into_iter().enumerate() {
        let body = Rect::from_center_size(pad, vec2(2.0 * (g::PAD_HALF + g::PAD_R), 2.0 * g::PAD_R));
        let strut = Shape::line(g::TYRES[i + 2], pad, 15.0);
        p.fill(&strut, metal);
        p.fill(&Shape::round_rect(body, g::PAD_R), metal);
        p.fill(&Shape::round_rect(g::plate(i), 6.0), well);
    }
    for c in g::TYRES {
        p.fill(&Shape::circle(c, g::SOCKET_R), metal);
        p.fill(&Shape::circle(c, g::SOCKET_WELL_R), well);
    }
    for c in g::LAMPS {
        let lens = Rect::from_center_size(c, g::LAMP);
        p.fill(&Shape::round_rect(lens, g::LAMP.y * 0.5), well);
        p.stroke(&Shape::round_rect(lens, g::LAMP.y * 0.5), rim, line);
    }
    p.fill(&Shape::circle(g::STROBE, 17.0), metal);
    p.fill(&Shape::circle(g::STROBE, g::STROBE_R), well);
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::deg;

    #[test]
    fn the_light_leans_to_one_key_at_a_time() {
        assert_eq!(swing(deg(-135.0)).1, 0.0);
        for (at, key, share) in [
            (-160.0, 1, 1.0),
            (-147.5, 1, 0.5),
            (-122.5, 2, 0.5),
            (-110.0, 2, 1.0),
            (-190.0, 1, 1.0),
            (-60.0, 2, 1.0),
        ] {
            let (k, s) = swing(deg(at));
            assert_eq!(k, key, "{at}°");
            assert!((s - share).abs() < 1e-4, "{at}°: {s}");
        }
        assert_eq!(swing(f32::NAN).1, 0.0);
    }
}
