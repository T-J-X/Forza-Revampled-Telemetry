//! The lines that shade trail braking.
//!
//! They lie along the travel ([`Window::stripes`]), so they stand still while the paper moves:
//! a pixel in one stays lit for as long as the shaded stretch passes it. Only their ends travel,
//! where the brake's line crosses them and where the steering comes on or goes off.
use super::geom::Window;
use super::trace::Point;
use fh6_kit::{vec2, Rect, Vec2};

/// Lines a window has room for.
const MOST: usize = 24;

/// Hands over every part of the window's lines that lies under the brake's line while the car is
/// braked with the steering on.
pub(super) fn trail_braking(points: impl Iterator<Item = Point>, window: &Window, mut each: impl FnMut(Rect)) {
    let mut lines = [[0.0; 2]; MOST];
    let mut count = 0;
    for (line, stripe) in lines.iter_mut().zip(window.stripes()) {
        *line = stripe;
        count += 1;
    }
    let lines = &lines[..count];
    // Where each line's open part began.
    let mut open = [None::<f32>; MOST];
    let mut part = |open: &mut Option<f32>, to: f32, [top, bottom]: [f32; 2]| {
        if let Some(from) = open.take().filter(|&from| from < to) {
            each(Rect::from_points(vec2(from, top), vec2(to, bottom)));
        }
    };
    // The brake's line at the point before, and whether the shading runs on from there.
    let mut before: Option<(Vec2, bool)> = None;
    for Point { age, bin } in points {
        let here = vec2(window.x(age), window.pedal_y(bin.brake));
        let from = before.filter(|&(_, shaded)| shaded).map(|(p, _)| p);
        if let (Some(from), true) = (from, bin.live) {
            for (open, &[top, bottom]) in open.iter_mut().zip(lines) {
                let crossing = || from.x + (here.x - from.x) * ((top - from.y) / (here.y - from.y));
                match (from.y <= top, here.y <= top) {
                    (true, true) => {
                        open.get_or_insert(from.x);
                    }
                    (false, true) => *open = Some(crossing()),
                    (true, false) => {
                        open.get_or_insert(from.x);
                        part(open, crossing(), [top, bottom]);
                    }
                    (false, false) => {}
                }
            }
        }
        let shaded = bin.live && bin.trail;
        if let (Some(from), false) = (from, shaded) {
            // The shading ends here, or at the last point before a break.
            let end = if bin.live { here.x } else { from.x };
            for (open, &line) in open.iter_mut().zip(lines) {
                part(open, end, line);
            }
        }
        before = bin.live.then_some((here, shaded));
    }
    if let Some((last, true)) = before {
        for (open, &line) in open.iter_mut().zip(lines) {
            part(open, last.x, line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::geom::{Geom, COCKPIT, HOOD};
    use super::super::trace::{Inputs, Trace};
    use super::*;

    const BIN: f32 = 1.0 / 64.0;

    fn views() -> [(&'static str, Geom); 2] {
        [("cockpit", COCKPIT), ("hood", HOOD)]
    }

    /// A trace of `seconds`, one bin at a time: `drive` gives the brake and the steering.
    fn driven(seconds: f32, drive: impl Fn(f32) -> (f32, f32)) -> Trace {
        let mut trace = Trace::new();
        for bin in 0..=(seconds / BIN) as u32 {
            let (brake, steer) = drive(bin as f32 * BIN);
            trace.update(
                Inputs {
                    brake,
                    steer,
                    speed_ms: 40.0,
                    race_on: true,
                    ..Inputs::default()
                },
                BIN,
            );
        }
        trace
    }

    fn shaded(trace: &Trace, w: &Window) -> Vec<Rect> {
        let mut parts = Vec::new();
        trail_braking(trace.points(w.seconds()), w, |part| parts.push(part));
        parts
    }

    #[test]
    fn both_windows_have_room_for_their_lines() {
        for (name, g) in views() {
            assert!(g.window.stripes().count() <= MOST, "{name}");
        }
    }

    #[test]
    fn a_held_brake_is_shaded_from_the_steering_on_to_the_steering_off() {
        // Braked at 60% from 1 s to 5 s of 6, with the steering on from 2 s to 4 s.
        let trace = driven(6.0, |t| {
            let on = |from: f32, to: f32, v: f32| if (from..to).contains(&t) { v } else { 0.0 };
            (on(1.0, 5.0, 0.6), on(2.0, 4.0, -0.3))
        });
        for (name, g) in views() {
            let w = g.window;
            let parts = shaded(&trace, &w);
            let under: Vec<_> = w.stripes().filter(|s| s[0] >= w.pedal_y(0.6)).collect();
            assert_eq!(
                parts.len(),
                under.len(),
                "{name}: one part for each line under the brake"
            );
            for (part, [top, bottom]) in parts.iter().zip(under) {
                assert_eq!([part.min.y, part.max.y], [top, bottom], "{name}");
                assert!((part.min.x - w.x(4.0)).abs() < 0.01, "{name}: {part:?}");
                assert!((part.max.x - w.x(2.0)).abs() < 0.01, "{name}: {part:?}");
            }
        }
    }

    #[test]
    fn a_line_ends_where_the_brake_s_line_crosses_it() {
        // Bled from 100% at 1 s to nothing at 5 s, steering all the way.
        let bleed = |t: f32| (1.25 - t * 0.25).clamp(0.0, 1.0);
        let trace = driven(5.5, |t| (if t < 1.0 { 0.0 } else { bleed(t) }, 0.5));
        for (name, g) in views() {
            let w = g.window;
            let parts = shaded(&trace, &w);
            assert_eq!(parts.len(), w.stripes().count(), "{name}");
            for part in parts {
                let at = 5.5 - (w.now() - part.max.x) / super::super::geom::PX_PER_S;
                let brake_y = w.pedal_y(bleed(at));
                assert!(
                    (brake_y - part.min.y).abs() < 0.02,
                    "{name}: {part:?}, brake at {brake_y}"
                );
            }
        }
    }

    #[test]
    fn no_part_reaches_over_the_brake_s_line() {
        // A brake that is pumped through every height while the steering comes and goes.
        let drive = |t: f32| {
            let brake = 0.5 + 0.5 * (t * 7.3).sin() * (t * 1.1).cos();
            (brake, 0.2 * (t * 2.9).sin())
        };
        let trace = driven(12.0, drive);
        for (name, g) in views() {
            let w = g.window;
            let line: Vec<_> = trace
                .points(w.seconds())
                .map(|p| (vec2(w.x(p.age), w.pedal_y(p.bin.brake)), p.bin.trail))
                .collect();
            let parts = shaded(&trace, &w);
            assert!(parts.len() > 40, "{name}: {}", parts.len());
            let mut covered = 0;
            for pair in line.windows(2) {
                let [(a, trail), (b, _)] = [pair[0], pair[1]];
                let (x, y) = ((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
                for [top, _] in w.stripes() {
                    let lit = parts.iter().any(|p| p.min.y == top && p.min.x < x && x < p.max.x);
                    covered += u32::from(lit);
                    if (y - top).abs() > 0.05 {
                        assert_eq!(lit, trail && y < top, "{name}: at {x}, line {top}, brake {y}");
                    }
                }
            }
            assert!(covered > 500, "{name}: {covered}");
        }
    }

    #[test]
    fn a_break_ends_the_shading_and_none_crosses_it() {
        let mut trace = driven(3.0, |_| (0.8, 0.5));
        let after = Inputs {
            brake: 0.8,
            steer: 0.5,
            speed_ms: 40.0,
            race_on: true,
            ..Inputs::default()
        };
        trace.update(after, 0.1);
        for _ in 0..64 {
            trace.update(after, BIN);
        }
        let gap = *trace.breaks().next().expect("a break");
        let w = COCKPIT.window;
        let [from, to] = [w.x(trace.age(gap.from)), w.x(trace.age(gap.to.expect("over")))];
        let parts = shaded(&trace, &w);
        assert!(parts.iter().any(|p| p.max.x <= from + 0.01) && parts.iter().any(|p| p.min.x >= to - 0.01));
        for p in parts {
            assert!(
                p.max.x <= from + 0.01 || p.min.x >= to - 0.01,
                "{p:?} over {from} to {to}"
            );
        }
    }
}
