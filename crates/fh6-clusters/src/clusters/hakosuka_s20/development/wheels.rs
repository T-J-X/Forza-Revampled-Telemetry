//! The figures that turn: the gear in its slot, and the wheels of the speedometer's two counters. The drums
//! under them are in the plate; the figures are live, move over the drum's curve and end at the edge of
//! their window. The shadow that a window throws on them is a layer of its own, over them.
use super::counter::Counters;
use super::drum::Drum;
use super::print::{stroke, Print, SPEEDO};
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Affine, Cap, Color, FontId, FontRole, Gear, Painter, Rect, Shape, TextStyle, Vec2};

/// The gear's slot: its middle, its opening and the corners of that; the radius of the drum behind it; and
/// the figure's height and extra stroke.
pub(super) const SLOT: Vec2 = vec2(0.0, -40.0);
pub(super) const OPENING: Vec2 = vec2(86.0, 206.0);
pub(super) const CORNER: f32 = 5.0;
const DRUM: f32 = 150.0;
const GEAR: (f32, f32) = (134.0, 3.2);
/// The 10 is as high as the others and 0.8 as wide, its figures a little closer (em).
const TEN: (f32, f32) = (0.8, -0.014);
/// How far right of the middle of its width each figure from 0 to 9 stands, in hundredths of its height:
/// the font gives it the car's own space before a 0, not an even one.
const LEAN: [f32; 10] = [0.0, 0.5, -0.5, 0.0, 1.0, 0.5, 0.0, 1.5, 1.0, 1.0];

const FIGURES: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
/// The counters' figures: white, and the yellow of the tenths. They are live, so they may be this light.
const WHITE: [f32; 3] = [0.926, 0.915, 0.883];
const YELLOW: [f32; 3] = [0.98, 0.68, 0.04];
/// What a counter's strokes have more than the font's (px).
const MORE: f32 = 0.7;

/// A counter's window and wheels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    centre: Vec2,
    size: Vec2,
    /// From one wheel to the next (px).
    step: f32,
    /// Height of a figure, and radius of the wheels.
    cap: f32,
    radius: f32,
}

const TRIP: Row = Row {
    centre: vec2(SPEEDO.x, SPEEDO.y - 38.5),
    size: vec2(94.6, 31.9),
    step: 22.99,
    cap: 17.9,
    radius: 29.35,
};
const ODO: Row = Row {
    centre: vec2(SPEEDO.x, SPEEDO.y + 44.55),
    size: vec2(97.9, 36.3),
    step: 17.62,
    cap: 19.6,
    radius: 33.4,
};

impl Row {
    /// From one figure to the next round the wheel (px).
    fn pitch(&self) -> f32 {
        1.72 * self.cap
    }

    /// The figures of a wheel that stands at `value`: each with how far round it stands from the middle.
    fn figures(value: f32) -> [(usize, f32); 2] {
        let turn = value.rem_euclid(1.0);
        let figure = value.rem_euclid(10.0) as usize % 10;
        [(figure, -turn), ((figure + 1) % 10, 1.0 - turn)]
    }
}

/// The type of what turns.
#[derive(Debug, Clone, Copy)]
pub(super) struct Wheels {
    gear: FontId,
    counter: FontId,
}

impl Wheels {
    /// The gear has the car's figures, the counters Barlow Semi Condensed.
    pub fn new(setup: &mut Setup<'_>, print: &Print) -> Self {
        let bold = setup.fonts.find("Barlow Semi Condensed", 700, false);
        let counter = bold.unwrap_or_else(|| setup.fonts.role(FontRole::Dial));
        setup.fonts.preload_text(counter, "0123456789");
        Self {
            gear: print.figures(),
            counter,
        }
    }

    /// The gear, and the one that leaves while the drum rolls.
    pub fn gear(&self, p: &mut Painter<'_>, drum: &Drum, color: Color) {
        p.scoped(|p| {
            p.clip(Rect::from_center_size(SLOT, OPENING), CORNER);
            for (gear, along) in drum.leaving().into_iter().chain([(drum.gear(), drum.offset())]) {
                self.face(p, gear, along, color);
            }
        });
    }

    /// One gear, `along` px round the drum from the middle of the slot.
    fn face(&self, p: &mut Painter<'_>, gear: Gear, along: f32, color: Color) {
        let Some((y, flat)) = turned(along, DRUM) else {
            return;
        };
        let (text, (cap, more)) = (gear.label(), GEAR);
        let (wide, tracking) = if text.len() > 1 { TEN } else { (1.0, 0.0) };
        let lean = match gear {
            Gear::Forward(n @ 1..=9) => LEAN[usize::from(n)],
            Gear::Forward(_) => 0.0,
            Gear::Reverse | Gear::Neutral => -0.5,
        };
        let style = TextStyle {
            weight: stroke(more, cap),
            ..TextStyle::new(self.gear, cap)
        };
        p.scoped(|p| {
            p.translate(SLOT + vec2(-0.01 * lean * cap, y));
            p.transform(&Affine::scale_xy(wide, flat));
            p.text(vec2(0.0, 0.0), text, &style.tracking(tracking).paint(color));
        });
    }

    /// Both counters.
    pub fn counters(&self, p: &mut Painter<'_>, counters: &Counters) {
        self.row(p, &TRIP, &counters.trip, Some(3));
        self.row(p, &ODO, &counters.odo, None);
        // The car has a thin white line between each two wheels of the odometer.
        for i in 0..4 {
            let at = ODO.centre + vec2((i as f32 - 1.5) * ODO.step, 0.0);
            let line = Shape::Line {
                a: at + vec2(0.0, -10.5),
                b: at + vec2(0.0, 11.3),
                width_a: 1.3,
                width_b: 1.3,
                cap: Cap::Butt,
            };
            p.fill(&line, Color::linear(0.344, 0.34, 0.328, 1.0));
        }
    }

    /// The wheels of one counter; the one at `tenths` is yellow.
    fn row(&self, p: &mut Painter<'_>, row: &Row, values: &[f32], tenths: Option<usize>) {
        let style = TextStyle {
            weight: stroke(MORE, row.cap),
            ..TextStyle::new(self.counter, row.cap)
        };
        let middle = 0.5 * (values.len() as f32 - 1.0);
        p.scoped(|p| {
            p.clip(Rect::from_center_size(row.centre, row.size), 0.0);
            for (i, value) in values.iter().enumerate() {
                let [r, g, b] = if tenths == Some(i) { YELLOW } else { WHITE };
                let style = style.paint(Color::linear(r, g, b, 1.0));
                let at = row.centre + vec2((i as f32 - middle) * row.step, 0.5);
                for (figure, along) in Row::figures(*value) {
                    let Some((y, flat)) = turned(along * row.pitch(), row.radius) else {
                        continue;
                    };
                    // A wheel at rest shows one figure: the next one is behind the edge.
                    if y.abs() - 0.5 * flat * row.cap > 0.5 * row.size.y {
                        continue;
                    }
                    p.scoped(|p| {
                        p.translate(at + vec2(0.0, y));
                        p.transform(&Affine::scale_xy(1.0, flat));
                        p.text(vec2(0.0, 0.0), FIGURES[figure], &style);
                    });
                }
            }
        });
    }
}

/// A figure `along` px round a drum of radius `r` from its middle: how far from the middle it stands to the
/// eye, and how flat it looks. `None` where the drum has turned it away.
fn turned(along: f32, r: f32) -> Option<(f32, f32)> {
    let angle = along / r;
    let (s, c) = angle.sin_cos();
    (angle.abs() < 1.5 && c > 0.0).then_some((r * s, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much of a figure `cap` high shows in a window `high`, 0 to 1.
    fn seen(y: f32, flat: f32, cap: f32, high: f32) -> f32 {
        let (top, foot) = (y - 0.5 * flat * cap, y + 0.5 * flat * cap);
        (foot.min(0.5 * high) - top.max(-0.5 * high)).max(0.0) / (flat * cap)
    }

    #[test]
    fn at_rest_a_window_shows_one_whole_figure() {
        for row in [TRIP, ODO] {
            for n in 0..10 {
                let [(is, at), (next, below)] = Row::figures(n as f32);
                assert_eq!((is, at, next), (n, 0.0, (n + 1) % 10));
                assert_eq!(turned(0.0, row.radius), Some((0.0, 1.0)));
                assert_eq!(seen(0.0, 1.0, row.cap, row.size.y), 1.0);
                let hidden = turned(below * row.pitch(), row.radius);
                assert!(
                    hidden.is_none_or(|(y, flat)| seen(y, flat, row.cap, row.size.y) == 0.0),
                    "{n}"
                );
            }
        }
    }

    #[test]
    fn a_turning_wheel_moves_up_and_brings_the_next_figure_from_below() {
        let [(is, up), (next, from_below)] = Row::figures(4.3);
        assert_eq!((is, next), (4, 5));
        assert!((up + 0.3).abs() < 1e-5 && (from_below - 0.7).abs() < 1e-5);
        assert_eq!(Row::figures(9.8)[1].0, 0);
        // Half way round neither is whole and both show, like on the car.
        for row in [TRIP, ODO] {
            for (_, along) in Row::figures(2.5) {
                let (y, flat) = turned(along * row.pitch(), row.radius).unwrap();
                let part = seen(y, flat, row.cap, row.size.y);
                assert!(part > 0.4 && part < 1.0, "{part}");
            }
        }
    }

    #[test]
    fn a_new_gear_is_whole_in_the_slot_on_its_first_frame() {
        let mut drum = Drum::new(Gear::Forward(3));
        drum.update(Gear::Forward(4), 1.0 / 60.0);
        let whole = |along: f32| turned(along, DRUM).map_or(0.0, |(y, flat)| seen(y, flat, GEAR.0, OPENING.y));
        assert!(whole(drum.offset()) > 0.97, "{}", whole(drum.offset()));
        let (gear, along) = drum.leaving().unwrap();
        assert_eq!(gear, Gear::Forward(3));
        assert!(whole(along) < 0.5, "{}", whole(along));
    }

    #[test]
    fn a_figure_turned_away_is_not_drawn() {
        assert_eq!(turned(400.0, DRUM), None);
        assert_eq!(turned(f32::NAN, DRUM), None);
    }
}
