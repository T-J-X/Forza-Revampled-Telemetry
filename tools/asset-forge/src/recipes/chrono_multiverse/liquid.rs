//! The ferrofluid crown's surface, as Penpot board r6.1 draws it: one height function over the
//! rail in which the pool and every spike join by a smooth maximum, so each spike shares its foot
//! with the next one and the crown reads as one liquid.
//!
//! Local axes, in 4K px: `s` along the rail (equal to the screen x at the rail's apex), `d` toward
//! the viewer, `z` along the rail's normal, 0 on its top face. The cluster draws the same function
//! at run time; this copy feeds the Blender look-dev. `tests` pins it to the board's numbers.
use serde::Deserialize;

/// The rail is seen from this many degrees above its top face.
pub const EL_DEG: f64 = 9.5;
/// Half the depth of the rail's top face, and the height of its front face (px).
pub const HALF_DEPTH: f64 = 86.0;
pub const FACE: f64 = 12.0;
/// The scale's last numeral (rpm).
const SCALE_RPM: f64 = 9000.0;
/// Lifts the rail's lowest back corner above the hero library's dial plane (px).
const LIFT: f64 = 92.0;
/// `height` outside the pool, before the mesh gives the edge a slope.
const DRY: f64 = -4.0;

/// The curved rail of one view, in 4K screen px.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rail {
    /// Centre x, and the y of the top face's middle line at the apex.
    pub cx: f64,
    pub apex: f64,
    /// Half chord and rise of the arc.
    pub half: f64,
    pub rise: f64,
    /// x of 0 rpm and of the scale's end.
    pub x0: f64,
    pub x9: f64,
    /// x of the rail's two ends.
    pub left: f64,
    pub right: f64,
    /// Share of the cockpit's spike height, and the height of the tall spike (px).
    pub share: f64,
    pub tall: f64,
    /// The view's anchor on the screen.
    pub anchor: [f64; 2],
}

/// Cockpit `[3]`.
pub const COCKPIT: Rail = Rail {
    cx: 1920.0,
    apex: 1646.0,
    half: 684.0,
    rise: 50.0,
    x0: 1236.0,
    x9: 2604.0,
    left: 1226.0,
    right: 2614.0,
    share: 1.0,
    tall: 150.0,
    anchor: [1920.0, 1835.0],
};

/// Hood `[4]`.
pub const HOOD: Rail = Rail {
    cx: 1920.0,
    apex: 1651.0,
    half: 790.0,
    rise: 24.0,
    x0: 1130.0,
    x9: 2710.0,
    left: 1118.0,
    right: 2722.0,
    share: 0.92,
    tall: 106.0,
    anchor: [1920.0, 1760.0],
};

impl Rail {
    /// The arc's radius.
    #[must_use]
    pub fn radius(&self) -> f64 {
        (self.half * self.half + self.rise * self.rise) / (2.0 * self.rise)
    }

    /// The length coordinate of a screen x.
    #[must_use]
    pub fn s(&self, x: f64) -> f64 {
        let r = self.radius();
        self.cx + r * ((x - self.cx) / r).asin()
    }

    /// The screen x of an engine speed.
    #[must_use]
    pub fn x_rpm(&self, rpm: f64) -> f64 {
        self.x0 + (self.x9 - self.x0) * rpm / SCALE_RPM
    }

    /// The point (`s`, `d`, `z`) in the hero library's frame: local px round the anchor, y down,
    /// and the height toward the viewer. Its first two numbers are exactly the board's pixels.
    #[must_use]
    pub fn place(&self, s: f64, d: f64, z: f64) -> [f64; 3] {
        let (se, ce) = EL_DEG.to_radians().sin_cos();
        let r = self.radius();
        let (st, ct) = ((s - self.cx) / r).sin_cos();
        let rho = r + z * ce - d * se;
        [
            self.cx + rho * st - self.anchor[0],
            self.apex + r - rho * ct - self.anchor[1],
            z * se + d * ce + LIFT,
        ]
    }
}

/// What the crown shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    /// Engine speed, and the car's limiter (rpm).
    pub rpm: f64,
    pub limiter: f64,
    /// Spike height (px, before the view's share).
    pub h: f64,
    /// On the limiter: the pool splits and the tall spike stands at the limiter mark.
    pub on_limiter: bool,
}

/// The crown's proportions (board r6.1).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shape {
    /// Distance between two spikes (px), and how many ranks stand behind each other.
    pub pitch: f64,
    pub rows: usize,
    /// Spread of the spikes' places (share of the pitch) and heights.
    pub jit: f64,
    pub vary: f64,
    /// How much lower the outer ranks are.
    pub rowdrop: f64,
    /// Slope of a spike, the extra slope near its tip, and the length that extra slope fades over.
    pub sa: f64,
    pub sb: f64,
    pub sc: f64,
    /// Tip radius (px) and the width of the joins (px).
    pub rho: f64,
    pub k: f64,
    /// Pool: height, slope at its edge, half width and end radius (px).
    pub hp: f64,
    pub ca: f64,
    pub w: f64,
    pub re: f64,
    /// Lean of the first and last spikes along the rail, of the outer ranks across it, and the
    /// last spike's share.
    pub splay: f64,
    pub dlean: f64,
    pub lead: f64,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            pitch: 54.0,
            rows: 3,
            jit: 0.045,
            vary: 0.13,
            rowdrop: 0.15,
            sa: 2.35,
            sb: 0.35,
            sc: 9.0,
            rho: 0.7,
            k: 7.5,
            hp: 12.0,
            ca: 0.85,
            w: 80.0,
            re: 58.0,
            splay: 0.42,
            dlean: 0.10,
            lead: 0.5,
        }
    }
}

/// A pool of liquid on the rail: a stadium from `s0` to `s1`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pool {
    s0: f64,
    s1: f64,
    w: f64,
    re: f64,
    hp: f64,
    ca: f64,
}

impl Pool {
    /// Distance inside the outline (px, negative outside).
    fn inside(&self, s: f64, d: f64) -> f64 {
        let c = s.max(self.s0 + self.re).min(self.s1 - self.re);
        (1.0 - ((s - c) / self.re).hypot(d / self.w)) * self.w.min(self.re)
    }
}

/// One spike.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spike {
    s: f64,
    d: f64,
    h: f64,
    a: f64,
    b: f64,
    sc: f64,
    ls: f64,
    ld: f64,
    /// The slope terms at the tip, and the squared reach.
    c0: f64,
    r2: f64,
}

/// The crown for one state.
#[derive(Debug, Clone, PartialEq)]
pub struct Liquid {
    k: f64,
    rho2: f64,
    pools: Vec<Pool>,
    spikes: Vec<Spike>,
    /// Spike indices per `CELL` px of the rail, from `first`.
    cells: Vec<Vec<usize>>,
    first: f64,
    /// Length coordinate of the limiter mark.
    pub mark: f64,
}

/// Width of a look-up cell (px).
const CELL: f64 = 24.0;

/// The board's hash: −1..1 from three small integers.
fn hash(i: i32, j: i32, k: i32) -> f64 {
    let m = |v: i32, by: u32| (v as u32).wrapping_mul(by);
    let mut h = m(i + 101, 374_761_393) ^ m(j + 17, 668_265_263) ^ m(k + 5, 2_147_483_647);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    f64::from(h) / 4_294_967_295.0 * 2.0 - 1.0
}

/// Smooth step from `a` to `b` (either way round).
#[must_use]
pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Liquid {
    /// The crown of `state` on `rail`.
    #[must_use]
    pub fn new(rail: &Rail, state: &State, o: &Shape) -> Self {
        let start = rail.s(rail.x0);
        let front = rail.s(rail.x_rpm(state.rpm));
        let mark = rail.s(rail.x_rpm(state.limiter));
        let h0 = state.h * rail.share;
        let steep = (h0 / 98.0).max(0.34);
        let main = Pool {
            s0: start,
            s1: front,
            w: o.w,
            re: o.re.min((front - start) * 0.5),
            hp: o.hp * (0.55 + 0.45 * (h0 / 80.0).min(1.0)),
            ca: o.ca,
        };
        let mut l = Self {
            k: o.k,
            rho2: o.rho * o.rho,
            pools: vec![main],
            spikes: Vec::new(),
            cells: Vec::new(),
            first: 0.0,
            mark,
        };
        let across = o.pitch * 3.0_f64.sqrt() * 0.5;
        let n = ((front - start) / o.pitch).ceil() as i32 + 2;
        for j in 0..o.rows as i32 {
            let row = f64::from(j) - (o.rows as f64 - 1.0) * 0.5;
            let half = if j % 2 == 1 { 0.5 } else { 0.0 };
            for i in -1..n {
                let s = start + o.pitch * (0.66 + f64::from(i) + half) + hash(i, j, 0) * o.pitch * o.jit;
                let d = row * across + hash(i, j, 2) * o.pitch * o.jit * 0.6;
                if main.inside(s, d) < 9.0 {
                    continue;
                }
                let edge = 0.14 + 0.86 * smooth(8.0, 56.0, (s - start).min(front - s));
                let last = (-(front - s) / (o.pitch * 1.1)).exp();
                let first = (-(s - start) / (o.pitch * 1.3)).exp();
                let mut h =
                    h0 * edge * (1.0 - o.rowdrop * row.abs()) * (1.0 + o.vary * hash(i, j, 1)) * (1.0 - 0.12 * first);
                if state.on_limiter {
                    let t = (s - mark).abs();
                    h *= smooth(34.0, 120.0, t);
                    if t < 40.0 {
                        continue;
                    }
                }
                if h < 7.0 {
                    continue;
                }
                l.spike(Spike {
                    s,
                    d,
                    h,
                    a: o.sa * steep * (1.0 + 0.06 * hash(i, j, 3)),
                    b: o.sb * steep,
                    sc: o.sc,
                    ls: o.splay * (last * o.lead - first) + 0.035 * hash(i, j, 4),
                    ld: o.dlean * row,
                    c0: 0.0,
                    r2: 0.0,
                });
            }
        }
        // The magnet under the limiter mark: a small resting spike, the tall one on the limiter.
        let (half, w, hp, ca, h, a, b, sc) = if state.on_limiter {
            (40.0, 52.0, 13.0, 0.9, rail.tall, 3.3, 0.9, 16.0)
        } else {
            (23.0, 34.0, 8.0, 0.8, REST_H, 1.9, 0.5, 7.0)
        };
        l.pools.push(Pool {
            s0: mark - half,
            s1: mark + half,
            w,
            re: half,
            hp,
            ca,
        });
        l.spike(Spike {
            s: mark,
            d: 0.0,
            h,
            a,
            b,
            sc,
            ls: 0.0,
            ld: 0.0,
            c0: 0.0,
            r2: 0.0,
        });
        l.index();
        l
    }

    /// Adds a spike with its derived terms.
    fn spike(&mut self, mut p: Spike) {
        let rho = self.rho2.sqrt();
        p.c0 = p.a * rho + p.b * p.sc * (1.0 - (-rho / p.sc).exp());
        p.r2 = (p.sc * 1.5).max((p.h + 24.0 - p.b * p.sc * 0.8) / p.a).powi(2);
        self.spikes.push(p);
    }

    /// Sorts the spikes into cells along the rail.
    fn index(&mut self) {
        let (s0, s1) = self.span();
        self.first = s0 - 40.0;
        let n = ((s1 + 40.0 - self.first) / CELL).ceil() as usize + 1;
        self.cells = vec![Vec::new(); n];
        for (i, p) in self.spikes.iter().enumerate() {
            let r = p.r2.sqrt() + p.ls.abs() * p.h;
            let cell = |s: f64| (((s - self.first) / CELL).floor().max(0.0) as usize).min(n - 1);
            for c in &mut self.cells[cell(p.s - r)..=cell(p.s + r)] {
                c.push(i);
            }
        }
    }

    /// The pools' extent along the rail.
    #[must_use]
    pub fn span(&self) -> (f64, f64) {
        self.pools
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.s0), b.max(p.s1)))
    }

    /// Distance inside the nearest pool's outline (px, negative on the bare rail).
    #[must_use]
    pub fn inside(&self, s: f64, d: f64) -> f64 {
        self.pools.iter().map(|p| p.inside(s, d)).fold(f64::MIN, f64::max)
    }

    /// The surface equation's right side: the height at (`s`, `d`) if the leaning spikes are cut
    /// at `z`.
    fn f(&self, s: f64, d: f64, z: f64) -> f64 {
        let (mut base, mut e) = (f64::MIN, 0.0_f64);
        for p in &self.pools {
            let q = p.inside(s, d);
            if q > 0.0 {
                base = base.max(p.hp * (1.0 - (-q * p.ca / p.hp).exp()));
                e = e.max(1.0 - (-q / 7.0).exp());
            }
        }
        if base < 0.0 {
            return DRY;
        }
        let mut acc = (base / self.k).exp();
        let cell = ((s - self.first) / CELL).floor();
        let here = if cell < 0.0 {
            None
        } else {
            self.cells.get(cell as usize)
        };
        for p in here.into_iter().flatten().filter_map(|&i| self.spikes.get(i)) {
            let (x, y) = (s - p.s - p.ls * z, d - p.d - p.ld * z);
            let r2 = x * x + y * y;
            if r2 > p.r2 {
                continue;
            }
            let r = (r2 + self.rho2).sqrt();
            let t = p.h - (p.a * r + p.b * p.sc * (1.0 - (-r / p.sc).exp()) - p.c0);
            if t > -22.0 {
                acc += (t / self.k).exp();
            }
        }
        self.k * acc.ln() * e
    }

    /// The liquid's height at (`s`, `d`), or below −3.9 where the rail is dry.
    #[must_use]
    pub fn height(&self, s: f64, d: f64) -> f64 {
        let mut z = self.f(s, d, 0.0);
        if z <= -3.9 {
            return DRY;
        }
        for _ in 0..5 {
            let (a, b) = (self.f(s, d, z), self.f(s, d, z + 0.25));
            let next = z - (z - a) / (1.0 - (b - a) / 0.25).max(0.25);
            if (next - z).abs() < 0.004 {
                return next;
            }
            z = next;
        }
        z
    }
}

/// Height of the resting spike at the limiter mark (px).
pub const REST_H: f64 = 34.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// Heights printed by the board's own tracer (`boards/r6_1/src/trace2.js`), `s` from the
    /// rail's centre.
    const AT: [[f64; 2]; 8] = [
        [-600.0, 0.0],
        [-420.5, 20.0],
        [-300.0, -46.0],
        [-150.25, 47.0],
        [-30.0, 5.0],
        [60.0, 0.0],
        [590.0, 10.0],
        [606.0, 0.0],
    ];

    fn crown(rpm: f64, h: f64, on_limiter: bool) -> Liquid {
        let state = State {
            rpm,
            limiter: 8700.0,
            h,
            on_limiter,
        };
        Liquid::new(&COCKPIT, &state, &Shape::default())
    }

    #[test]
    fn the_hash_is_the_boards() {
        for (at, want) in [
            ([0, 0, 0], 0.974_231_358),
            ([3, 1, 2], -0.864_417_025),
            ([-1, 2, 4], 0.612_025_280),
            ([24, 0, 1], -0.554_043_504),
        ] {
            let got = hash(at[0], at[1], at[2]);
            assert!((got - want).abs() < 1e-8, "{at:?}: {got} is not {want}");
        }
    }

    #[test]
    fn the_surface_is_the_boards_in_cruise_and_on_the_limiter() {
        let cruise = [29.1869, 29.7129, 28.7836, 35.5808, 68.7731, 13.9118, -4.0, -4.0];
        let limiter = [32.6418, 34.0945, 32.9484, 40.7950, 81.0149, 56.7511, 11.5714, 27.3982];
        for (l, want, spikes) in [
            (crown(5200.0, 86.0, false), cruise, 43),
            (crown(8700.0, 100.0, true), limiter, 71),
        ] {
            assert_eq!(l.spikes.len(), spikes);
            for ([s, d], z) in AT.into_iter().zip(want) {
                let got = l.height(COCKPIT.cx + s, d);
                assert!((got - z).abs() < 0.01, "({s}, {d}): {got} is not {z}");
            }
        }
    }

    #[test]
    fn the_front_of_the_liquid_is_the_engine_speed() {
        let l = crown(5200.0, 86.0, false);
        let front = COCKPIT.s(COCKPIT.x_rpm(5200.0));
        assert!((front - COCKPIT.cx - 106.4091).abs() < 1e-3);
        assert!((l.height(front - 30.0, 0.0) - 23.602).abs() < 0.01);
        // Dry just past the front, then nothing but the resting spike at the limiter mark.
        assert!(l.height(front + 1.0, 0.0) < -3.9);
        assert!(l.height((front + l.mark) * 0.5, 0.0) < -3.9);
        assert!((l.height(l.mark, 0.0) - 32.928).abs() < 0.01);
    }

    #[test]
    fn neighbours_share_their_feet() {
        // One liquid, not pins: between two spikes the surface stays well above the pool.
        let l = crown(5200.0, 86.0, false);
        let start = COCKPIT.s(COCKPIT.x0) + 80.0;
        let lowest = (0..400)
            .map(|i| l.height(start + f64::from(i), 0.0))
            .fold(f64::MAX, f64::min);
        assert!((lowest - 24.134).abs() < 0.02, "the trough drops to {lowest}");
    }

    #[test]
    fn a_point_lands_on_the_boards_pixel() {
        // The rail's front top edge at the apex: 86 px toward the viewer, 14.2 px lower on screen.
        let p = COCKPIT.place(1920.0, HALF_DEPTH, 0.0);
        assert!(p[0].abs() < 1e-9);
        assert!((p[1] - (1646.0 - 1835.0 + 14.194)).abs() < 1e-2, "{p:?}");
        // Both ends of the scale sit on the arc's ends.
        let e = COCKPIT.place(COCKPIT.s(COCKPIT.x0), 0.0, 0.0);
        assert!(
            (e[0] + 684.0).abs() < 1e-6 && (e[1] - (1696.0 - 1835.0)).abs() < 1e-6,
            "{e:?}"
        );
        // Every corner of the rail stands above the dial plane.
        assert!(COCKPIT.place(1226.0, -HALF_DEPTH, -FACE)[2] > 0.0);
    }
}
