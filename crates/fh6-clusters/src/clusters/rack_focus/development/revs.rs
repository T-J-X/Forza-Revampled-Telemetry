//! The revs: ten pods in the lens barrel, the strobe jewel between them and the 60-cell bar along
//! the foot. They are one instrument (rev-limiter spec RL2): this one model reads the signals and
//! every part changes on the same frame. No `Painter` here, so all of it is tested without a GPU.
//!
//! | State | Pods | Jewel | Bar |
//! |---|---|---|---|
//! | rest | dark | dark | lit to the rpm |
//! | build-up, 0.90 to 0.98 of the shift rpm | pairs light outside in: go, go, amber, amber, red | dark | the red zone and the shift mark show from the first amber pair |
//! | shift | all ten the shift lamp, steady | dark | lit cells past the shift rpm are red |
//! | limiter | all ten red, steady | white, in the driver's limiter style (10 Hz as shipped) | full, steady |
//!
//! Only the jewel strobes: it is one 38 px lens, so the part that changes stays inside the 42 px
//! box of RL13 (Lead · Design, 2026-12-16). The strobe follows the engine on and off its cut; every
//! other part follows the limiter look, which the kit holds through the bounce
//! ([`Signals::limiter_held`]).
use crate::common::ShiftLights;
use fh6_core::LimiterStyle;
use fh6_kit::math::finite_or;
use fh6_kit::{Color, Palette, Signals, Tokens};

pub(super) const PODS: usize = 10;
pub(super) const CELLS: usize = 60;
const PAIRS: usize = PODS / 2;

/// The shares of the shift rpm at which the pairs light, outside in (board r6's stage table).
const PAIR_FROM: [f32; PAIRS] = [0.90, 0.92, 0.94, 0.96, 0.98];
/// The first amber pair: from here the bar shows its red zone (RL15, RL18).
const RED_ZONE_PAIR: usize = 2;
/// A lamp is full on its first frame and dies with this time constant.
const LAMP_TAU: f32 = 0.025;
/// Light under this is none, so a lamp ends at 0 and the dash comes to rest.
const DARK: f32 = 1e-3;

/// What a pod shows (and goes on showing while it dies).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Stage,
    Shift,
    Limiter,
}

/// The revs' state.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Revs {
    /// The shared shift state: its hysteresis, its limiter split and its strobe.
    lights: ShiftLights,
    hysteresis: f32,
    /// The limiter look: on the cut, and through its bounce.
    held: bool,
    /// The pairs, outermost first: lit, its light (0 to 1), and what it shows.
    pairs: [(bool, f32, Look); PAIRS],
    jewel: f32,
    /// Lit cells, and the run above them that is still dying.
    lit: usize,
    tail: (usize, f32),
    /// The shift rpm as a share of the limiter; `None` with no shift cue to give (RL17).
    shift_at: Option<f32>,
    limiter_rpm: f32,
}

impl Revs {
    pub(super) fn new(tokens: &Tokens) -> Self {
        Self {
            lights: ShiftLights::new(PODS as u32),
            hysteresis: tokens.rev_stages.hysteresis_rpm,
            held: false,
            pairs: [(false, 0.0, Look::Stage); PAIRS],
            jewel: 0.0,
            lit: 0,
            tail: (0, 0.0),
            shift_at: None,
            limiter_rpm: 0.0,
        }
    }

    /// Advances with this frame's signals. `t` is the frame clock (the breath of
    /// [`LimiterStyle::Breath`]).
    pub(super) fn update(&mut self, sig: &Signals, palette: &Palette, t: f32, dt: f32, style: LimiterStyle) {
        let limiter_rpm = finite_or(sig.limiter_rpm, 0.0);
        if !sig.race_on || limiter_rpm < 1.0 {
            let (count, hysteresis) = (self.lights.count, self.hysteresis);
            *self = Self {
                lights: ShiftLights::new(count),
                hysteresis,
                held: false,
                pairs: [(false, 0.0, Look::Stage); PAIRS],
                jewel: 0.0,
                lit: 0,
                tail: (0, 0.0),
                shift_at: None,
                limiter_rpm,
            };
            return;
        }
        let dt = finite_or(dt, 0.0).max(0.0);
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        let shift = finite_or(sig.shift_rpm, 0.0);
        let cue = shift >= 1.0 && !sig.no_shift_cue;
        self.limiter_rpm = limiter_rpm;
        self.shift_at = cue.then_some((shift / limiter_rpm).min(1.0));
        self.held = sig.limiter_held || sig.on_limiter;
        // The strobe stops with the cut. The breath and the steady light would then flash with the
        // engine's bounce, so they stay on through it.
        let jewel = match style {
            LimiterStyle::Strobe => sig.on_limiter,
            LimiterStyle::Breath | LimiterStyle::Steady => self.held,
        };
        self.lights
            .update_split(sig, jewel, self.hysteresis, palette, t, dt, style);

        // The pods.
        let decay = (-dt / LAMP_TAU).exp();
        let all = self.held || self.lights.over_shift();
        let look = match (self.held, all) {
            (true, _) => Look::Limiter,
            (_, true) => Look::Shift,
            _ => Look::Stage,
        };
        for ((on, light, shows), from) in self.pairs.iter_mut().zip(PAIR_FROM) {
            let at = from * shift;
            *on = all || (cue && (rpm >= at || (*on && rpm >= at - self.hysteresis)));
            if *on {
                (*light, *shows) = (1.0, look);
            } else {
                *light = fade(*light, decay);
            }
        }

        // The jewel: the shared strobe, read from the colour it would give a pod.
        self.jewel = if self.lights.strobing() {
            self.lights.color_of(PAIRS, palette).map_or(0.0, |c| c.a)
        } else {
            0.0
        };

        // The bar: the raw rpm, full and still on the limiter. A cell lights at its half and goes
        // out half a cell under that, so an engine that hunts at one speed flickers nothing.
        let cells = (rpm / limiter_rpm).min(1.0) * CELLS as f32;
        let was = self.lit;
        if self.held {
            self.lit = CELLS;
        } else if cells.round() as usize > self.lit || cells < self.lit as f32 - 1.0 {
            self.lit = cells.round() as usize;
        }
        self.tail.1 = fade(self.tail.1, decay);
        if self.lit < was {
            let end = if self.tail.1 > 0.0 { self.tail.0.max(was) } else { was };
            self.tail = (end, 1.0);
        }
    }

    /// The colour of pod `i` and its light, 0 (dark) to 1.
    pub(super) fn pod(&self, i: usize, palette: &Palette) -> (Color, f32) {
        let pair = i.min(PODS - 1 - i.min(PODS - 1));
        let (_, light, look) = self.pairs[pair];
        let color = match look {
            Look::Shift => palette.shift_lamp(),
            Look::Limiter => palette.roles.warning,
            Look::Stage => match pair {
                0 | 1 => palette.roles.go,
                2 | 3 => palette.roles.caution,
                _ => palette.roles.warning,
            },
        };
        (color, light)
    }

    /// The jewel's light, 0 to 1: the limiter's strobe and nothing else.
    pub(super) fn jewel(&self) -> f32 {
        self.jewel
    }

    /// True while the steady cue under the gear shows (RL20): the shift, under the limiter.
    pub(super) fn cue(&self) -> bool {
        self.lights.over_shift() && !self.held
    }

    /// The bar's lit cells.
    pub(super) fn lit(&self) -> usize {
        self.lit
    }

    /// The cells still dying above the lit ones: where the run ends, and its light.
    pub(super) fn tail(&self) -> (usize, f32) {
        (self.tail.0.max(self.lit), self.tail.1)
    }

    /// The first cell past the shift rpm. With no shift to call, only the limiter turns the end of
    /// the bar red.
    pub(super) fn first_red(&self) -> usize {
        match self.shift_at {
            Some(at) => (at * CELLS as f32) as usize,
            None if self.held => CELLS - 2,
            None => CELLS,
        }
    }

    /// True from the first pair on: the bar's fill then comes up to its full light (RL18).
    pub(super) fn staged(&self) -> bool {
        self.pairs[0].0
    }

    /// Where the shift mark stands along the bar (0 to 1) while the red zone shows.
    pub(super) fn shift_mark(&self) -> Option<f32> {
        self.shift_at.filter(|_| self.pairs[RED_ZONE_PAIR].0)
    }

    /// The bar's printed scale: how many numerals, and the thousands from one to the next.
    pub(super) fn scale(&self) -> (usize, usize) {
        let thousands = self.limiter_rpm / 1000.0;
        let step = match thousands {
            t if t <= 12.5 => 1,
            t if t <= 25.0 => 2,
            t if t <= 60.0 => 5,
            _ => 10_usize.max((thousands / 10.0) as usize),
        };
        ((thousands / step as f32) as usize + 1, step)
    }

    /// Where numeral `i` of [`Revs::scale`] stands along the bar (0 to 1).
    pub(super) fn numeral_at(&self, i: usize) -> f32 {
        i as f32 * self.scale().1 as f32 * 1000.0 / self.limiter_rpm.max(1.0)
    }

    /// True while a light changes between packets: the limiter's, or a lamp that is dying.
    pub(super) fn animating(&self) -> bool {
        self.held || self.tail.1 > 0.0 || self.pairs.iter().any(|&(on, light, _)| !on && light > 0.0)
    }
}

fn fade(light: f32, decay: f32) -> f32 {
    let l = light * decay;
    if l < DARK {
        0.0
    } else {
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::SignalSmoother;
    use std::sync::LazyLock;

    const DT: f32 = 1.0 / 60.0;

    /// The family's colours, read once: these tests ask for them per lamp and frame.
    fn pal() -> Palette {
        static PALETTE: LazyLock<Palette> = LazyLock::new(|| Palette::family(&Tokens::default(), "raceDash"));
        *PALETTE
    }

    fn at_limit(rpm: f32, limiter: f32, shift: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm: shift,
            rpm_fraction: rpm / limiter,
            shift_fraction: rpm / shift,
            on_limiter: rpm >= 0.985 * limiter,
            ..Signals::default()
        }
    }

    fn at(rpm: f32) -> Signals {
        at_limit(rpm, 8700.0, 7800.0)
    }

    fn step(r: &mut Revs, sig: &Signals, n: u32) {
        for _ in 0..n {
            r.update(sig, &pal(), 0.0, DT, LimiterStyle::Strobe);
        }
    }

    fn fresh() -> Revs {
        Revs::new(&Tokens::default())
    }

    fn lit_pods(r: &Revs) -> usize {
        (0..PODS).filter(|&i| r.pod(i, &pal()).1 == 1.0).count()
    }

    #[test]
    fn four_states_four_pictures() {
        let p = pal();
        let mut r = fresh();
        step(&mut r, &at(5000.0), 1);
        assert_eq!(
            (lit_pods(&r), r.jewel(), r.cue(), r.shift_mark()),
            (0, 0.0, false, None)
        );
        // One pair per 2% of the shift rpm, outside in; red shows on the bar with the third.
        for (i, share) in [0.901, 0.921, 0.941, 0.961, 0.981].into_iter().enumerate() {
            step(&mut r, &at(share * 7800.0), 1);
            assert_eq!(lit_pods(&r), 2 * (i + 1), "at {share}");
            assert_eq!(r.pod(i, &p), r.pod(PODS - 1 - i, &p));
            assert_eq!(r.shift_mark().is_some(), i >= 2);
        }
        let colours: Vec<_> = (0..5).map(|i| r.pod(i, &p).0).collect();
        let (go, amber, red) = (p.roles.go, p.roles.caution, p.roles.warning);
        assert_eq!(colours, [go, go, amber, amber, red]);
        // The shift: all ten the lamp, with the cue at the gear, and nothing strobes for 2 s.
        for _ in 0..120 {
            step(&mut r, &at(7850.0), 1);
            assert_eq!((lit_pods(&r), r.jewel(), r.cue()), (PODS, 0.0, true));
            assert!((0..PODS).all(|i| r.pod(i, &p).0 == p.shift_lamp()));
            assert!(!r.animating());
        }
        // The limiter: ten steady red, the cue gone, the jewel lit on the first frame.
        step(&mut r, &at(8600.0), 1);
        assert_eq!((lit_pods(&r), r.jewel(), r.cue()), (PODS, 1.0, false));
        assert!((0..PODS).all(|i| r.pod(i, &p).0 == red));
    }

    #[test]
    fn only_the_jewel_strobes() {
        let p = pal();
        let mut r = fresh();
        let mut on = Vec::new();
        for i in 0..60 {
            // The engine bounces off the cut.
            step(&mut r, &at(if i % 2 == 0 { 8690.0 } else { 8640.0 }), 1);
            on.push(r.jewel() == 1.0);
            assert!((0..PODS).all(|i| r.pod(i, &p) == (p.roles.warning, 1.0)));
            assert_eq!((r.lit(), r.tail().1), (CELLS, 0.0), "the bar is still");
        }
        assert!(on[0]);
        let rises = 1 + on.windows(2).filter(|w| !w[0] && w[1]).count();
        assert_eq!(rises, 10, "10 Hz");
        assert_eq!(on.iter().filter(|&&l| l).count(), 30, "half of the time");
    }

    /// The jewel's light in each frame of an engine that falls `drop` off its cut eight times a
    /// second. Nothing else may change once the limiter look is on.
    fn bouncing(style: LimiterStyle, drop: f32, hz: f32) -> Vec<f32> {
        let (tokens, config) = (Tokens::default(), AppConfig::default());
        let (mut signals, mut r) = (SignalSmoother::new(), fresh());
        (0..(2.0 * hz) as usize)
            .map(|i| {
                let t = i as f32 / hz;
                let cut = (t * 8.0).fract() >= 0.4;
                let packet = FH6TelemetryData {
                    is_race_on: 1,
                    gear: 4,
                    engine_max_rpm: 8700.0,
                    current_engine_rpm: 8690.0 * if cut { 1.0 - drop } else { 1.0 },
                    ..FH6TelemetryData::default()
                };
                let sig = signals.update(&packet, &config, &tokens, 1.0 / hz);
                r.update(&sig, &pal(), t, 1.0 / hz, style);
                let red = (pal().roles.warning, 1.0);
                assert!((0..PODS).all(|i| r.pod(i, &pal()) == red), "{style:?} {drop} at {t} s");
                assert_eq!((r.lit(), r.tail().1, r.cue()), (CELLS, 0.0, false), "{drop} at {t} s");
                r.jewel()
            })
            .collect()
    }

    #[test]
    fn an_engine_that_bounces_on_its_cut_flashes_only_the_jewel() {
        for (drop, hz) in [(0.03, 60.0), (0.05, 60.0), (0.08, 60.0), (0.05, 120.0), (0.08, 144.0)] {
            let strobe = bouncing(LimiterStyle::Strobe, drop, hz);
            assert!(strobe.iter().all(|&l| l == 0.0 || l == 1.0));
            let rises = strobe.windows(2).filter(|w| w[1] > w[0]).count();
            assert!((10..=20).contains(&rises), "{drop} at {hz} Hz: {rises} in 2 s");
            let breath = bouncing(LimiterStyle::Breath, drop, hz);
            assert!(breath.iter().all(|l| (0.59..=1.0).contains(l)));
            assert!(breath.windows(2).all(|w| (w[1] - w[0]).abs() < 0.05), "no jump");
            assert!(bouncing(LimiterStyle::Steady, drop, hz).iter().all(|&l| l == 1.0));
        }
    }

    #[test]
    fn each_state_ends_120_rpm_under_its_threshold() {
        let mut r = fresh();
        step(&mut r, &at(7850.0), 1);
        step(&mut r, &at(7690.0), 1);
        assert!(r.cue(), "110 rpm under the shift rpm");
        step(&mut r, &at(7670.0), 1);
        assert!(!r.cue());
        assert_eq!(lit_pods(&r), PODS, "0.98 of 7,800 is 7,644");
        // An upshift: dark within three frames, and at rest.
        step(&mut r, &at(5600.0), 1);
        assert_eq!(lit_pods(&r), 0);
        assert!(r.pod(0, &pal()).1 < 0.52);
        step(&mut r, &at(5600.0), 2);
        assert!(r.pod(0, &pal()).1 < 0.15);
        step(&mut r, &at(5600.0), 12);
        assert_eq!(r.pod(0, &pal()).1, 0.0);
        assert!(!r.animating());
    }

    #[test]
    fn an_engine_that_hunts_at_the_shift_point_moves_nothing() {
        let mut r = fresh();
        let sig = |i: u32| at_limit(if i.is_multiple_of(2) { 8470.0 } else { 8530.0 }, 8700.0, 8439.0);
        step(&mut r, &sig(0), 1);
        step(&mut r, &sig(1), 1);
        let still = r.clone();
        for i in 2..40 {
            step(&mut r, &sig(i), 1);
            assert_eq!(r, still);
        }
    }

    #[test]
    fn the_limiter_implies_the_shift_at_every_shift_point() {
        // The kit holds the shift rpm at or under the limiter's entry (`Signals::shift_rpm`).
        for share in [0.80_f32, 0.97, 0.985] {
            let mut r = fresh();
            let (mut shift, mut limit) = (None, None);
            for rpm in (4000..=8700).step_by(5) {
                step(&mut r, &at_limit(rpm as f32, 8700.0, share * 8700.0), 1);
                let full = lit_pods(&r) == PODS && r.pod(0, &pal()).0 != pal().roles.go;
                shift = shift.or(full.then_some(rpm));
                limit = limit.or((r.jewel() > 0.0).then_some(rpm));
            }
            assert!(shift.is_some() && shift <= limit, "{share}: {shift:?} {limit:?}");
        }
    }

    #[test]
    fn the_red_zone_and_the_scale_follow_the_car() {
        for limiter in [
            1500.0_f32, 4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 22000.0, 60000.0, 250_000.0,
        ] {
            for share in [0.80, 0.97] {
                let mut r = fresh();
                step(&mut r, &at_limit(limiter, limiter, share * limiter), 1);
                assert!((r.shift_mark().unwrap() - share).abs() < 1e-4);
                let red = r.first_red();
                assert!(red < CELLS && (red as f32 / CELLS as f32 - share).abs() <= 1.0 / 60.0);
                let (n, step) = r.scale();
                assert!((2..=14).contains(&n), "{limiter}: {n} numerals");
                let last = r.numeral_at(n - 1);
                assert!(last <= 1.0 && last + step as f32 * 1000.0 / limiter > 1.0);
            }
        }
    }

    #[test]
    fn no_shift_cue_leaves_the_limiter_alone() {
        let mut r = fresh();
        let top = |rpm: f32| Signals {
            no_shift_cue: true,
            ..at(rpm)
        };
        for rpm in [5000.0, 7300.0, 7900.0, 8400.0] {
            step(&mut r, &top(rpm), 1);
            assert_eq!(
                (lit_pods(&r), r.cue(), r.shift_mark(), r.first_red()),
                (0, false, None, CELLS)
            );
        }
        step(&mut r, &top(8690.0), 1);
        assert_eq!((lit_pods(&r), r.jewel(), r.cue()), (PODS, 1.0, false));
        assert!(r.first_red() < CELLS);
    }

    #[test]
    fn the_bar_takes_the_raw_rpm_and_a_fall_leaves_a_short_tail() {
        let mut r = fresh();
        step(&mut r, &at(7830.0), 1);
        assert_eq!(r.lit(), 54, "same frame");
        step(&mut r, &at(5510.0), 1);
        assert_eq!((r.lit(), r.tail()), (38, (54, 1.0)));
        step(&mut r, &at(5510.0), 1);
        assert!(r.tail().1 < 0.52);
        step(&mut r, &at(5510.0), 12);
        assert_eq!(r.tail().1, 0.0);
    }

    #[test]
    fn pause_and_hostile_numbers_leave_it_dark_and_finite() {
        let mut r = fresh();
        step(&mut r, &at(8690.0), 3);
        step(
            &mut r,
            &Signals {
                race_on: false,
                ..at(8690.0)
            },
            1,
        );
        assert_eq!((lit_pods(&r), r.jewel(), r.lit(), r.animating()), (0, 0.0, 0, false));
        for bad in [f32::NAN, f32::INFINITY, -1e30, 1e30, 0.0] {
            for sig in [
                Signals { rpm: bad, ..at(6000.0) },
                Signals {
                    limiter_rpm: bad,
                    ..at(6000.0)
                },
                Signals {
                    shift_rpm: bad,
                    ..at(6000.0)
                },
            ] {
                let mut r = fresh();
                r.update(&sig, &pal(), bad, bad, LimiterStyle::Strobe);
                r.update(&sig, &pal(), 0.0, DT, LimiterStyle::Breath);
                assert!(r.lit() <= CELLS && r.tail().0 <= CELLS && r.first_red() <= CELLS);
                assert!((0..PODS).all(|i| r.pod(i, &pal()).1.is_finite()));
                assert!(r.numeral_at(r.scale().0.min(20)).is_finite());
            }
        }
    }
}
