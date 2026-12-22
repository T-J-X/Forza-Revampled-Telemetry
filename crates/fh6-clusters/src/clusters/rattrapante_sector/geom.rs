//! Board v4.1's geometry (`D:\FH6\dashes\rattrapante_sector\boards\v4\proto\board4.mjs`, `G`) and
//! the piecewise rpm scale. Local 4K px around the anchor, y down; dial angles in degrees clockwise
//! from 12 o'clock about the hidden pivot `(0, piv)`.

use super::tiles::Area;
use fh6_kit::cluster::LIMITER_IN_PCT;
use fh6_kit::{deg, vec2, Rect, Vec2};

/// The fan's left end (degrees from 12 o'clock): the scale is printed from here on, and no hand goes
/// further. Idle stands here in the cockpit, a little higher in the hood ([`Geom::fan`]).
pub const FAN_DEG: f32 = 55.0;
/// The limiter's angle: the red sector runs from 12 o'clock (the live shift point) to here.
pub const LIMIT_DEG: f32 = 20.0;
/// The rail runs the whole fan, both sides (the plate's rail, ±55°).
pub const RAIL_DEG: f32 = 55.0;

/// The air between a baton and the nearest corner of its numeral (px).
const NUMERAL_AIR: f32 = 10.2;
/// Half the main hand's width at its widest, and the air between it, at rest on the limiter, and the
/// numeral beside it (px).
const RESTING_HAND: f32 = 11.0 + 12.0;
/// The size of a numeral of two figures beside one of a single figure.
const TWO_FIGURES: f32 = 0.86;
/// How deep the double baton's blocks of lume are, from their outer end. Another px is the dark seam
/// between them and the gold (reference 06).
const LUME_DEPTH: f32 = 8.0;

/// The figures of a face: the advance widths of 0 to 9, and the cap height (em).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub width: [f32; 10],
    pub cap: f32,
}

impl Metrics {
    /// The printed numerals' own face, Jost 800.
    pub const JOST: Self = Self {
        width: [0.681, 0.527, 0.682, 0.643, 0.732, 0.669, 0.697, 0.626, 0.651, 0.697],
        cap: 0.70,
    };

    /// How wide the widest figure is at a cap height of 1.
    #[must_use]
    pub fn widest(&self) -> f32 {
        self.width.iter().copied().fold(0.0, f32::max) / self.cap.max(0.1)
    }

    /// The share of its size at which no figure is wider than `own`'s widest: a wide font of the
    /// driver's keeps to the room that the dash's own face has.
    #[must_use]
    pub fn fit(&self, own: &Self) -> f32 {
        (own.widest() / self.widest().max(0.01)).min(1.0)
    }
}

/// One view's geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geom {
    /// Pivot below the anchor.
    pub piv: f32,
    /// How far left of 12 o'clock idle stands (degrees): where a hand at rest shows whole.
    pub fan: f32,
    /// Rail outer radius and width.
    pub rail: [f32; 2],
    /// Chapter track (flange): inner and outer radius.
    pub track: [f32; 2],
    /// Applied batons: inner and outer radius, width.
    pub baton: [f32; 3],
    /// Double baton at 12 o'clock: bar width and gap.
    pub double: [f32; 2],
    /// Printed numerals: radius at 12 o'clock and cap height ([`Geom::numeral`]).
    pub num: [f32; 2],
    /// Cap height of the scale's unit, in the free end of the track.
    pub legend: f32,
    /// Gear lens: inner and outer radius, half angle (degrees), gear cap height.
    pub lens: [f32; 4],
    /// Where the hands fade out at the envelope's bottom (top, bottom).
    pub hand_fade: [f32; 2],
    /// The hood's black dial under the print, which has to read over a white bonnet too: solid down to
    /// the first, gone at the second (anchor-relative). The cockpit has its case, or the app's black
    /// glass.
    pub ground: Option<[f32; 2]>,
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
    pub double_frame: Rect,
    /// The frame of the sapphire and its setting.
    pub lens_frame: Rect,
    /// The frames of the light that the lamps throw, and of what the track holds back of its own: from
    /// the track up to the shift point, from the red sector, from the double baton's inlay.
    pub shift_light: Rect,
    /// See [`Geom::shift_light`].
    pub red_light: Rect,
    /// See [`Geom::shift_light`].
    pub inlay_light: Rect,
    /// See [`Geom::shift_light`].
    pub shade_frame: Rect,
    /// What the plate's picture shows, the parts with a picture of their own left out
    /// (anchor-relative).
    pub plate: &'static [Area],
}

/// The cockpit view.
pub const COCKPIT: Geom = Geom {
    piv: 640.0,
    fan: FAN_DEG,
    rail: [878.0, 22.0],
    track: [826.0, 852.0],
    baton: [794.0, 822.0, 14.0],
    double: [12.0, 4.0],
    num: [768.5, 31.0],
    legend: 16.0,
    lens: [500.0, 730.0, 13.0, 196.0],
    hand_fade: [206.0, 240.0],
    ground: None,
    bridge_deg: [39.5, 42.5],
    tip: 842.0,
    root: 380.0,
    mech: true,
    speed: [425.0, 75.0, 100.0],
    unit: Vec2 { x: 425.0, y: 152.5 },
    shot: [-455.0, 170.0, 0.14],
    name_zone: Rect {
        min: Vec2 { x: 331.0, y: 171.5 },
        max: Vec2 { x: 519.0, y: 213.5 },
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
        max: Vec2 { x: 11.0, y: -790.0 },
    },
    double_frame: Rect {
        min: Vec2 { x: -18.0, y: -828.0 },
        max: Vec2 { x: 18.0, y: -790.0 },
    },
    lens_frame: Rect {
        min: Vec2 { x: -182.0, y: -752.0 },
        max: Vec2 { x: 182.0, y: -472.0 },
    },
    shift_light: Rect {
        min: Vec2 { x: -130.0, y: -882.0 },
        max: Vec2 { x: 34.0, y: -786.0 },
    },
    red_light: Rect {
        min: Vec2 { x: -34.0, y: -882.0 },
        max: Vec2 { x: 336.0, y: -738.0 },
    },
    inlay_light: Rect {
        min: Vec2 { x: -20.0, y: -840.0 },
        max: Vec2 { x: 20.0, y: -800.0 },
    },
    shade_frame: Rect {
        min: Vec2 { x: -140.0, y: -856.0 },
        max: Vec2 { x: 320.0, y: -748.0 },
    },
    plate: &[
        fan([787.0, 881.0], 640.0),
        // The movement's plate, its bosses round the column wheel, the right arm's pivot and the feet of
        // the blade springs, and the shift counter.
        disc(0.0, 640.0, 551.0),
        disc(-300.0, 190.0, 56.0),
        disc(300.0, 196.0, 56.0),
        disc(-222.0, 135.0, 19.0),
        disc(222.0, 135.0, 19.0),
        disc(-455.0, 170.0, 62.0),
    ],
};

/// The hood view: no mechanism, wider and lower.
pub const HOOD: Geom = Geom {
    piv: 644.0,
    // The envelope cuts the fan's end off here: at -55 degrees no hand would show.
    fan: 48.75,
    rail: [844.0, 20.0],
    track: [796.0, 820.0],
    baton: [766.0, 792.0, 12.0],
    double: [10.0, 4.0],
    num: [740.5, 31.0],
    legend: 15.0,
    lens: [510.0, 702.0, 13.0, 158.0],
    hand_fade: [150.0, 180.0],
    ground: Some([182.0, 220.0]),
    bridge_deg: [0.0, 0.0],
    tip: 812.0,
    root: 444.0,
    mech: false,
    speed: [366.0, 52.0, 80.0],
    unit: Vec2 { x: 366.0, y: 119.0 },
    shot: [-369.0, 112.0, 0.14],
    name_zone: Rect {
        min: Vec2 { x: 257.0, y: 137.7 },
        max: Vec2 { x: 475.0, y: 179.7 },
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
        max: Vec2 { x: 10.0, y: -762.0 },
    },
    double_frame: Rect {
        min: Vec2 { x: -16.0, y: -798.0 },
        max: Vec2 { x: 16.0, y: -762.0 },
    },
    lens_frame: Rect {
        min: Vec2 { x: -176.0, y: -724.0 },
        max: Vec2 { x: 176.0, y: -488.0 },
    },
    shift_light: Rect {
        min: Vec2 { x: -126.0, y: -848.0 },
        max: Vec2 { x: 34.0, y: -758.0 },
    },
    red_light: Rect {
        min: Vec2 { x: -34.0, y: -848.0 },
        max: Vec2 { x: 325.0, y: -712.0 },
    },
    inlay_light: Rect {
        min: Vec2 { x: -20.0, y: -810.0 },
        max: Vec2 { x: 20.0, y: -770.0 },
    },
    shade_frame: Rect {
        min: Vec2 { x: -140.0, y: -824.0 },
        max: Vec2 { x: 320.0, y: -721.0 },
    },
    plate: &[fan([759.0, 847.0], 644.0), disc(-369.0, 112.0, 62.0)],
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

/// The cockpit's own case, as the recipe's `parts::case` cuts it: black glass that follows the fan
/// 12 px outside the rail, in a chamfer 3 px wide.
pub mod case {
    use super::{Area, Rect, Vec2, COCKPIT};

    /// The frame of the picture of the chamfer and of the glass along it (anchor-relative).
    pub const FRAME: Rect = Rect {
        min: Vec2 { x: -740.0, y: -256.0 },
        max: Vec2 { x: 740.0, y: 258.0 },
    };

    /// What that picture shows.
    pub const RIM: [Area; 4] = [
        Area::Fan {
            center: Vec2 { x: 0.0, y: COCKPIT.piv },
            r: [877.5, 893.5],
            turn: [0.0, 57.0],
        },
        Area::Bar {
            ends: [Vec2 { x: 0.0, y: 247.7 }, Vec2 { x: 575.0, y: 246.5 }],
            half: 8.6,
        },
        Area::Bar {
            ends: [Vec2 { x: 540.0, y: 248.0 }, Vec2 { x: 640.0, y: 203.0 }],
            half: 14.0,
        },
        Area::Bar {
            ends: [Vec2 { x: 600.0, y: 231.0 }, Vec2 { x: 743.0, y: 137.0 }],
            half: 10.5,
        },
    ];

    /// The black inside it, clockwise from 12 o'clock: its edge lies under the picture's glass, 11 to
    /// 18 px inside the case's own.
    pub const BLACK: [Vec2; 22] = [
        Vec2 { x: 0.0, y: -245.5 },
        Vec2 { x: 107.9, y: -238.9 },
        Vec2 { x: 213.8, y: -219.3 },
        Vec2 { x: 316.5, y: -187.0 },
        Vec2 { x: 414.6, y: -142.5 },
        Vec2 { x: 507.2, y: -85.9 },
        Vec2 { x: 592.1, y: -18.4 },
        Vec2 { x: 669.8, y: 60.8 },
        Vec2 { x: 730.4, y: 141.5 },
        Vec2 { x: 629.6, y: 212.2 },
        Vec2 { x: 529.7, y: 244.0 },
        Vec2 { x: 0.0, y: 247.5 },
        Vec2 { x: -529.7, y: 244.0 },
        Vec2 { x: -629.6, y: 212.2 },
        Vec2 { x: -730.4, y: 141.5 },
        Vec2 { x: -669.8, y: 60.8 },
        Vec2 { x: -592.1, y: -18.4 },
        Vec2 { x: -507.2, y: -85.9 },
        Vec2 { x: -414.6, y: -142.5 },
        Vec2 { x: -316.5, y: -187.0 },
        Vec2 { x: -213.8, y: -219.3 },
        Vec2 { x: -107.9, y: -238.9 },
    ];
}

/// The cockpit's movement. Rectangles are the sprites' frames: those of the split-seconds wheel are
/// pivot-relative, the others anchor-relative.
pub mod mech {
    use super::{Area, Rect, Vec2, COCKPIT};

    const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect {
            min: Vec2 { x: x0, y: y0 },
            max: Vec2 { x: x1, y: y1 },
        }
    }

    /// The split-seconds wheel's teeth, as far as they can come into view. The ring they stand on
    /// lies in the plate's picture: turned steel looks the same at any angle.
    pub const TEETH: Rect = rect(-262.0, -484.0, 262.0, -400.0);
    /// The pitch of its 180 teeth (degrees).
    pub const PITCH_DEG: f32 = 2.0;
    /// Where the teeth show (anchor-relative).
    pub const TEETH_AREA: [Area; 1] = [Area::Fan {
        center: Vec2 { x: 0.0, y: COCKPIT.piv },
        r: [465.0, 482.0],
        turn: [0.0, 33.0],
    }];
    /// The wheel's one pair of steel pins, at 12 o'clock.
    pub const PINS: Rect = rect(-42.0, -460.0, 42.0, -426.0);
    /// Where the pair sits on the wheel, from the split hand's own angle: in sight at cruising revs.
    pub const PINS_AT_DEG: f32 = 14.0;
    /// Beyond this angle the arms and the bridge cover them.
    pub const PINS_SHOWN_DEG: f32 = 36.0;

    /// A part of the clamp that turns about its own screw: its picture closed, the screw, and how far
    /// it stands open (degrees).
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Hinged {
        pub rect: Rect,
        pub pivot: Vec2,
        pub open: f32,
    }

    /// The clamp's arms, left and right.
    pub const ARMS: [Hinged; 2] = [
        Hinged {
            rect: rect(-292.0, 122.0, -116.0, 206.0),
            pivot: Vec2 { x: -238.0, y: 173.0 },
            open: -5.0,
        },
        Hinged {
            rect: rect(116.0, 122.0, 332.0, 240.0),
            pivot: Vec2 { x: 300.0, y: 196.0 },
            open: 3.2,
        },
    ];
    /// Their blade springs, which bend with them: about its foot each one turns so far that its tip
    /// stays on the back of its arm.
    pub const BLADES: [Hinged; 2] = [
        Hinged {
            rect: rect(-234.0, 121.0, -142.0, 163.0),
            pivot: Vec2 { x: -222.0, y: 135.0 },
            open: -6.4,
        },
        Hinged {
            rect: rect(142.0, 121.0, 234.0, 163.0),
            pivot: Vec2 { x: 222.0, y: 135.0 },
            open: 7.6,
        },
    ];
    /// How far an arm and a blade throw their shadows (px): the key stands 38 degrees up, so 1.28 px
    /// for each px of height.
    pub const ARM_THROW: f32 = 11.0;
    /// See [`ARM_THROW`].
    pub const BLADE_THROW: f32 = 6.0;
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
    /// The bridge along the bottom, over the hands' roots, with the hump that holds the ruby.
    pub const BRIDGE: Rect = rect(-396.0, 184.0, 396.0, 240.0);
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

    /// Where the numeral of `k` thousand in `face` stands at dial angle `a`: the radius of its centre, and
    /// its cap height. The outermost corner of its box keeps the same air to the batons at every angle,
    /// and two figures are set a little smaller, so that they clear the gear lens as well.
    #[must_use]
    pub fn numeral(&self, face: &Metrics, k: u32, a: f32) -> [f32; 2] {
        let [half, cap] = self.figures(face, k);
        let (sin, cos) = a.to_radians().sin_cos();
        let reach = 0.5 * cap * cos.abs() + half * sin.abs();
        [self.baton[0] - NUMERAL_AIR - reach, cap]
    }

    /// Half the width of the numeral of `k` thousand, and its cap height.
    fn figures(&self, face: &Metrics, k: u32) -> [f32; 2] {
        let figure = |d: u32| face.width[(d % 10) as usize];
        let (share, em) = if k < 10 {
            (1.0, figure(k))
        } else {
            (TWO_FIGURES, figure(k / 10) + figure(k))
        };
        let cap = share * self.num[1] * face.fit(&Metrics::JOST);
        [0.5 * cap * em / face.cap.max(0.1), cap]
    }

    /// The dial angle of the numeral that belongs to the baton at `a`: the same, unless the hand at
    /// rest on the limiter would cover it. Then it stands just past that hand.
    #[must_use]
    pub fn numeral_deg(&self, face: &Metrics, k: u32, a: f32) -> f32 {
        let ([half, cap], (sin, cos)) = (self.figures(face, k), LIMIT_DEG.to_radians().sin_cos());
        let clear = RESTING_HAND + (half * cos).hypot(0.5 * cap * sin);
        let off = (clear / self.numeral(face, k, LIMIT_DEG)[0]).to_degrees();
        if LIMIT_DEG - a < off {
            LIMIT_DEG + off
        } else {
            a
        }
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

    /// How wide a gear of cap height `cap` may be: at its foot, where the lens is narrowest, it keeps 8 px
    /// to the setting on both sides.
    #[must_use]
    pub fn gear_room(&self, cap: f32) -> f32 {
        let [r0, r1, half, _] = self.lens;
        2.0 * ((0.5 * (r0 + r1 - cap)) * half.to_radians().sin() - 7.0 - 8.0)
    }

    /// What the picture of the sapphire's setting shows: a frame 14 px wide on the sector's border.
    #[must_use]
    pub fn setting(&self) -> [Area; 3] {
        self.border(8.5)
    }

    /// Where the light of the sapphire's bevel shows: on the bevel itself and on the setting.
    #[must_use]
    pub fn lens_light(&self) -> [Area; 3] {
        self.border(15.0)
    }

    /// A frame on the lens sector's border, `half_px` to either side of it.
    fn border(&self, half_px: f32) -> [Area; 3] {
        let [r0, r1, half, _] = self.lens;
        // The sides are as wide as the arcs, so their edges stand off by an angle that shrinks
        // outwards.
        let side = (half_px / r0).to_degrees();
        let band = |r: [f32; 2], from: f32| Area::Fan {
            center: self.pivot(),
            r,
            turn: [from, half + side],
        };
        [
            band([r0 - half_px, r0 + half_px], 0.0),
            band([r1 - half_px, r1 + half_px], 0.0),
            band([r0 - half_px, r1 + half_px], half - side),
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

    /// One of the double baton's two blocks of lume, its middle `x` px from 12 o'clock
    /// (pivot-relative): at the outer end of its bar.
    #[must_use]
    pub fn lume_block(&self, x: f32) -> Rect {
        let (width, outer) = (self.double[0], self.baton[1] + 2.0);
        Rect::from_points(vec2(x - 0.5 * width, -outer), vec2(x + 0.5 * width, LUME_DEPTH - outer))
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

/// The rpm scale: idle at the view's own angle, the live shift point at 12 o'clock, the limiter at +20°
/// (rev-limiter spec RL15: the sector's end follows `limiter_rpm`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// Idle rpm.
    pub idle: f32,
    /// Shift rpm (12 o'clock).
    pub shift: f32,
    /// Limiter rpm (+20°).
    pub limit: f32,
    /// How far left of 12 o'clock idle stands (degrees, [`Geom::fan`]).
    pub fan: f32,
}

impl Default for Scale {
    fn default() -> Self {
        Self {
            idle: 900.0,
            shift: 7760.0,
            limit: 8000.0,
            fan: FAN_DEG,
        }
    }
}

impl Scale {
    /// The scale from the frame's revs, kept ordered whatever the packet holds: idle at least 200 rpm
    /// below the shift point, and that no higher than the kit lets it come to the limiter
    /// ([`LIMITER_IN_PCT`]), or 100 rpm below it where that is higher.
    #[must_use]
    pub fn new(idle: f32, shift: f32, limit: f32) -> Self {
        let finite = |v: f32, d: f32| if v.is_finite() { v } else { d };
        let limit = finite(limit, 8000.0).max(1200.0);
        let idle = finite(idle, 0.0).clamp(0.0, limit - 400.0);
        let shift = finite(shift, limit).clamp(idle + 200.0, (limit - 100.0).max(LIMITER_IN_PCT * limit));
        Self {
            idle,
            shift,
            limit,
            fan: FAN_DEG,
        }
    }

    /// The same revs on a dial whose idle stands `fan` degrees left of 12 o'clock.
    #[must_use]
    pub fn on(self, fan: f32) -> Self {
        Self { fan, ..self }
    }

    /// The revs at which the printed scale begins: it runs on below idle to the track's end.
    #[must_use]
    pub fn lowest(&self) -> f32 {
        (self.idle - (FAN_DEG - self.fan) * (self.shift - self.idle) / self.fan).max(0.0)
    }

    /// The dial angle of `rpm` (degrees clockwise from 12 o'clock), within −55..=+20.
    #[must_use]
    pub fn angle(&self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm } else { self.idle };
        if rpm <= self.shift {
            (self.fan * ((rpm - self.idle) / (self.shift - self.idle) - 1.0)).max(-FAN_DEG)
        } else {
            (LIMIT_DEG * (rpm - self.shift) / (self.limit - self.shift)).min(LIMIT_DEG)
        }
    }

    /// Arc length per 100 rpm at radius `r` below the shift point (px).
    #[must_use]
    pub fn px_per_100_below(&self, r: f32) -> f32 {
        r * self.fan.to_radians() * 100.0 / (self.shift - self.idle)
    }

    /// The step of the fine ticks below the shift point (rpm) on a rail of radius `r`: the first that
    /// leaves 7.5 px between two of them, so that no engine turns them into a grey band.
    #[must_use]
    pub fn fine_step(&self, r: f32) -> u32 {
        [100, 250]
            .into_iter()
            .find(|&n| self.px_per_100_below(r) * n as f32 >= 750.0)
            .unwrap_or(500)
    }

    /// The step of the fine ticks in the red sector (rpm) on a rail of radius `r`: 20 where that
    /// leaves 12 px between two of them, else 50 or 100 (Lead · Design, 2026-12-22). The sector is
    /// 240 rpm long on one car and 900 on another.
    #[must_use]
    pub fn red_step(&self, r: f32) -> u32 {
        let px = r * LIMIT_DEG.to_radians() / (self.limit - self.shift);
        [20, 50].into_iter().find(|&n| px * n as f32 >= 12.0).unwrap_or(100)
    }

    /// Thousands between two numbered marks at radius `r`: numerals of two figures need 62 px.
    #[must_use]
    pub fn mark_step(&self, r: f32) -> u32 {
        [1, 2, 5]
            .into_iter()
            .find(|&n| 10.0 * self.px_per_100_below(r) * n as f32 >= 62.0)
            .unwrap_or(10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two faces the driver may put in the place of Jost: a wide one (Orbitron 900) and a narrow one
    /// (Saira Condensed 800, this dash's own for the gear).
    const ORBITRON: Metrics = Metrics {
        width: [0.834, 0.391, 0.830, 0.826, 0.730, 0.830, 0.820, 0.660, 0.834, 0.828],
        cap: 0.72,
    };
    const SAIRA: Metrics = Metrics {
        width: [0.479, 0.319, 0.456, 0.443, 0.473, 0.459, 0.475, 0.427, 0.489, 0.475],
        cap: 0.688,
    };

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
    fn in_the_hood_the_hand_shows_at_idle_and_the_scale_runs_on_below_it() {
        let g = HOOD;
        for (idle, shift, limit) in [
            (900.0, 7760.0, 8000.0),
            (1000.0, 7760.0, 8000.0),
            (2000.0, 11600.0, 12500.0),
        ] {
            let s = Scale::new(idle, shift, limit).on(g.fan);
            assert!((s.angle(idle) + g.fan).abs() < 1e-3);
            // The hand shows on 60 px or more before it starts to fade.
            let (tip, a) = (g.at(g.tip, s.angle(idle)), s.angle(idle).to_radians());
            assert!((g.hand_fade[0] - tip.y) / a.cos() >= 60.0, "idle {idle}");
            // The first numeral of an engine that idles at a round thousand keeps inside the edge.
            let k = (idle / 1000.0).ceil() as u32;
            let q = s.angle(1000.0 * k as f32);
            let [r, cap] = g.numeral(&Metrics::JOST, k, q);
            assert!(g.at(r, q).y + 0.5 * cap <= g.env.max.y - 4.0, "idle {idle}");
            // The printed scale begins at the track's end, or at 0 rpm.
            assert!(
                (s.angle(s.lowest()) + FAN_DEG).abs() < 1e-2 || s.lowest() == 0.0,
                "idle {idle}"
            );
        }
        let s = Scale::new(900.0, 7760.0, 8000.0);
        assert_eq!(s.lowest(), 900.0, "in the cockpit idle stands at the track's end");
    }

    #[test]
    fn a_hand_at_rest_on_the_limiter_covers_no_numeral() {
        for (g, face) in [COCKPIT, HOOD]
            .into_iter()
            .flat_map(|g| [(g, Metrics::JOST), (g, ORBITRON)])
        {
            for (shift, limit) in [
                (7760.0, 8000.0),
                (3900.0, 4000.0),
                (11600.0, 12000.0),
                (15900.0, 16000.0),
                (8600.0, 8950.0),
            ] {
                let s = Scale::new(900.0, shift, limit).on(g.fan);
                let k = (limit / 1000.0) as u32;
                let a = s.angle(1000.0 * k as f32);
                let at = g.numeral_deg(&face, k, a);
                let ([half, cap], [r, _]) = (g.figures(&face, k), g.numeral(&face, k, at));
                // From the hand's middle line to the figure, which fills the ellipse in its box.
                let (c, (sin, cos)) = (g.at(r, at), LIMIT_DEG.to_radians().sin_cos());
                let near = (c.x * cos + (c.y - g.piv) * sin).abs() - (half * cos).hypot(0.5 * cap * sin);
                assert!(near >= 11.0 + 10.0, "{k} of {limit}: {near}");
            }
            assert_eq!(
                g.numeral_deg(&face, 5, -20.0),
                -20.0,
                "the others stand at their batons"
            );
        }
    }

    #[test]
    fn speed_unit_and_name_share_one_axis() {
        for g in [COCKPIT, HOOD] {
            assert_eq!([g.unit.x, g.name_zone.center().x], [g.speed[0]; 2]);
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
    fn ticks_and_numerals_keep_their_distance_on_every_engine() {
        // RL16, at the limiters of RL15's list and beyond, up to an EV's. The hood's scale is shorter,
        // so on the fastest engines it has fewer ticks and marks.
        let cars = [
            ((700.0, 4300.0, 4500.0), [(100, 1); 2]),
            ((900.0, 6800.0, 7000.0), [(100, 1); 2]),
            ((900.0, 6800.0, 7050.0), [(100, 1); 2]),
            ((900.0, 7760.0, 8000.0), [(100, 1); 2]),
            ((900.0, 8600.0, 8700.0), [(100, 1); 2]),
            ((1000.0, 9300.0, 9500.0), [(100, 1); 2]),
            ((1500.0, 11500.0, 12000.0), [(100, 1), (250, 1)]),
            ((2000.0, 11600.0, 12500.0), [(100, 1), (250, 1)]),
            ((3000.0, 17400.0, 18000.0), [(250, 2); 2]),
            ((0.0, 15900.0, 16000.0), [(250, 2); 2]),
            ((0.0, 20900.0, 21000.0), [(250, 2), (250, 5)]),
        ];
        for ((idle, shift, limit), want) in cars {
            for (g, (fine, mark)) in [COCKPIT, HOOD].into_iter().zip(want) {
                let s = Scale::new(idle, shift, limit).on(g.fan);
                let (rail, num) = (g.track[0] + 3.0, g.num[0]);
                assert_eq!((s.fine_step(rail), s.mark_step(num)), (fine, mark), "limiter {limit}");
                let apart = |r: f32, rpm: u32| r * (s.angle(idle + rpm as f32) - s.angle(idle)).to_radians();
                assert!(
                    apart(rail, fine) >= 7.5 && apart(num, 1000 * mark) >= 62.0,
                    "limiter {limit}"
                );
            }
        }
    }

    #[test]
    fn the_numerals_keep_their_air_in_any_font() {
        let faces = [Metrics::JOST, ORBITRON, SAIRA];
        for (g, face) in [COCKPIT, HOOD].into_iter().flat_map(|g| faces.map(|f| (g, f))) {
            // The setting of the lens reaches 7 px out of it.
            let (batons, lens, half) = (g.baton[0], g.lens[1] + 7.0, g.lens[2]);
            for k in 1..20u32 {
                for a in (-550..=194).map(|a| a as f32 / 10.0) {
                    let [r, cap] = g.numeral(&face, k, a);
                    let em: f32 = k.to_string().bytes().map(|d| face.width[(d - b'0') as usize]).sum();
                    let c = g.at(r, a);
                    let (x, y) = (0.5 * cap / face.cap * em, 0.5 * cap);
                    let along = |dx: f32, dy: f32| {
                        let t = a.to_radians();
                        (c.x + dx) * t.sin() - (c.y + dy - g.piv) * t.cos()
                    };
                    let corners = [along(-x, -y), along(x, -y), along(-x, y), along(x, y)];
                    let far = corners.iter().fold(f32::MIN, |m, &r| m.max(r));
                    let near = corners.iter().fold(f32::MAX, |m, &r| m.min(r));
                    assert!((batons - far - NUMERAL_AIR).abs() < 0.01, "{k} at {a}: {far}");
                    assert!(a.abs() > half || near >= lens + 9.0, "{k} at {a}: {near}");
                }
            }
        }
    }

    #[test]
    fn everything_the_hood_prints_stands_on_its_black_dial() {
        let g = HOOD;
        let [solid, gone] = g.ground.expect("the hood has a dial of its own");
        assert!(solid >= g.env.max.y && gone <= g.env.max.y + 40.0);
        let on = |x: f32, y: f32| {
            let up = g.piv - y;
            y <= solid && x.hypot(up) <= g.rail[0] && x.atan2(up).to_degrees().abs() <= RAIL_DEG
        };
        let boxed = |c: Vec2, half: Vec2, what: &str| {
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let (x, y) = (c.x + sx * half.x, c.y + sy * half.y);
                assert!(on(x, y), "{what}: {x}, {y}");
            }
        };
        boxed(vec2(g.speed[0], g.speed[1]), vec2(112.0, 0.5 * g.speed[2]), "speed");
        boxed(g.unit, vec2(50.0, 16.0), "unit");
        boxed(g.name_zone.center(), g.name_zone.size() * 0.5, "logo zone");
        boxed(vec2(g.shot[0], g.shot[1]), vec2(44.0, 44.0), "shift counter");
        boxed(g.at(0.5 * (g.lens[0] + g.lens[1]), 0.0), vec2(170.0, 118.0), "gear");
        for face in [Metrics::JOST, ORBITRON] {
            for (k, deg) in (1..=9).flat_map(|k| (-49..=20).map(move |a| (k, a as f32))) {
                let ([half, cap], [r, _]) = (g.figures(&face, k), g.numeral(&face, k, deg));
                let c = g.at(r, deg);
                // A numeral whose foot would hang over the envelope is left out.
                if c.y + 0.5 * cap <= g.env.max.y - 4.0 {
                    boxed(c, vec2(half, 0.5 * cap), "numeral");
                }
            }
        }
    }

    #[test]
    fn the_gear_fits_its_lens_in_any_font() {
        for g in [COCKPIT, HOOD] {
            let ([r0, r1, half, own], room) = (g.lens, |cap: f32| g.gear_room(cap));
            // The dash's own face keeps its full size.
            assert!(SAIRA.widest() * own <= room(own));
            // A wide one shrinks to the room at the full size, and has more once it is smaller.
            let cap = own * (room(own) / (ORBITRON.widest() * own)).min(1.0);
            let foot = 0.5 * (r0 + r1 - cap);
            let side = foot * half.to_radians().sin() - 0.5 * ORBITRON.widest() * cap;
            assert!(side >= 7.0 + 8.0 - 0.01, "{side}");
        }
    }

    #[test]
    fn a_wide_font_is_set_smaller_and_a_narrow_one_is_not() {
        assert_eq!((SAIRA.fit(&SAIRA), Metrics::JOST.fit(&Metrics::JOST)), (1.0, 1.0));
        assert_eq!(SAIRA.fit(&Metrics::JOST), 1.0);
        let fit = ORBITRON.fit(&SAIRA);
        assert!(
            (fit * ORBITRON.widest() - SAIRA.widest()).abs() < 1e-4 && fit < 0.7,
            "{fit}"
        );
        // A font with no figures in it leaves the size alone.
        let none = Metrics {
            width: [0.0; 10],
            cap: 0.7,
        };
        assert_eq!(none.fit(&SAIRA), 1.0);
    }

    #[test]
    fn the_red_sectors_ticks_follow_the_car() {
        // The two cars Lead · Design named: 240 rpm past the shift point on one, 900 on another.
        for (sector, want) in [
            (100.0, 20),
            (240.0, 20),
            (430.0, 20),
            (600.0, 50),
            (900.0, 50),
            (1000.0, 50),
            (1500.0, 100),
            (2000.0, 100),
        ] {
            let s = Scale::new(1000.0, 9000.0, 9000.0 + sector);
            for g in [COCKPIT, HOOD] {
                let r = g.track[0] + 3.0;
                let step = s.red_step(r);
                assert_eq!(step, want, "{sector} rpm");
                let px = r * (s.angle(9000.0 + step as f32) - s.angle(9000.0)).to_radians();
                assert!(px >= 11.9, "{sector} rpm: {px}");
            }
        }
    }

    #[test]
    fn the_latest_shift_point_stands_at_12_o_clock_on_every_engine() {
        // The kit lets the live shift point come up to its limiter threshold, and no higher.
        for limit in [4_500.0f32, 6_600.0, 6_700.0, 8_700.0, 18_000.0, 22_000.0] {
            let live = LIMITER_IN_PCT * limit;
            assert_eq!(Scale::new(900.0, live, limit).angle(live), 0.0, "limiter {limit}");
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
