//! Where everything sits, as board r5.2 draws it: local 4K px round the view's anchor (cockpit
//! 1920, 1835; hood 1920, 1760), x to the right, y down.
//!
//! The recipe (`tools/asset-forge/src/recipes/sim_input_trace.rs`) renders the plates from the
//! same numbers. A change to the housing, the rail, the channel, a lens, the window or a pedal
//! slot is a change there too, and a new plate render. Type and marks are drawn over the plate
//! and can move on their own.
//!
//! The window has a glass and a paper. On the glass, and still: the lines at 0 to 100%, one line
//! for each second before now ([`Window::seconds_lines`]), and the print under them. On the paper,
//! on the trace's clock: the traces and every mark on them, placed by [`Window::x`].
use super::revs::{Marks, LENSES};
use fh6_kit::{vec2, Rect, Vec2};

/// How far the traces travel in a second, in both views.
pub(super) const PX_PER_S: f32 = 125.0;
/// A pedal at 0 or 100% and the wheel at full lock stay this far inside the window.
const TRACE_INSET: f32 = 7.0;
/// The newest sample is born this far inside the glass, so that its dot stands free of the frame.
const LIVE: f32 = 6.0;
/// Trail braking is shaded with lines along the travel. A line across it would flicker as the
/// paper moves: at 45 degrees and 9 px apart, 9.8 times a second in each pixel.
const STRIPES: Stripes = Stripes {
    first: 6.0,
    pitch: 9.0,
    height: 3.0,
};
/// The most graduations the scale draws, whatever limiter a packet claims.
const MAX_GRADUATIONS: u32 = 16;
/// The black collar round a lens. The light of the strobing lens ends with it.
pub(super) const COLLAR: f32 = 1.5;

/// A line of print: its baseline and its cap height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Line {
    /// The baseline.
    pub y: f32,
    /// The cap height.
    pub cap: f32,
}

/// One view's zones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    /// The plate's frame: the housing and 8 px round it.
    pub plate: Rect,
    /// The housing's outline.
    pub house: Rect,
    /// The housing's corner radius.
    pub house_r: f32,
    /// The rev rule in its rail.
    pub rule: Rule,
    /// The lane above the window that marks the time on the limiter.
    pub limit: Limit,
    /// The numbers of the gears over the window.
    pub shifts: Line,
    /// The trace window.
    pub window: Window,
    /// The time labels under the window.
    pub times: Line,
    /// The legend under the time labels.
    pub legend: Line,
    /// The pedal bars and the steering rail (cockpit only).
    pub pedals: Option<Pedals>,
    /// The gear.
    pub gear: GearZone,
    /// The speed.
    pub speed: SpeedZone,
    /// The logo zone, right-aligned with the window.
    pub logo: Rect,
}

/// The rev rule: the thread of rpm, the shift lenses, the red zone and the limiter mark, in one
/// channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rule {
    /// The top of the rail, where the graduations begin.
    pub rail_top: f32,
    /// The channel milled in the rail.
    pub channel: Rect,
    /// The thread: x from and x to.
    pub thread: [f32; 2],
    /// The thread's height.
    pub thread_h: f32,
    /// The left edge of the first lens.
    pub lens_x: f32,
    /// From one lens to the next.
    pub pitch: f32,
    /// A lens.
    pub lens: Vec2,
    /// The red zone: x from and x to.
    pub red: [f32; 2],
    /// The scale's numerals.
    pub numerals: Line,
    /// The shift caret: its top edge.
    pub caret_y: f32,
    /// The shift caret: width and height.
    pub caret: Vec2,
}

impl Rule {
    /// The height everything in the channel is centred on.
    pub fn y(&self) -> f32 {
        self.channel.center().y
    }

    /// Lens `i`.
    pub fn lens_rect(&self, i: usize) -> Rect {
        let x = self.lens_x + self.pitch * i as f32;
        Rect::from_xywh(x, self.y() - self.lens.y * 0.5, self.lens.x, self.lens.y)
    }

    /// The red zone, 3 px lower than the lenses at both edges.
    pub fn red_rect(&self) -> Rect {
        let h = self.lens.y - 6.0;
        Rect::from_xywh(self.red[0], self.y() - h * 0.5, self.red[1] - self.red[0], h)
    }

    /// The middle of the limiter mark.
    pub fn limiter_x(&self) -> f32 {
        self.red[1] + 5.0
    }

    /// The tip of the shift caret: the middle of the gap between the last lens and the red zone.
    pub fn caret_x(&self) -> f32 {
        (self.lens_rect(LENSES - 1).max.x + self.red[0]) * 0.5
    }

    /// Where `rpm` stands on the scale: along the thread up to the first lens's rpm, then from
    /// the middle of one lens to the middle of the next.
    pub fn x(&self, rpm: f32, marks: &Marks) -> f32 {
        if rpm < marks.start {
            let [from, to] = self.thread;
            from + (to - from) * (rpm / marks.start).max(0.0)
        } else {
            let steps = (rpm - marks.start) / marks.step();
            self.lens_x + self.lens.x * 0.5 + self.pitch * steps
        }
    }

    /// The scale's graduations, from low to high.
    pub fn graduations(&self, marks: &Marks) -> impl Iterator<Item = Graduation> + '_ {
        let (marks, every) = (*marks, thousands_per_graduation(marks.limiter));
        (1..=MAX_GRADUATIONS)
            .map(move |n| n * every)
            .take_while(move |&thousands| thousands as f32 * 1000.0 <= marks.shift)
            .map(move |thousands| {
                let rpm = thousands as f32 * 1000.0;
                Graduation {
                    thousands,
                    x: self.x(rpm, &marks),
                    numbered: rpm >= marks.start,
                }
            })
    }
}

/// One graduation of the rev scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Graduation {
    /// Its rpm in thousands.
    pub thousands: u32,
    /// Where it stands.
    pub x: f32,
    /// Whether its number is printed: only over the lenses, where the driver acts on it (Lead
    /// Design, 2026-12-22).
    pub numbered: bool,
}

/// Thousands of rpm between two graduations, so that the scale never crowds.
fn thousands_per_graduation(limiter: f32) -> u32 {
    match limiter {
        rpm if rpm <= 13_000.0 => 1,
        rpm if rpm <= 26_000.0 => 2,
        rpm if rpm <= 65_000.0 => 5,
        _ => 10,
    }
}

/// The lane of the time on the limiter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Limit {
    /// The lane. Its label stands in the window's first 72 px, left of it.
    pub lane: Rect,
    /// The label.
    pub label: Line,
}

impl Limit {
    /// The part of the lane between two moments, `None` when it lies outside the lane. A stretch
    /// that is still open reaches the lane's end.
    pub fn stretch(&self, from: f32, to: Option<f32>) -> Option<Rect> {
        let x0 = from.max(self.lane.min.x);
        let x1 = to.unwrap_or(self.lane.max.x).min(self.lane.max.x);
        (x1 > x0).then(|| Rect::from_points(vec2(x0, self.lane.min.y), vec2(x1, self.lane.max.y)))
    }

    /// The two lines along the travel that fill `stretch`, on whole pixels: 2 px of dark inside its
    /// outline of 1 px, and 2 or 3 px of dark between them.
    pub fn lines(&self, stretch: Rect) -> [Rect; 2] {
        const EDGE: f32 = 3.0;
        let height = ((self.lane.height() - 2.0 * EDGE - 2.0) * 0.5).floor();
        let at = |y: f32| Rect::from_xywh(stretch.min.x, y, stretch.width(), height);
        [at(self.lane.min.y + EDGE), at(self.lane.max.y - EDGE - height)]
    }
}

/// The trace window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Window {
    /// The glass.
    pub rect: Rect,
    /// The throttle's line.
    pub throttle: f32,
    /// The steering's line.
    pub steer: f32,
    /// The seconds between two printed times. The line over each of them is the brighter one.
    pub printed: u32,
    /// How far over the floor the word `COAST` stands: clear of the steering line about the
    /// middle.
    pub coast: f32,
}

/// Lines along the travel that shade an area, counted up from the floor.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stripes {
    first: f32,
    pitch: f32,
    height: f32,
}

/// The mark of a stretch of time between the pedals: a level line with an end at each side, and
/// its label, which ends [`Bracket::ASIDE`] px left of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bracket {
    /// The level line.
    pub y: f32,
    /// How far its ends go from that line; up is negative.
    pub ends: f32,
    /// The label's baseline.
    pub label: Line,
}

impl Bracket {
    /// From the label to the bracket.
    pub const ASIDE: f32 = 8.0;
}

impl Window {
    /// Where the newest sample stands.
    pub fn now(&self) -> f32 {
        self.rect.max.x - LIVE
    }

    /// The seconds the window shows.
    pub fn seconds(&self) -> f32 {
        (self.rect.width() - LIVE) / PX_PER_S
    }

    /// The x of what happened `age` seconds ago.
    pub fn x(&self, age: f32) -> f32 {
        self.now() - age * PX_PER_S
    }

    /// The lines of the glass, one for each second before now: where it stands, and whether a time
    /// is printed under it.
    pub fn seconds_lines(&self) -> impl Iterator<Item = (f32, bool)> + '_ {
        (1..)
            .map(|second: u32| (self.x(second as f32), second.is_multiple_of(self.printed)))
            .take_while(|&(x, _)| x > self.rect.min.x)
    }

    /// The lines that shade trail braking, from the floor up: top and bottom.
    pub fn stripes(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        let floor = self.pedal_y(0.0) - STRIPES.first;
        (0..)
            .map(move |i: u16| floor - STRIPES.pitch * f32::from(i))
            .map(|bottom| [bottom - STRIPES.height, bottom])
            .take_while(|&[top, _]| top > self.pedal_y(1.0))
    }

    /// The gap from the throttle to the brake: a bracket on the floor.
    pub fn gap(&self) -> Bracket {
        let y = self.pedal_y(0.0) - 3.0;
        Bracket {
            y,
            ends: -10.0,
            label: line(y, 16.0),
        }
    }

    /// Both pedals down at once: the gap's bracket turned over, under the 100% line.
    pub fn overlap(&self) -> Bracket {
        let y = self.pedal_y(1.0) + 9.0;
        Bracket {
            y,
            ends: 10.0,
            label: line(y + 15.0, 16.0),
        }
    }

    /// Coasting: a line of 3 px along the floor.
    pub fn coasting(&self) -> [f32; 2] {
        let floor = self.pedal_y(0.0);
        [floor - 1.0, floor + 2.0]
    }

    /// The word `COAST`, over the middle of its line.
    pub fn coast_label(&self) -> Line {
        line(self.pedal_y(0.0) - self.coast, 16.0)
    }

    /// The y of a pedal, 0 (up) to 1 (down).
    pub fn pedal_y(&self, pressed: f32) -> f32 {
        self.rect.max.y - TRACE_INSET - pressed * (self.rect.height() - TRACE_INSET * 2.0)
    }

    /// The y of the wheel, -1 to 1 about the middle. A left turn goes up, as the road does on a map
    /// with the car driving to the right.
    pub fn steer_y(&self, steer: f32) -> f32 {
        self.rect.center().y + steer * (self.rect.height() * 0.5 - TRACE_INSET)
    }
}

/// How visible a label is that starts at `x` on its way out to the left: it fades over its last
/// 40 px before `edge`, so it never touches what stands there.
pub(super) fn fade(x: f32, edge: f32) -> f32 {
    ((x - edge) / 40.0).clamp(0.0, 1.0)
}

/// The pedal bars and the steering rail.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pedals {
    /// The brake's slot.
    pub brake: Rect,
    /// The throttle's slot.
    pub throttle: Rect,
    /// The values over the slots.
    pub values: Line,
    /// The labels under the slots.
    pub labels: Line,
    /// The steering rail: x from and x to.
    pub steer: [f32; 2],
    /// The steering rail's height on the dash.
    pub steer_y: f32,
    /// The steering rail's label.
    pub steer_label: Line,
}

impl Pedals {
    /// The lit part of `slot` with the pedal at `pressed` (0 to 1).
    pub fn fill(slot: Rect, pressed: f32) -> Rect {
        let inside = slot.inset(4.0);
        let top = inside.max.y - inside.height() * pressed;
        Rect::from_points(vec2(inside.min.x, top), inside.max)
    }
}

/// The gear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct GearZone {
    /// The line between the traces and the gear.
    pub divider_x: f32,
    /// The middle of the gear.
    pub x: f32,
    /// The gear's baseline and cap height.
    pub line: Line,
    /// The cap height of a gear of two digits.
    pub cap_two: f32,
}

/// The speed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SpeedZone {
    /// Where the digits end. The unit starts 8 px right of it.
    pub x: f32,
    /// The digits.
    pub line: Line,
    /// The unit's cap height.
    pub unit_cap: f32,
}

/// The corners of a rectangle, for the tables below.
const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect {
        min: vec2(x0, y0),
        max: vec2(x1, y1),
    }
}

/// A baseline and a cap height, for the tables below.
const fn line(y: f32, cap: f32) -> Line {
    Line { y, cap }
}

/// The cockpit: 8 s of trace, the pedal bars and the gear.
pub(super) const COCKPIT: Geom = Geom {
    plate: rect(-720.0, -232.0, 720.0, 194.0),
    house: rect(-712.0, -224.0, 712.0, 186.0),
    house_r: 20.0,
    rule: Rule {
        rail_top: -184.0,
        channel: rect(-708.0, -176.0, 696.0, -146.0),
        thread: [-700.0, 150.0],
        thread_h: 14.0,
        lens_x: 172.0,
        pitch: 29.0,
        lens: vec2(22.0, 22.0),
        red: [640.0, 688.0],
        numerals: line(-188.0, 28.0),
        caret_y: -138.0,
        caret: vec2(17.0, 11.0),
    },
    limit: Limit {
        lane: rect(-628.0, -126.0, 300.0, -112.0),
        label: line(-109.0, 22.0),
    },
    shifts: line(-86.0, 20.0),
    window: Window {
        rect: rect(-700.0, -76.0, 300.0, 94.0),
        throttle: 5.0,
        steer: 3.0,
        printed: 4,
        coast: 24.0,
    },
    times: line(126.0, 24.0),
    legend: line(166.0, 22.0),
    pedals: Some(Pedals {
        brake: rect(330.0, -76.0, 364.0, 94.0),
        throttle: rect(378.0, -76.0, 412.0, 94.0),
        values: line(-86.0, 24.0),
        labels: line(124.0, 20.0),
        steer: [330.0, 412.0],
        steer_y: 143.0,
        steer_label: line(177.0, 22.0),
    }),
    gear: GearZone {
        divider_x: 446.0,
        x: 604.0,
        line: line(54.0, 172.0),
        cap_two: 150.0,
    },
    speed: SpeedZone {
        x: 624.0,
        line: line(160.0, 84.0),
        unit_cap: 22.0,
    },
    logo: rect(-120.0, 131.0, 300.0, 179.0),
};

/// The hood: 12 s of trace and the gear, in a lower band.
pub(super) const HOOD: Geom = Geom {
    plate: rect(-880.0, -202.0, 880.0, 152.0),
    house: rect(-872.0, -194.0, 872.0, 144.0),
    house_r: 18.0,
    rule: Rule {
        rail_top: -154.0,
        channel: rect(-868.0, -148.0, 854.0, -120.0),
        thread: [-860.0, 380.0],
        thread_h: 12.0,
        lens_x: 398.0,
        pitch: 24.5,
        lens: vec2(18.5, 20.0),
        red: [790.0, 846.0],
        numerals: line(-158.0, 30.0),
        caret_y: -114.0,
        caret: vec2(16.0, 10.0),
    },
    limit: Limit {
        lane: rect(-788.0, -102.0, 640.0, -89.0),
        label: line(-85.0, 22.0),
    },
    shifts: line(-62.0, 18.0),
    window: Window {
        rect: rect(-860.0, -50.0, 640.0, 60.0),
        throttle: 5.0,
        steer: 3.0,
        printed: 6,
        coast: 10.0,
    },
    times: line(92.0, 24.0),
    legend: line(128.0, 22.0),
    pedals: None,
    gear: GearZone {
        divider_x: 656.0,
        x: 764.0,
        line: line(39.0, 132.0),
        cap_two: 118.0,
    },
    speed: SpeedZone {
        x: 792.0,
        line: line(126.0, 66.0),
        unit_cap: 22.0,
    },
    logo: rect(160.0, 95.0, 640.0, 139.0),
};

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Tokens;

    /// Limiters the rev law asks for (RL15, RL16), and three beyond any car.
    const LIMITERS: [f32; 11] = [
        4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 13_000.0, 18_000.0, 22_000.0, 40_000.0, 90_000.0,
    ];

    fn marks(limiter: f32) -> Marks {
        let shift = limiter * 0.97;
        Marks {
            start: shift * 0.75,
            shift,
            limiter,
        }
    }

    fn views() -> [(&'static str, Geom); 2] {
        [("cockpit", COCKPIT), ("hood", HOOD)]
    }

    fn inside(outer: &Rect, r: &Rect) -> bool {
        r.min.x >= outer.min.x && r.min.y >= outer.min.y && r.max.x <= outer.max.x && r.max.y <= outer.max.y
    }

    #[test]
    fn the_plate_fits_its_view_and_holds_every_zone() {
        let layout = Tokens::default().layout;
        for ((name, g), envelope) in views().into_iter().zip([layout.cockpit_envelope, layout.hood_envelope]) {
            assert!(
                inside(&envelope, &g.plate),
                "{name}: plate {:?} in {envelope:?}",
                g.plate
            );
            assert_eq!(g.house.expand(8.0), g.plate, "{name}");
            let mut zones = vec![g.rule.channel, g.limit.lane, g.window.rect, g.logo];
            zones.extend(g.pedals.iter().flat_map(|p| [p.brake, p.throttle]));
            for zone in zones {
                assert!(inside(&g.house, &zone), "{name}: {zone:?} in the housing");
            }
        }
    }

    #[test]
    fn the_rule_reads_thread_then_lenses_then_red_zone() {
        for (name, g) in views() {
            let r = g.rule;
            assert!(r.channel.min.x < r.thread[0], "{name}");
            assert!(
                r.thread[1] + COLLAR < r.lens_rect(0).min.x,
                "{name}: the thread ends before the first lens"
            );
            for i in 1..LENSES {
                let gap = r.lens_rect(i).min.x - r.lens_rect(i - 1).max.x;
                assert!(
                    gap >= 2.0 * COLLAR + 1.0,
                    "{name}: lens {i} has its own collar, gap {gap}"
                );
            }
            let last = r.lens_rect(LENSES - 1);
            assert!(
                last.max.x + COLLAR < r.red_rect().min.x,
                "{name}: the red zone starts after the last lens"
            );
            assert!(r.caret_x() > last.max.x && r.caret_x() < r.red[0], "{name}");
            assert!(
                r.limiter_x() + 1.5 <= r.channel.max.x,
                "{name}: the limiter mark stands in the channel"
            );
            assert!(last.min.y > r.channel.min.y && last.max.y < r.channel.max.y, "{name}");
        }
    }

    #[test]
    fn the_strobe_stays_under_42_px_with_its_collar() {
        for (name, g) in views() {
            let lit = g.rule.lens_rect(LENSES - 1).expand(COLLAR);
            // One pixel of anti-aliasing either side.
            let longest = lit.width().max(lit.height()) + 2.0;
            assert!(longest <= 42.0, "{name}: {longest} px");
            assert!(
                !lit.expand(1.0).contains(vec2(g.rule.red[0], g.rule.y())),
                "{name}: clear of the red zone"
            );
        }
    }

    #[test]
    fn a_lens_stands_where_its_rpm_is_on_the_scale() {
        for (name, g) in views() {
            for limiter in LIMITERS {
                let m = marks(limiter);
                for i in 0..LENSES {
                    let (x, lens) = (g.rule.x(m.lens(i), &m), g.rule.lens_rect(i).center().x);
                    assert!(
                        (x - lens).abs() < 0.1,
                        "{name} at {limiter}: lens {i} at {lens}, its rpm at {x}"
                    );
                }
                assert_eq!(g.rule.x(0.0, &m), g.rule.thread[0], "{name}");
                let mut before = f32::MIN;
                for step in 0..=1000 {
                    let x = g.rule.x(m.shift * step as f32 / 1000.0, &m);
                    assert!(x > before, "{name} at {limiter}: the scale only goes up");
                    before = x;
                }
            }
        }
    }

    #[test]
    fn the_scale_never_crowds_and_numbers_only_the_lenses() {
        // The widest number in Saira 800 is about 1.8 cap heights (two digits).
        for (name, g) in views() {
            let wide = g.rule.numerals.cap * 1.8;
            for limiter in LIMITERS {
                let m = marks(limiter);
                let all: Vec<_> = g.rule.graduations(&m).collect();
                assert!(
                    (3..=14).contains(&all.len()),
                    "{name} at {limiter}: {} graduations",
                    all.len()
                );
                assert!(
                    all.iter().any(|n| n.numbered),
                    "{name} at {limiter}: no number over the lenses"
                );
                for pair in all.windows(2) {
                    let gap = pair[1].x - pair[0].x;
                    assert!(gap >= 40.0, "{name} at {limiter}: graduations {gap} px apart");
                    if pair[0].numbered {
                        assert!(gap >= wide + 8.0, "{name} at {limiter}: numbers {gap} px apart");
                    }
                }
                for n in &all {
                    let rpm = n.thousands as f32 * 1000.0;
                    assert_eq!(n.numbered, rpm >= m.start, "{name} at {limiter}: {}", n.thousands);
                    assert!(
                        n.x + wide * 0.5 < g.house.max.x - 8.0,
                        "{name} at {limiter}: {n:?} in the housing"
                    );
                }
            }
        }
    }

    #[test]
    fn both_views_show_the_same_scale() {
        for limiter in LIMITERS {
            let m = marks(limiter);
            let of = |g: Geom| {
                g.rule
                    .graduations(&m)
                    .map(|n| (n.thousands, n.numbered))
                    .collect::<Vec<_>>()
            };
            assert_eq!(of(COCKPIT), of(HOOD), "{limiter}");
        }
    }

    #[test]
    fn the_board_s_car_reads_as_on_the_board() {
        // Limiter 7,350: shift 7,130, first lens 5,347. The board numbers 6 and 7.
        let m = marks(7_350.0);
        let numbers: Vec<_> = COCKPIT
            .rule
            .graduations(&m)
            .filter(|n| n.numbered)
            .map(|n| n.thousands)
            .collect();
        assert_eq!(numbers, [6, 7]);
        assert_eq!(COCKPIT.rule.graduations(&m).count(), 7);
    }

    #[test]
    fn the_window_is_8_and_12_seconds_long_as_printed() {
        // The printed times are -8 s and -12 s at the left edge; the live end's 6 px are 0.05 s.
        for ((name, g), printed) in views().into_iter().zip([8.0, 12.0]) {
            let w = g.window;
            assert!((printed - w.seconds() - LIVE / PX_PER_S).abs() < 1e-4, "{name}");
            assert_eq!(w.x(0.0), w.rect.max.x - 6.0, "{name}");
            assert!((w.x(w.seconds()) - w.rect.min.x).abs() < 1e-3, "{name}");
            // One 64 Hz bin is a little under 2 px.
            assert_eq!(w.x(0.0) - w.x(1.0 / 64.0), 1.953_125, "{name}");
        }
    }

    #[test]
    fn the_traces_stay_inside_the_glass() {
        for (name, g) in views() {
            let w = g.window;
            let half = w.throttle * 0.5;
            assert!(
                w.pedal_y(0.0) + half < w.rect.max.y && w.pedal_y(1.0) - half > w.rect.min.y,
                "{name}"
            );
            assert!(
                w.steer_y(-1.0) + half < w.rect.max.y && w.steer_y(1.0) - half > w.rect.min.y,
                "{name}"
            );
            assert!(w.pedal_y(1.0) < w.pedal_y(0.0), "{name}: pressed is up");
            assert!(w.steer_y(-0.5) < w.steer_y(0.0), "{name}: left is up");
            assert_eq!(w.steer_y(0.0), w.rect.center().y, "{name}");
        }
        // One step of the 8-bit pedal is over half a pixel in the cockpit.
        let step = COCKPIT.window.pedal_y(0.0) - COCKPIT.window.pedal_y(1.0 / 255.0);
        assert!((step - 156.0 / 255.0).abs() < 1e-3, "{step}");
    }

    #[test]
    fn a_line_stands_over_every_printed_time() {
        // The board prints -4 s in the cockpit and -6 s on the hood, half way back.
        for ((name, g), seconds) in views().into_iter().zip([7, 11]) {
            let w = g.window;
            let lines: Vec<_> = w.seconds_lines().collect();
            assert_eq!(lines.len(), seconds, "{name}: one a second, none under the frame");
            assert!(lines.windows(2).all(|l| l[0].0 - l[1].0 == PX_PER_S), "{name}");
            let printed: Vec<_> = lines.iter().filter(|l| l.1).map(|l| l.0).collect();
            assert_eq!(printed, [w.x(w.printed as f32)], "{name}");
        }
    }

    #[test]
    fn the_shading_runs_along_the_travel_between_the_floor_and_full_brake() {
        for ((name, g), count) in views().into_iter().zip([17, 10]) {
            let w = g.window;
            let stripes: Vec<_> = w.stripes().collect();
            assert_eq!(stripes.len(), count, "{name}");
            for [top, bottom] in stripes {
                assert_eq!(bottom - top, 3.0, "{name}");
                assert!(top > w.pedal_y(1.0) && bottom < w.pedal_y(0.0), "{name}: {top}");
            }
        }
    }

    #[test]
    fn the_marks_between_the_pedals_stay_in_the_window_and_apart() {
        for (name, g) in views() {
            let (w, gap, both) = (g.window, g.window.gap(), g.window.overlap());
            let coast = w.coast_label();
            for (what, top, bottom) in [
                ("gap", gap.y + gap.ends, gap.y),
                ("gap's label", gap.label.y - gap.label.cap, gap.label.y),
                ("overlap", both.y, both.y + both.ends),
                ("overlap's label", both.label.y - both.label.cap, both.label.y),
                ("COAST", coast.y - coast.cap, coast.y),
            ] {
                assert!(top > w.rect.min.y && bottom < w.rect.max.y, "{name}: {what}");
            }
            assert!(
                both.y - 1.5 > w.pedal_y(1.0) + w.throttle * 0.5,
                "{name}: under the 100% line"
            );
            assert!(coast.y < w.coasting()[0] - 3.0, "{name}: the word stands over its line");
            assert!(
                both.label.y < gap.label.y - gap.label.cap,
                "{name}: the two times never share a height"
            );
        }
    }

    #[test]
    fn the_limiter_s_two_lines_lie_evenly_in_their_lane() {
        for (name, g) in views() {
            let lane = g.limit.lane;
            assert_eq!(g.limit.stretch(lane.max.x + 1.0, None), None, "{name}");
            assert_eq!(g.limit.stretch(-5_000.0, Some(lane.min.x - 1.0)), None, "{name}");
            let open = g.limit.stretch(lane.min.x - 50.0, None).expect("it fills the lane");
            assert_eq!(open, lane, "{name}: an open stretch reaches the lane's end");
            let [a, b] = g.limit.lines(open);
            assert_eq!([a.min.y - lane.min.y, lane.max.y - b.max.y], [3.0, 3.0], "{name}");
            assert!((2.0..=3.0).contains(&(b.min.y - a.max.y)), "{name}: {a:?} {b:?}");
            for l in [a, b] {
                assert!((2.0..=3.0).contains(&l.height()), "{name}: {l:?}");
                assert_eq!([l.min.y.fract(), l.max.y.fract()], [0.0, 0.0], "{name}: whole pixels");
            }
        }
    }

    #[test]
    fn a_pedal_bar_fills_from_the_bottom() {
        let slot = COCKPIT.pedals.expect("the cockpit has bars").brake;
        assert!(Pedals::fill(slot, 0.0).is_empty());
        let full = Pedals::fill(slot, 1.0);
        assert_eq!(full, slot.inset(4.0));
        let half = Pedals::fill(slot, 0.5);
        assert_eq!((half.max.y, half.height()), (full.max.y, full.height() * 0.5));
    }

    #[test]
    fn nothing_overlaps_from_the_window_to_the_gear() {
        for (name, g) in views() {
            let mut edges = vec![g.window.rect.min.x, g.window.rect.max.x];
            edges.extend(
                g.pedals
                    .iter()
                    .flat_map(|p| [p.brake.min.x, p.brake.max.x, p.throttle.min.x, p.throttle.max.x]),
            );
            edges.push(g.gear.divider_x);
            assert!(edges.windows(2).all(|e| e[0] < e[1]), "{name}: {edges:?}");
            assert_eq!(
                g.logo.max.x, g.window.rect.max.x,
                "{name}: the logo ends with the window"
            );
            assert!(
                g.logo.min.y > g.times.y,
                "{name}: the logo stands under the time labels"
            );
        }
    }

    #[test]
    fn the_gear_leads_and_the_speed_keeps_its_size() {
        // Tokens, `zones`: a gear cap of 150 px or more and a speed cap of 84 px or more in the
        // cockpit; the gear leads in both views.
        const { assert!(COCKPIT.gear.cap_two >= 150.0 && COCKPIT.speed.line.cap >= 84.0) };
        for (name, g) in views() {
            assert!(g.gear.line.cap >= 1.9 * g.speed.line.cap, "{name}");
            let gear_top = g.gear.line.y - g.gear.line.cap;
            let caret_tip = g.rule.caret_y + g.rule.caret.y;
            assert!(gear_top > caret_tip + 6.0, "{name}: the caret stands clear of the gear");
            let speed_top = g.speed.line.y - g.speed.line.cap;
            assert!(
                speed_top - g.gear.line.y >= 18.0,
                "{name}: the speed stands clear of the gear"
            );
            assert!(g.house.max.y - g.speed.line.y >= 16.0, "{name}");
        }
    }
}
