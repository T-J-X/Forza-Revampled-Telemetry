"""Writes the dash's tree.rs from the grown cell (scratch): python gen_tree.py cell7.json port/body.py tree.rs"""
import json, sys, numpy as np
cell = json.load(open(sys.argv[1])); ns = {}; exec(open(sys.argv[2]).read(), ns)
N = 9
def path(p):
    p = np.array(p, float); s = np.r_[0, np.cumsum(np.hypot(*np.diff(p[:, :2], axis=0).T))]; t = np.linspace(0, s[-1], N)
    # nine points at equal steps, nudged to the least error against the grown curve
    q = np.column_stack([np.interp(t, s, p[:, k]) for k in range(2)]); err = 0
    for a in p[:, :2]:
        d = min(np.hypot(*(a-(q[i]+(q[i+1]-q[i])*np.clip(np.dot(a-q[i], q[i+1]-q[i])/max(1e-9, np.dot(q[i+1]-q[i], q[i+1]-q[i])), 0, 1)))) for i in range(N-1)); err = max(err, d)
    return q, s[-1], p[:, 3], err
f1 = lambda v: ("%.1f" % v) if abs(v) >= .05 else "0.0"
rows, worst = [], 0
for f in cell["fibres"]:
    q, ln, r, e = path(f["pts"]); worst = max(worst, e)
    rows.append((f["level"], r[0], r[-1], q))
print("worst deviation %.2f px" % worst)
L = []
for lv, a, b, q in rows:
    L.append("    fibre(%d, %s, [%s])," % (lv, "%.1f" % ((a+b)/2), ", ".join("[%s, %s]" % (f1(x), f1(y)) for x, y in q)))
B = []
for e in sorted(cell["ends"], key=lambda e: e["j"]):
    p = np.array(e["pts"]); d = p[-1, :2]-p[0, :2]; B.append("    bud([%s, %s], [%s, %s], %s)," % (f1(p[0, 0]), f1(p[0, 1]), f1(p[-1, 0]), f1(p[-1, 1]), "%.1f" % p[:, 3].max()))
ys = np.linspace(-60, 212, 18); pts = []
for y in ys: pts.append((ns["axis"](y)-ns["half_width"](y, True)+2, y))
for y in ys[::-1]: pts.append((ns["axis"](y)+ns["half_width"](y, False)-2, y))
O = ", ".join("vec2(%s, %s)" % (f1(x), f1(y)) for x, y in pts)
src = '''//! The nerve cell's shape in local px (board r7, seed %d): the 31 fibres the front climbs, the
//! sixteen terminal buds and the cell body's outline.
//!
//! The numbers come from the growth step of the asset recipe
//! (`tools/asset-forge/src/recipes/neural_cyber_synapse/cell.rs`, `cell.json` beside the
//! masters), so the light runs exactly on the rendered glass. Change the recipe's seed and both
//! change together.
use fh6_kit::{vec2, Vec2};

/// Levels of the tree.
pub const LEVELS: usize = 5;
/// Fibres: 1, 2, 4, 8 and 16 per level.
pub const FIBRES: usize = 31;
/// Points of each fibre, root to tip, at equal steps of its length: eight segments, one cheap
/// polyline.
pub const PTS: usize = %d;
/// Terminal buds, left to right.
pub const BUDS: usize = 16;

/// One fibre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fibre {
    /// 1 (the trunk) to 5 (the last fibres).
    pub level: u8,
    /// Mean radius of its glass (px).
    pub r: f32,
    /// Its middle line.
    pub pts: [Vec2; PTS],
}

const fn fibre(level: u8, r: f32, p: [[f32; 2]; PTS]) -> Fibre {
    let mut pts = [Vec2::ZERO; PTS];
    let mut i = 0;
    while i < PTS {
        pts[i] = vec2(p[i][0], p[i][1]);
        i += 1;
    }
    Fibre { level, r, pts }
}

impl Fibre {
    /// The point at `share` (0..1) of the way from root to tip.
    #[must_use]
    pub fn at(&self, share: f32) -> Vec2 {
        let s = if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 } * (PTS - 1) as f32;
        let i = (s as usize).min(PTS - 2);
        self.pts[i] + (self.pts[i + 1] - self.pts[i]) * (s - i as f32)
    }

    /// Writes the part from the root to `share` into `out`; returns how many points it took
    /// (0 when there is nothing to draw).
    pub fn cut(&self, share: f32, out: &mut [Vec2; PTS]) -> usize {
        let s = if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 } * (PTS - 1) as f32;
        if s < 1e-3 {
            return 0;
        }
        let whole = (s as usize).min(PTS - 1);
        out[..=whole].copy_from_slice(&self.pts[..=whole]);
        if s - whole as f32 <= 1e-3 {
            return whole + 1;
        }
        out[whole + 1] = self.at(share);
        whole + 2
    }

    /// Length of its middle line (px).
    #[must_use]
    pub fn length(&self) -> f32 {
        self.pts.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }
}

/// One terminal bud: the capsule its light stays in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bud {
    /// Where it leaves its fibre.
    pub root: Vec2,
    /// Its tip.
    pub tip: Vec2,
    /// Its largest radius (px).
    pub r: f32,
}

const fn bud(root: [f32; 2], tip: [f32; 2], r: f32) -> Bud {
    Bud {
        root: vec2(root[0], root[1]),
        tip: vec2(tip[0], tip[1]),
        r,
    }
}

/// The fibres, level by level.
#[rustfmt::skip]
pub const TREE: [Fibre; FIBRES] = [
%s
];

/// The buds, left to right.
#[rustfmt::skip]
pub const ENDS: [Bud; BUDS] = [
%s
];

/// The cell body's outline, 2 px inside its glass.
#[rustfmt::skip]
pub const BODY: [Vec2; %d] = [
    %s,
];

/// First and past-the-end index of the fibres of `level` (1 to 5) in [`TREE`].
#[must_use]
pub const fn of_level(level: usize) -> (usize, usize) {
    ((1 << (level - 1)) - 1, (1 << level) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_levels_double() {
        for level in 1..=LEVELS {
            let (a, b) = of_level(level);
            assert_eq!(b - a, 1 << (level - 1));
            assert!(TREE[a..b].iter().all(|f| usize::from(f.level) == level));
        }
        assert_eq!(of_level(LEVELS).1, FIBRES);
    }

    #[test]
    fn every_fibre_starts_where_its_parent_ends() {
        for i in 1..FIBRES {
            let parent = TREE[(i - 1) / 2].pts[PTS - 1];
            assert!((TREE[i].pts[0] - parent).length() < 0.8, "fibre {i}");
        }
        for (j, b) in ENDS.iter().enumerate() {
            let tip = TREE[of_level(LEVELS).0 + j].pts[PTS - 1];
            assert!((b.root - tip).length() < 2.0, "bud {j}");
        }
    }

    #[test]
    fn a_cut_ends_at_its_share() {
        let mut out = [Vec2::ZERO; PTS];
        for f in &TREE {
            assert_eq!(f.cut(0.0, &mut out), 0);
            assert_eq!(f.cut(f32::NAN, &mut out), 0);
            for k in 1..=40 {
                let share = k as f32 / 40.0;
                let n = f.cut(share, &mut out);
                assert!((2..=PTS).contains(&n));
                assert_eq!(out[0], f.pts[0]);
                assert!((out[n - 1] - f.at(share)).length() < 0.05);
            }
            assert_eq!(f.cut(1.0, &mut out), PTS);
        }
    }

    #[test]
    fn the_cell_stays_inside_its_box() {
        // The shared compact box, 1200 x 540, centred on the anchor (y -320 to 240 in cockpit).
        let inside = |p: Vec2| p.x.abs() <= 600.0 && (-300.0..=240.0).contains(&p.y);
        assert!(TREE.iter().all(|f| f.length() > 10.0 && f.pts.iter().all(|p| inside(*p))));
        assert!(ENDS.iter().all(|b| b.r > 1.0 && inside(b.tip)));
        assert!(BODY.iter().all(|p| inside(*p)));
    }
}
''' % (cell["seed"], N, "\n".join(L), "\n".join(B), len(pts), O)
open(sys.argv[3], "w", encoding="utf-8", newline="\n").write(src)
