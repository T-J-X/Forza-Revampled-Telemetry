//! GT7's thin-ring pictograms as data: each is a list of primitives on a 24-unit grid round its
//! centre (board r5.1), drawn with kit shapes at any size, so they stay sharp and take the
//! palette's colours. No text in the lamps: GT7's telltales are icons.
use super::geom::arc;
use fh6_kit::{vec2, Color, Painter, Shape, Vec2};

/// One stroke or fill of a pictogram, in grid units; angles are degrees clockwise from 12.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Mark {
    /// A round-ended stroke through points: its width and the points.
    Line(f32, &'static [[f32; 2]]),
    /// A filled polygon.
    Fill(&'static [[f32; 2]]),
    /// A circle's outline: width, centre, radius.
    Ring(f32, [f32; 2], f32),
    /// A filled circle: centre, radius.
    Dot([f32; 2], f32),
    /// An arc: width, centre, radius, from, to.
    Arc(f32, [f32; 2], f32, f32, f32),
}
use Mark::{Arc, Dot, Fill, Line, Ring};

/// The most points one mark has (a skid mark), so a mark is scaled on the stack.
const MAX_POINTS: usize = 9;

/// The dash's pictograms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Icon {
    /// Front wheels locked: a padlock between the brake symbol's brackets.
    Lock,
    /// Handbrake on.
    Handbrake,
    /// A wheel on a kerb: a tyre over a rumble strip.
    Kerb,
    /// Driven wheels spinning: a car over its skid marks.
    Spin,
    /// The car slides: a steering wheel with its four ways.
    Slide,
    /// Fuel pump.
    Fuel,
    /// The brake pedal's bar: pads on a disc.
    Brake,
    /// The throttle pedal's bar: the butterfly in its pipe.
    Throttle,
    /// Boost: a compressor wheel in its volute.
    Turbo,
    /// Engine power: a piston on its rod.
    Piston,
}

impl Icon {
    fn marks(self) -> &'static [Mark] {
        match self {
            Icon::Lock => &[
                Arc(1.9, [0.0, 0.0], 11.0, 52.0, 128.0),
                Arc(1.9, [0.0, 0.0], 11.0, 232.0, 308.0),
                Fill(&[[-5.0, -0.6], [5.0, -0.6], [5.0, 6.6], [-5.0, 6.6]]),
                Arc(1.9, [0.0, -1.4], 3.3, 270.0, 450.0),
            ],
            Icon::Handbrake => &[
                Arc(1.9, [0.0, 0.0], 11.2, 52.0, 128.0),
                Arc(1.9, [0.0, 0.0], 11.2, 232.0, 308.0),
                Ring(1.9, [0.0, 0.0], 7.4),
                Line(2.2, &[[0.0, -4.0], [0.0, 0.9]]),
                Dot([0.0, 4.2], 1.35),
            ],
            Icon::Kerb => &[
                Ring(2.4, [0.0, -3.6], 5.6),
                Dot([0.0, -3.6], 1.5),
                Line(
                    2.0,
                    &[
                        [-10.5, 8.6],
                        [-7.0, 4.8],
                        [-3.5, 8.6],
                        [0.0, 4.8],
                        [3.5, 8.6],
                        [7.0, 4.8],
                        [10.5, 8.6],
                    ],
                ),
            ],
            Icon::Spin => &[
                Fill(&[
                    [-7.8, 1.6],
                    [-7.8, -2.6],
                    [-6.6, -4.0],
                    [6.6, -4.0],
                    [7.8, -2.6],
                    [7.8, 1.6],
                ]),
                Line(1.7, &[[-5.7, -3.6], [-4.1, -8.8], [4.1, -8.8], [5.7, -3.6]]),
                Fill(&[[-7.2, 1.2], [-4.2, 1.2], [-4.2, 3.2], [-7.2, 3.2]]),
                Fill(&[[4.2, 1.2], [7.2, 1.2], [7.2, 3.2], [4.2, 3.2]]),
                // The skid marks: one S each.
                Line(
                    1.7,
                    &[
                        [-5.70, 5.6],
                        [-4.50, 6.4],
                        [-4.00, 7.2],
                        [-4.50, 8.0],
                        [-5.70, 8.8],
                        [-6.90, 9.6],
                        [-7.40, 10.4],
                        [-6.90, 11.2],
                        [-5.70, 12.0],
                    ],
                ),
                Line(
                    1.7,
                    &[
                        [5.70, 5.6],
                        [6.90, 6.4],
                        [7.40, 7.2],
                        [6.90, 8.0],
                        [5.70, 8.8],
                        [4.50, 9.6],
                        [4.00, 10.4],
                        [4.50, 11.2],
                        [5.70, 12.0],
                    ],
                ),
            ],
            Icon::Slide => &[
                Ring(2.1, [0.0, 0.0], 7.2),
                Dot([0.0, 0.0], 2.2),
                Line(2.1, &[[-7.0, 0.0], [7.0, 0.0]]),
                Line(2.1, &[[0.0, 0.0], [0.0, 7.0]]),
                Line(2.0, &[[0.0, -9.4], [0.0, -12.0]]),
                Line(2.0, &[[0.0, 9.4], [0.0, 12.0]]),
                Line(2.0, &[[-9.4, 0.0], [-12.0, 0.0]]),
                Line(2.0, &[[9.4, 0.0], [12.0, 0.0]]),
            ],
            Icon::Fuel => &[
                Line(1.9, &[[-6.2, 8.2], [-6.2, -8.2], [2.2, -8.2], [2.2, 8.2]]),
                Line(2.1, &[[-8.0, 8.6], [4.0, 8.6]]),
                Fill(&[[-4.1, -5.9], [0.1, -5.9], [0.1, -1.4], [-4.1, -1.4]]),
                Line(
                    1.8,
                    &[[2.2, 0.4], [5.2, 0.4], [5.2, 5.4], [8.2, 5.4], [8.2, -3.4], [4.8, -7.0]],
                ),
            ],
            Icon::Brake => &[
                Arc(1.9, [0.0, 0.0], 10.4, 52.0, 128.0),
                Arc(1.9, [0.0, 0.0], 10.4, 232.0, 308.0),
                Ring(1.7, [0.0, 0.0], 6.9),
                Fill(&[[-4.9, -2.3], [-1.2, 0.0], [-4.9, 2.3]]),
                Fill(&[[4.9, -2.3], [1.2, 0.0], [4.9, 2.3]]),
            ],
            Icon::Throttle => &[
                Arc(1.8, [-15.6, 0.0], 8.6, 52.0, 128.0),
                Arc(1.8, [15.6, 0.0], 8.6, 232.0, 308.0),
                Line(1.9, &[[-4.4, -5.4], [4.4, 5.4]]),
                Dot([0.0, 0.0], 2.2),
            ],
            Icon::Turbo => &[
                Arc(1.5, [0.0, 0.0], 9.0, 14.0, 316.0),
                Line(1.5, &[[2.2, -8.8], [12.4, -8.8]]),
                Line(1.5, &[[7.2, -5.2], [12.4, -5.2]]),
                Dot([0.0, 0.0], 1.7),
                Line(1.3, &[[0.0, -2.4], [1.321, -3.987], [2.406, -5.387]]),
                Line(1.3, &[[2.078, -1.2], [4.113, -0.85], [5.869, -0.61]]),
                Line(1.3, &[[2.078, 1.2], [2.792, 3.138], [3.463, 4.777]]),
                Line(1.3, &[[0.0, 2.4], [-1.321, 3.987], [-2.406, 5.387]]),
                Line(1.3, &[[-2.078, 1.2], [-4.113, 0.85], [-5.869, 0.61]]),
                Line(1.3, &[[-2.078, -1.2], [-2.792, -3.138], [-3.463, -4.777]]),
            ],
            Icon::Piston => &[
                Fill(&[[-6.4, -9.4], [6.4, -9.4], [6.4, -7.6], [-6.4, -7.6]]),
                Fill(&[[-6.4, -6.4], [6.4, -6.4], [6.4, -4.8], [-6.4, -4.8]]),
                Line(
                    1.6,
                    &[
                        [-5.6, -3.2],
                        [-5.6, 1.4],
                        [-2.6, 1.4],
                        [-2.6, -0.6],
                        [2.6, -0.6],
                        [2.6, 1.4],
                        [5.6, 1.4],
                        [5.6, -3.2],
                    ],
                ),
                Line(2.0, &[[0.0, -0.2], [0.0, 5.2]]),
                Ring(1.8, [0.0, 8.0], 2.5),
            ],
        }
    }

    /// Draws the pictogram round `c` at `s` px per grid unit in `ink`.
    pub fn draw(self, p: &mut Painter<'_>, c: Vec2, s: f32, ink: Color) {
        let at = |q: [f32; 2]| c + vec2(q[0], q[1]) * s;
        for mark in self.marks() {
            match *mark {
                Line(w, pts) => {
                    let (buf, n) = scaled(pts, at);
                    p.fill(
                        &Shape::Polyline {
                            points: &buf[..n],
                            width: w * s,
                            closed: false,
                        },
                        ink,
                    );
                }
                Fill(pts) => {
                    let (buf, n) = scaled(pts, at);
                    p.fill(&Shape::Polygon { points: &buf[..n] }, ink);
                }
                Ring(w, o, r) => p.fill(&Shape::ring(at(o), r * s, w * s), ink),
                Dot(o, r) => p.fill(&Shape::circle(at(o), r * s), ink),
                Arc(w, o, r, from, to) => p.fill(&arc(at(o), r * s, w * s, from, to), ink),
            }
        }
    }
}

/// A mark's points placed on the dash, on the stack.
fn scaled(pts: &[[f32; 2]], at: impl Fn([f32; 2]) -> Vec2) -> ([Vec2; MAX_POINTS], usize) {
    let mut buf = [Vec2::ZERO; MAX_POINTS];
    let n = pts.len().min(MAX_POINTS);
    for (b, q) in buf.iter_mut().zip(pts) {
        *b = at(*q);
    }
    (buf, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Icon; 10] = [
        Icon::Lock,
        Icon::Handbrake,
        Icon::Kerb,
        Icon::Spin,
        Icon::Slide,
        Icon::Fuel,
        Icon::Brake,
        Icon::Throttle,
        Icon::Turbo,
        Icon::Piston,
    ];

    #[test]
    fn every_pictogram_fits_its_grid_and_its_point_buffer() {
        for icon in ALL {
            assert!(!icon.marks().is_empty());
            for mark in icon.marks() {
                let pts: &[[f32; 2]] = match mark {
                    Line(_, pts) | Fill(pts) => pts,
                    _ => &[],
                };
                assert!(pts.len() <= MAX_POINTS, "{icon:?}: a mark of {} points", pts.len());
                for q in pts {
                    assert!(q[0].abs() <= 12.5 && q[1].abs() <= 12.5, "{icon:?}: {q:?}");
                }
            }
        }
    }
}
