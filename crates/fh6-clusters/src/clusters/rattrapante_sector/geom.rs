//! Board v3's geometry (`D:\FH6\dashes\rattrapante_sector\boards\v3\gen3.mjs`, `VIEWS`) and the
//! piecewise rpm scale. Local 4K px around the anchor, y down; dial angles in degrees clockwise
//! from 12 o'clock about the hidden pivot `(0, piv)`.

use super::tiles::Area;
use fh6_kit::{deg, vec2, Rect, Vec2};

/// The fan's left end: idle sits here (degrees from 12 o'clock).
pub const FAN_DEG: f32 = 55.0;
/// The limiter's angle: the red sector runs from 12 o'clock (the live shift point) to here.
pub const LIMIT_DEG: f32 = 20.0;
/// The rail runs the whole fan, both sides (the plate's rail, ±55°).
pub const RAIL_DEG: f32 = 55.0;

/// One view's geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geom {
    /// Pivot below the anchor.
    pub piv: f32,
    /// Rail outer radius and width.
    pub rail: [f32; 2],
    /// Chapter track (flange): inner and outer radius.
    pub track: [f32; 2],
    /// Applied batons: inner and outer radius, width.
    pub baton: [f32; 3],
    /// Double baton at 12 o'clock: bar width and gap.
    pub double: [f32; 2],
    /// Printed numerals: radius and cap height.
    pub num: [f32; 2],
    /// Gear lens: inner and outer radius, half angle (degrees), gear cap height.
    pub lens: [f32; 4],
    /// Where the hands fade out at the envelope's bottom (top, bottom).
    pub hand_fade: [f32; 2],
    /// The movement's bridge covers the hands' roots, so they need no fade there: it comes on
    /// between these angles (degrees), where the bridge ends. Equal where there is no bridge.
    pub bridge_deg: [f32; 2],
    /// Hand tip radius (the main hand) and root radius.
    pub tip: f32,
    /// Hand root radius (out of the envelope at 12 o'clock).
    pub root: f32,
    /// True when the split-seconds mechanism shows (cockpit).
    pub mech: bool,
    /// Speed digits centre and cap height.
    pub speed: [f32; 3],
    /// Unit label centre.
    pub unit: Vec2,
    /// Shot group centre and px per rpm.
    pub shot: [f32; 3],
    /// The logo zone: the car's emblem or wordmark, or the driver's name.
    pub name_zone: Rect,
    /// The envelope (local).
    pub env: Rect,
    /// Sprite frames, pivot-relative (as the recipe renders them).
    pub hand_frame: Rect,
    /// The split hand's frame.
    pub split_frame: Rect,
    /// The 1,000 rpm baton's frame (at 12 o'clock).
    pub baton_frame: Rect,
    /// The frame of the sapphire and its setting.
    pub lens_frame: Rect,
    /// What the plate's picture shows, the parts with a picture of their own left out
    /// (anchor-relative).
    pub plate: &'static [Area],
}

/// The cockpit view (board v3 `VIEWS.cockpit`).
pub const COCKPIT: Geom = Geom {
    piv: 640.0,
    rail: [878.0, 22.0],
    track: [826.0, 852.0],
    baton: [790.0, 822.0, 14.0],
    double: [9.0, 7.0],
    num: [770.0, 25.2],
    lens: [500.0, 740.0, 13.0, 210.0],
    hand_fade: [206.0, 240.0],
    bridge_deg: [39.5, 42.5],
    tip: 842.0,
    root: 380.0,
    mech: true,
    speed: [420.0, 45.0, 100.0],
    unit: Vec2 { x: 420.0, y: 118.0 },
    shot: [420.0, 186.0, 0.14],
    name_zone: Rect {
        min: Vec2 { x: 470.0, y: 194.0 },
        max: Vec2 { x: 694.0, y: 236.0 },
    },
    env: Rect {
        min: Vec2 { x: -720.0, y: -320.0 },
        max: Vec2 { x: 720.0, y: 240.0 },
    },
    hand_frame: Rect {
        min: Vec2 { x: -16.0, y: -848.0 },
        max: Vec2 { x: 16.0, y: -376.0 },
    },
    split_frame: Rect {
        min: Vec2 { x: -6.0, y: -848.0 },
        max: Vec2 { x: 6.0, y: -376.0 },
    },
    baton_frame: Rect {
        min: Vec2 { x: -11.0, y: -826.0 },
        max: Vec2 { x: 11.0, y: -786.0 },
    },
    lens_frame: Rect {
        min: Vec2 { x: -182.0, y: -752.0 },
        max: Vec2 { x: 182.0, y: -472.0 },
    },
    plate: &[
        fan([787.0, 881.0], 640.0),
        // The movement's plate, its boss round the right lever's pivot, and the shift counter.
        disc(0.0, 640.0, 551.0),
        disc(300.0, 196.0, 56.0),
        disc(-455.0, 170.0, 62.0),
    ],
};

/// The hood view (board v3 `VIEWS.hood`): no mechanism, wider and lower.
pub const HOOD: Geom = Geom {
    piv: 644.0,
    rail: [844.0, 20.0],
    track: [796.0, 820.0],
    baton: [762.0, 792.0, 12.0],
    double: [8.0, 6.0],
    num: [742.0, 22.0],
    lens: [516.0, 712.0, 13.0, 160.0],
    hand_fade: [150.0, 180.0],
    bridge_deg: [0.0, 0.0],
    tip: 812.0,
    root: 444.0,
    mech: false,
    speed: [410.0, 60.0, 80.0],
    unit: Vec2 { x: 410.0, y: 122.0 },
    shot: [780.0, 70.0, 0.14],
    name_zone: Rect {
        min: Vec2 { x: -868.0, y: 58.0 },
        max: Vec2 { x: -650.0, y: 102.0 },
    },
    env: Rect {
        min: Vec2 { x: -880.0, y: -220.0 },
        max: Vec2 { x: 880.0, y: 180.0 },
    },
    hand_frame: Rect {
        min: Vec2 { x: -16.0, y: -818.0 },
        max: Vec2 { x: 16.0, y: -440.0 },
    },
    split_frame: Rect {
        min: Vec2 { x: -6.0, y: -818.0 },
        max: Vec2 { x: 6.0, y: -440.0 },
    },
    baton_frame: Rect {
        min: Vec2 { x: -10.0, y: -796.0 },
        max: Vec2 { x: 10.0, y: -758.0 },
    },
    lens_frame: Rect {
        min: Vec2 { x: -176.0, y: -724.0 },
        max: Vec2 { x: 176.0, y: -488.0 },
    },
    plate: &[fan([759.0, 847.0], 644.0), disc(-385.0, 112.0, 62.0)],
};

/// A band of the whole fan round a pivot `piv` under the anchor.
const fn fan(r: [f32; 2], piv: f32) -> Area {
    Area::Fan {
        center: Vec2 { x: 0.0, y: piv },
        r,
        turn: [0.0, FAN_DEG + 0.4],
    }
}

const fn disc(x: f32, y: f32, radius: f32) -> Area {
    Area::Disc {
        center: Vec2 { x, y },
        radius,
    }
}

/// The cockpit's movement. Rectangles are the sprites' frames: the wheels' are pivot-relative, the
/// others anchor-relative.
pub mod mech {
    use super::{disc, Area, Rect, Vec2, COCKPIT};

    const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect {
            min: Vec2 { x: x0, y: y0 },
            max: Vec2 { x: x1, y: y1 },
        }
    }

    /// The chronograph wheel (under the main hand), its visible top.
    pub const CHRONO: Rect = rect(-176.0, -446.0, 176.0, -388.0);
    /// The split-seconds wheel (under the split hand): the ±53° that can come into view.
    pub const SPLIT: Rect = rect(-388.0, -486.0, 388.0, -238.0);
    /// The left clamp lever with its closed shoe on the rim, and its pivot.
    pub const LEVER_L: Rect = rect(-292.0, 126.0, -124.0, 206.0);
    /// The left lever's pivot.
    pub const LEVER_L_PIVOT: Vec2 = Vec2 { x: -238.0, y: 173.0 };
    /// How far the left lever opens (degrees; its shoe lifts off the rim).
    pub const LEVER_L_OPEN: f32 = -6.0;
    /// The right clamp lever.
    pub const LEVER_R: Rect = rect(124.0, 124.0, 332.0, 228.0);
    /// The right lever's pivot.
    pub const LEVER_R_PIVOT: Vec2 = Vec2 { x: 300.0, y: 196.0 };
    /// How far the right lever opens (degrees).
    pub const LEVER_R_OPEN: f32 = 3.6;
    /// Column wheel centre.
    pub const COLUMN: Vec2 = Vec2 { x: -300.0, y: 190.0 };
    /// The column wheel's sprite half size.
    pub const COLUMN_HALF: f32 = 38.0;
    /// The half size of the sprite of its screw, which stands still.
    pub const COLUMN_SCREW_HALF: f32 = 14.0;
    /// Seven columns: the wheel's picture repeats every pitch, and one step is half of it.
    pub const COLUMN_PERIOD_DEG: f32 = 360.0 / 7.0;
    /// One step of the column wheel.
    pub const COLUMN_STEP_DEG: f32 = COLUMN_PERIOD_DEG / 2.0;
    /// The bridge along the bottom, over the hands' roots.
    pub const BRIDGE: Rect = rect(-396.0, 208.0, 396.0, 240.0);
    /// Where the split-seconds wheel and its shadow show (anchor-relative): above the bridge.
    pub const SHOWN: Rect = rect(-306.0, 128.0, 306.0, 228.0);
    /// What of the wheel, of its shadow and of its teeth lies there (anchor-relative).
    pub const SPLIT_DISC: [Area; 1] = [disc(0.0, COCKPIT.piv, 488.0)];
    /// See [`SPLIT_DISC`].
    pub const SPLIT_SHADOW: [Area; 1] = [disc(0.0, COCKPIT.piv, 488.0 + WHEEL_THROW)];
    /// See [`SPLIT_DISC`].
    pub const SPLIT_TEETH: [Area; 1] = [Area::Fan {
        center: Vec2 { x: 0.0, y: COCKPIT.piv },
        r: [471.0, 488.0],
        turn: [0.0, 40.0],
    }];
    /// How far a lever throws its shadow onto the split-seconds wheel (px): the key stands 38
    /// degrees up, so 1.28 px for each px of height.
    pub const LEVER_THROW: f32 = 11.0;
    /// How far the split-seconds wheel throws its onto the chronograph wheel.
    pub const WHEEL_THROW: f32 = 20.0;
}

impl Geom {
    /// The geometry of a view (chase uses the hood's).
    #[must_use]
    pub fn of(view: fh6_kit::View) -> &'static Geom {
        match view {
            fh6_kit::View::Cockpit => &COCKPIT,
            _ => &HOOD,
        }
    }

    /// The pivot (anchor-relative).
    #[must_use]
    pub fn pivot(&self) -> Vec2 {
        vec2(0.0, self.piv)
    }

    /// A point `r` from the pivot at dial angle `a` (degrees clockwise from 12 o'clock).
    #[must_use]
    pub fn at(&self, r: f32, a: f32) -> Vec2 {
        let t = a.to_radians();
        vec2(r * t.sin(), self.piv - r * t.cos())
    }

    /// How far the root of a hand at dial angle `a` fades before the envelope's bottom edge: 1 is all
    /// the way, 0 (behind the bridge, which covers it) not at all.
    #[must_use]
    pub fn hand_leaves(&self, a: f32) -> f32 {
        let [on, all] = self.bridge_deg;
        if all > on {
            ((a.abs() - on) / (all - on)).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// What the picture of the sapphire's setting shows: a frame 14 px wide on the sector's border.
    #[must_use]
    pub fn setting(&self) -> [Area; 3] {
        const HALF: f32 = 8.5;
        let [r0, r1, half, _] = self.lens;
        // The sides are as wide as the arcs, so their edges stand off by an angle that shrinks
        // outwards.
        let side = (HALF / r0).to_degrees();
        let band = |r: [f32; 2], from: f32| Area::Fan {
            center: self.pivot(),
            r,
            turn: [from, half + side],
        };
        [
            band([r0 - HALF, r0 + HALF], 0.0),
            band([r1 - HALF, r1 + HALF], 0.0),
            band([r0 - HALF, r1 + HALF], half - side),
        ]
    }

    /// What the picture of the sapphire's reflections shows: the sector inside its setting.
    #[must_use]
    pub fn sapphire(&self) -> [Area; 1] {
        let [r0, r1, half, _] = self.lens;
        [Area::Fan {
            center: self.pivot(),
            r: [r0 + 5.0, r1 - 5.0],
            turn: [0.0, half],
        }]
    }

    /// A pivot-relative frame placed in anchor space (unrotated).
    #[must_use]
    pub fn placed(&self, frame: Rect) -> Rect {
        Rect::from_points(frame.min + self.pivot(), frame.max + self.pivot())
    }
}

/// The kit's angle (radians clockwise from 3 o'clock) of a dial angle (degrees clockwise from
/// 12 o'clock).
#[must_use]
pub fn kit_angle(a: f32) -> f32 {
    deg(a - 90.0)
}

/// The rpm scale: idle at −55°, the live shift point at 12 o'clock, the limiter at +20°
/// (rev-limiter spec RL15: the sector's end follows `limiter_rpm`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// Idle rpm.
    pub idle: f32,
    /// Shift rpm (12 o'clock).
    pub shift: f32,
    /// Limiter rpm (+20°).
    pub limit: f32,
}

impl Default for Scale {
    fn default() -> Self {
        Self {
            idle: 900.0,
            shift: 7760.0,
            limit: 8000.0,
        }
    }
}

impl Scale {
    /// The scale from the frame's revs, kept ordered: idle below shift below the limiter, each
    /// gap at least 100 rpm, whatever the packet holds.
    #[must_use]
    pub fn new(idle: f32, shift: f32, limit: f32) -> Self {
        let finite = |v: f32, d: f32| if v.is_finite() { v } else { d };
        let limit = finite(limit, 8000.0).max(1200.0);
        let idle = finite(idle, 0.0).clamp(0.0, limit - 400.0);
        let shift = finite(shift, limit).clamp(idle + 200.0, limit - 100.0);
        Self { idle, shift, limit }
    }

    /// The dial angle of `rpm` (degrees clockwise from 12 o'clock), within −55..=+20.
    #[must_use]
    pub fn angle(&self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm } else { self.idle };
        if rpm <= self.shift {
            (-FAN_DEG + FAN_DEG * (rpm - self.idle) / (self.shift - self.idle)).max(-FAN_DEG)
        } else {
            (LIMIT_DEG * (rpm - self.shift) / (self.limit - self.shift)).min(LIMIT_DEG)
        }
    }

    /// Arc length per 100 rpm at radius `r` below the shift point (px).
    #[cfg(test)]
    #[must_use]
    pub fn px_per_100_below(&self, r: f32) -> f32 {
        r * FAN_DEG.to_radians() * 100.0 / (self.shift - self.idle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rail_meets_the_envelope_as_the_board_draws_it() {
        // AGENTS.md: arc top y = −240 and ends y = +135.3 at R 880.
        let g = COCKPIT;
        assert!((g.piv - 880.0 - -240.0).abs() < 1e-3);
        assert!((g.piv - 880.0 * FAN_DEG.to_radians().cos() - 135.3).abs() < 0.05);
        // The rail itself (R 878) tops out inside the envelope.
        assert!(g.piv - g.rail[0] >= g.env.min.y);
    }

    #[test]
    fn the_plate_starts_inside_the_batons_and_ends_outside_the_rail() {
        for g in [COCKPIT, HOOD] {
            let Some(Area::Fan { center, r, .. }) = g.plate.first() else {
                panic!("the fan comes first");
            };
            assert_eq!(*center, g.pivot());
            assert!(r[0] < g.baton[0] - 2.0 && r[1] > g.rail[0] + 2.0);
        }
    }

    #[test]
    fn a_hand_is_gone_before_the_envelopes_edge() {
        for g in [COCKPIT, HOOD] {
            assert_eq!(g.hand_fade[1], g.env.max.y, "gone at the edge");
        }
        for a in [-55.0, -43.0] {
            assert_eq!(COCKPIT.hand_leaves(a), 1.0, "{a}: beside the bridge");
        }
        assert_eq!(COCKPIT.hand_leaves(-20.0), 0.0, "behind the bridge");
        assert_eq!(HOOD.hand_leaves(0.0), 1.0, "the hood has none");
        // A hand has left all the way before its root comes out beside the bridge.
        let clear = (mech::BRIDGE.max.x / (COCKPIT.piv - 228.0)).atan().to_degrees();
        assert!(COCKPIT.bridge_deg[1] < clear, "{clear}");
    }

    #[test]
    fn the_fans_fit_their_envelopes() {
        // Cockpit tip chord 2 R sin(55°) ≤ 1440; hood sagitta R (1 − cos 55°) ≤ 400.
        let half = FAN_DEG.to_radians();
        assert!(2.0 * COCKPIT.rail[0] * half.sin() <= 1440.0);
        assert!(HOOD.rail[0] * (1.0 - half.cos()) <= 400.0);
        assert!(2.0 * HOOD.rail[0] * half.sin() <= 1760.0);
        for g in [COCKPIT, HOOD] {
            assert!(g.piv - g.rail[0] >= g.env.min.y, "rail crest inside the envelope");
            for a in [-FAN_DEG, FAN_DEG] {
                let p = g.at(g.rail[0], a);
                assert!(p.x.abs() <= g.env.max.x, "rail end inside the envelope");
            }
        }
    }

    #[test]
    fn the_scale_puts_shift_at_twelve_and_the_limiter_at_twenty() {
        let s = Scale::new(900.0, 7760.0, 8000.0);
        assert!((s.angle(900.0) + 55.0).abs() < 1e-4);
        assert!(s.angle(7760.0).abs() < 1e-4);
        assert!((s.angle(8000.0) - 20.0).abs() < 1e-4);
        assert!((s.angle(9000.0) - 20.0).abs() < 1e-4, "pinned at the stop");
        assert!((s.angle(0.0) + 55.0).abs() < 1e-4, "pinned at idle");
        // Monotonic.
        let mut last = -100.0;
        for k in 0..=90 {
            let a = s.angle(k as f32 * 100.0);
            assert!(a >= last);
            last = a;
        }
    }

    #[test]
    fn the_sector_end_follows_the_limiter_not_a_numeral() {
        // RL15: at every listed limiter the +20° stop is the limiter rpm.
        for (idle, shift, limit) in [
            (900.0, 7760.0, 8000.0),
            (800.0, 6800.0, 7000.0),
            (1500.0, 11500.0, 12000.0),
            (700.0, 4300.0, 4500.0),
            (900.0, 8600.0, 8700.0),
            (1000.0, 9300.0, 9500.0),
        ] {
            let s = Scale::new(idle, shift, limit);
            assert!((s.angle(limit) - LIMIT_DEG).abs() < 1e-3, "limit {limit}");
            assert!(s.angle(limit - 1.0) < LIMIT_DEG);
        }
    }

    #[test]
    fn px_per_100_rpm_follows_the_car() {
        // Board v3's piecewise scale: below the shift point the 55° span holds idle..shift, so at
        // the track's mid radius (839) 9,000/900 (shift 8,700) reads 10.3 px per 100 rpm and a
        // 4,500 diesel (700 idle, 4,300 shift) 22.4 px. (AGENTS.md's 10.8 / 14.1 / 8.3 / 23.0
        // were for the pre-board 110° linear fan.)
        let mid = 0.5 * (COCKPIT.track[0] + COCKPIT.track[1]);
        let cases = [
            ((900.0, 8700.0, 9000.0), 10.3),
            ((800.0, 6800.0, 7000.0), 13.4),
            ((1500.0, 11600.0, 12000.0), 8.0),
            ((700.0, 4300.0, 4500.0), 22.4),
        ];
        for ((idle, shift, limit), want) in cases {
            let s = Scale::new(idle, shift, limit);
            let got = s.px_per_100_below(mid);
            assert!((got - want).abs() < 0.25, "{limit}/{idle}: {got}");
        }
    }

    #[test]
    fn a_hostile_scale_stays_ordered() {
        for (i, s, l) in [
            (f32::NAN, f32::NAN, f32::NAN),
            (0.0, 0.0, 0.0),
            (9000.0, 100.0, 5000.0),
            (-50.0, 1e9, 1e9),
        ] {
            let k = Scale::new(i, s, l);
            assert!(k.idle < k.shift && k.shift < k.limit, "{k:?}");
            assert!(k.angle(f32::NAN).is_finite());
        }
    }

    #[test]
    fn the_sprite_frames_match_the_recipe() {
        // The recipe renders the hands from 6 px past the tip to 4 px under the root.
        for g in [COCKPIT, HOOD] {
            assert!((g.hand_frame.min.y + g.tip + 6.0).abs() < 1e-3);
            assert!((g.hand_frame.max.y + g.root - 4.0).abs() < 1e-3);
            assert!((g.split_frame.min.y - g.hand_frame.min.y).abs() < 1e-3);
        }
    }
}
