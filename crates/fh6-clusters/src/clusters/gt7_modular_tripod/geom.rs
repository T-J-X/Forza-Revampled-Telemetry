//! The layout of both views in local px round the anchor: board r5.1 (Penpot page
//! `07 · Gt7ModularTripod`), the same numbers the Blender plates were rendered from
//! (`tools/asset-forge/src/recipes/gt7_modular_tripod.rs`). Angles on the dials are degrees
//! clockwise from 12 o'clock, as GT7's rings read; the kit counts from 3 o'clock ([`turn`]).
use fh6_kit::{vec2, Cap, Rect, Shape, Vec2, View};

/// GT7's ring: 276° with its 84° gap centred on 6 o'clock.
pub(super) const START_DEG: f32 = 222.0;
pub(super) const SWEEP_DEG: f32 = 276.0;
/// The dial radius the board's part sizes are written for; other dials scale by `r / 188`.
const DIAL_REF: f32 = 188.0;
/// Lenses of the tick strip, the ones that strobe at its limiter end, and the dark one before.
pub(super) const LENSES: usize = 100;
pub(super) const TIP: usize = 5;
pub(super) const GAP_LENS: usize = LENSES - TIP - 1;
/// A lens: its width and its inset from the pod's top edge.
pub(super) const LENS_W: f32 = 4.2;
const LENS_TOP: f32 = 5.0;
/// The strip's margin inside the pod's ends.
const STRIP_PAD: f32 = 16.0;
/// The kerb half-rings: their centre inside the pod's end and under its shoulder, and radii.
const KERB_IN: f32 = 34.0;
const KERB_DROP: f32 = 6.0;
pub(super) const KERB_R: [f32; 3] = [10.0, 17.0, 24.0];
/// The suggested-gear box.
pub(super) const BOX: Vec2 = Vec2::new(66.0, 56.0);
pub(super) const BOX_R: f32 = 6.0;
/// The box sprite's frame round it (the render keeps its shadow and edge light).
const BOX_FRAME: Vec2 = Vec2::new(80.0, 70.0);

/// The rev pod: GT7's shallow arch over the readout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pod {
    /// The crown of the arch.
    pub top: f32,
    /// Width at the shoulders, and at the bottom edge.
    pub w: f32,
    pub wb: f32,
    /// How far the arch falls from the crown to the shoulders.
    pub sag: f32,
    /// Height of the vertical shoulders, and of the whole pod.
    pub side: f32,
    pub h: f32,
    /// Lens height.
    pub lens_h: f32,
}

impl Pod {
    fn radius(&self) -> f32 {
        (self.w * self.w * 0.25 + self.sag * self.sag) / (2.0 * self.sag)
    }

    /// The arch's top edge at `x`.
    pub fn arc_y(&self, x: f32) -> f32 {
        let r = self.radius();
        self.top + r - (r * r - x * x).max(0.0).sqrt()
    }

    /// The top centre of lens `i` and its lean (radians), so it stands square to the arch.
    pub fn lens(&self, i: usize) -> (Vec2, f32) {
        let x = self.lens_x(i as f32);
        let r = self.radius();
        let lean = (x / (r * r - x * x).max(1.0).sqrt()).atan();
        (vec2(x, self.arc_y(x) + LENS_TOP), lean)
    }

    fn lens_x(&self, i: f32) -> f32 {
        let half = self.w * 0.5 - STRIP_PAD;
        -half + 2.0 * half * i / (LENSES - 1) as f32
    }

    /// The arc through the middle of the lenses from lens `from` to lens `to`, `extra` px longer
    /// at each end and `thickness` high: the light a lit run throws on the rail.
    pub fn run(&self, from: f32, to: f32, extra: f32, thickness: f32) -> Shape<'static> {
        let r = self.radius();
        let mid = r - LENS_TOP - self.lens_h * 0.5;
        let c = vec2(0.0, self.top + r);
        let a = ((self.lens_x(from) - extra) / mid).clamp(-1.0, 1.0).asin();
        let b = ((self.lens_x(to) + extra) / mid).clamp(-1.0, 1.0).asin();
        Shape::arc(c, mid, thickness, a - core::f32::consts::FRAC_PI_2, b - a, Cap::Butt)
    }

    /// The pod's outline: the arch as a polyline, then the shoulders and the chamfered foot.
    pub fn outline(&self) -> [Vec2; POD_POINTS] {
        let mut out = [Vec2::ZERO; POD_POINTS];
        let half = self.w * 0.5;
        let n = POD_POINTS - 4;
        for (i, p) in out.iter_mut().take(n).enumerate() {
            let x = -half + self.w * i as f32 / (n - 1) as f32;
            *p = vec2(x, self.arc_y(x));
        }
        let shoulder = self.top + self.sag + self.side;
        let foot = self.top + self.h;
        out[n] = vec2(half, shoulder);
        out[n + 1] = vec2(self.wb * 0.5, foot);
        out[n + 2] = vec2(-self.wb * 0.5, foot);
        out[n + 3] = vec2(-half, shoulder);
        out
    }

    /// The centre of one side's kerb half-rings (`-1.0` left, `1.0` right).
    pub fn kerb(&self, side: f32) -> Vec2 {
        vec2(
            side * (self.w * 0.5 - KERB_IN),
            self.top + self.sag + self.side + KERB_DROP,
        )
    }
}

/// Points of [`Pod::outline`].
pub(super) const POD_POINTS: usize = 28;

/// The multi-function display: GT7's paged window, its title, page dots and the pedal bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Mfd {
    /// Baseline of the page title, and the page buttons' distance from the centre line.
    pub title_y: f32,
    pub button_x: f32,
    /// The window.
    pub window: Rect,
    /// The page dots' row.
    pub dots_y: f32,
    /// The pedal bars: top, height and the gap from the window's edge to their centre line.
    pub bar_y: f32,
    pub bar_h: f32,
    pub bar_gap: f32,
    /// How far the page's own centre sits under the window's.
    pub drop: f32,
}

impl Mfd {
    /// The centre the pages are drawn round.
    pub fn center(&self) -> Vec2 {
        vec2(0.0, (self.window.min.y + self.window.max.y) * 0.5 + self.drop)
    }

    /// The brake bar (`-1.0`) or the throttle bar (`1.0`).
    pub fn bar(&self, side: f32) -> Rect {
        let x = side * (self.window.max.x + self.bar_gap);
        Rect::from_xywh(x - BAR_W * 0.5, self.bar_y, BAR_W, self.bar_h)
    }
}

/// Width of a pedal bar.
pub(super) const BAR_W: f32 = 18.0;

/// A row of three telltales under each dial: its height, the lamps' radius and pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lamps {
    pub y: f32,
    pub r: f32,
    pub pitch: f32,
}

/// One view's layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    /// The hood view: daylight pools and black keylines under the live parts.
    pub hood: bool,
    /// The envelope the board was drawn for, and the plate's rectangle.
    pub frame: Rect,
    /// Radius of both dials and the speedometer's centre (the tachometer's is mirrored).
    pub dial_r: f32,
    pub speedo: Vec2,
    pub pod: Pod,
    /// Baseline of the speed and the gear, and their cap heights.
    pub base: f32,
    pub speed_cap: f32,
    pub gear_cap: f32,
    pub mfd: Mfd,
    pub lamps: Lamps,
}

/// The cockpit layout (also the chase view, which shares its envelope).
pub(super) const COCKPIT: Geom = Geom {
    hood: false,
    frame: Rect {
        min: vec2(-720.0, -320.0),
        max: vec2(720.0, 240.0),
    },
    dial_r: 188.0,
    speedo: vec2(-490.0, -24.0),
    pod: Pod {
        top: -289.0,
        w: 623.0,
        wb: 524.0,
        sag: 17.0,
        side: 44.0,
        h: 133.0,
        lens_h: 19.0,
    },
    base: -183.0,
    speed_cap: 46.0,
    gear_cap: 72.0,
    mfd: Mfd {
        title_y: -105.0,
        button_x: 215.0,
        window: Rect {
            min: vec2(-184.0, -87.0),
            max: vec2(184.0, 197.0),
        },
        dots_y: 219.0,
        bar_y: -63.0,
        bar_h: 180.0,
        bar_gap: 44.0,
        drop: 4.0,
    },
    lamps: Lamps {
        y: 201.0,
        r: 25.0,
        pitch: 70.0,
    },
};

/// The hood layout: the dials rise beside the pod and the display sits lower and wider.
pub(super) const HOOD: Geom = Geom {
    hood: true,
    frame: Rect {
        min: vec2(-880.0, -220.0),
        max: vec2(880.0, 180.0),
    },
    dial_r: 176.0,
    speedo: vec2(-568.0, -10.0),
    pod: Pod {
        top: -212.0,
        w: 640.0,
        wb: 540.0,
        sag: 16.0,
        side: 40.0,
        h: 140.0,
        lens_h: 18.0,
    },
    base: -102.0,
    speed_cap: 48.0,
    gear_cap: 74.0,
    mfd: Mfd {
        title_y: -41.0,
        button_x: 205.0,
        window: Rect {
            min: vec2(-196.0, -30.0),
            max: vec2(196.0, 142.0),
        },
        dots_y: 162.0,
        bar_y: -18.0,
        bar_h: 140.0,
        bar_gap: 36.0,
        drop: 8.0,
    },
    lamps: Lamps {
        y: 144.0,
        r: 22.0,
        pitch: 58.0,
    },
};

impl Geom {
    /// The layout of a view.
    pub fn of(view: View) -> &'static Geom {
        match view {
            View::Hood => &HOOD,
            View::Cockpit | View::Chase => &COCKPIT,
        }
    }

    /// The tachometer's centre.
    pub fn tach(&self) -> Vec2 {
        vec2(-self.speedo.x, self.speedo.y)
    }

    /// The dials' parts are written for a 188 px ring and scale with it.
    pub fn k(&self) -> f32 {
        self.dial_r / DIAL_REF
    }

    /// The scale and shift that put the board into `envelope` (1 and 0 on the tokens' own).
    pub fn fit(&self, envelope: Rect) -> (f32, Vec2) {
        let k = (envelope.width() / self.frame.width()).min(envelope.height() / self.frame.height());
        if !(k.is_finite() && k > 0.0) {
            return (1.0, Vec2::ZERO);
        }
        (k, envelope.center() - self.frame.center() * k)
    }

    /// The suggested-gear box right of a gear whose figure is `gear_w` wide.
    pub fn gear_box(&self, gear_w: f32) -> Rect {
        let x = GEAR_LEFT + gear_w + BOX_GAP;
        let y = self.base + GEAR_DROP - self.gear_cap + (self.gear_cap - BOX.y) * 0.5;
        Rect::from_xywh(x, y, BOX.x, BOX.y)
    }
}

/// The speed ends left of the divider, the gear starts right of it, the box after the gear.
pub(super) const SPEED_RIGHT: f32 = -16.0;
pub(super) const GEAR_LEFT: f32 = 18.0;
const BOX_GAP: f32 = 14.0;
/// The gear's baseline sits this far under the speed's (its figures are taller).
pub(super) const GEAR_DROP: f32 = 2.0;

/// The box sprite's rectangle round `face`.
pub(super) fn box_frame(face: Rect) -> Rect {
    Rect::from_center_size(face.center(), BOX_FRAME)
}

/// The kit's angle (radians clockwise from 3 o'clock) of a dial angle.
pub(super) fn turn(deg: f32) -> f32 {
    (deg - 90.0).to_radians()
}

/// The point at `deg` on the circle of radius `r` round `c`.
pub(super) fn on(c: Vec2, r: f32, deg: f32) -> Vec2 {
    Vec2::polar(c, r, turn(deg))
}

/// The dial angle of `v` on a scale that ends at `end`.
pub(super) fn dial_deg(v: f32, end: f32) -> f32 {
    let share = if end > 0.0 { v / end } else { 0.0 };
    START_DEG + SWEEP_DEG * fh6_kit::math::finite_or(share, 0.0).clamp(0.0, 1.0)
}

/// The ring segment between the radii `r0` and `r1` from one dial angle to another.
pub(super) fn band(c: Vec2, r0: f32, r1: f32, from: f32, to: f32) -> Shape<'static> {
    Shape::arc(
        c,
        (r0 + r1) * 0.5,
        (r1 - r0).max(0.0),
        turn(from),
        (to - from).to_radians(),
        Cap::Butt,
    )
}

/// A thin arc of width `w`.
pub(super) fn arc(c: Vec2, r: f32, w: f32, from: f32, to: f32) -> Shape<'static> {
    band(c, r - w * 0.5, r + w * 0.5, from, to)
}

/// A square-ended tick between the radii `r0` and `r1` at `deg`.
pub(super) fn tick(c: Vec2, r0: f32, r1: f32, deg: f32, w: f32) -> Shape<'static> {
    Shape::Line {
        a: on(c, r0, deg),
        b: on(c, r1, deg),
        width_a: w,
        width_b: w,
        cap: Cap::Butt,
    }
}

/// How far a numeral's centre stands inside the ticks so that its box clears its own tick by
/// `clear` px along the tick's ray: GT7 sets its figures upright, so a wide figure at 3 o'clock
/// needs more room than the same figure at 12.
pub(super) fn numeral_reach(deg: f32, half: Vec2, clear: f32) -> f32 {
    let (s, c) = deg.to_radians().sin_cos();
    let across = if s.abs() > 1e-3 { half.x / s.abs() } else { f32::MAX };
    let down = if c.abs() > 1e-3 { half.y / c.abs() } else { f32::MAX };
    clear + across.min(down)
}
