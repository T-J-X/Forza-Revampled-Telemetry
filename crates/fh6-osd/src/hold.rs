//! How a held button repeats: a D-pad direction, or the on-screen keyboard's Backspace.
//!
//! The press itself is one step. After [`REPEAT_DELAY`] the hold goes on by itself, at a pace that
//! fits what it moves ([`Pace`]): a row or a key every tenth of a second, so the light of the
//! focused row keeps up; a dash of the Cluster card or a typeface every 0.3 s, so each one is seen;
//! a slider by its own range, so it stands near the value it showed when the thumb decided to let go.
//!
//! An eye and a thumb need about a quarter of a second for that. A slider then goes 11% of its
//! range, whatever its number of steps ([`RANGE_PER_SECOND`]).
use crate::nav::DPAD;
use std::time::Duration;

/// First repeat after this long.
pub const REPEAT_DELAY: Duration = Duration::from_millis(280);
/// The keyboard's Backspace waits this long: a letter lost by a press that lasted a little too long
/// costs more than a row.
pub const BACK_DELAY: Duration = Duration::from_millis(400);
/// A held list goes one row in this time, and the on-screen keyboard one key.
pub const ROW_EVERY: Duration = Duration::from_millis(100);
/// The held Cluster card goes one dash in this time, and the Font row one typeface.
pub const DASH_EVERY: Duration = Duration::from_millis(300);
/// A held slider that comes to its default mark stands there for this long, then goes on.
pub const REST: Duration = Duration::from_millis(300);
/// The share of its range a held slider goes in a second, once it is up to speed.
pub const RANGE_PER_SECOND: f32 = 0.45;
/// Steps a second a held slider starts at. One with so few steps that its full speed is lower
/// goes at that from the start.
const START_SPEED: f32 = 10.0;
/// Seconds from the start speed to the full one.
const RAMP: f32 = 0.6;
/// The most one frame adds to a hold: after a stalled frame it goes on from where it was.
const LONGEST_FRAME: Duration = Duration::from_millis(100);

/// How fast a held direction repeats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pace {
    /// Not at all: one step for each press.
    Once,
    /// One step in this time.
    Every(Duration),
    /// A slider with this many steps from end to end.
    Range(f32),
}

impl Pace {
    /// The repeats that are due once a button has been held for `held`, the first of them after
    /// `delay`; the press is not one.
    fn due(self, held: Duration, delay: Duration) -> u32 {
        let Some(on) = held.checked_sub(delay) else {
            return 0;
        };
        match self {
            Pace::Once => 0,
            Pace::Every(each) => 1 + (on.as_nanos() / each.as_nanos().max(1)) as u32,
            Pace::Range(steps) => 1 + slid(steps, on.as_secs_f32()) as u32,
        }
    }
}

/// How many steps a slider of `steps` steps has gone after `secs` of repeating: its speed climbs
/// smoothly from [`START_SPEED`] to its full speed over [`RAMP`] and stays there.
fn slid(steps: f32, secs: f32) -> f32 {
    let full = RANGE_PER_SECOND * steps;
    let start = START_SPEED.min(full);
    let k = (secs / RAMP).min(1.0);
    start * secs + (full - start) * (RAMP * k * k * k * (1.0 - 0.5 * k) + (secs - RAMP).max(0.0))
}

/// What a [`Repeater`]'s buttons did this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fire {
    /// The button's bit, or 0.
    pub dir: u16,
    /// Steps to apply (0 when nothing fired).
    pub count: u32,
    /// True for the press itself (not a repeat).
    pub first: bool,
}

/// Hold-to-repeat for a set of buttons, one at a time. Every press starts over, also the one that
/// turns round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Repeater {
    /// The buttons it looks for.
    buttons: u16,
    /// The first repeat comes this long after the press.
    delay: Duration,
    dir: u16,
    /// The time of the last frame.
    seen: Duration,
    /// How long the button has been held, without the rests.
    held: Duration,
    /// What is left of a rest.
    rest: Duration,
}

impl Default for Repeater {
    /// The D-pad's.
    fn default() -> Self {
        Self::new(DPAD, REPEAT_DELAY)
    }
}

impl Repeater {
    /// One for `buttons`, whose first repeat comes `delay` after the press.
    #[must_use]
    pub const fn new(buttons: u16, delay: Duration) -> Self {
        Self {
            buttons,
            delay,
            dir: 0,
            seen: Duration::ZERO,
            held: Duration::ZERO,
            rest: Duration::ZERO,
        }
    }

    /// The button that is held, or 0.
    #[must_use]
    pub fn dir(&self) -> u16 {
        self.dir
    }

    /// Feeds one frame; `pace` is how the held button repeats. Returns what fired.
    pub fn update(&mut self, held: u16, pressed: u16, now: Duration, pace: Pace) -> Fire {
        let frame = now.saturating_sub(self.seen).min(LONGEST_FRAME);
        self.seen = now;
        // The lowest bit of what was pressed: up before down, left before right.
        let hit = pressed & self.buttons;
        let dir = hit & hit.wrapping_neg();
        if dir != 0 {
            // Released within the same frame it is one step and no hold.
            *self = Self {
                dir: held & dir,
                seen: now,
                ..Self::new(self.buttons, self.delay)
            };
            return Fire {
                dir,
                count: 1,
                first: true,
            };
        }
        self.dir &= held;
        if self.dir == 0 {
            return Fire::default();
        }
        let rest = frame.min(self.rest);
        self.rest -= rest;
        let before = pace.due(self.held, self.delay);
        self.held += frame - rest;
        Fire {
            dir: self.dir,
            count: pace.due(self.held, self.delay).saturating_sub(before),
            first: false,
        }
    }

    /// The held slider has come to its default: it stands there for [`REST`], then goes on as fast
    /// as it came.
    pub fn rest(&mut self) {
        self.rest = REST;
    }
}
