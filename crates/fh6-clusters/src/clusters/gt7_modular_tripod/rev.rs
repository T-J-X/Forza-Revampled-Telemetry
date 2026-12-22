//! The rev instrument's state, with no painter: GT7's tick strip, the suggested-gear box, the
//! tachometer's fill and its scale. Every stage comes from the shared rev signals
//! (`REV-LIMITER-SPEC.md` S1: `shift_rpm`, `limiter_rpm`, `on_limiter`), so the strip, the ring
//! and the box change on the same frame (RL2) and nothing here holds an rpm of its own.
use super::geom::LENSES;
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, Signals, Strobe, StrobeClock, Tokens, MIN_LIMITER_RPM};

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

    /// Advances one frame.
    pub fn update(&mut self, sig: &Signals, dt: f32, fresh: bool) {
        self.strip.update(sig, self.alert_from, self.release, dt, fresh);
        if fresh {
            self.slot.clear();
        }
        let changed = !fresh && sig.gear != self.gear;
        self.gear = sig.gear;
        let cue = self.strip.stage() >= Stage::Shift && !sig.no_shift_cue;
        self.slot.update(sig.gear, changed, cue, dt);
        self.fill.update(sig.rpm, !fresh && sig.on_limiter, dt);
        self.scale = rev_scale(sig.limiter_rpm);
    }

    /// True while a part moves without new telemetry.
    pub fn animating(&self) -> bool {
        self.strip.stage() == Stage::Limiter || (self.slot.digit().is_none() && self.slot.level() > 0.0)
    }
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
    /// On the limiter: the strip steady red, its last lenses strobing white.
    Limiter,
}

/// The tick strip: which stage it is in and how many lenses are lit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct RevStrip {
    stage: Stage,
    lit: usize,
    clock: StrobeClock,
}

impl RevStrip {
    /// Advances one frame. `start` is the alert's first rpm as a share of the shift rpm (the
    /// tokens' `stage3`, 0.93: GT7's `MinAlertRPM` reading) and `hyst` the release (tokens
    /// `revStages.hysteresisRpm`). Each stage lands on its crossing frame (RL9) and lets go
    /// `hyst` rpm under it (RL10). With no gear to shift to (RL17) only the limiter shows.
    pub fn update(&mut self, sig: &Signals, start: f32, hyst: f32, dt: f32, fresh: bool) {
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
        self.stage = if known && sig.on_limiter {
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
        self.clock.update(self.stage == Stage::Limiter, dt);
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

    /// The light of the strobing lenses this frame, 0..=1 (0 off the limiter): 10 Hz and lit on
    /// its first frame, or the 2 Hz breath with reduced flash (RL13, RL14).
    pub fn tip(&self, calm: bool) -> f32 {
        if self.stage != Stage::Limiter {
            0.0
        } else if calm {
            Strobe::breath(self.clock.t()).clamp(0.0, 1.0)
        } else if Strobe::LIMITER.lit(&self.clock) {
            1.0
        } else {
            0.0
        }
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

/// The limiter's bounce the ring rides out: a drop up to this many rpm holds the peak for
/// [`BOUNCE_HOLD_S`], then sinks at [`BOUNCE_SINK`] rpm a second.
const BOUNCE_RPM: f32 = 200.0;
const BOUNCE_HOLD_S: f32 = 0.1;
const BOUNCE_SINK: f32 = 400.0;

/// The tachometer's fill: the raw rpm on its frame. On the limiter the ring rests on the peak,
/// so its end does not shiver with the cut; the figures it stands for are within 200 rpm.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct TachFill {
    rpm: f32,
    held: f32,
}

impl TachFill {
    /// Advances one frame.
    pub fn update(&mut self, rpm: f32, on_limiter: bool, dt: f32) {
        let drop = self.rpm - rpm;
        if !on_limiter || drop <= 0.0 || drop > BOUNCE_RPM {
            self.rpm = rpm;
            self.held = 0.0;
            return;
        }
        self.held += dt;
        if self.held > BOUNCE_HOLD_S {
            self.rpm = (self.rpm - BOUNCE_SINK * dt).max(rpm);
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
/// The scale when the packet carries no limiter: the ring and its numerals stay, unlit.
const UNKNOWN_REVS: Scale = Scale {
    end: 8000.0,
    major: 1000.0,
};

/// The tachometer's scale for a limiter: whole thousands, coarser steps once more than twelve
/// numerals would crowd the ring. The red zone and the limiter mark sit at the car's own rpm on
/// it (RL15), so a rounded end never stands for either.
pub(super) fn rev_scale(limiter: f32) -> Scale {
    let limiter = finite_or(limiter, 0.0);
    if limiter < MIN_LIMITER_RPM {
        return UNKNOWN_REVS;
    }
    for major in [1000.0, 2000.0, 5000.0] {
        let steps = (limiter / major).ceil();
        if steps <= MAX_MAJORS {
            return Scale {
                end: steps * major,
                major,
            };
        }
    }
    let major = 10_000.0;
    Scale {
        end: (limiter / major).ceil().min(MAX_MAJORS) * major,
        major,
    }
}
