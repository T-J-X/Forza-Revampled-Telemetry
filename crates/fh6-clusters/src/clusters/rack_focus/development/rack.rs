//! The rack: the focus pull RackFocus is named after. No `Painter` here, so all of it is tested
//! without a GPU.
//!
//! The dash is one lens on three planes. At rest the iris is stopped down to T22 and every plane is
//! sharp. Under load (combined g, or the brake) the iris opens to T2 over 300 ms: plane 0 (pods,
//! gear, speed) stays in focus, planes 1 and 2 go soft and a little dimmer, and the eye has only
//! the three things it needs. Once the car has been calm for 400 ms the iris closes over 500 ms.
//!
//! The lens is a 50 mm T2, as the catalog's benchmark. A blur circle grows with the aperture's
//! diameter, so the blur is linear in the amount `e` and the iris ring reads `T = 2 / e`
//! ([`t_stop`]). The numbers are checked against the thin-lens formula in the tests. Plane 1's blur
//! is a stylisation (2.2 px where the lens gives 4): the rev bar must stay readable under load.
use fh6_core::config::AppConfig;
use fh6_kit::math::{finite_or, vec2, Vec2};
use fh6_kit::Easing;

/// Combined g that opens the iris until the car's own grip is learned ([`Grip`]).
pub(super) const G_ENTER: f32 = 0.85;
/// Combined g under which the car counts as calm.
const G_CALM: f32 = 0.5;
/// Brake that opens the iris, and under which the car counts as calm.
const BRAKE: f32 = 0.35;
/// Seconds the car must stay calm, without a break, before the iris closes.
const CALM_S: f32 = 0.4;
/// Seconds the iris stays open at least, so a chicane is one pull and not three.
const OPEN_MIN_S: f32 = 1.2;
/// Seconds to open and to close the iris.
const OPEN_S: f32 = 0.30;
const CLOSE_S: f32 = 0.50;
/// The hood's wings go first by this much: they are the furthest from the gaze.
const WINGS_LEAD_S: f32 = 0.05;
/// A g reading over this is a kerb or a landing, not load, unless it holds for [`SPIKE_S`].
const SPIKE_G: f32 = 3.0;
const SPIKE_S: f32 = 0.05;
/// A frame this long means the stream stalled: nothing eases across it.
pub(super) const STALL_S: f32 = 0.09;

/// The widest and the smallest stop on the iris ring.
pub(super) const T_OPEN: f32 = 2.0;
pub(super) const T_CLOSED: f32 = 22.0;

/// The blur (Gaussian sigma, local px) of planes 1 and 2 with the iris open.
const SIGMA: [f32; 2] = [2.2, 8.0];
/// How far each plane slides against plane 0 with the iris open and the head thrown sideways.
const SLIDE: [f32; 2] = [0.5, 4.0];
/// The light plane 2 keeps with the iris open. In reduced-flash mode it loses half as much.
const LIGHT: f32 = 0.70;

/// The driver's own pull: keys of `config.json`, applied on the next frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Settings {
    /// `RackFocusTriggerG`: the g that opens the iris, instead of the one learned from the car.
    pub trigger: Option<f32>,
    /// `RackFocusBrake`: the brake that opens it, 0 to 1.
    pub brake: f32,
    /// `RackFocusBlur`: the blur of plane 2 in px, plane 1 in step with it. At 0 no plane goes
    /// soft or moves.
    pub blur: f32,
    /// `RackFocusLight`: the light plane 2 keeps.
    pub light: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            trigger: None,
            brake: BRAKE,
            blur: SIGMA[1],
            light: LIGHT,
        }
    }
}

impl Settings {
    pub(super) fn read(cfg: &AppConfig) -> Self {
        let number = |key: &str, lo: f32, hi: f32| {
            let v = cfg.extra.get(key)?.as_f64()? as f32;
            v.is_finite().then(|| v.clamp(lo, hi))
        };
        let own = Self::default();
        Self {
            trigger: number("RackFocusTriggerG", 0.4, 2.0),
            brake: number("RackFocusBrake", 0.1, 1.0).unwrap_or(own.brake),
            blur: number("RackFocusBlur", 0.0, 12.0).unwrap_or(own.blur),
            light: number("RackFocusLight", 0.35, 1.0).unwrap_or(own.light),
        }
    }
}

/// What the rack needs from a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Load {
    /// Lateral and longitudinal g, unsmoothed.
    pub g: [f32; 2],
    /// Brake, 0 to 1.
    pub brake: f32,
    /// Speed in m/s (grip is only learned on the move).
    pub speed_ms: f32,
    /// The car, so a new one starts with nothing learned.
    pub car: i32,
    /// False in menus and on a stale stream.
    pub live: bool,
    /// The hood view, whose wings go first.
    pub hood: bool,
    pub settings: Settings,
}

/// One plane's part in the pull: from where, to where, and how far along.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pull {
    from: f32,
    to: f32,
    t: f32,
    over: f32,
}

impl Pull {
    fn at_rest(e: f32) -> Self {
        Self {
            from: e,
            to: e,
            t: 1.0,
            over: 1.0,
        }
    }

    /// Starts toward `to` from where the plane is now, after `wait` seconds.
    fn go(&mut self, to: f32, over: f32, wait: f32, ease: &Easing) {
        *self = Self {
            from: self.amount(ease),
            to,
            t: -wait,
            over,
        };
    }

    fn amount(&self, ease: &Easing) -> f32 {
        self.from + (self.to - self.from) * ease.eval((self.t / self.over).clamp(0.0, 1.0))
    }

    fn moving(&self) -> bool {
        self.t < self.over && self.from != self.to
    }
}

/// How hard this car can pull: a histogram of the combined g it has shown on the move.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grip {
    car: i32,
    seconds: f32,
    bins: [f32; Grip::BINS],
}

impl Grip {
    const BINS: usize = 60;
    /// Combined g per bin (the histogram ends at 3 g, where a spike begins).
    const STEP: f32 = 0.05;
    /// Driving time before the learned trigger counts.
    const NEEDS_S: f32 = 30.0;
    /// Slower than this the g says nothing about grip (m/s).
    const MOVING_MS: f32 = 8.0;
    /// The trigger is this share of the g the car stays under 95% of the time.
    const SHARE: f32 = 0.75;
    const FLOOR: f32 = 0.6;
    const CAP: f32 = 1.2;

    fn new(car: i32) -> Self {
        Self {
            car,
            seconds: 0.0,
            bins: [0.0; Self::BINS],
        }
    }

    fn update(&mut self, car: i32, g: f32, speed_ms: f32, dt: f32) {
        if car != self.car {
            *self = Self::new(car);
        }
        if speed_ms < Self::MOVING_MS {
            return;
        }
        let i = ((g / Self::STEP) as usize).min(Self::BINS - 1);
        self.bins[i] += dt;
        self.seconds += dt;
    }

    /// The g that opens the iris for this car.
    fn trigger(&self) -> f32 {
        if self.seconds < Self::NEEDS_S {
            return G_ENTER;
        }
        let mut left = self.seconds * 0.05;
        let mut top = 0;
        for (i, &b) in self.bins.iter().enumerate().rev() {
            left -= b;
            top = i;
            if left <= 0.0 {
                break;
            }
        }
        (Self::SHARE * (top as f32 + 0.5) * Self::STEP).clamp(Self::FLOOR, Self::CAP)
    }
}

/// How one plane is drawn this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Focus {
    /// Gaussian sigma in local px (0 = sharp).
    pub sigma: f32,
    /// The slide against plane 0, in local px.
    pub slide: Vec2,
    /// The light left, 0 to 1.
    pub light: f32,
}

/// The rack's state.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Rack {
    ease: Easing,
    open: bool,
    /// Seconds since the iris last opened, and seconds of unbroken calm.
    since_open: f32,
    calm: f32,
    /// The last g that was not a spike, and how long the present spike has held.
    g: f32,
    spike: f32,
    /// Where the head is thrown, -1 (left) to 1 (right).
    throw: f32,
    grip: Grip,
    /// Planes 1 and 2.
    pulls: [Pull; 2],
    booted: bool,
    settings: Settings,
}

impl Rack {
    /// Out of focus: the first live frame starts the pull to sharp.
    pub(super) fn new() -> Self {
        Self {
            ease: Easing::cubic_bezier(0.2, 0.0, 0.0, 1.0),
            open: false,
            since_open: 0.0,
            calm: 0.0,
            g: 0.0,
            spike: 0.0,
            throw: 0.0,
            grip: Grip::new(0),
            pulls: [Pull::at_rest(1.0); 2],
            booted: false,
            settings: Settings::default(),
        }
    }

    /// Advances with this frame's load. `reduced` is the reduced-flash mode, which opens as slowly
    /// as it closes.
    pub(super) fn update(&mut self, load: &Load, reduced: bool, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        let own = load.settings;
        self.settings = own;
        if !load.live {
            // Paused, in a menu or stale: sharp at once, and the next live frame starts sharp.
            self.open = false;
            self.calm = 0.0;
            self.spike = 0.0;
            self.g = 0.0;
            self.throw = 0.0;
            if self.booted {
                self.pulls = [Pull::at_rest(0.0); 2];
            }
            return;
        }
        for p in &mut self.pulls {
            p.t += dt;
        }
        if !self.booted {
            self.booted = true;
            for p in &mut self.pulls {
                p.go(0.0, CLOSE_S, 0.0, &self.ease);
            }
        }
        let g = self.clean_g(load.g, dt);
        self.grip.update(load.car, g, load.speed_ms, dt);
        self.throw = throw_of(load.g[0], self.throw, dt);
        let brake = finite_or(load.brake, 0.0);
        let loaded = g >= own.trigger.unwrap_or_else(|| self.grip.trigger()) || brake >= own.brake;
        self.since_open += dt;
        self.calm = if g < G_CALM && brake < own.brake {
            self.calm + dt
        } else {
            0.0
        };
        if loaded && !self.open {
            self.open = true;
            self.since_open = 0.0;
            let over = if reduced { CLOSE_S } else { OPEN_S };
            self.pull(1.0, over, load.hood);
        } else if self.open && self.calm >= CALM_S && self.since_open >= OPEN_MIN_S {
            self.open = false;
            self.pull(0.0, CLOSE_S, load.hood);
        }
        if dt >= STALL_S {
            for p in &mut self.pulls {
                *p = Pull::at_rest(p.to);
            }
        }
    }

    /// Both planes toward `to`; in the hood the bar follows the wings.
    fn pull(&mut self, to: f32, over: f32, hood: bool) {
        let wait = if hood { WINGS_LEAD_S } else { 0.0 };
        self.pulls[0].go(to, over, wait, &self.ease);
        self.pulls[1].go(to, over, 0.0, &self.ease);
    }

    /// The combined g, holding the last one through a spike under 50 ms.
    fn clean_g(&mut self, g: [f32; 2], dt: f32) -> f32 {
        let g = finite_or(g[0], 0.0).hypot(finite_or(g[1], 0.0));
        if g > SPIKE_G {
            self.spike += dt;
            if self.spike < SPIKE_S {
                return self.g;
            }
        } else {
            self.spike = 0.0;
        }
        self.g = g;
        g
    }

    /// How far the iris is open, 0 (T22, everything sharp) to 1 (T2).
    pub(super) fn amount(&self) -> f32 {
        self.pulls[1].amount(&self.ease)
    }

    /// Plane 1: the stone, the rev bar and the tiles' figures.
    pub(super) fn plane1(&self) -> Focus {
        Focus {
            light: 1.0,
            ..self.focus(0, 0.0)
        }
    }

    /// Plane 2: the tiles, the lamps and the labels.
    pub(super) fn plane2(&self, reduced: bool) -> Focus {
        let lost = 1.0 - self.settings.light;
        self.focus(1, if reduced { lost * 0.5 } else { lost })
    }

    fn focus(&self, plane: usize, dim: f32) -> Focus {
        let e = self.pulls[plane].amount(&self.ease);
        let depth = self.settings.blur / SIGMA[1];
        Focus {
            sigma: SIGMA[plane] * depth * e,
            slide: vec2(SLIDE[plane] * depth * e * self.throw, 0.0),
            light: 1.0 - dim * e,
        }
    }

    /// True while a plane moves (the host then renders between packets).
    pub(super) fn animating(&self) -> bool {
        self.pulls.iter().any(Pull::moving)
    }
}

/// Where the head is thrown: against the car's acceleration, full at 0.85 g, settling in 120 ms.
/// The eye goes with the head, and what lies behind the plane it looks at goes with the eye.
fn throw_of(g_lat: f32, now: f32, dt: f32) -> f32 {
    let to = (-finite_or(g_lat, 0.0) / G_ENTER).clamp(-1.0, 1.0);
    now + (to - now) * (1.0 - (-dt / 0.12).exp())
}

/// The T-stop the iris ring reads at `e`: the blur is linear in `e`, and so is the aperture.
pub(super) fn t_stop(e: f32) -> f32 {
    (T_OPEN / finite_or(e, 0.0).max(T_OPEN / T_CLOSED)).clamp(T_OPEN, T_CLOSED)
}

/// Where a T-stop sits on the iris ring, in stops from T2 (a ring is marked evenly in stops).
pub(super) fn stops_from_open(t: f32) -> f32 {
    2.0 * (t / T_OPEN).max(1.0).log2()
}

/// Under this sigma (device px) the kit's blur shows more than was asked for, so the plane
/// cross-fades between its sharp and its blurred copy instead.
pub(super) const BLUR_FLOOR: f32 = 1.4;

/// What to ask the kit for, so that `sigma` device px of blur is what shows. The pyramid adds a
/// blur of its own: about 1.4 px² at half resolution, 6.4 px² at a quarter (`RESEARCH.md` 11.2, K2).
pub(super) fn kit_sigma(sigma: f32) -> f32 {
    let own = if sigma <= 4.17 { 1.4 } else { 6.4 };
    (sigma * sigma - own).max(0.25).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn calm() -> Load {
        Load {
            g: [0.05, 0.1],
            brake: 0.0,
            speed_ms: 40.0,
            car: 7,
            live: true,
            hood: false,
            settings: Settings::default(),
        }
    }

    fn cornering(g: f32) -> Load {
        Load { g: [-g, 0.0], ..calm() }
    }

    fn run(r: &mut Rack, load: &Load, secs: f32, dt: f32) {
        for _ in 0..(secs / dt).round() as u32 {
            r.update(load, false, dt);
        }
    }

    /// A rack that has finished its first pull and is sharp.
    fn sharp() -> Rack {
        let mut r = Rack::new();
        run(&mut r, &calm(), 0.6, DT);
        assert_eq!(r.amount(), 0.0);
        r
    }

    /// The blur circle on the sensor (mm) of a point at `s2` mm with the lens focused at `s1`.
    fn blur_circle(f: f32, n: f32, s1: f32, s2: f32) -> f32 {
        f * f / (n * (s1 - f)) * (s2 - s1).abs() / s2
    }

    #[test]
    fn the_lens_is_a_real_one() {
        // The textbook case: 50 mm at f/2, focused at 5 m, a point at 2.5 m.
        assert!((blur_circle(50.0, 2.0, 5000.0, 2500.0) - 0.2525).abs() < 1e-4);
        // The dash's planes stand at 1.000, 1.0909 and 1.200 m. A disc of diameter c blurs like a
        // Gaussian of sigma c / 4, and the sensor is scaled so that plane 2 shows 8 px at T2.
        let sigma = |n: f32, s2: f32| blur_circle(50.0, n, 1000.0, s2) / 4.0;
        let mm_per_px = sigma(2.0, 1200.0) / SIGMA[1];
        assert!((mm_per_px - 0.006_853).abs() < 1e-5, "{mm_per_px}");
        for e in [0.25_f32, 0.5, 0.75, 1.0] {
            let n = T_OPEN / e;
            assert!(
                (sigma(n, 1200.0) / mm_per_px - SIGMA[1] * e).abs() < 1e-3,
                "plane 2 at {e}"
            );
            assert!((sigma(n, 1090.9) / mm_per_px - 4.0 * e).abs() < 5e-3, "plane 1 at {e}");
        }
        // Plane 1 is drawn softer on the eye than the lens would have it: the stated departure.
        const { assert!(SIGMA[0] < 4.0) };
    }

    #[test]
    fn the_ring_reads_the_stop_the_blur_comes_from() {
        assert_eq!(t_stop(1.0), 2.0);
        assert!((t_stop(0.5) - 4.0).abs() < 1e-5);
        assert_eq!(t_stop(0.0), 22.0);
        assert_eq!(t_stop(f32::NAN), 22.0);
        assert_eq!(stops_from_open(2.0), 0.0);
        assert!((stops_from_open(4.0) - 2.0).abs() < 1e-5);
        assert!((stops_from_open(22.0) - 6.92).abs() < 0.01);
    }

    #[test]
    fn load_opens_the_iris_in_300_ms_and_calm_closes_it_in_500() {
        for dt in [1.0 / 60.0, 1.0 / 120.0, 1.0 / 144.0] {
            let mut r = Rack::new();
            run(&mut r, &calm(), 0.6, dt);
            r.update(&cornering(1.0), false, dt);
            assert!(r.amount() < 1e-6, "the pull starts from where the plane stands");
            run(&mut r, &cornering(1.0), 0.15, dt);
            assert!((0.80..0.98).contains(&r.amount()), "{} at {dt}", r.amount());
            run(&mut r, &cornering(1.0), 0.17, dt);
            assert_eq!(r.amount(), 1.0);
            assert_eq!(r.plane2(false).sigma, 8.0);
            assert!((r.plane2(false).light - 0.70).abs() < 1e-6);
            assert_eq!(r.plane1().light, 1.0);
            // Calm at once: still held to 1.2 s from the start, then 500 ms to close.
            run(&mut r, &calm(), 0.80, dt);
            assert_eq!(r.amount(), 1.0);
            run(&mut r, &calm(), 0.65, dt);
            assert_eq!(r.amount(), 0.0, "at {dt}");
            assert!(!r.animating());
        }
    }

    #[test]
    fn a_chicane_is_one_pull() {
        let mut r = sharp();
        for _ in 0..4 {
            run(&mut r, &cornering(1.1), 0.4, DT);
            run(&mut r, &calm(), 0.3, DT);
        }
        assert_eq!(r.amount(), 1.0, "0.3 s of calm between the corners never closes it");
        // One long calm does.
        run(&mut r, &calm(), 1.0, DT);
        assert_eq!(r.amount(), 0.0);
    }

    #[test]
    fn the_brake_opens_it_and_a_kerb_does_not() {
        let mut r = sharp();
        r.update(&cornering(5.0), false, DT);
        r.update(&cornering(6.0), false, DT);
        run(&mut r, &calm(), 0.4, DT);
        assert_eq!(r.amount(), 0.0, "33 ms over 3 g is a kerb");
        run(&mut r, &cornering(3.5), 0.4, DT);
        assert_eq!(r.amount(), 1.0, "a car that holds 3.5 g is loaded");
        let mut r = sharp();
        run(&mut r, &Load { brake: 0.4, ..calm() }, 0.4, DT);
        assert_eq!(r.amount(), 1.0);
    }

    #[test]
    fn pause_is_sharp_at_once_and_a_reversal_never_jumps() {
        let mut r = sharp();
        run(&mut r, &cornering(1.0), 0.5, DT);
        r.update(&Load { live: false, ..calm() }, false, DT);
        assert_eq!(r.amount(), 0.0);
        assert!(!r.animating());
        // A stalled stream lands on the target instead of easing across the gap.
        r.update(&cornering(1.0), false, 0.2);
        assert_eq!(r.amount(), 1.0);
        // Turned round half way, the pull goes on from where it is.
        let ease = Easing::cubic_bezier(0.2, 0.0, 0.0, 1.0);
        let mut p = Pull::at_rest(0.0);
        p.go(1.0, OPEN_S, 0.0, &ease);
        p.t = 0.08;
        let now = p.amount(&ease);
        assert!(now > 0.1 && now < 1.0);
        p.go(0.0, CLOSE_S, 0.0, &ease);
        assert_eq!(p.amount(&ease), now);
    }

    #[test]
    fn the_first_frame_is_soft_and_racks_in() {
        let mut r = Rack::new();
        assert_eq!(r.plane2(false).sigma, 8.0);
        r.update(&calm(), false, DT);
        assert!(r.animating());
        run(&mut r, &calm(), 0.25, DT);
        assert!(r.amount() < 0.2);
        run(&mut r, &calm(), 0.3, DT);
        assert_eq!(r.amount(), 0.0);
        // In a menu before the first race frame it waits, soft.
        let mut r = Rack::new();
        r.update(&Load { live: false, ..calm() }, false, DT);
        assert_eq!(r.amount(), 1.0);
    }

    #[test]
    fn the_hood_wings_go_first() {
        let mut r = sharp();
        let load = Load {
            hood: true,
            ..cornering(1.0)
        };
        for _ in 0..4 {
            r.update(&load, false, DT);
        }
        assert!(r.plane2(false).sigma > 0.5);
        assert!(r.plane1().sigma < 0.1, "{}", r.plane1().sigma);
        run(&mut r, &load, 0.4, DT);
        assert_eq!(r.plane1().sigma, 2.2);
    }

    #[test]
    fn far_planes_go_with_the_eye() {
        let mut r = sharp();
        // The car accelerates to the left, the head goes right, plane 2 slides right.
        run(&mut r, &cornering(1.0), 1.0, DT);
        let (p1, p2) = (r.plane1().slide.x, r.plane2(false).slide.x);
        assert!(p2 > 3.9 && p2 <= 4.0, "{p2}");
        assert!(p1 > 0.4 && p1 < p2);
        // Straight-line braking throws no head sideways.
        let mut r = sharp();
        run(
            &mut r,
            &Load {
                g: [0.0, -1.1],
                brake: 1.0,
                ..calm()
            },
            0.5,
            DT,
        );
        assert!(r.plane2(false).slide.x.abs() < 0.02);
    }

    #[test]
    fn reduced_flash_is_slower_and_dims_less() {
        let mut r = sharp();
        for _ in 0..20 {
            r.update(&cornering(1.0), true, DT);
        }
        assert!(r.amount() < 1.0, "333 ms of a 500 ms pull");
        for _ in 0..12 {
            r.update(&cornering(1.0), true, DT);
        }
        assert_eq!(r.amount(), 1.0);
        assert!((r.plane2(true).light - 0.85).abs() < 1e-6);
    }

    #[test]
    fn the_trigger_follows_the_cars_grip() {
        // A road car that never passes 0.8 g still racks, once 30 s of driving are known.
        let mut r = sharp();
        run(&mut r, &cornering(0.8), 20.0, DT);
        assert_eq!(r.amount(), 0.0);
        run(&mut r, &cornering(0.8), 12.0, DT);
        assert_eq!(r.amount(), 1.0, "0.75 x 0.8 g is the trigger now");
        // A downforce car does not rack at 1 g, but the cap keeps 1.2 g enough.
        let mut g = Grip::new(1);
        for _ in 0..4000 {
            g.update(1, 2.6, 60.0, DT);
        }
        assert_eq!(g.trigger(), 1.2);
        // A new car starts from the shared trigger; standing still teaches nothing.
        g.update(2, 0.4, 60.0, DT);
        assert_eq!(g.trigger(), G_ENTER);
        for _ in 0..4000 {
            g.update(2, 0.0, 0.0, DT);
        }
        assert_eq!(g.trigger(), G_ENTER);
        // The OSD's own trigger wins.
        let mut r = sharp();
        let load = Load {
            settings: Settings {
                trigger: Some(0.3),
                ..Settings::default()
            },
            ..cornering(0.55)
        };
        run(&mut r, &load, 0.4, DT);
        assert_eq!(r.amount(), 1.0);
    }

    #[test]
    fn hostile_numbers_leave_it_finite() {
        let mut r = Rack::new();
        for bad in [f32::NAN, f32::INFINITY, -f32::INFINITY, 1e30] {
            let load = Load {
                g: [bad, bad],
                brake: bad,
                speed_ms: bad,
                ..calm()
            };
            r.update(&load, false, bad);
            r.update(&load, false, DT);
            let f = r.plane2(false);
            assert!(f.sigma.is_finite() && f.slide.x.is_finite() && f.light.is_finite());
            assert!((0.0..=1.0).contains(&r.amount()));
        }
    }

    #[test]
    fn the_kit_is_asked_for_less_blur_than_shows() {
        assert!((kit_sigma(4.0) - (16.0_f32 - 1.4).sqrt()).abs() < 1e-6);
        assert!((kit_sigma(8.0) - (64.0_f32 - 6.4).sqrt()).abs() < 1e-6);
        // 8 px asked this way stays on the quarter-resolution level (the kit steps up over 8).
        assert!(kit_sigma(8.39) <= 8.0);
        assert!(kit_sigma(4.17) <= 4.0);
        assert!(kit_sigma(0.0) > 0.0);
    }
}
