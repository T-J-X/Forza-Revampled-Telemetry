//! The obsidian: a polished black face, slightly domed, whose edges were struck like a flint. Each
//! blow leaves a shell: deepest at the edge, ending on a crisp line, with ripples round the point
//! of impact and fine lines running out from it. Also the grid that cuts any such surface to its
//! outline ([`cast`]).
//!
//! Local 4K px, y down, heights towards the viewer.
use crate::hero::geom::Mesh;
use crate::img::Img;
use crate::procedural::{fbm, pnoise, Rng};
use std::collections::HashMap;
use std::f64::consts::{SQRT_2, TAU};

/// The rail's axis: the face starts under it.
pub(super) const RAIL_Y: f64 = -256.0;
/// The face is level from this line down and falls away towards the rail, on this radius.
pub(super) const LEVEL_Y: f64 = 36.0;
pub(super) const FALL_R: f64 = 980.0;
/// How strong a shell's fine radial lines are (px).
const LINES: f64 = 0.16;
/// The clean edge's rolled lip (px).
const ROLL: f64 = 1.8;
/// The flakes of crushed glass: how far apart (px), and how steeply they lean.
const FLAKE: f64 = 5.2;
const LEAN: f64 = 0.46;

/// Height of the crushed glass over the shell it lies in: flat flakes, each leaning its own way.
fn flakes(x: f64, y: f64) -> f64 {
    let (i, j) = ((x / FLAKE).floor(), (y / FLAKE).floor());
    let mut nearest = (f64::MAX, 0.0);
    for (di, dj) in (0..9).map(|k| (f64::from(k % 3 - 1), f64::from(k / 3 - 1))) {
        let (ci, cj) = (i + di, j + dj);
        let seed = (ci as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (cj as i64 as u64).rotate_left(32);
        let mut rng = Rng::new(seed);
        let mut pick = || f64::from(rng.f32());
        let (dx, dy) = (x - (ci + pick()) * FLAKE, y - (cj + pick()) * FLAKE);
        let far = dx.hypot(dy);
        if far < nearest.0 {
            let lean = [pick() * 2.0 - 1.0, pick() * 2.0 - 1.0];
            nearest = (far, LEAN * (lean[0] * dx + lean[1] * dy) + 0.5 * pick());
        }
    }
    nearest.1
}

/// The bands lava froze in as it flowed: a tile of thin layers, gently folded, that fade in and out
/// along their length. They run 18 degrees off level, three down for one across, so they meet
/// themselves at the tile's edges.
pub(super) fn flow_bands(size: usize) -> Img {
    /// Layers per tile along the fold: how many, and how much of the pattern.
    const LAYERS: [(i64, f32); 3] = [(40, 0.50), (97, 0.34), (230, 0.20)];
    Img::from_fn(size, size, 1, |x, y| {
        let (u, v) = (x as f32 / size as f32, y as f32 / size as f32);
        let fold = 0.16 * fbm(u, v, 2, 3, 0.5, 580_003) + 0.03 * fbm(u, v, 7, 2, 0.5, 580_004);
        let along = (3.0 * v + u + fold).rem_euclid(1.0);
        let layers: f32 = LAYERS
            .iter()
            .map(|&(n, share)| share * pnoise(along * n as f32, 0.37, n, 580_005 + n as u64))
            .sum();
        let strong = (0.55 + 0.9 * fbm(u, v, 3, 2, 0.5, 580_006)).clamp(0.1, 1.0);
        let cloud = 0.16 * fbm(u, v, 2, 3, 0.5, 580_007);
        [(0.42 + layers * strong + cloud).clamp(0.0, 1.0); 4]
    })
}

/// Knots of a curve: `[position, value]`, linear between them and level outside.
type Knots = &'static [[f64; 2]];

fn along(k: Knots, x: f64) -> f64 {
    let Some(i) = k.iter().position(|p| x < p[0]) else {
        return k.last().map_or(0.0, |p| p[1]);
    };
    if i == 0 {
        return k[0][1];
    }
    let (a, b) = (k[i - 1], k[i]);
    a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
}

pub(super) fn ease(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The face's own height, before anything broke.
pub(super) fn crown(y: f64) -> f64 {
    let a = (LEVEL_Y - y).max(0.0);
    -a * a / (2.0 * FALL_R)
}

/// One shell. `at`: where along the edge it was struck.
#[derive(Debug)]
struct Shell {
    at: f64,
    half: f64,
    run: f64,
    deep: f64,
    ripple: f64,
    wave: f64,
    lean: f64,
    rise: f64,
}

/// The shells along one straight edge, `u` along it and `v` in from it.
#[derive(Debug)]
struct Edge {
    shells: Vec<Shell>,
    /// The first of the small shells that crush the lip on top of the large ones.
    lip: usize,
    reach: f64,
    /// What each shell takes out of the outline: position, half width, depth.
    nicks: Vec<[f64; 3]>,
    lines: Vec<f64>,
    /// The shells near each [`BUCKET`] of the edge.
    near: Vec<Vec<usize>>,
}

const BUCKET: f64 = 24.0;
const MARGIN: f64 = 48.0;

impl Edge {
    /// `reach(u)`: how far in the shells may run there, so the break comes and goes and never
    /// draws a frame.
    fn new(len: f64, seed: u64, reach: impl Fn(f64) -> f64) -> Self {
        let mut rng = Rng::new(seed);
        let mut pick = move |a: f64, b: f64| a + (b - a) * f64::from(rng.f32());
        let reach = |u: f64| reach(u.clamp(0.0, len));
        let mut shells = Vec::new();
        for (runs, aspect, keep, step, ripple, wave) in [
            ([0.60, 1.0], [1.6, 3.0], 1.0, 0.66, 0.10, 8.0),
            ([0.28, 0.62], [1.3, 2.4], 0.6, 0.95, 0.05, 5.0),
        ] {
            let mut u = -30.0;
            while u < len + 30.0 {
                let run = reach(u) * pick(runs[0], runs[1]);
                let w = (run * pick(aspect[0], aspect[1])).max(4.0);
                if pick(0.0, 1.0) < keep && run > 2.5 {
                    let at = u + w * 0.5 + pick(-0.1, 0.1) * w;
                    shells.push(shell(&mut pick, at, w, run, 0.30 * run + 3.0, ripple, wave));
                }
                u += w * step * pick(0.8, 1.2);
            }
        }
        let lip = shells.len();
        for (width, runs, deep, keep, step) in [
            ([9.0_f64, 64.0_f64], [6.0, 24.0], [2.0, 8.0], 0.62, 0.85),
            ([3.0, 22.0], [2.0, 10.0], [1.5, 6.0], 0.8, 0.75),
        ] {
            let mut u = -width[1] * 0.5;
            while u < len + width[1] * 0.5 {
                let w = pick(width[0].ln(), width[1].ln()).exp();
                let k = 0.16 + 0.84 * (reach(u) / 44.0).min(1.0);
                if pick(0.0, 1.0) < keep && w * k > 2.0 {
                    let (run, d) = (pick(runs[0], runs[1]) * k, pick(deep[0], deep[1]) * k);
                    shells.push(shell(&mut pick, u + w * 0.5, w * k, run, d, 0.0, 3.0));
                }
                u += w * k * step * pick(0.8, 1.2);
            }
        }
        let reach = shells.iter().map(|s| s.run).fold(0.0, f64::max) + 4.0;
        let nicks = shells
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let share = if i < lip { pick(0.05, 0.22) } else { pick(0.1, 0.5) };
                [s.at, s.half * 0.95, s.deep * share]
            })
            .collect();
        let raw: Vec<f64> = (0..4096).map(|_| pick(-1.0, 1.0)).collect();
        let lines = (0..raw.len())
            .map(|i| {
                let k = [0.1, 0.2, 0.4, 0.2, 0.1];
                let n = raw.len();
                (0..5).map(|j| k[j] * raw[(i + n + j - 2) % n]).sum::<f64>() / 0.8
            })
            .collect();
        let mut near = vec![Vec::new(); ((len + 2.0 * MARGIN) / BUCKET).ceil() as usize + 1];
        let last = near.len() - 1;
        for (i, s) in shells.iter().enumerate() {
            let m = s.half + s.lean.abs() * s.run;
            let b = |u: f64| (((u + MARGIN) / BUCKET).max(0.0) as usize).min(last);
            for n in &mut near[b(s.at - m)..=b(s.at + m)] {
                n.push(i);
            }
        }
        Self {
            shells,
            lip,
            reach,
            nicks,
            lines,
            near,
        }
    }

    /// The broken surface under the face at `(u, v)`: the deepest shell with its lines, and the
    /// crushed lip.
    fn depth(&self, u: f64, v: f64) -> f64 {
        if v <= -8.0 || v >= self.reach {
            return 0.0;
        }
        let v = v.max(0.0);
        let (mut deepest, mut line, mut lip) = (0.0_f64, 0.0, 0.0_f64);
        for &i in &self.near[self.bucket(u)] {
            let s = &self.shells[i];
            let off = u - s.at - s.lean * v;
            let t = v / s.run;
            let e = 1.0 - t.powf(1.7) - (off / s.half).powi(2);
            if e <= 0.0 {
                continue;
            }
            let strike = off.hypot(v + 4.0);
            let ripple = s.ripple * (TAU * strike / (s.wave * (1.0 + strike / 80.0))).sin();
            let z = -s.deep * e.powf(s.rise) * (1.0 - 0.25 * t) + ripple * (e * 2.5).min(1.0);
            if i >= self.lip {
                lip = lip.min(z);
            } else if z < deepest {
                deepest = z;
                line = 0.0;
                if s.run >= 16.0 {
                    let q = v + 0.35 * s.run;
                    let k = (off.atan2(q) * s.run * 1.35 + i as f64 * 37.0).floor() as i64;
                    line = self.lines[k.rem_euclid(4096) as usize]
                        * (1.0 - e * 2.1).clamp(0.0, 1.0)
                        * (e * 8.0).min(1.0)
                        * (off.hypot(q) / 12.0).min(1.0);
                }
            }
        }
        deepest + LINES * line + lip
    }

    fn bucket(&self, u: f64) -> usize {
        (((u + MARGIN) / BUCKET).max(0.0) as usize).min(self.near.len() - 1)
    }

    /// True where a blow crushed the glass instead of cleaving it: a patch at the point of impact
    /// of each shell on the lip.
    fn crushed(&self, u: f64, v: f64) -> bool {
        let d = v - self.nick(u);
        self.near[self.bucket(u)].iter().any(|&i| {
            let s = &self.shells[i];
            let deep = s.run * 0.42;
            i >= self.lip && s.run > 4.5 && ((u - s.at) / (s.half * 0.7)).powi(2) + (d / deep).powi(2) < 1.0
        })
    }

    /// How far the break has eaten into the outline at `u`.
    fn nick(&self, u: f64) -> f64 {
        self.near[self.bucket(u)]
            .iter()
            .map(|&i| self.nicks[i])
            .map(|[at, half, d]| d * (1.0 - ((u - at) / half).powi(2)))
            .fold(0.0, f64::max)
    }
}

fn shell(
    pick: &mut impl FnMut(f64, f64) -> f64,
    at: f64,
    w: f64,
    run: f64,
    deep: f64,
    ripple: f64,
    wave: f64,
) -> Shell {
    Shell {
        at,
        half: w * pick(0.56, 0.80),
        run,
        deep,
        ripple: ripple * pick(0.6, 1.4),
        wave: wave * pick(0.8, 1.25),
        lean: pick(-0.45, 0.45),
        rise: pick(0.8, 1.5),
    }
}

/// One edge of a slab: how far in its line runs, and how far the shells reach from it, along x
/// (the foot) or y (the sides).
#[derive(Debug, Clone, Copy)]
pub(super) struct Break {
    pub line: Knots,
    pub reach: Knots,
}

/// A piece of the stone, from the rail down to `foot`.
#[derive(Debug)]
pub(super) struct Slab {
    pub x0: f64,
    pub x1: f64,
    pub foot: f64,
    /// What the lower corners lost (px).
    corners: [f64; 2],
    lines: [Knots; 3],
    edges: [Edge; 3],
}

impl Slab {
    /// `breaks`: foot, left, right.
    pub(super) fn new(x: [f64; 2], foot: f64, breaks: [Break; 3], corners: [f64; 2], seed: u64) -> Self {
        let [x0, x1] = x;
        let [b, l, r] = breaks;
        Self {
            x0,
            x1,
            foot,
            corners,
            lines: [b.line, l.line, r.line],
            edges: [
                Edge::new(x1 - x0, seed, |u| along(b.reach, u + x0)),
                Edge::new(foot - RAIL_Y, seed + 1, |v| along(l.reach, foot - v)),
                Edge::new(foot - RAIL_Y, seed + 12, |v| along(r.reach, foot - v)),
            ],
        }
    }

    /// `(along, in from)` each edge.
    fn edge_coords(&self, x: f64, y: f64) -> [[f64; 2]; 3] {
        let up = self.foot - y;
        [
            [x - self.x0, up - along(self.lines[0], x)],
            [up, x - self.x0 - along(self.lines[1], y)],
            [up, self.x1 - x - along(self.lines[2], y)],
        ]
    }

    /// Px to the broken outline, positive inside.
    pub(super) fn outline(&self, x: f64, y: f64) -> f64 {
        let [b, l, r] = self.edge_coords(x, y);
        [b, l, r]
            .iter()
            .zip(&self.edges)
            .map(|(p, e)| p[1] - e.nick(p[0]))
            .fold(y - RAIL_Y + 4.0, f64::min)
            .min((l[1] + b[1] - self.corners[0]) / SQRT_2)
            .min((r[1] + b[1] - self.corners[1]) / SQRT_2)
    }

    /// True on the crushed glass along the break.
    pub(super) fn crushed(&self, x: f64, y: f64) -> bool {
        self.edge_coords(x, y)
            .iter()
            .zip(&self.edges)
            .any(|(p, e)| e.crushed(p[0], p[1]))
    }

    pub(super) fn height(&self, x: f64, y: f64) -> f64 {
        let q = (1.0 - self.outline(x, y) / ROLL).clamp(0.0, 1.0);
        let broken = self
            .edge_coords(x, y)
            .iter()
            .zip(&self.edges)
            .map(|(p, e)| e.depth(p[0], p[1]))
            .fold(0.0, f64::min);
        let grit = if self.crushed(x, y) { flakes(x, y) } else { 0.0 };
        crown(y) + broken + grit - ROLL * (1.0 - (1.0 - 0.97 * q * q).sqrt())
    }
}

/// The cockpit's monolith: broken at the lower left and the upper right, a clean edge with a few
/// nicks elsewhere.
pub(super) fn cockpit() -> Vec<Slab> {
    let foot = Break {
        line: &[
            [-700.0, 8.0],
            [-420.0, 2.0],
            [-180.0, 7.0],
            [60.0, 0.0],
            [420.0, 5.0],
            [560.0, 0.0],
            [700.0, 9.0],
        ],
        // The shells end under the rev bar's numerals (their feet stand at 194).
        reach: &[
            [-700.0, 40.0],
            [-660.0, 32.0],
            [-450.0, 38.0],
            [-290.0, 28.0],
            [-200.0, 5.0],
            [40.0, 4.0],
            [70.0, 20.0],
            [130.0, 22.0],
            [170.0, 4.0],
            [470.0, 5.0],
            [560.0, 26.0],
            [670.0, 34.0],
            [700.0, 42.0],
        ],
    };
    let left = Break {
        line: &[
            [-256.0, 52.0],
            [-218.0, 50.0],
            [-190.0, 26.0],
            [-150.0, 9.0],
            [-60.0, 8.0],
            [90.0, 0.0],
            [238.0, 10.0],
        ],
        reach: &[
            [-256.0, 24.0],
            [-196.0, 22.0],
            [-168.0, 8.0],
            [-70.0, 5.0],
            [-40.0, 16.0],
            [20.0, 18.0],
            [60.0, 6.0],
            [110.0, 8.0],
            [198.0, 12.0],
            [238.0, 26.0],
        ],
    };
    let right = Break {
        line: &[
            [-256.0, 52.0],
            [-216.0, 46.0],
            [-200.0, 25.0],
            [-178.0, 13.0],
            [-120.0, 2.0],
            [60.0, 7.0],
            [238.0, 2.0],
        ],
        reach: &[
            [-256.0, 18.0],
            [-192.0, 18.0],
            [-160.0, 30.0],
            [-120.0, 44.0],
            [-60.0, 34.0],
            [-20.0, 6.0],
            [90.0, 5.0],
            [130.0, 16.0],
            [196.0, 14.0],
            [238.0, 36.0],
        ],
    };
    vec![Slab::new([-700.0, 700.0], 238.0, [foot, left, right], [26.0, 26.0], 11)]
}

/// The hood's: the same stone, wider and lower, broken twice so that the road shows through both
/// cracks, whose two sides still match. In the cockpit's coordinates (the rail at [`RAIL_Y`]).
pub(super) fn hood() -> Vec<Slab> {
    let centre = [
        Break {
            line: &[[-461.0, 4.0], [-250.0, 0.0], [40.0, 6.0], [300.0, 1.0], [461.0, 8.0]],
            reach: &[
                [-461.0, 26.0],
                [-440.0, 18.0],
                [-330.0, 22.0],
                [-250.0, 5.0],
                [120.0, 4.0],
                [170.0, 14.0],
                [230.0, 5.0],
                [330.0, 6.0],
                [436.0, 15.0],
                [461.0, 26.0],
            ],
        },
        Break {
            line: &[[-256.0, 18.0], [-150.0, 2.0], [-60.0, 14.0], [20.0, 1.0], [97.0, 12.0]],
            reach: &[
                [-256.0, 6.0],
                [-170.0, 6.0],
                [-140.0, 20.0],
                [-80.0, 18.0],
                [-50.0, 5.0],
                [20.0, 6.0],
                [72.0, 14.0],
                [97.0, 36.0],
            ],
        },
        Break {
            line: &[[-256.0, 1.0], [-170.0, 15.0], [-40.0, 4.0], [40.0, 17.0], [97.0, 5.0]],
            reach: &[
                [-256.0, 20.0],
                [-190.0, 18.0],
                [-150.0, 5.0],
                [-20.0, 4.0],
                [20.0, 14.0],
                [72.0, 13.0],
                [97.0, 20.0],
            ],
        },
    ];
    let left = [
        Break {
            line: &[[-878.0, 10.0], [-700.0, 0.0], [-560.0, 5.0], [-465.0, 1.0]],
            reach: &[
                [-878.0, 44.0],
                [-840.0, 34.0],
                [-690.0, 32.0],
                [-640.0, 6.0],
                [-540.0, 5.0],
                [-465.0, 24.0],
            ],
        },
        Break {
            line: &[
                [-256.0, 48.0],
                [-218.0, 46.0],
                [-190.0, 24.0],
                [-150.0, 8.0],
                [-90.0, 8.0],
                [61.0, 0.0],
            ],
            reach: &[
                [-256.0, 22.0],
                [-196.0, 18.0],
                [-168.0, 6.0],
                [-120.0, 5.0],
                [-80.0, 20.0],
                [-20.0, 30.0],
                [61.0, 46.0],
            ],
        },
        Break {
            line: &[[-256.0, 0.0], [-150.0, 16.0], [-60.0, 4.0], [20.0, 17.0], [97.0, 6.0]],
            reach: &[[-256.0, 5.0], [-90.0, 5.0], [-60.0, 16.0], [-10.0, 14.0], [61.0, 20.0]],
        },
    ];
    let right = [
        Break {
            line: &[[465.0, 0.0], [620.0, 6.0], [760.0, 0.0], [878.0, 9.0]],
            reach: &[[465.0, 20.0], [520.0, 5.0], [660.0, 5.0], [720.0, 34.0], [878.0, 50.0]],
        },
        Break {
            line: &[[-256.0, 17.0], [-170.0, 3.0], [-40.0, 14.0], [40.0, 1.0], [97.0, 13.0]],
            reach: &[[-256.0, 5.0], [-200.0, 14.0], [-140.0, 5.0], [0.0, 5.0], [61.0, 20.0]],
        },
        Break {
            line: &[
                [-256.0, 48.0],
                [-218.0, 46.0],
                [-180.0, 18.0],
                [-130.0, 2.0],
                [61.0, 6.0],
            ],
            reach: &[
                [-256.0, 26.0],
                [-180.0, 30.0],
                [-130.0, 32.0],
                [-80.0, 8.0],
                [-30.0, 8.0],
                [61.0, 40.0],
            ],
        },
    ];
    vec![
        Slab::new([-461.0, 461.0], 97.0, centre, [30.0, 16.0], 31),
        Slab::new([-878.0, -465.0], 61.0, left, [40.0, 12.0], 52),
        Slab::new([465.0, 878.0], 61.0, right, [12.0, 36.0], 73),
    ]
}

/// The compact box's: 1188 px of the same stone, struck at the lower left, the upper right and the
/// lower right. Its lower corners stay inside the box's 80 px radius.
pub(super) fn compact() -> Vec<Slab> {
    let foot = Break {
        line: &[[-594.0, 6.0], [-300.0, 1.0], [0.0, 5.0], [300.0, 0.0], [594.0, 7.0]],
        reach: &[
            [-594.0, 30.0],
            [-560.0, 26.0],
            [-540.0, 19.0],
            [-400.0, 20.0],
            [-300.0, 12.0],
            [-240.0, 5.0],
            [250.0, 4.0],
            [330.0, 12.0],
            [420.0, 14.0],
            [540.0, 18.0],
            [594.0, 30.0],
        ],
    };
    let left = Break {
        line: &[
            [-256.0, 48.0],
            [-218.0, 46.0],
            [-188.0, 22.0],
            [-146.0, 7.0],
            [-40.0, 7.0],
            [120.0, 0.0],
            [222.0, 8.0],
        ],
        reach: &[
            [-256.0, 22.0],
            [-190.0, 20.0],
            [-160.0, 7.0],
            [-60.0, 5.0],
            [-30.0, 14.0],
            [30.0, 16.0],
            [70.0, 6.0],
            [130.0, 8.0],
            [222.0, 22.0],
        ],
    };
    let right = Break {
        line: &[
            [-256.0, 48.0],
            [-218.0, 46.0],
            [-180.0, 18.0],
            [-120.0, 2.0],
            [60.0, 6.0],
            [222.0, 2.0],
        ],
        reach: &[
            [-256.0, 28.0],
            [-180.0, 32.0],
            [-130.0, 42.0],
            [-60.0, 30.0],
            [-20.0, 6.0],
            [90.0, 5.0],
            [130.0, 10.0],
            [222.0, 26.0],
        ],
    };
    vec![Slab::new([-594.0, 594.0], 222.0, [foot, left, right], [56.0, 56.0], 94)]
}

/// Grid lines from `a` to `b`: `fine` apart inside `bands`, `coarse` elsewhere.
pub(super) fn grid(a: f64, b: f64, fine: f64, coarse: f64, bands: &[[f64; 2]]) -> Vec<f64> {
    let mut v = vec![a];
    let mut x = a;
    while x < b - 1e-9 {
        let near = bands.iter().any(|k| k[0] <= x && x < k[1]);
        x = (x + if near { fine } else { coarse }).min(b);
        v.push(x);
    }
    v
}

/// The part of a height field where `field` (px to the border, positive inside) is positive, cut
/// clean along the border. `height` and `slot` get that distance too. With a `floor`, walls go
/// down to it from the border (slot 2).
pub(super) fn cast(
    xs: &[f64],
    ys: &[f64],
    floor: Option<f64>,
    field: &dyn Fn(f64, f64) -> f64,
    height: &dyn Fn(f64, f64, f64) -> f64,
    slot: &dyn Fn(f64, f64, f64) -> u8,
) -> Mesh {
    let nx = xs.len();
    let d: Vec<f64> = ys.iter().flat_map(|&y| xs.iter().map(move |&x| field(x, y))).collect();
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let put = |m: &mut Mesh, x: f64, y: f64, z: f64| {
        m.verts.push([x as f32, y as f32, z as f32]);
        (m.verts.len() - 1) as u32
    };
    // A vertex is a grid corner (a, a) or where the border crosses the grid edge (a, b).
    let mut index: HashMap<(usize, usize), u32> = HashMap::new();
    // A wall has its own top vertices, so smooth shading never smears the border.
    let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
    for j in 0..ys.len() - 1 {
        for i in 0..nx - 1 {
            // Counter-clockwise as seen on the screen.
            let c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            if c.iter().all(|&(a, b)| d[b * nx + a] <= 0.0) {
                continue;
            }
            let mut poly: Vec<(u32, bool)> = Vec::with_capacity(5);
            for k in 0..4 {
                let ((pa, pb), (qa, qb)) = (c[k], c[(k + 1) % 4]);
                let (ip, iq) = (pb * nx + pa, qb * nx + qa);
                let (dp, dq) = (d[ip], d[iq]);
                let (p, q) = ([xs[pa], ys[pb]], [xs[qa], ys[qb]]);
                if dp > 0.0 {
                    let v = *index
                        .entry((ip, ip))
                        .or_insert_with(|| put(&mut m, p[0], p[1], height(p[0], p[1], dp)));
                    poly.push((v, false));
                }
                if (dp > 0.0) != (dq > 0.0) {
                    let t = dp / (dp - dq);
                    let (x, y) = (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t);
                    let v = *index
                        .entry((ip.min(iq), ip.max(iq)))
                        .or_insert_with(|| put(&mut m, x, y, height(x, y, 0.0)));
                    poly.push((v, true));
                }
            }
            if poly.len() < 3 {
                continue;
            }
            let (x, y) = ((xs[i] + xs[i + 1]) * 0.5, (ys[j] + ys[j + 1]) * 0.5);
            m.faces.push(poly.iter().map(|v| v.0).collect());
            m.mats.push(slot(x, y, field(x, y).max(0.0)));
            let Some(floor) = floor else { continue };
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if a.1 && b.1 {
                    let mut down = |v: u32| {
                        *walls.entry(v).or_insert_with(|| {
                            let [x, y, z] = m.verts[v as usize].map(f64::from);
                            [put(&mut m, x, y, z), put(&mut m, x, y, floor)]
                        })
                    };
                    let ([ta, fa], [tb, fb]) = (down(a.0), down(b.0));
                    m.faces.push(vec![fa, fb, tb, ta]);
                    m.mats.push(2);
                }
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flow_bands_meet_themselves_and_use_their_range() {
        let n = 256;
        let t = flow_bands(n);
        // A step over the tile's edge is no larger than the steps inside it.
        let step = |a: (usize, usize), b: (usize, usize)| (t.get(a.0, a.1, 0) - t.get(b.0, b.1, 0)).abs();
        let (mut edge, mut inside) = (0.0_f32, 0.0_f32);
        for i in 0..n {
            edge = edge.max(step((i, n - 1), (i, 0))).max(step((n - 1, i), (0, i)));
            for j in 1..n {
                inside = inside.max(step((i, j - 1), (i, j))).max(step((j - 1, i), (j, i)));
            }
        }
        assert!(edge <= inside, "{edge} over the edge, {inside} inside");
        let mean = t.data.iter().sum::<f32>() / t.data.len() as f32;
        let (lo, hi) = t
            .data
            .iter()
            .fold((1.0_f32, 0.0_f32), |(a, b), &v| (a.min(v), b.max(v)));
        assert!((0.3..0.55).contains(&mean) && lo < 0.2 && hi > 0.65, "{lo} {mean} {hi}");
    }

    #[test]
    fn the_instruments_stand_clear_of_the_break() {
        // The rev bar, the lamps and the right-hand tiles in the cockpit; the same and the tyres
        // in the hood. Every point keeps the untouched face.
        let clear = |slabs: &[Slab], x: f64, y: f64| {
            slabs
                .iter()
                .any(|s| s.outline(x, y) > 6.0 && (s.height(x, y) - crown(y)).abs() < 0.02)
        };
        let c = cockpit();
        let blocked: Vec<_> = (0..=60)
            .map(|k| -662.0 + 22.07 * f64::from(k))
            .flat_map(|x| [[x, 143.0], [x, 171.0]])
            .filter(|p| !clear(&c, p[0], p[1]))
            .collect();
        assert!(blocked.is_empty(), "bar at {blocked:?}");
        // The numerals under the bar, wherever a car's limiter puts them.
        let printed = |slabs: &[Slab], x: [i32; 2], y: [f64; 2]| {
            (x[0]..=x[1])
                .step_by(3)
                .map(f64::from)
                .flat_map(|x| y.map(|y| [x, y]))
                .filter(|p| !slabs.iter().any(|s| (s.height(p[0], p[1]) - crown(p[1])).abs() < 0.3))
                .collect::<Vec<_>>()
        };
        let blocked = printed(&c, [-660, 669], [174.0, 194.0]);
        assert!(blocked.is_empty(), "numerals at {blocked:?}");
        for y in [-170.0, -60.0, 0.0, 78.0] {
            assert!(clear(&c, -670.0, y), "lamps at {y}");
        }
        for y in [-200.0, -186.0, -120.0, -50.0, 40.0, 110.0] {
            let free = (560..=700).rev().map(f64::from).find(|&x| clear(&c, x, y));
            assert!(free.is_some_and(|x| x >= 645.0), "tiles at {y}: clear to {free:?}");
        }
        let h = hood();
        let blocked: Vec<_> = (0..=60)
            .map(|k| -422.0 + 14.07 * f64::from(k))
            .flat_map(|x| [[x, 25.0], [x, 49.0]])
            .filter(|p| !clear(&h, p[0], p[1]))
            .collect();
        assert!(blocked.is_empty(), "hood bar at {blocked:?}");
        let blocked = printed(&h, [-420, 428], [54.0, 70.0]);
        assert!(blocked.is_empty(), "hood numerals at {blocked:?}");
        let b = compact();
        let blocked: Vec<_> = (0..=60)
            .map(|k| -536.0 + 17.8 * f64::from(k))
            .flat_map(|x| [[x, 152.0], [x, 190.0]])
            // Its ends are round.
            .chain([[-551.0, 171.0], [-546.0, 184.0], [547.0, 171.0], [542.0, 184.0]])
            .filter(|p| !clear(&b, p[0], p[1]))
            .collect();
        assert!(blocked.is_empty(), "compact bar at {blocked:?}");
        assert!(clear(&b, 540.0, -139.0) && clear(&b, 540.0, 11.0) && clear(&b, -544.0, 90.0));
        for (x, y) in [
            (-838.0, 18.0),
            (-700.0, 18.0),
            (-838.0, -72.0),
            (610.0, 38.0),
            (500.0, -197.0),
            (498.0, -60.0),
            (498.0, 36.0),
        ] {
            assert!(clear(&h, x, y), "wings at {x}, {y}");
        }
    }

    #[test]
    fn the_cracks_stay_open_and_the_stone_inside_its_envelope() {
        let h = hood();
        for i in 0..80 {
            let y = -212.0 + 3.4 * f64::from(i);
            let inside = (0..60).filter(|&k| {
                let x = -492.0 + f64::from(k);
                h.iter().all(|s| s.outline(x, y) <= 0.0)
            });
            assert!(inside.count() >= 12, "the left crack closes at {y}");
        }
        for s in h.iter().chain(&cockpit()).chain(&compact()) {
            assert!(s.outline(s.x0 - 0.5, 0.0) < 0.0 && s.outline(s.x1 + 0.5, 0.0) < 0.0);
            assert!(s.outline((s.x0 + s.x1) * 0.5, s.foot + 0.5) < 0.0);
        }
    }

    #[test]
    fn a_cast_square_keeps_its_area_and_its_walls_close() {
        let g = grid(-1.3, 11.4, 0.7, 0.7, &[]);
        let square = |x: f64, y: f64| x.min(y).min(10.0 - x).min(10.0 - y);
        let m = cast(&g, &g, Some(-2.0), &square, &|_, _, _| 1.0, &|_, _, d| {
            u8::from(d > 1.0)
        });
        let area: f64 = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, &s)| s != 2)
            .map(|(f, _)| {
                let p = |k: usize| m.verts[f[k % f.len()] as usize];
                // Positive when counter-clockwise on a screen whose y points down.
                (0..f.len())
                    .map(|k| f64::from(p(k)[1] * p(k + 1)[0] - p(k)[0] * p(k + 1)[1]) * 0.5)
                    .sum::<f64>()
            })
            .sum();
        assert!((area - 100.0).abs() < 1.5, "{area}");
        let wall: usize = m.mats.iter().filter(|&&s| s == 2).count();
        assert!(wall > 50);
        assert!(m.verts.iter().all(|v| v[2] == 1.0 || v[2] == -2.0));
    }
}
