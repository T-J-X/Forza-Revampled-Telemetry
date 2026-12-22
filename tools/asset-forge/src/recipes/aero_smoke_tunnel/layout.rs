//! Where the parts sit, in local 4K px, x right, y down: round the cockpit anchor for the full
//! layout, round the box's own centre for the compact one. The dash draws its live layer on the same
//! numbers, so a change here changes its `Geom` too.
use super::car::{smax, smin, Curve};
use super::solid::Station;
use std::f64::consts::FRAC_PI_2;

/// The rake's smoke manifold, a glass tube: along the header, round one corner, down beside the
/// gear. It is the dash's rev scale.
#[derive(Debug, Clone, Copy)]
pub struct Tube {
    /// The header's height and its left end.
    pub start: [f64; 2],
    /// The leg's centre line and its lower end.
    pub end: [f64; 2],
    /// Radius of the corner.
    pub turn: f64,
    /// Outer radius of the glass, and the radius of its bore.
    pub outer: f64,
    /// Radius of the bore, where the light runs.
    pub bore: f64,
}

impl Tube {
    /// Lengths of the header, the corner and the leg.
    fn runs(&self) -> [f64; 3] {
        [
            self.end[0] - self.turn - self.start[0],
            self.turn * FRAC_PI_2,
            self.end[1] - self.start[1] - self.turn,
        ]
    }

    /// Length of the centre line.
    #[must_use]
    pub fn length(&self) -> f64 {
        self.runs().iter().sum()
    }

    /// The centre line `s` px from its left end, and its direction there.
    #[must_use]
    pub fn at(&self, s: f64) -> Station {
        let [header, corner, _] = self.runs();
        if s <= header {
            return [self.start[0] + s, self.start[1], 1.0, 0.0];
        }
        let t = (s - header) / self.turn;
        if s <= header + corner {
            return [
                self.end[0] - self.turn * (1.0 - t.sin()),
                self.start[1] + self.turn * (1.0 - t.cos()),
                t.cos(),
                t.sin(),
            ];
        }
        [self.end[0], self.start[1] + self.turn + s - header - corner, 0.0, 1.0]
    }

    /// Stations along it, close together in the corner.
    #[must_use]
    pub fn stations(&self) -> Vec<Station> {
        let ([header, corner, _], length) = (self.runs(), self.length());
        let (mut s, mut out) = (0.0, Vec::new());
        while s < length {
            out.push(self.at(s));
            s += if s > header - 14.0 && s < header + corner + 14.0 {
                2.0
            } else {
                8.0
            };
        }
        out.push(self.at(length));
        out
    }
}

/// One layout of the dash.
#[derive(Debug, Clone)]
pub struct Layout {
    /// Prefix of its files.
    pub name: &'static str,
    /// What the plate shows: x, y, width, height.
    pub view: [f64; 4],
    /// Whether it has the milled frame with its window; the compact box is all black glass.
    pub frame: bool,
    /// The rev tube.
    pub tube: Tube,
    /// Centre lines of the nozzles.
    pub nozzles: Vec<f64>,
    /// Where the smoke leaves them.
    pub tip: f64,
    /// Size of the nozzles against the full layout's.
    pub nozzle_scale: f64,
    /// Where the glass is held, px along the tube.
    pub unions: Vec<f64>,
    /// Size of the plug, the strobe's lens, against its tube.
    pub plug_scale: f64,
    /// Centre of the car.
    pub car: [f64; 2],
    /// Its size: 1 makes it 240 px long.
    pub car_scale: f64,
    /// Radius of the turntable's ring.
    pub table: Option<f64>,
}

/// The cockpit layout, 1440 × 548 px.
#[must_use]
pub fn full() -> Layout {
    let tube = Tube {
        start: [-664.0, -232.0],
        end: [474.0, -6.0],
        turn: 34.0,
        outer: 11.0,
        bore: 7.8,
    };
    Layout {
        name: "cockpit",
        view: [-720.0, -320.0, 1440.0, 560.0],
        frame: true,
        nozzles: (-5..=5).map(|k| f64::from(k) * 62.0).collect(),
        tip: -164.0,
        nozzle_scale: 1.0,
        unions: vec![268.0, 1060.0, tube.length() - 172.0],
        plug_scale: 1.0,
        car: [0.0, 0.0],
        car_scale: 0.95,
        table: Some(140.0),
        tube,
    }
}

/// The compact layout for narrow binnacles, 1200 × 540 px (scale 0.438 in the GT-R).
#[must_use]
pub fn compact() -> Layout {
    let tube = Tube {
        start: [-520.0, -220.0],
        end: [200.0, 10.0],
        turn: 44.0,
        outer: 17.0,
        bore: 12.4,
    };
    Layout {
        name: "compact",
        view: [-600.0, -270.0, 1200.0, 540.0],
        frame: false,
        nozzles: (-3..=3).map(|k| f64::from(k) * 98.0 - 190.0).collect(),
        tip: -138.0,
        nozzle_scale: 1.5,
        unions: vec![150.0, tube.length() - 120.0],
        plug_scale: 1.28,
        car: [-190.0, 52.0],
        car_scale: 1.3,
        table: None,
        tube,
    }
}

/// Signed distance to a rounded rectangle, negative inside.
#[must_use]
pub fn rounded([x, y]: [f64; 2], [cx, cy]: [f64; 2], [w, h]: [f64; 2], r: f64) -> f64 {
    let (qx, qy) = ((x - cx).abs() - w + r, (y - cy).abs() - h + r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// Width of the frame's rim, of the window's rolled lip and of the metal round it.
pub const RIM: f64 = 14.0;
/// Width of the window's lip.
pub const LIP: f64 = 9.0;
const FLANGE: f64 = 12.0;
/// Top of the window. The rake stands on it.
pub const WINDOW_TOP: f64 = -199.0;
const WINDOW_BOTTOM: f64 = 214.0;
/// Centre and half size of the frame.
const FRAME: ([f64; 2], [f64; 2]) = ([0.0, -35.0], [720.0, 274.0]);

/// The milled frame: a rim, and a window whose walls run like a wind tunnel's in plan, narrowing
/// from the rake to the car and opening again behind it.
pub struct Milled {
    half: Curve,
}

impl Milled {
    /// The frame's shape.
    #[must_use]
    pub fn new() -> Self {
        Self {
            half: Curve::new(&[
                [-240.0, 446.0],
                [-199.0, 440.0],
                [-150.0, 431.0],
                [-90.0, 420.0],
                [0.0, 416.0],
                [90.0, 417.0],
                [160.0, 423.0],
                [214.0, 431.0],
                [300.0, 440.0],
            ]),
        }
    }

    /// Distance to the frame's outer edge, positive inside.
    #[must_use]
    pub fn outer(&self, x: f64, y: f64) -> f64 {
        -rounded([x, y], FRAME.0, FRAME.1, 60.0)
    }

    /// Distance to the edge of the black recess inside the rim, positive in the recess.
    fn recess(&self, x: f64, y: f64) -> f64 {
        let (at, [w, h]) = FRAME;
        -rounded([x, y], at, [w - RIM, h - RIM], 60.0 - RIM)
    }

    /// Distance to the window's edge grown by `pad`, positive in the window; `k` rounds its corners.
    #[must_use]
    pub fn window(&self, x: f64, y: f64, pad: f64, k: f64) -> f64 {
        let row = y.clamp(-215.0, 230.0);
        let slope = 0.5 * (self.half.at(row + 1.0) - self.half.at(row - 1.0));
        let side = (self.half.at(row) + pad - x.abs()) / slope.hypot(1.0);
        smin(side, y - (WINDOW_TOP - pad), k)
    }

    /// Distance to the outer edge of the window's lip, positive inside.
    #[must_use]
    pub fn pocket(&self, x: f64, y: f64) -> f64 {
        smin(self.window(x, y, 0.0, 40.0), WINDOW_BOTTOM - y, 40.0)
    }

    /// Distance to the edge of the metal between the outer edge, the recess and the window's lip.
    #[must_use]
    pub fn metal(&self, x: f64, y: f64) -> f64 {
        self.outer(x, y)
            .min(smax(-self.recess(x, y), self.window(x, y, FLANGE, 26.0), 22.0))
            .min(-self.pocket(x, y))
    }
}

impl Default for Milled {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tube_is_one_smooth_line_from_end_to_end() {
        for l in [full(), compact()] {
            let t = l.tube;
            let stations = t.stations();
            for p in stations.windows(2) {
                let [dx, dy] = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
                let along = (dx * p[0][2] + dy * p[0][3]) / dx.hypot(dy);
                assert!(along > 0.998, "{}: a kink at {:?}", l.name, p[0]);
            }
            let end = t.at(t.length());
            assert!((end[0] - t.end[0]).hypot(end[1] - t.end[1]) < 1.0e-9);
        }
    }

    #[test]
    fn the_frame_stays_inside_the_cockpit_envelope() {
        let f = Milled::new();
        for i in -760..=760 {
            for j in -330..=250 {
                let (x, y) = (f64::from(i), f64::from(j));
                if f.outer(x, y) > 0.0 {
                    // 1200..2640 by 1515..2075 on screen.
                    assert!(x.abs() <= 720.0 && (-320.0..=240.0).contains(&y));
                }
            }
        }
    }

    #[test]
    fn nozzles_and_car_keep_clear_of_the_window() {
        let (l, f) = (full(), Milled::new());
        for x in &l.nozzles {
            assert!(f.pocket(*x, l.tip) > LIP + 20.0);
        }
        for i in -120..=120 {
            let y = f64::from(i) * l.car_scale;
            assert!(f.pocket(60.0 * l.car_scale, y) > 60.0);
        }
    }
}
