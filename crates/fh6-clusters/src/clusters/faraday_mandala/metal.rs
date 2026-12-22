//! The light on the liquid metal and how the waves come and go (board r13, v26).
//!
//! Two lights stand over the dish, both close to straight above it. The lamp band on the lip is the
//! first: the metal sees it as a soft ring [`RING_DEG`] off the view axis, lit over the revs' arc
//! and faint all the way round. The second is one round lamp of milky glass at the zenith, the
//! picture `lamp_head_env.png` that the recipe makes. A mirror that lies level sends the zenith to
//! the eye, so the crests, the troughs and the saddles between them join into one net of light and
//! every slope falls away into black: the pattern a photograph of a Faraday dish shows under a lamp
//! beside the camera.
//!
//! Level metal is therefore the brightest metal, and waves that merely shrank would flash the whole
//! dish as they lay down. The lamps follow the waves instead ([`HEIGHT_POWER`]): on no frame of a
//! lift, a throttle-on, a gear change or the limiter's cut is the metal brighter than before or
//! after it (`light_tests.rs`). Nothing here knows a `Painter`.
use super::physics::Mix;
use fh6_kit::{deg, Color, OpticalGlass, RingLight};

/// The band as the metal sees it (degrees): its angle off the view axis, its width and the half
/// width of its soft edges. The edges are wide, so its light runs into the lamp's without a line
/// (Lead · Design on board r13: no two flat tones side by side).
pub(super) const RING_DEG: (f32, f32, f32) = (4.0, 5.0, 3.0);
/// The band's light on the metal, and the share of it the unlit stretch still gives.
const RING_LIGHT: f32 = 0.6;
const RING_BASE: f32 = 0.12;
/// The lamp's light in its middle, its own cool white (linear, luminance 1), and what white in its
/// picture stands for: this many times the light in the middle (the recipe's `LAMP_RANGE`).
const LAMP_LIGHT: f32 = 0.15;
const LAMP_WHITE: [f32; 3] = [0.93, 0.98, 1.05];
pub(super) const LAMP_RANGE: f32 = 2.0;
/// The least share of light a channel of the lamp keeps, so the ring's light can be divided by it.
const LEAST_TINT: f32 = 1e-3;

/// The steepest tilt of the settled waves (degrees), just past the onset and at full throttle, for
/// the squares, the hexagons and the twelve-fold pattern. The first is steep enough that the net
/// stands clear of its slopes as soon as there are waves; the second is the most each pattern takes
/// before its net breaks into single marks (`light_tests.rs`).
const TILT_DEG: [(f32, f32); 3] = [(6.5, 10.0), (7.0, 10.0), (7.5, 9.5)];
/// The lamps brighten with this power of the waves' steepness, for the squares, the hexagons and the
/// twelve-fold pattern: steeper waves turn less metal to the lamp, and without it a closing throttle
/// would light the dish up (worked out on the CPU: 2.57, 1.38 and 1.56 hold the light level).
const SPARK_POWER: [f32; 3] = [2.6, 1.4, 1.6];
/// The metal's share of the light in the twelve-fold pattern: it turns more metal to the lamp than
/// the hexagons do, and from the first shift stage on the band leads the metal.
const TWELVE_LEVEL: f32 = 0.7;
/// The metal's share of the light from the shift point on. The metal mirrors the band's colour, and
/// the orange has less than half the light of the pale blue before it, so it takes a bigger share for
/// the dish to step up with the band (RL11). 1.03 holds the light on the review car and 1.15 after
/// the brightest brand's green, which 1.13 misses by 1.5%; from 1.16 on, the red of the crests passes
/// 250 of 255 (`light_tests.rs`).
pub(super) const SHIFT_LEVEL: f32 = 1.13;
/// The lamps' light goes with this power of the waves' height. The flatter the waves, the more
/// metal faces the lamp: the squares need 2.7 for their light to fall as they lie down, the other
/// patterns less.
const HEIGHT_POWER: f32 = 2.8;

/// Growth and decay of the waves (s, to about 95%): a design time far faster than the real viscous
/// time, faster still at high revs (`RESEARCH.md` §9).
const GROW_S: f32 = 0.12;
const DECAY_S: f32 = 0.25;
/// Waves lower than this share of their height are gone, and a drive this close has arrived.
const ARRIVED: f32 = 1e-3;

/// The share of the metal's light the far side loses: the metal darkens towards the wall opposite
/// the middle of the lit arc, as it lies farther from the lamps that are on.
pub(super) const SHADE: f32 = 0.5;

/// The shade's strength `along` the way from the dish's middle (0) to the wall opposite the lit
/// arc's middle (1): the share of the metal's light it takes.
pub(super) fn shade(along: f32) -> f32 {
    let s = along.clamp(0.0, 1.0);
    SHADE * s * s * (3.0 - 2.0 * s)
}

/// The waves on the metal: how hard the throttle drives them and how far they have grown.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Waves {
    /// 0 just past the onset, 1 at full throttle. It keeps its last value while the waves die, so
    /// they lie down as they stood.
    drive: f32,
    /// 0 flat, 1 settled.
    height: f32,
    /// The drive asked for, or `None` when nothing drives the surface.
    goal: Option<f32>,
}

impl Waves {
    /// One frame of `dt` seconds towards `goal` (a drive, or `None` for no waves). `pace` scales the
    /// two times (less is quicker) and `snap` lands at once, for a frame after a gap.
    pub(super) fn update(&mut self, goal: Option<f32>, pace: f32, dt: f32, snap: bool) {
        self.goal = goal;
        let to = if goal.is_some() { 1.0 } else { 0.0 };
        if snap {
            self.drive = goal.unwrap_or(self.drive);
            self.height = to;
            return;
        }
        if let Some(drive) = goal {
            // The first waves of a flat surface stand at the throttle's own steepness.
            self.drive = if self.height > 0.0 {
                approach(self.drive, drive, pace, dt)
            } else {
                drive
            };
        }
        self.height = approach(self.height, to, pace, dt);
    }

    /// Whether nothing moves until the goal changes.
    pub(super) fn settled(&self) -> bool {
        match self.goal {
            Some(drive) => self.height == 1.0 && self.drive == drive,
            None => self.height == 0.0,
        }
    }

    /// Whether the surface lies flat and unlit.
    pub(super) fn flat(&self) -> bool {
        self.height == 0.0
    }

    /// The steepest tilt of the waves of `mix` this frame (radians).
    pub(super) fn tilt(&self, mix: Mix) -> f32 {
        steepest(self.drive, mix) * self.height
    }

    /// The lamps' light on the waves of `mix` this frame, as a share of what they give at full
    /// throttle.
    pub(super) fn light(&self, mix: Mix) -> f32 {
        // Half way from the squares to the hexagons the light still behaves as the squares' does.
        let power = blend(SPARK_POWER, mix.hex * mix.hex, mix.fine());
        (steepest(self.drive, mix) / steepest(1.0, mix)).powf(power) * self.height.powf(HEIGHT_POWER)
    }
}

/// The steepest tilt of the settled waves of `mix` at `drive` (radians).
fn steepest(drive: f32, mix: Mix) -> f32 {
    let tilt = TILT_DEG.map(|(onset, full)| onset + (full - onset) * drive);
    deg(blend(tilt, mix.hex, mix.fine()))
}

/// The three patterns' own values (squares, hexagons, twelve-fold) blended for a mix.
fn blend([squares, hexagons, twelve]: [f32; 3], hex: f32, fine: f32) -> f32 {
    let low = squares + (hexagons - squares) * hex;
    low + (twelve - low) * fine
}

/// `from` one frame closer to `to`, at the growth or the decay time scaled by `pace`; it lands on
/// `to` once it is within [`ARRIVED`].
fn approach(from: f32, to: f32, pace: f32, dt: f32) -> f32 {
    let span = if to > from { GROW_S } else { DECAY_S } * pace;
    let at = from + (to - from) * (1.0 - (-3.0 * dt / span.max(1e-3)).exp());
    if (to - at).abs() <= ARRIVED {
        to
    } else {
        at
    }
}

/// The metal's share of the light in the pattern `mix`, below the shift point.
pub(super) fn level(mix: Mix) -> f32 {
    1.0 + (TWELVE_LEVEL - 1.0) * mix.fine()
}

/// What the metal mirrors this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lamps {
    /// The band's colour.
    pub(super) colour: Color,
    /// How far the lamp above the dish takes that colour: 0 its own cool white, 1 all of it.
    pub(super) tint: f32,
    /// The light: the waves' ([`Waves::light`]) times the rev state's share.
    pub(super) light: f32,
    /// Where the lit arc starts and ends (radians, clockwise from 3 o'clock).
    pub(super) arc: (f32, f32),
}

impl Lamps {
    /// The lamp's colour: its cool white mixed with the band's colour, at the same luminance.
    fn lamp_colour(&self) -> [f32; 3] {
        let (r, g, b) = self.colour.straight_rgb();
        let luma = self.colour.luminance();
        let own = if luma > 1e-4 {
            [r / luma, g / luma, b / luma]
        } else {
            LAMP_WHITE
        };
        let m = self.tint.clamp(0.0, 1.0);
        core::array::from_fn(|i| (LAMP_WHITE[i] + (own[i] - LAMP_WHITE[i]) * m).max(LEAST_TINT))
    }

    /// Lights `metal`. The kit scales the ring's radiance by the picture's gain, so the ring's is
    /// divided by it here.
    pub(super) fn shine(&self, metal: &mut OpticalGlass) {
        let white = self.lamp_colour().map(|c| c * LAMP_LIGHT * LAMP_RANGE);
        metal.env_gain = white.map(|w| w * self.light.max(0.0));
        let (r, g, b) = self.colour.straight_rgb();
        let band: [f32; 3] = [r, g, b];
        let radiance: [f32; 3] = core::array::from_fn(|i| band[i] * RING_LIGHT / white[i]);
        metal.ring = RingLight::new(deg(RING_DEG.0), deg(RING_DEG.1), radiance)
            .arc(self.arc.0, self.arc.1)
            .soft(deg(RING_DEG.2))
            .base(radiance.map(|v| v * RING_BASE));
    }
}
