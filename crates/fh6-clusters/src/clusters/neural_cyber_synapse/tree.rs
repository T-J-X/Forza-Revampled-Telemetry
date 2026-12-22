//! The dendritic tree: the r6 board's seeded generator (`grow_tree` in the board's source,
//! `D:\FH6\dashes\neural_cyber_synapse\boards\r6_src\`), ported step for step in `f64` with the
//! same xorshift64* stream, so the dash draws the tree Lead · Design passed (seed 370037).
//!
//! It runs once, when the dash is built; every frame reads the fixed arrays. The tree is
//! non-mirrored and unbalanced by design: Rall's 3/2 law sets the diameters
//! (d_parent^1.5 = d_1^1.5 + d_2^1.5), each branch point sits at its own height, and the
//! sixteen terminal fibres end on the straight bouton strip.
use fh6_kit::{vec2, Vec2};

/// The board's seed.
pub const SEED: u64 = 370_037;
/// Fibres of the tree, level by level: 1 trunk, 2, 4, 8 and 16 terminals.
pub const SEGS: usize = 31;
/// Points of every fibre.
pub const PTS: usize = 32;
/// Oblique twigs (short blind side branches).
pub const TWIGS: usize = 7;
/// Room for the spines (the board's seed grows 37).
pub const MAX_SPINES: usize = 64;
/// Terminal fibres, one per bouton.
pub const BOUTONS: usize = 16;
/// Points of the trunk's flare into the soma.
pub const FLARE_PTS: usize = 18;
/// The first terminal fibre's index (level 5).
pub const FIRST_TERMINAL: usize = 15;

/// The board's 4K screen coordinates of the cockpit anchor; the arrays are local to it.
const ANCHOR: [f64; 2] = [1920.0, 1835.0];
const CX: f64 = 1920.0;
const SOMA_Y: f64 = 1890.0;
const SOMA_R: f64 = 130.0;
const SOMA_TOP: f64 = SOMA_Y - SOMA_R;
const NECK_Y: f64 = 1558.0;
/// Spacing of the bouton strip (4K px).
pub const BOUTON_PITCH: f32 = 84.667;
/// The range of the wobble's phases: the board's own 6.283, not 2π. The exact value would shift
/// every fibre away from the tree that passed.
#[expect(clippy::approx_constant, reason = "the board's literal: 2π would grow another tree")]
const WOBBLE_TURN: f64 = 6.283;

/// The x of bouton `j` on the board (4K screen px).
fn bouton_x(j: usize) -> f64 {
    CX + (j as f64 - 7.5) * f64::from(BOUTON_PITCH)
}

/// xorshift64*: the board's stream.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        let s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Self(if s == 0 { 1 } else { s })
    }

    fn u(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}

type P = [f64; 2];

fn norm(v: P) -> P {
    let l = v[0].hypot(v[1]);
    let l = if l == 0.0 { 1.0 } else { l };
    [v[0] / l, v[1] / l]
}

fn bez(p0: P, c1: P, c2: P, p3: P, t: f64) -> P {
    let m = 1.0 - t;
    let f = |i: usize| m * m * m * p0[i] + 3.0 * m * m * t * c1[i] + 3.0 * m * t * t * c2[i] + t * t * t * p3[i];
    [f(0), f(1)]
}

fn rall(a: f64, b: f64) -> f64 {
    (a.powf(1.5) + b.powf(1.5)).powf(2.0 / 3.0)
}

/// One fibre while growing (board units, `f64`).
#[derive(Clone, Copy)]
struct Fib {
    pts: [P; PTS],
    acc: [f64; PTS],
    len: f64,
}

impl Fib {
    fn new(pts: [P; PTS]) -> Self {
        let mut acc = [0.0; PTS];
        for i in 1..PTS {
            acc[i] = acc[i - 1] + (pts[i][0] - pts[i - 1][0]).hypot(pts[i][1] - pts[i - 1][1]);
        }
        Self {
            pts,
            acc,
            len: acc[PTS - 1],
        }
    }

    /// The last point of the first fraction `f` of the arc length.
    fn prefix_end(&self, f: f64) -> P {
        let target = f * self.len;
        for i in 1..PTS {
            if self.acc[i] >= target {
                let (a, b) = (self.pts[i - 1], self.pts[i]);
                let seg = self.acc[i] - self.acc[i - 1];
                let seg = if seg == 0.0 { 1.0 } else { seg };
                let t = (target - self.acc[i - 1]) / seg;
                return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            }
        }
        self.pts[PTS - 1]
    }

    /// The point at `f` and the unit direction of travel there.
    fn at(&self, f: f64) -> (P, P) {
        let p = self.prefix_end(f.max(1e-4));
        let q = self.prefix_end((f - 0.01).max(1e-4));
        (p, norm([p[0] - q[0], p[1] - q[1]]))
    }
}

/// A cubic from `p0` to `p3` whose control points stay inside the chord's box (monotone in x
/// and y: a fibre never folds back), plus a seeded wobble of at most 2.2 px that is zero at
/// both ends. `v0` and `v3` (0 along the chord, 1 vertical) pick how it leaves and arrives.
fn fibre(rng: &mut Rng, p0: P, v0: f64, p3: P, v3: f64) -> Fib {
    let (dx, dy) = (p3[0] - p0[0], p3[1] - p0[1]);
    let r1 = (1.0 - v0) * rng.r(0.25, 0.5);
    let r2 = (1.0 - v3) * rng.r(0.25, 0.5);
    let c1 = [p0[0] + r1 * dx, p0[1] + rng.r(0.35, 0.6) * dy];
    let c2 = [p3[0] - r2 * dx, p3[1] - rng.r(0.35, 0.6) * dy];
    let l = dx.hypot(dy);
    let amp = (0.012 * l).min(2.2) * rng.r(0.4, 1.0);
    let (ph1, ph2) = (rng.r(0.0, WOBBLE_TURN), rng.r(0.0, WOBBLE_TURN));
    let last = (PTS - 1) as f64;
    let mut raw = [[0.0; 2]; PTS];
    for (i, r) in raw.iter_mut().enumerate() {
        *r = bez(p0, c1, c2, p3, i as f64 / last);
    }
    let pi = std::f64::consts::PI;
    let mut pts = [[0.0; 2]; PTS];
    for (i, p) in raw.iter().enumerate() {
        let t = i as f64 / last;
        let a = raw[i.saturating_sub(1)];
        let b = raw[(i + 1).min(PTS - 1)];
        let [tx, ty] = norm([b[0] - a[0], b[1] - a[1]]);
        let w = amp * (pi * t).sin() * (0.7 * (2.1 * pi * t + ph1).sin() + 0.3 * (4.3 * pi * t + ph2).sin());
        pts[i] = [p[0] - ty * w, p[1] + tx * w];
    }
    Fib::new(pts)
}

fn local(p: P) -> Vec2 {
    vec2((p[0] - ANCHOR[0]) as f32, (p[1] - ANCHOR[1]) as f32)
}

fn local_pts(f: &Fib) -> [Vec2; PTS] {
    let mut out = [Vec2::ZERO; PTS];
    for (o, p) in out.iter_mut().zip(f.pts.iter()) {
        *o = local(*p);
    }
    out
}

/// The grown tree in local px round the cockpit anchor.
#[derive(Debug, Clone)]
pub struct Tree {
    /// Every fibre: index 0 the trunk, 1..3 level 2, 3..7 level 3, 7..15 level 4, 15..31 the
    /// terminals (terminal `j` ends under bouton `j`).
    pub seg: [[Vec2; PTS]; SEGS],
    /// Arc length up to each point of each fibre.
    pub acc: [[f32; PTS]; SEGS],
    /// Length of each fibre.
    pub len: [f32; SEGS],
    /// Level of each fibre (1 trunk to 5 terminal).
    pub level: [u8; SEGS],
    /// Diameter of each fibre (px, Rall's law).
    pub d: [f32; SEGS],
    /// The twigs' points.
    pub twig: [[Vec2; PTS]; TWIGS],
    /// The fibre each twig grows from.
    pub twig_host: [usize; TWIGS],
    /// Where on its host each twig starts (fraction of the host's length).
    pub twig_f: [f32; TWIGS],
    /// Diameter of each twig.
    pub twig_d: [f32; TWIGS],
    /// Spine stubs, base then tip.
    pub spine: [[Vec2; 2]; MAX_SPINES],
    /// The fibre each spine sits on.
    pub spine_host: [usize; MAX_SPINES],
    /// Where on its host each spine sits.
    pub spine_f: [f32; MAX_SPINES],
    /// Spines grown.
    pub spines: usize,
    /// The two short basal dendrites on the soma's shoulders.
    pub basal: [[Vec2; PTS]; 2],
    /// The trunk's flare into the soma (a closed polygon).
    pub flare: [Vec2; FLARE_PTS],
}

impl Tree {
    /// Grows the board's tree from `seed` (the dash uses [`SEED`]).
    #[must_use]
    pub fn grow(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut dt = [0.0; BOUTONS];
        for d in &mut dt {
            *d = 2.0 * rng.r(0.82, 1.20);
        }
        let d4: [f64; 8] = std::array::from_fn(|i| rall(dt[2 * i], dt[2 * i + 1]));
        let d3: [f64; 4] = std::array::from_fn(|i| rall(d4[2 * i], d4[2 * i + 1]));
        let d2: [f64; 2] = std::array::from_fn(|i| rall(d3[2 * i], d3[2 * i + 1]));
        let d1 = rall(d2[0], d2[1]);

        let kids_x = |i: usize, w: usize| (i * w..(i + 1) * w).map(bouton_x).sum::<f64>() / w as f64;
        let n1 = [CX - 16.0, 1702.0];
        let mut n2 = [[0.0; 2]; 2];
        for (i, (lo, hi)) in [(1678.0, 1686.0), (1648.0, 1656.0)].into_iter().enumerate() {
            let x = kids_x(i, 8) + rng.r(-40.0, 40.0);
            n2[i] = [x, rng.r(lo, hi)];
        }
        let mut n3 = [[0.0; 2]; 4];
        for (i, n) in n3.iter_mut().enumerate() {
            let x = kids_x(i, 4) + rng.r(-34.0, 34.0);
            *n = [x, (n2[i / 2][1] - 24.0).min(rng.r(1612.0, 1655.0))];
        }
        let mut n4 = [[0.0; 2]; 8];
        for (i, n) in n4.iter_mut().enumerate() {
            let x = kids_x(i, 2) + rng.r(-16.0, 16.0);
            *n = [x, (n3[i / 2][1] - 20.0).min(rng.r(1584.0, 1612.0))];
        }

        let mut fibs = Vec::with_capacity(SEGS);
        let mut level = [0_u8; SEGS];
        let mut d = [0.0_f32; SEGS];
        let trunk_base = [CX - 4.0, SOMA_TOP + 4.0];
        fibs.push(fibre(&mut rng, trunk_base, 1.0, n1, 1.0));
        level[0] = 1;
        d[0] = d1 as f32;
        for (i, n) in n2.iter().enumerate() {
            let (v0, v3) = (rng.r(0.0, 0.5), rng.r(0.0, 0.6));
            fibs.push(fibre(&mut rng, n1, v0, *n, v3));
            level[1 + i] = 2;
            d[1 + i] = d2[i] as f32;
        }
        for (i, n) in n3.iter().enumerate() {
            let (v0, v3) = (rng.r(0.1, 0.7), rng.r(0.2, 0.8));
            fibs.push(fibre(&mut rng, n2[i / 2], v0, *n, v3));
            level[3 + i] = 3;
            d[3 + i] = d3[i] as f32;
        }
        for (i, n) in n4.iter().enumerate() {
            let (v0, v3) = (rng.r(0.2, 0.8), rng.r(0.3, 0.9));
            fibs.push(fibre(&mut rng, n3[i / 2], v0, *n, v3));
            level[7 + i] = 4;
            d[7 + i] = d4[i] as f32;
        }
        for (j, dj) in dt.iter().enumerate() {
            let v0 = rng.r(0.2, 0.7);
            fibs.push(fibre(&mut rng, n4[j / 2], v0, [bouton_x(j), NECK_Y], 1.0));
            level[FIRST_TERMINAL + j] = 5;
            d[FIRST_TERMINAL + j] = *dj as f32;
        }

        // Oblique twigs on levels 1 to 3: short, blind, longer on the left.
        let hosts: [usize; 7] = [0, 1, 2, 3, 4, 5, 6];
        let mut twig = [[Vec2::ZERO; PTS]; TWIGS];
        let mut twig_host = [0; TWIGS];
        let mut twig_f = [0.0; TWIGS];
        let mut twig_d = [0.0; TWIGS];
        for k in 0..TWIGS {
            let host = hosts[((rng.u() * hosts.len() as f64) as usize).min(hosts.len() - 1)];
            let s = fibs[host];
            let f = rng.r(0.25, 0.8);
            let (p, tdir) = s.at(f);
            let side = if rng.u() < 0.5 { -1.0 } else { 1.0 };
            let ang = rng.r(35.0, 65.0).to_radians() * side;
            let dx = tdir[0] * ang.cos() - tdir[1] * ang.sin();
            let mut dy = tdir[0] * ang.sin() + tdir[1] * ang.cos();
            if dy > 0.2 {
                // Twigs never droop into the soma band.
                dy = -dy.abs();
            }
            let l = rng.r(14.0, 34.0) * if p[0] < CX { 1.25 } else { 0.85 };
            let end = [p[0] + dx * l, p[1] + dy * l];
            let t = fibre(&mut rng, p, 0.0, end, 0.3);
            twig[k] = local_pts(&t);
            twig_host[k] = host;
            twig_f[k] = f as f32;
            twig_d[k] = (0.42 * f64::from(d[host])).max(1.1) as f32;
        }

        // Spines on levels 4 and 5: 3 to 6 px stubs at seeded sides and spacing.
        let mut spine = [[Vec2::ZERO; 2]; MAX_SPINES];
        let mut spine_host = [0; MAX_SPINES];
        let mut spine_f = [0.0; MAX_SPINES];
        let mut spines = 0;
        for (i, s) in fibs.iter().enumerate() {
            if level[i] < 4 {
                continue;
            }
            let half = f64::from(d[i]) / 2.0;
            let mut pos = rng.r(14.0, 34.0);
            while pos < s.len - 6.0 {
                let f = pos / s.len;
                let (p, tdir) = s.at(f);
                let side = if rng.u() < 0.5 { -1.0 } else { 1.0 };
                let (nx, ny) = (-tdir[1] * side, tdir[0] * side);
                let l = rng.r(2.5, 4.5);
                if spines < MAX_SPINES {
                    spine[spines] = [local(p), local([p[0] + nx * (l + half), p[1] + ny * (l + half)])];
                    spine_host[spines] = i;
                    spine_f[spines] = f as f32;
                    spines += 1;
                }
                pos += rng.r(30.0, 55.0);
            }
        }

        // Basal dendrites: two short dark fibres on the soma's shoulders, unequal.
        let mut basal = [[Vec2::ZERO; PTS]; 2];
        for (b, (ang, l, bend)) in basal.iter_mut().zip([(205.0_f64, 74.0, -0.35), (-28.0, 58.0, -0.5)]) {
            let a = ang.to_radians();
            let p0 = [CX + a.cos() * SOMA_R, SOMA_Y + a.sin() * SOMA_R];
            let p3 = [p0[0] + a.cos() * l, p0[1] + a.sin() * l + bend * l * 0.6];
            *b = local_pts(&fibre(&mut rng, p0, 0.0, p3, 0.2));
        }

        let mut seg = [[Vec2::ZERO; PTS]; SEGS];
        let mut acc = [[0.0; PTS]; SEGS];
        let mut len = [0.0; SEGS];
        for (i, f) in fibs.iter().enumerate() {
            seg[i] = local_pts(f);
            for (a, v) in acc[i].iter_mut().zip(f.acc.iter()) {
                *a = *v as f32;
            }
            len[i] = f.len as f32;
        }
        Self {
            flare: flare(trunk_base, d1),
            seg,
            acc,
            len,
            level,
            d,
            twig,
            twig_host,
            twig_f,
            twig_d,
            spine,
            spine_host,
            spine_f,
            spines,
            basal,
        }
    }

    /// Writes the first fraction `f` of fibre `s` into `out` (its points up to the cut, then the
    /// cut point); returns how many points it wrote (at least 2).
    pub fn prefix(&self, s: usize, f: f32, out: &mut [Vec2; PTS + 1]) -> usize {
        let target = f.clamp(0.0, 1.0) * self.len[s];
        let (pts, acc) = (&self.seg[s], &self.acc[s]);
        out[0] = pts[0];
        for i in 1..PTS {
            if acc[i] >= target {
                let span = acc[i] - acc[i - 1];
                let t = if span > 0.0 { (target - acc[i - 1]) / span } else { 1.0 };
                out[i] = pts[i - 1] + (pts[i] - pts[i - 1]) * t;
                return i + 1;
            }
            out[i] = pts[i];
        }
        PTS
    }

    /// The point at fraction `f` of fibre `s`.
    #[must_use]
    pub fn at(&self, s: usize, f: f32) -> Vec2 {
        let target = f.clamp(0.0, 1.0) * self.len[s];
        let (pts, acc) = (&self.seg[s], &self.acc[s]);
        for i in 1..PTS {
            if acc[i] >= target {
                let span = acc[i] - acc[i - 1];
                let t = if span > 0.0 { (target - acc[i - 1]) / span } else { 1.0 };
                return pts[i - 1] + (pts[i] - pts[i - 1]) * t;
            }
        }
        pts[PTS - 1]
    }
}

/// The apical cone where the trunk leaves the soma: two quadratic flanks and a flat top, as on
/// the board.
fn flare(base: P, d1: f64) -> [Vec2; FLARE_PTS] {
    let h = d1 / 2.0;
    let quad = |a: P, c: P, b: P, t: f64| {
        let m = 1.0 - t;
        [
            m * m * a[0] + 2.0 * m * t * c[0] + t * t * b[0],
            m * m * a[1] + 2.0 * m * t * c[1] + t * t * b[1],
        ]
    };
    let half = FLARE_PTS / 2;
    let mut out = [Vec2::ZERO; FLARE_PTS];
    let left = (
        [base[0] - 15.0, SOMA_TOP + 10.0],
        [base[0] - h, SOMA_TOP - 6.0],
        [base[0] - h, SOMA_TOP - 22.0],
    );
    let right = (
        [base[0] + h, SOMA_TOP - 22.0],
        [base[0] + h, SOMA_TOP - 6.0],
        [base[0] + 15.0, SOMA_TOP + 10.0],
    );
    for i in 0..half {
        let t = i as f64 / (half - 1) as f64;
        out[i] = local(quad(left.0, left.1, left.2, t));
        out[half + i] = local(quad(right.0, right.1, right.2, t));
    }
    out
}

/// The amplitude of the back-propagating spike after `um` micrometres of apical trunk (Park et
/// al. 2025: length constant 255 µm without a dendritic spike; RESEARCH §4).
#[must_use]
pub fn bap_decay(um: f32) -> f32 {
    (-um.max(0.0) / 255.0).exp()
}

/// Micrometres of trunk the dash's tree stands for (RESEARCH §4: 1300 px to 400 µm).
pub const TREE_UM: f32 = 400.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// The travelling Nagumo front's speed, c = √(D/2)(1 − 2a) (RESEARCH §4).
    fn nagumo_speed(d: f64, a: f64) -> f64 {
        (d / 2.0).sqrt() * (1.0 - 2.0 * a)
    }

    /// The front's shape, v(x) = 1 / (1 + exp(x / √(2D))) at t = 0.
    fn nagumo_front(x: f64, d: f64) -> f64 {
        1.0 / (1.0 + (x / (2.0 * d).sqrt()).exp())
    }

    #[test]
    fn the_research_maths_checks() {
        assert!((nagumo_speed(1.0, 0.25) - 0.35355).abs() < 1e-5);
        assert!(nagumo_speed(1.0, 0.5).abs() < 1e-12);
        assert!((nagumo_speed(1.0, 0.75) + 0.35355).abs() < 1e-5);
        let ratio = 2.0_f64.powf(-2.0 / 3.0);
        assert!((ratio - 0.62996).abs() < 1e-5);
        assert!((rall(1.0, 1.0) - 1.0 / ratio).abs() < 1e-12, "symmetric branch by Rall");
        assert!((12.70 * ratio.powi(4) - 2.000).abs() < 1e-3);
        assert!((10.0 * ratio.powi(4) - 1.575).abs() < 1e-3);
        let lengths: f64 = (0..5).map(|k| ratio.powi(k).sqrt()).sum();
        assert!((lengths - 3.3205).abs() < 1e-4);
        assert!((nagumo_front(2.0_f64.sqrt(), 1.0) - 0.26894).abs() < 1e-5);
        assert!((bap_decay(400.0) - 0.208).abs() < 1e-3);
    }

    #[test]
    fn the_tree_is_the_boards() {
        let t = Tree::grow(SEED);
        // The board generator's printout for seed 370037.
        assert!((t.d[0] - 13.008).abs() < 1e-3, "trunk {}", t.d[0]);
        assert!((t.d[1] - 8.428).abs() < 1e-3, "left {}", t.d[1]);
        assert!((t.d[2] - 7.957).abs() < 1e-3, "right {}", t.d[2]);
        assert_eq!(t.spines, 37);
        assert_eq!(t.twig_host.len(), TWIGS);
    }

    #[test]
    fn rall_holds_at_every_branch_point() {
        let t = Tree::grow(SEED);
        let p = |x: f32| f64::from(x).powf(1.5);
        let parents = [(0, 1, 2), (1, 3, 4), (2, 5, 6)];
        for (a, b, c) in parents {
            assert!((p(t.d[a]) - p(t.d[b]) - p(t.d[c])).abs() < 1e-3, "{a}");
        }
        for i in 0..8 {
            let (a, b, c) = (7 + i, FIRST_TERMINAL + 2 * i, FIRST_TERMINAL + 2 * i + 1);
            assert!((p(t.d[a]) - p(t.d[b]) - p(t.d[c])).abs() < 1e-3, "{a}");
        }
    }

    #[test]
    fn terminals_end_on_the_bouton_strip() {
        let t = Tree::grow(SEED);
        for j in 0..BOUTONS {
            let end = t.seg[FIRST_TERMINAL + j][PTS - 1];
            let x = (j as f32 - 7.5) * BOUTON_PITCH;
            assert!(
                (end.x - x).abs() < 1e-3 && (end.y - (1558.0 - 1835.0)).abs() < 1e-3,
                "{j}: {end:?}"
            );
        }
        // The trunk leaves the soma's top.
        let base = t.seg[0][0];
        assert!((base.x + 4.0).abs() < 1e-3 && (base.y - (1764.0 - 1835.0)).abs() < 1e-3);
    }

    #[test]
    fn the_tree_is_deterministic_and_unbalanced() {
        let a = Tree::grow(SEED);
        let b = Tree::grow(SEED);
        assert_eq!(a.seg, b.seg);
        assert_eq!(a.spine, b.spine);
        // Not mirrored: the left and right level-2 branch points sit at different heights.
        assert!((a.seg[1][PTS - 1].y - a.seg[2][PTS - 1].y).abs() > 10.0);
    }

    #[test]
    fn prefix_cuts_at_the_fraction() {
        let t = Tree::grow(SEED);
        let mut buf = [Vec2::ZERO; PTS + 1];
        let n = t.prefix(0, 1.0, &mut buf);
        assert_eq!(n, PTS);
        assert_eq!(buf[n - 1], t.seg[0][PTS - 1]);
        let n = t.prefix(3, 0.5, &mut buf);
        assert!((2..=PTS).contains(&n));
        let len: f32 = buf[..n].windows(2).map(|w| (w[1] - w[0]).length()).sum();
        assert!((len - 0.5 * t.len[3]).abs() < 0.05, "{len} vs {}", t.len[3]);
        assert!((t.at(3, 0.5) - buf[n - 1]).length() < 1e-3);
        let n = t.prefix(5, 0.0, &mut buf);
        assert_eq!(n, 2);
    }
}
