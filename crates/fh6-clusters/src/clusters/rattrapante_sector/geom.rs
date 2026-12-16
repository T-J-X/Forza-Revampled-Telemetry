//! Board v3's geometry (`D:\FH6\dashes\rattrapante_sector\boards\v3\gen3.mjs`, `VIEWS`) and the
//! piecewise rpm scale. Local 4K px around the anchor, y down; dial angles in degrees clockwise
//! from 12 o'clock about the hidden pivot `(0, piv)`.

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
    /// Dial fade (top, bottom) and the hands' fade.
    pub fade: [f32; 2],
    /// The hands' fade (top, bottom).
    pub hand_fade: [f32; 2],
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
    /// Logo zone centre (a 44 px square).
    pub logo: Vec2,
    /// The wide logo zone that holds a custom name.
    pub name_zone: Rect,
    /// The envelope (local).
    pub env: Rect,
    /// Sprite frames, pivot-relative (as the recipe renders them).
    pub hand_frame: Rect,
    /// The split hand's frame.
    pub split_frame: Rect,
    /// The 1,000 rpm baton's frame (at 12 o'clock).
    pub baton_frame: Rect,
    /// The lens setting's frame.
    pub lens_frame: Rect,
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
    fade: [200.0, 240.0],
    hand_fade: [206.0, 240.0],
    tip: 842.0,
    root: 380.0,
    mech: true,
    speed: [420.0, 45.0, 100.0],
    unit: Vec2 { x: 420.0, y: 118.0 },
    shot: [420.0, 186.0, 0.14],
    logo: Vec2 { x: 672.0, y: 214.0 },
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
        min: Vec2 { x: -180.0, y: -750.0 },
        max: Vec2 { x: 181.0, y: -471.0 },
    },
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
    fade: [132.0, 180.0],
    hand_fade: [150.0, 180.0],
    tip: 812.0,
    root: 444.0,
    mech: false,
    speed: [410.0, 60.0, 80.0],
    unit: Vec2 { x: 410.0, y: 122.0 },
    shot: [780.0, 70.0, 0.14],
    logo: Vec2 { x: -790.0, y: 80.0 },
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
        min: Vec2 { x: -174.0, y: -722.0 },
        max: Vec2 { x: 174.0, y: -487.0 },
    },
};

/// The cockpit's split-seconds mechanism (board v3 `wheel`, `jawA`, `colW`, `pivScrew`).
pub mod mech {
    use fh6_kit::{Rect, Vec2};

    /// Ruby chaton radius on the split-seconds wheel (wheel R 480 − 46).
    pub const RUBY_R: f32 = 434.0;
    /// The ruby travels 0.4° per degree of the split hand, within ±16°.
    pub const RUBY_GAIN: f32 = 0.4;
    /// The ruby's travel limit (degrees).
    pub const RUBY_MAX: f32 = 16.0;
    /// Tooth pitch (degrees): the teeth sprite turns modulo one pitch.
    pub const PITCH: f32 = 0.9;
    /// The wheel turns this many degrees per degree of the split hand.
    pub const WHEEL_GAIN: f32 = 0.25;
    /// Column wheel centre (anchor-relative) and its sprite half size.
    pub const COLUMN: Vec2 = Vec2 { x: -300.0, y: 204.0 };
    /// The column wheel's sprite half size.
    pub const COLUMN_HALF: f32 = 40.0;
    /// One column step (seven columns: a step is half a column pitch).
    pub const COLUMN_STEP_DEG: f32 = 360.0 / 14.0;
    /// Ruby sprite half size.
    pub const RUBY_HALF: f32 = 34.0;
    /// Teeth sprite frame, pivot-relative.
    pub const TEETH: Rect = Rect {
        min: Vec2 { x: -292.0, y: -488.0 },
        max: Vec2 { x: 292.0, y: -392.0 },
    };
    /// Clamp sprite frame, pivot-relative.
    pub const CLAMP: Rect = Rect {
        min: Vec2 { x: -292.0, y: -506.0 },
        max: Vec2 { x: 320.0, y: -394.0 },
    };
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
