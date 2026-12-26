//! The R4 sky and the driver's elevation. Coordinates are centred on
//! the horizon. The field is confined to the bowed opening in either trim.
use super::rect;
use super::scene::raster::{snap, PITCH};
use super::scene::road::Window;
use super::scene::ElevationTrail;
use super::tube::Tube;
use fh6_kit::{vec2, Color, Gradient, Painter, Shape, Vec2};

/// The range from the board continues behind the setting sun.
/// Its fixed contour and the elevation trace share a scan pitch.
fn altitude(x: f32, lift: f32) -> f32 {
    let h = 22. + 8. * (0.03 * x).sin() + 6. * (0.052 * x).cos() + 5. * (0.004 * x).sin() + lift;
    snap(-h)
}

fn ridge<const N: usize>(trail: &ElevationTrail, edge: f32, amplitude: f32) -> [Vec2; N] {
    debug_assert_eq!(2. * edge, (N - 1) as f32 * 16.);
    let mut heights = [0.; N];
    trail.profile(&mut heights);
    std::array::from_fn(|i| {
        let x = i as f32 * 16. - edge;
        vec2(x, altitude(x, amplitude * heights[i]))
    })
}

impl Tube {
    pub fn landscape(self, p: &mut Painter<'_>, trail: &ElevationTrail, drive: f32) {
        let window = Window::new(self.hood);
        let ink = |n| self.phosphor.show(Color::rgb_u32(n)).intensity(drive);
        for lower in [false, true] {
            let end = window.end_arc(lower);
            let y = end[0].y;
            let (start, finish) = if lower { (-1., y + 1.) } else { (y - 1., 0.) };
            let field = rect(-window.edge, start, window.edge * 2., finish - start);
            let paint = || {
                if lower {
                    Gradient::linear(vec2(0., 0.), vec2(0., window.bottom))
                        .stop(0., ink(0x030106))
                        .stop(0.5, ink(0x090316))
                        .stop(1., ink(0x06030c))
                } else {
                    Gradient::linear(vec2(0., window.top), vec2(0., 0.))
                        .stop(0., ink(0x000000))
                        .stop(0.6, ink(0x07030d))
                        .stop(1., ink(0x2a0b33))
                }
            };
            p.fill(&Shape::rect(field), paint());
            p.fill(&Shape::Polygon { points: &end }, paint());
        }
        let mut mountains = |path: &[Vec2]| {
            // Work in short spans. A single 100-edge polygon over
            // the full width spends most of its time testing distant edges.
            let mut polygon = [Vec2::ZERO; 11];
            for start in (0..path.len() - 1).step_by(8) {
                let section = &path[start..=(start + 8).min(path.len() - 1)];
                let n = section.len();
                polygon[..n].copy_from_slice(section);
                polygon[n] = vec2(section[n - 1].x, 0.);
                polygon[n + 1] = vec2(section[0].x, 0.);
                p.fill(
                    &Shape::Polygon {
                        points: &polygon[..n + 2],
                    },
                    ink(0x06040d),
                );
                p.fill(
                    &Shape::Polyline {
                        points: section,
                        width: 2.,
                        closed: false,
                    },
                    ink(0x295760),
                );
            }
        };
        if self.hood {
            mountains(&ridge::<103>(trail, window.edge, 15.));
        } else {
            mountains(&ridge::<84>(trail, window.edge, 18.));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_car_crest_moves_behind_the_sun_and_off_the_left() {
        let mut trail = ElevationTrail::default();
        let flat = ridge::<84>(&trail, 664., 18.);
        let flat_hood = ridge::<103>(&trail, 816., 15.);
        for i in 0..120 {
            trail.update(22, if i == 0 { 3. } else { 0. }, i as f32 * 5.);
            let points = ridge::<84>(&trail, 664., 18.);
            let hood = ridge::<103>(&trail, 816., 15.);
            assert_eq!(points[0].x, -664.);
            assert_eq!(points[83].x, 664.);
            assert_eq!(hood[0].x, -816.);
            assert_eq!(hood[102].x, 816.);
            for p in points.iter().chain(&hood) {
                assert!(p.y < 0. && p.y >= -64. && p.y % PITCH == 0.);
            }
            if i > 0 {
                let index = (119 - i) * 84 / 120;
                assert!(points[index].y < flat[index].y);
                let index = (119 - i) * 103 / 120;
                assert!(hood[index].y < flat_hood[index].y);
            }
        }
        trail.update(22, 0., 600.);
        assert_eq!(ridge::<84>(&trail, 664., 18.), flat);
        assert_eq!(ridge::<103>(&trail, 816., 15.), flat_hood);
    }
}
