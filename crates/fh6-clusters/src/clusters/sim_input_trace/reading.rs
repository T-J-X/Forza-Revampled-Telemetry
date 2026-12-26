//! The number over a pedal's bar.
//!
//! A pedal moves on nearly every packet. A number that followed it could not be read and would
//! flicker, so it takes at most four readings a second. A driver looks for the ends, so 0 and 100
//! show at once and then stay for [`END_S`]: however fast a pedal is pumped, the number goes there
//! and back at most three times in any one second. The bar under it shows every packet.
use super::trace::PRESSED;

/// Between two readings (s).
const NEXT_S: f32 = 0.25;
/// 0 and 100 stay this long (s).
const END_S: f32 = 0.34;
/// A pedal has to move by this much (percent) to be read again: less is a trigger's jitter.
const MOVED: f32 = 0.6;

/// What the number over one pedal's bar shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Reading {
    percent: u8,
    /// For how long it has shown that (s), up to [`END_S`].
    shown: f32,
}

impl Reading {
    /// The pedal at `pressed` (0 to 1), as at the start of a drive.
    pub fn new(pressed: f32) -> Self {
        Self {
            percent: percent(pressed).round() as u8,
            shown: END_S,
        }
    }

    /// The number, 0 to 100.
    pub fn percent(&self) -> u8 {
        self.percent
    }

    /// Takes the pedal's place in this frame, `dt` seconds after the last one.
    pub fn update(&mut self, pressed: f32, dt: f32) {
        self.shown = (self.shown + dt).min(END_S);
        let exact = percent(pressed);
        let next = exact.round() as u8;
        let wait = match (is_end(self.percent), is_end(next)) {
            (true, _) => END_S,
            (false, true) => 0.0,
            (false, false) => NEXT_S,
        };
        let moved = is_end(next) || (exact - f32::from(self.percent)).abs() >= MOVED;
        if next != self.percent && moved && self.shown >= wait {
            *self = Self {
                percent: next,
                shown: 0.0,
            };
        }
    }
}

/// A pedal in percent; one that does not count as pressed reads 0.
fn percent(pressed: f32) -> f32 {
    if pressed > PRESSED {
        pressed.min(1.0) * 100.0
    } else {
        0.0
    }
}

fn is_end(percent: u8) -> bool {
    percent == 0 || percent == 100
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    /// The number in every frame of `seconds` at `fps`, with the pedal where `pedal` has it.
    fn read(fps: f32, seconds: f32, pedal: impl Fn(f32) -> f32) -> Vec<u8> {
        let mut reading = Reading::new(pedal(0.0));
        (1..=(seconds * fps) as u32)
            .map(|frame| {
                reading.update(pedal(frame as f32 / fps), 1.0 / fps);
                reading.percent()
            })
            .collect()
    }

    /// The most changes in any one second.
    fn busiest(numbers: &[u8], fps: f32) -> usize {
        let changes: Vec<_> = numbers.windows(2).map(|n| n[0] != n[1]).collect();
        let second = fps as usize;
        (0..changes.len())
            .map(|from| changes[from..].iter().take(second).filter(|&&c| c).count())
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn a_moving_pedal_is_read_four_times_a_second() {
        for fps in RATES {
            let numbers = read(fps, 6.0, |t| 0.1 + 0.8 * t / 6.0);
            assert!((3..=4).contains(&busiest(&numbers, fps)), "{fps}");
            let last = f32::from(*numbers.last().expect("frames"));
            assert!((last - 90.0).abs() <= 80.0 / 6.0 * NEXT_S + 1.0, "{fps}: {last}");
        }
    }

    #[test]
    fn a_full_press_and_a_lift_show_in_their_own_frame() {
        let mut reading = Reading::new(0.0);
        reading.update(0.43, 1.0 / 60.0);
        assert_eq!(reading.percent(), 43, "a pedal that was up is read at once");
        reading.update(1.0, 1.0 / 60.0);
        assert_eq!(reading.percent(), 100);
        for _ in 0..30 {
            reading.update(1.0, 1.0 / 60.0);
        }
        reading.update(0.0, 1.0 / 60.0);
        assert_eq!(reading.percent(), 0);
    }

    #[test]
    fn a_pumped_pedal_changes_the_number_there_and_back_at_most_three_times_a_second() {
        for fps in RATES {
            for hz in 1..=30 {
                for (low, high) in [(0.0, 1.0), (0.4, 1.0), (0.0, 0.6), (0.3, 0.7), (0.99, 1.0)] {
                    let numbers = read(fps, 5.0, |t| if (t * hz as f32).fract() < 0.5 { high } else { low });
                    let changes = busiest(&numbers, fps);
                    assert!(
                        changes <= 2 * 3,
                        "{fps} fps, {low} to {high} at {hz} Hz: {changes} changes"
                    );
                }
            }
        }
    }

    #[test]
    fn a_trigger_s_jitter_changes_nothing() {
        // 126 and 127 of 255 are 49.4% and 49.8%.
        for fps in RATES {
            let numbers = read(fps, 3.0, |t| (126.0 + (t * fps).round() % 2.0) / 255.0);
            assert!(numbers.windows(2).all(|n| n[0] == n[1]), "{fps}: {numbers:?}");
        }
    }

    #[test]
    fn a_pedal_s_play_at_rest_reads_0_and_the_last_steps_read_100() {
        for (step, shows) in [(0, 0), (5, 0), (6, 2), (128, 50), (253, 99), (254, 100), (255, 100)] {
            assert_eq!(Reading::new(step as f32 / 255.0).percent(), shows, "{step}");
        }
    }
}
