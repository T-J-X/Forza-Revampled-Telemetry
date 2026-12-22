//! The zone table: every part's place in board px (the Penpot board `07 · Gt7CockpitPro`, round
//! 10, is the 1440 × 560 cockpit envelope at 4K, origin at its top-left), and the arch's maths.
//! [`b`] and [`br`] move a board point or rect into the cluster's local px round the cockpit
//! anchor (1920, 1835), where the envelope is (−720, −320) .. (720, 240).
use core::f32::consts::FRAC_PI_2;
use fh6_kit::{vec2, Cap, Rect, Shape, Vec2};

/// The board's origin in local px.
pub const ORIGIN: [f32; 2] = [-720.0, -320.0];
/// The board (the cockpit envelope).
pub const BOARD: [f32; 4] = [0.0, 0.0, 1440.0, 560.0];

/// A board point in local px.
#[must_use]
pub fn b(v: [f32; 2]) -> Vec2 {
    vec2(v[0] + ORIGIN[0], v[1] + ORIGIN[1])
}

/// A board rect `[x, y, w, h]` in local px.
#[must_use]
pub fn br(r: [f32; 4]) -> Rect {
    Rect::from_xywh(r[0] + ORIGIN[0], r[1] + ORIGIN[1], r[2], r[3])
}

/// The rev arch: radial LED ticks on a circle, the rev scale and the shift lights in one part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arch {
    /// The circle's centre (board px).
    pub c: [f32; 2],
    /// The ticks' outer radius, their length and width.
    pub r_out: f32,
    pub len: f32,
    pub w: f32,
    /// Half the arch's angle (degrees, from straight up) and the tick count.
    pub half_deg: f32,
    pub ticks: usize,
}

impl Arch {
    /// Tick `i`'s angle from straight up (degrees, clockwise).
    #[must_use]
    pub fn tick_deg(&self, i: usize) -> f32 {
        -self.half_deg + 2.0 * self.half_deg * (i as f32 + 0.5) / self.ticks.max(1) as f32
    }

    /// The first tick's angle in the kit's convention (radians, clockwise from 3 o'clock, y down).
    #[must_use]
    pub fn start(&self) -> f32 {
        self.tick_deg(0).to_radians() - FRAC_PI_2
    }

    /// LED `i` as a butt-capped line in local px, shrunk by `inset` ([along, across]). One small
    /// quad per lens: a `TickRing` would shade the square round its whole circle (r ≈ 1,100 px),
    /// most of the frame, for every ring drawn.
    #[must_use]
    pub fn lens(&self, i: usize, inset: [f32; 2]) -> Shape<'static> {
        let a = self.start() + self.pitch() * i as f32;
        let dir = vec2(a.cos(), a.sin());
        let c = b(self.c);
        let (r1, r0) = (self.r_out - inset[0], self.r_out - self.len + inset[0]);
        let w = (self.w - 2.0 * inset[1]).max(0.5);
        Shape::Line {
            a: c + dir * r0,
            b: c + dir * r1,
            width_a: w,
            width_b: w,
            cap: Cap::Butt,
        }
    }

    /// The square round LED `i`'s middle, as wide as the LED shrunk by `inset` is long: light that
    /// falls off inside the lens ([`LimiterLamps::red_lens`](crate::common::shift::LimiterLamps::red_lens))
    /// is measured on it.
    #[must_use]
    pub fn lens_box(&self, i: usize, inset: [f32; 2]) -> Rect {
        let a = self.start() + self.pitch() * i as f32;
        let middle = b(self.c) + vec2(a.cos(), a.sin()) * (self.r_out - 0.5 * self.len);
        Rect::from_center_size(middle, Vec2::splat(self.len - 2.0 * inset[0]))
    }

    /// The angle from one tick to the next.
    #[must_use]
    pub fn pitch(&self) -> f32 {
        (2.0 * self.half_deg / self.ticks.max(1) as f32).to_radians()
    }

    /// The chord and the rise of the ticks' outer arc.
    #[cfg(test)]
    #[must_use]
    pub fn chord_rise(&self) -> (f32, f32) {
        let a = self.half_deg.to_radians();
        (2.0 * self.r_out * a.sin(), self.r_out * (1.0 - a.cos()))
    }
}

/// The board's arch: 95 ticks of 9 × 30 px with outer radius 1126 round (720, 1166), so the
/// crest's top is y 40, chord 1240 and rise 186 (rise / chord 0.15, `RESEARCH.md` §11.4).
pub const ARCH: Arch = Arch {
    c: [720.0, 1166.0],
    r_out: 1126.0,
    len: 30.0,
    w: 9.0,
    half_deg: 33.4,
    ticks: 95,
};

/// The arch's static rim (board r10): a 14 px band at radius 1087, half-angle 33.9°.
pub const RIM_R: f32 = 1087.0;
pub const RIM_W: f32 = 14.0;
pub const RIM_HALF_DEG: f32 = 33.9;

/// The shift-rpm marker (board r11): a small triangle outside the arch pointing in at the live
/// shift point, its apex and base radii and its half-width (degrees).
pub const MARKER_R: [f32; 2] = [1130.0, 1146.0];
pub const MARKER_HALF_DEG: f32 = 0.35;

/// The steering rail `[x, y, w, h]`, the dot's centre line, radius and travel each side.
pub const RAIL: [f32; 4] = [520.0, 23.0, 400.0, 2.0];
pub const DOT_Y: f32 = 24.0;
pub const DOT_R: f32 = 7.0;
pub const DOT_TRAVEL: f32 = 193.0;

/// GT7's trapezoid pod behind the readout: the plate's frosted glass over forged carbon (the
/// cluster draws only its 1 px keyline).
/// The top chamfers start 90 px in, so the top corners clear the arch rim above them by about
/// 40 px (they came within 3 to 9 px at x 380 and 1060; panel, the design director).
pub const POD: [[f32; 2]; 8] = [
    [420.0, 150.0],
    [1020.0, 150.0],
    [1110.0, 200.0],
    [1110.0, 260.0],
    [1050.0, 300.0],
    [390.0, 300.0],
    [330.0, 260.0],
    [330.0, 200.0],
];
/// The pod's bounds (x, y, w, h), the gear's clip.
pub const POD_BOUNDS: [f32; 4] = [330.0, 150.0, 780.0, 150.0];

/// The readout: speed right-aligned to the divider's left, its unit under it, the gear right of
/// the divider, as far from it as on GT7's cockpit still. The gear is 1.71 times as high as the
/// speed there, and here (120 to 70); three of the game's wide digits end inside the pod.
pub const DIVIDER: [f32; 4] = [719.0, 165.0, 2.0, 112.0];
pub const SPEED_RIGHT: f32 = 684.0;
pub const SPEED_TOP: f32 = 171.0;
pub const SPEED_CAP: f32 = 70.0;
pub const SPEED_CELLS: u8 = 3;
pub const UNIT_TOP: f32 = 266.0;
pub const UNIT_CAP: f32 = 24.0;
pub const GEAR_LEFT: f32 = 757.0;
pub const GEAR_TOP: f32 = 165.0;
pub const GEAR_CAP: f32 = 120.0;
/// A two-digit gear is set smaller to keep clear of the tile.
pub const GEAR_MAX_W: f32 = 190.0;

/// The suggested-gear tile: `Gt7HoodPro`'s tile at its own size (K2, sizes hold across views),
/// centred where the board puts its tile. Outer edge, face, corner radius, the sprite's frame,
/// the digit's cap and its drop below the centre, and the up chevron (apex above the centre,
/// drop, half width, stroke).
pub const TILE_C: [f32; 2] = [1032.0, 221.0];
pub const TILE_OUTER: [f32; 2] = [94.0, 86.0];
pub const TILE_FACE: [f32; 2] = [88.0, 80.0];
pub const TILE_R: f32 = 11.0;
pub const TILE_FRAME: [f32; 2] = [110.0, 102.0];
pub const TILE_CAP: f32 = 42.0;
pub const TILE_DIGIT_DY: f32 = 12.0;
pub const TILE_CHEVRON: [f32; 4] = [-29.0, 10.0, 15.0, 5.0];
/// How far the tile slides towards the gear during the hand-over.
pub const HAND_SLIDE: f32 = 159.0;

/// The pedal slots (brake left, throttle right) and the fill's inset.
pub const SLOTS: [[f32; 4]; 2] = [[218.0, 240.0, 24.0, 98.0], [1198.0, 240.0, 24.0, 98.0]];
pub const FILL_INSET: f32 = 4.0;
/// Their labels: cap top and cap.
pub const SLOT_LABEL_TOP: f32 = 352.0;
pub const SLOT_LABEL_CAP: f32 = 19.0;

/// The G puck: centre, the 1 g radius and the dot's radius; its readout's left edge and cap.
pub const PUCK_C: [f32; 2] = [170.0, 440.0];
pub const PUCK_R: f32 = 64.0;
pub const G_DOT_R: f32 = 8.0;
pub const G_TEXT_LEFT: f32 = 250.0;
/// The SLIDE lamp: centre and lens radius; its letters' cap.
pub const LAMP_C: [f32; 2] = [1150.0, 440.0];
pub const LAMP_R: f32 = 32.0;
pub const LAMP_CAP: f32 = 13.0;
/// The power readout's right edge.
pub const POWER_RIGHT: f32 = 1380.0;
/// The side readouts' (G and power) centre line and cap.
pub const SIDE_Y: f32 = 440.0;
pub const SIDE_CAP: f32 = 27.0;
/// The acceleration timer's centre and cap.
pub const TIMER_C: [f32; 2] = [720.0, 367.0];
pub const TIMER_CAP: f32 = 24.0;
/// The logo zone (the car's logo, its brand or the custom name): 56 px tall, so in Both mode a
/// square emblem keeps about 25 px over the name line (48 px left 21, near the 15 px collapse of
/// DESIGN_BAR 5.2; panel, HMI/UX).
pub const LOGO: [f32; 4] = [600.0, 476.0, 240.0, 56.0];

/// The whole envelope in local px (the plate's frame).
#[must_use]
pub fn plate_rect() -> Rect {
    br(BOARD)
}

/// The tile's outer edge in local px.
#[must_use]
pub fn tile_outer() -> Rect {
    Rect::from_center_size(b(TILE_C), vec2(TILE_OUTER[0], TILE_OUTER[1]))
}

/// The tile's face in local px.
#[must_use]
pub fn tile_face() -> Rect {
    Rect::from_center_size(b(TILE_C), vec2(TILE_FACE[0], TILE_FACE[1]))
}

/// The tile sprite's frame in local px.
#[must_use]
pub fn tile_frame() -> Rect {
    Rect::from_center_size(b(TILE_C), vec2(TILE_FRAME[0], TILE_FRAME[1]))
}

/// The radius of a circular arc with chord `c` and sagitta `s`: R = (c²/4 + s²) / 2s.
#[cfg(test)]
#[must_use]
pub fn arc_radius(chord: f32, sagitta: f32) -> f32 {
    (chord * chord / 4.0 + sagitta * sagitta) / (2.0 * sagitta).max(1e-6)
}

/// The length of that arc: 2R·asin(c / 2R).
#[cfg(test)]
#[must_use]
pub fn arc_length(chord: f32, sagitta: f32) -> f32 {
    let r = arc_radius(chord, sagitta);
    let half = (chord / (2.0 * r)).clamp(-1.0, 1.0).asin();
    // A sagitta past the radius means the major arc.
    let half = if sagitta > r {
        core::f32::consts::PI - half
    } else {
        half
    };
    2.0 * r * half
}

/// The cluster's bounds in local px (everything sits inside the board).
#[must_use]
pub fn bounds() -> Rect {
    plate_rect()
}

/// Fits the board into `envelope`: 1 and no offset when it is inside (the cockpit view), else the
/// largest scale (≤ 1) that fits, centred.
#[must_use]
pub fn fit(envelope: Rect) -> (f32, Vec2) {
    let band = bounds();
    if envelope.contains(band.min) && envelope.contains(band.max) {
        return (1.0, Vec2::ZERO);
    }
    let k = (envelope.width() / band.width().max(1.0)).min(envelope.height() / band.height().max(1.0));
    if !k.is_finite() || k <= 0.0 {
        return (1.0, Vec2::ZERO);
    }
    let k = k.min(1.0);
    (k, envelope.center() - band.center() * k)
}

// The gear clears the tile and is the largest glyph (checked when the crate compiles).
const _: () = {
    assert!(GEAR_LEFT + GEAR_MAX_W < TILE_C[0] - TILE_OUTER[0] * 0.5);
    assert!(GEAR_CAP > SPEED_CAP && GEAR_CAP > TILE_CAP);
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(r: [f32; 4]) -> bool {
        r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= BOARD[2] && r[1] + r[3] <= BOARD[3]
    }

    #[test]
    fn gt7s_strip_and_the_briefs_arch_have_the_research_radii() {
        // GT7's Normal View strip (RESEARCH.md §4): chord 803, sagitta 22. The formula gives
        // 3674.7 px; the research's 3711 was an arithmetic slip (corrected there, 2026-12-09).
        assert!((arc_radius(803.0, 22.0) - 3674.7).abs() < 0.1);
        // The brief's circle through (±690, +170) and (0, −270): chord 1380, sagitta 440.
        assert!((arc_radius(1380.0, 440.0) - 761.0).abs() < 0.1);
        assert!((arc_length(1380.0, 440.0) - 1728.0).abs() < 2.0);
    }

    #[test]
    fn the_boards_arch_has_its_chord_rise_and_crest() {
        let (chord, rise) = ARCH.chord_rise();
        assert!((chord - 1240.0).abs() < 1.0, "{chord}");
        assert!((rise - 186.0).abs() < 1.0, "{rise}");
        assert!((rise / chord - 0.15).abs() < 0.001);
        assert!((arc_radius(chord, rise) - ARCH.r_out).abs() < 0.5);
        // The crest's top is y 40 and tick 47 sits on the centre line.
        assert!((ARCH.c[1] - ARCH.r_out - 40.0).abs() < 1e-3);
        assert!(ARCH.tick_deg(47).abs() < 1e-3);
        // The first tick's outer end is where the board draws it (96.2 .. 120.2, 223.6).
        let a = ARCH.tick_deg(0).to_radians();
        let x = ARCH.c[0] + ARCH.r_out * a.sin();
        let y = ARCH.c[1] - ARCH.r_out * a.cos();
        assert!((x - 106.0).abs() < 2.0 && (y - 222.0).abs() < 2.0, "{x} {y}");
        // Pitch on the arc 13.2 px: gaps of about half a 9 px tick.
        let pitch = (ARCH.r_out - ARCH.len * 0.5) * ARCH.pitch();
        assert!((pitch - 13.6).abs() < 0.5, "{pitch}");
    }

    #[test]
    fn there_are_60_px_of_true_black_between_the_arch_and_the_readout() {
        // The rim's lower edge at the crest against the readout's top.
        let rim_bottom = ARCH.c[1] - RIM_R + RIM_W * 0.5;
        assert!(GEAR_TOP.min(SPEED_TOP) - rim_bottom >= 60.0 - 1e-3);
    }

    #[test]
    fn every_zone_sits_inside_the_envelope_and_the_gear_is_the_largest_glyph() {
        for r in [RAIL, DIVIDER, SLOTS[0], SLOTS[1], LOGO] {
            assert!(inside(r), "{r:?}");
        }
        let tile = [
            TILE_C[0] - TILE_FRAME[0] * 0.5,
            TILE_C[1] - TILE_FRAME[1] * 0.5,
            TILE_FRAME[0],
            TILE_FRAME[1],
        ];
        assert!(inside(tile));
        for c in [PUCK_C, LAMP_C] {
            assert!(inside([c[0] - PUCK_R, c[1] - PUCK_R, 2.0 * PUCK_R, 2.0 * PUCK_R]));
        }
        // The cockpit envelope holds the board at 1:1.
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        assert_eq!(fit(env), (1.0, Vec2::ZERO));
        // The hood envelope (1760 × 400) fits it scaled, centred.
        let (k, off) = fit(Rect::from_xywh(-880.0, -220.0, 1760.0, 400.0));
        assert!((k - 400.0 / 560.0).abs() < 1e-4);
        assert!((off.y - (-20.0 - (-40.0) * k)).abs() < 1e-3);
    }
}
