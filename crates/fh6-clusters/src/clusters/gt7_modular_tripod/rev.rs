//! The rev instrument's state, with no painter: GT7's tick strip, the suggested-gear box, the
//! tachometer's fill and its scale. Every stage comes from the shared rev signals
//! (`REV-LIMITER-SPEC.md` S1: `shift_rpm`, `limiter_rpm`, `limiter_held`; only the strobe reads
//! `on_limiter`), so the strip, the ring and the box change on the same frame (RL2) and nothing
//! here holds an rpm of its own.
use super::geom::LENSES;
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, LimiterStyle, Signals, Strobe, StrobeClock, Tokens, MIN_LIMITER_RPM};

/// The rev instrument: every part of it moves on the same signals and the same frame (RL2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Revs {
    pub strip: RevStrip,
    pub slot: GearBox,
    pub fill: TachFill,
    pub scale: Scale,
    gear: Gear,
    /// The alert's first rpm as a share of the shift rpm, and the stages' release (rpm).
    alert_from: f32,
    release: f32,
}

impl Revs {
    /// At rest, on the tokens' stages.
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            strip: RevStrip::default(),
            slot: GearBox::default(),
            fill: TachFill::default(),
            scale: rev_scale(0.0),
            gear: Gear::Neutral,
            alert_from: tokens.rev_stages.stage3,
            release: tokens.rev_stages.hysteresis_rpm,
        }
    }

    /// Advances one frame, with the limiter light in the driver's `style`.
    pub fn update(&mut self, sig: &Signals, style: LimiterStyle, dt: f32, fresh: bool) {
        self.strip
            .update(sig, style, (self.alert_from, self.release), dt, fresh);
        if fresh {
            self.slot.clear();
        }
        let changed = !fresh && sig.gear != self.gear;
        self.gear = sig.gear;
        let cue = self.strip.stage() >= Stage::Shift && !sig.no_shift_cue;
        self.slot.update(sig.gear, changed, cue, dt);
        self.fill.update(sig.rpm, !fresh && held(sig), dt);
        self.scale = rev_scale(sig.limiter_rpm);
    }

    /// True while a part moves without new telemetry.
    pub fn animating(&self) -> bool {
        self.strip.stage() == Stage::Limiter || (self.slot.digit().is_none() && self.slot.level() > 0.0)
    }
}

/// True while the limiter look shows: on the limiter and through its bounce (RL13's note).
fn held(sig: &Signals) -> bool {
    sig.limiter_held || sig.on_limiter
}

/// An engine that idles inside the alert range shows no alert until it revs this far past idle.
const IDLE_MARGIN: f32 = 1.02;

/// The four states of the rev instrument (RL4), in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) enum Stage {
    /// Under GT7's alert range: the strip is dark and the ring fills in the ink.
    #[default]
    Rest,
    /// GT7's `MinAlertRPM` to the shift point: the strip lights red from the left.
    BuildUp,
    /// At the shift point: the whole strip, white-hot and steady.
    Shift,
    /// On the limiter and through its bounce: the strip steady red, its last lenses strobing
    /// white.
    Limiter,
}

/// The tick strip: which stage it is in and how many lenses are lit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct RevStrip {
    stage: Stage,
    lit: usize,
    clock: StrobeClock,
    tip: f32,
}

impl RevStrip {
    /// Advances one frame. `start` is the alert's first rpm as a share of the shift rpm (the
    /// tokens' `stage3`, 0.93: GT7's `MinAlertRPM` reading) and `hyst` the release (tokens
    /// `revStages.hysteresisRpm`). Each stage lands on its crossing frame (RL9) and lets go
    /// `hyst` rpm under it (RL10). With no gear to shift to (RL17) only the limiter shows.
    ///
    /// The strip stays red while the limiter look holds, so an engine that bounces off its
    /// limiter flashes nothing but the tip. The 10 Hz strobe runs on the limiter's own frames;
    /// the breath and the steady light run as long as the look, so they never blink with it.
    pub fn update(&mut self, sig: &Signals, style: LimiterStyle, (start, hyst): (f32, f32), dt: f32, fresh: bool) {
        let rpm = sig.rpm;
        let known = sig.limiter_rpm >= MIN_LIMITER_RPM && sig.shift_rpm > 0.0;
        let cue = known && !sig.no_shift_cue;
        let shift = sig.shift_rpm;
        let alert = start * shift;
        let from = if sig.idle_rpm >= alert {
            (sig.idle_rpm * IDLE_MARGIN).min(shift)
        } else {
            alert
        };
        let hold = if fresh { 0.0 } else { hyst.max(0.0) };
        let past = |rpm_at: f32, on: bool| cue && rpm >= if on { rpm_at - hold } else { rpm_at };
        self.stage = if known && held(sig) {
            Stage::Limiter
        } else if past(shift, self.stage >= Stage::Shift) {
            Stage::Shift
        } else if past(from, self.stage >= Stage::BuildUp) {
            Stage::BuildUp
        } else {
            Stage::Rest
        };
        self.lit = match self.stage {
            Stage::Rest => 0,
            // One lens from the crossing frame on, so the strip and the ring turn together.
            Stage::BuildUp => (LENSES as f32 * progress(rpm, alert, shift)).round().max(1.0) as usize,
            Stage::Shift | Stage::Limiter => LENSES,
        };
        let lamp = self.stage == Stage::Limiter && (style != LimiterStyle::Strobe || sig.on_limiter);
        self.clock.update(lamp, dt);
        self.tip = Strobe::LIMITER.limiter_light(&self.clock, self.clock.t(), style);
    }

    /// The stage this frame.
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// True from the alert's first rpm: the ring's fill is red and its red zone shows.
    pub fn alert(&self) -> bool {
        self.stage >= Stage::BuildUp
    }

    /// Lenses lit from the left.
    pub fn lit(&self) -> usize {
        self.lit
    }

    /// The light of the tip's lenses this frame, 0..=1 (0 off the limiter): 10 Hz and lit on its
    /// first frame, the 2 Hz breath, or steady, as the driver's limiter style says (RL13, RL14).
    pub fn tip(&self) -> f32 {
        self.tip
    }
}

/// GT7's alert progress: 0 at its first rpm, 1 at the shift point.
pub(super) fn progress(rpm: f32, from: f32, shift: f32) -> f32 {
    let span = shift - from;
    if span < 1.0 {
        return if rpm >= shift { 1.0 } else { 0.0 };
    }
    ((rpm - from) / span).clamp(0.0, 1.0)
}

/// The highest gear the box can name.
const TOP_GEAR: u8 = 10;
/// The box empties toward the gear in this long (5 frames) when the shift is taken.
const DRAIN_S: f32 = 1.0 / 12.0;
/// Under this share of its width the box is empty.
const EMPTY: f32 = 0.01;

/// GT7's suggested-gear box: red with the next gear from the shift point, a dark slot otherwise.
/// Taken, it empties toward the gear as the new figure lands (the slot hand-off).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct GearBox {
    digit: Option<u8>,
    level: f32,
    /// The gear changed while the revs still ask for a shift: wait until they drop.
    taken: bool,
}

impl GearBox {
    /// Advances one frame: `changed` on the frame the gear changes, `cue` while a shift is due.
    pub fn update(&mut self, gear: Gear, changed: bool, cue: bool, dt: f32) {
        self.taken = cue && (self.taken || changed);
        let next = match gear {
            Gear::Forward(n) if cue && !self.taken && n < TOP_GEAR => Some(n + 1),
            _ => None,
        };
        if next.is_some() {
            self.digit = next;
            self.level = 1.0;
        } else {
            self.digit = None;
            let left = self.level - dt / DRAIN_S;
            self.level = if left < EMPTY { 0.0 } else { left };
        }
    }

    /// The gear it names.
    pub fn digit(&self) -> Option<u8> {
        self.digit
    }

    /// How much of the box is still red, from the gear's side: 1 while it names a gear.
    pub fn level(&self) -> f32 {
        self.level
    }

    /// Empty at once (the first frame, or after a gap).
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// The limiter's bounce the ring rides out: a drop keeps the peak this long (s), and one that
/// lasts longer is caught up at this many rpm a second.
const BOUNCE_HOLD_S: f32 = 0.1;
const CATCH_UP: f32 = 12_000.0;

/// The tachometer's fill: the raw rpm on its frame. While the limiter look holds, the ring rests
/// on the engine's peak, so its end does not shiver with the cut; a lift shows 0.1 s late. An
/// upshift ends the hold, and the ring falls on its frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct TachFill {
    rpm: f32,
    /// Seconds since the revs left the peak.
    down: f32,
}

impl TachFill {
    /// Advances one frame.
    pub fn update(&mut self, rpm: f32, held: bool, dt: f32) {
        if !held || rpm >= self.rpm {
            self.rpm = rpm;
            self.down = 0.0;
            return;
        }
        self.down += dt;
        if self.down > BOUNCE_HOLD_S {
            self.rpm = (self.rpm - CATCH_UP * dt).max(rpm);
        }
    }

    /// The rpm the ring shows.
    pub fn rpm(&self) -> f32 {
        self.rpm
    }
}

/// A dial's scale: its last value and the step between its numerals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    pub end: f32,
    pub major: f32,
}

/// The most numerals a ring takes before they crowd (one every 23°).
pub(super) const MAX_MAJORS: f32 = 12.0;
/// The full layouts' steps between the numerals, each with the most of them it is used for: whole
/// thousands, and coarser ones once more than twelve would crowd the ring.
const STEPS: [(f32, f32); 4] = [
    (1000.0, MAX_MAJORS),
    (2000.0, MAX_MAJORS),
    (5000.0, MAX_MAJORS),
    (10_000.0, MAX_MAJORS),
];
/// The scale when the packet carries no limiter: the ring and its numerals stay, unlit.
const UNKNOWN_REVS: Scale = Scale {
    end: 8000.0,
    major: 1000.0,
};

/// The full layouts' tachometer scale for a limiter.
pub(super) fn rev_scale(limiter: f32) -> Scale {
    rev_scale_in(limiter, &STEPS)
}

/// The tachometer's scale for a limiter in the first of `steps` (the rpm between two numerals,
/// and how many of them fit) that reaches it. The red zone and the limiter mark sit at the car's
/// own rpm on it (RL15), so a rounded end never stands for either.
pub(super) fn rev_scale_in(limiter: f32, steps: &[(f32, f32)]) -> Scale {
    let limiter = finite_or(limiter, 0.0);
    if limiter < MIN_LIMITER_RPM {
        return UNKNOWN_REVS;
    }
    let mut scale = UNKNOWN_REVS;
    for &(major, most) in steps {
        let majors = (limiter / major).ceil();
        scale = Scale {
            end: majors.min(most) * major,
            major,
        };
        if majors <= most {
            break;
        }
    }
    scale
}
