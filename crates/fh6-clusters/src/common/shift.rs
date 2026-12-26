//! ShiftLights pod optics and variants (COMPONENTS.md §4) and the RevLimiterStrobe behaviour (§5).
//!
//! [`super::ShiftLights`] owns the logic (outside-in fill onto the centre pod, 0 ms attack,
//! ≤ 50 ms release, the 10 Hz limiter strobe on the strip only, the reduced-flash breath). This
//! module adds the **optics** every family shares, tokens `components.shiftLights.pod`:
//! - lit: a 2-stop radial (centre 40% toward white, edge full hue), a 1 px inner rim at 50%
//!   white, and a glow; it writes to the bloom buffer (rank 1);
//! - unlit: a grey lens, white at alpha ≤ 22 with a 12% rim. Unlit pods are never coloured.
//!
//! Variants are layouts of the same pod: `glass16` pills in a strip, `race10` round-rects,
//! `analog15` jewels on an arc, `modern11` converging diamonds, `beads11` droplets and `vfdStrip`
//! (use the segmented [`fh6_kit::SegmentedBar`] for that one).
use super::ShiftLights;
use fh6_kit::{
    vec2, Cap, Color, Glow, Gradient, LayerOptions, LimiterStyle, Painter, Palette, Rect, Shape, Signals, Strobe,
    StrobeClock, Stroke, Vec2,
};

/// The lens shape of a pod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PodShape {
    /// A pill (radius = half the height): Liquid Glass strips.
    #[default]
    Pill,
    /// A rounded rectangle (radius 35% of the height): Race Dash LED pods.
    RoundRect,
    /// A round jewel: analog dials.
    Jewel,
    /// A diamond (rotated square): Modern Digital converging pairs.
    Diamond,
}

/// How pods are drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PodStyle {
    /// Lens shape.
    pub shape: PodShape,
    /// Glow sigma (local px) of a lit pod.
    pub glow_sigma: f32,
    /// Glow intensity of a lit pod.
    pub glow: f32,
    /// Unlit lens alpha (tokens: ≤ 22 of 255). Colours blend in linear light, so 3% reads as
    /// about 19% grey on screen.
    pub unlit_alpha: f32,
    /// Alpha of the unlit lens's 1 px rim (linear; 0.12 reads as about 38% grey).
    pub unlit_rim: f32,
}

impl Default for PodStyle {
    fn default() -> Self {
        Self {
            shape: PodShape::Pill,
            glow_sigma: 10.0,
            glow: 0.55,
            unlit_alpha: 22.0 / 255.0,
            unlit_rim: 0.12,
        }
    }
}

impl PodStyle {
    /// The style with `shape`.
    #[must_use]
    pub fn with_shape(mut self, shape: PodShape) -> Self {
        self.shape = shape;
        self
    }
}

fn pod_shape(rect: Rect, shape: PodShape, pts: &mut [Vec2; 4]) -> Shape<'_> {
    match shape {
        PodShape::Pill => Shape::round_rect(rect, rect.height().min(rect.width()) * 0.5),
        PodShape::RoundRect => Shape::round_rect(rect, rect.height() * 0.35),
        PodShape::Jewel => Shape::circle(rect.center(), rect.width().min(rect.height()) * 0.5),
        PodShape::Diamond => {
            let c = rect.center();
            let (hw, hh) = (rect.width() * 0.5, rect.height() * 0.5);
            *pts = [
                vec2(c.x, c.y - hh),
                vec2(c.x + hw, c.y),
                vec2(c.x, c.y + hh),
                vec2(c.x - hw, c.y),
            ];
            Shape::Polygon { points: &pts[..] }
        }
    }
}

/// Draws one pod lens in `rect`: lit with `color` (bloomed optics) or unlit (`None`, a grey lens).
pub fn draw_pod(p: &mut Painter<'_>, rect: Rect, color: Option<Color>, style: &PodStyle, palette: &Palette) {
    let mut pts = [Vec2::ZERO; 4];
    let shape = pod_shape(rect, style.shape, &mut pts);
    let ink = palette.roles.ink;
    match color {
        Some(c) => {
            let center = rect.center();
            let r = rect.width().max(rect.height()) * 0.5;
            let core = c.lerp(ink.with_alpha(c.a), 0.4);
            p.glow(&shape, c, Glow::new(style.glow_sigma, style.glow));
            p.layer(LayerOptions::bloom(), |p| {
                p.fill(
                    &shape,
                    Gradient::radial(center, r).stop(0.0, core).stop(0.55, c).stop(1.0, c),
                );
            });
            p.stroke(&shape, ink.with_alpha(0.5), Stroke::inner(1.0));
        }
        None => {
            p.fill(&shape, ink.with_alpha(style.unlit_alpha));
            p.stroke(&shape, ink.with_alpha(style.unlit_rim), Stroke::rim_px(1.0));
        }
    }
}

impl ShiftLights {
    /// The fill level (0..1 of the strip, before the strobe).
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// True at or above the shift point (all pods take the shift colour; with
    /// [`ShiftLights::update`] they also strobe, with [`ShiftLights::update_split`] they hold the
    /// steady lamp and release 120 rpm under the shift point).
    #[must_use]
    pub fn over_shift(&self) -> bool {
        self.over_shift
    }

    /// True while the strip strobes: the shift point with [`ShiftLights::update`], the limiter
    /// with [`ShiftLights::update_split`].
    #[must_use]
    pub fn strobing(&self) -> bool {
        self.limiter
    }

    /// The colour of pod `i` this frame (`None` when unlit or strobed off).
    #[must_use]
    pub fn color_of(&self, i: usize, palette: &Palette) -> Option<Color> {
        self.pod_color(i, palette)
    }

    /// Draws the pods as a strip across `rect` (gap 30% of the pod width) with the shared optics.
    /// Keep `rect` ≤ 42 px tall: it is the only element that strobes.
    pub fn draw_strip(&self, p: &mut Painter<'_>, rect: Rect, palette: &Palette, style: &PodStyle) {
        let n = self.count as usize;
        // n w + (n - 1) 0.3 w = width.
        let w = rect.width() / (n as f32 + 0.3 * (n as f32 - 1.0));
        let gap = 0.3 * w;
        for i in 0..n {
            let pod = Rect::from_xywh(rect.min.x + i as f32 * (w + gap), rect.min.y, w, rect.height());
            draw_pod(p, pod, self.pod_color(i, palette), style, palette);
        }
    }

    /// Draws the pods centred on `centers` (one per pod, outermost first on the left), each
    /// `size` big: jewels on an arc, converging diamond pairs, beads on a path.
    pub fn draw_at(&self, p: &mut Painter<'_>, centers: &[Vec2], size: Vec2, palette: &Palette, style: &PodStyle) {
        for (i, c) in centers.iter().enumerate().take(self.count as usize) {
            let pod = Rect::from_center_size(*c, size);
            draw_pod(p, pod, self.pod_color(i, palette), style, palette);
        }
    }

    /// Fills `out` with `count` pod centres on an arc (analog jewels above a dial): around
    /// `center` at `radius`, from `start` over `sweep` (radians, clockwise from 3 o'clock).
    /// Returns how many were written.
    pub fn arc_centers(&self, center: Vec2, radius: f32, start: f32, sweep: f32, out: &mut [Vec2]) -> usize {
        let n = (self.count as usize).min(out.len());
        for (i, o) in out.iter_mut().enumerate().take(n) {
            let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
            *o = Vec2::polar(center, radius, start + sweep * t);
        }
        n
    }
}

/// The red of a strip on the limiter, as a share of `warning`'s light, unless the dash has its own
/// ([`LimiterLamps::with_red`]).
const LIMITER_RED: f32 = 0.45;
/// The breath's clock runs a quarter of a period ahead, so it starts at its peak: the core is at
/// full light on the limiter's first frame in every style.
const BREATH_LEAD: f32 = 0.25 / Strobe::REDUCED_FLASH_HZ;

/// The white-hot part of a [`LimiterLamps`] core (px) and the sigma (px) its light fades with. The
/// light is gone about 3.2 sigma past the hot part: keep that inside 42 px (RL13).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LimiterCore {
    /// Size of the part at full light.
    pub hot: Vec2,
    /// Sigma of the fade round it.
    pub sigma: f32,
}

impl LimiterCore {
    /// How wide and tall the light is until it no longer shows on a dark lens (12 of 255).
    #[must_use]
    pub fn reach(&self) -> Vec2 {
        self.hot + Vec2::splat(6.4 * self.sigma)
    }
}

/// The limiter look of a lamp strip (the board of 2026-12-22, `limiter-style/board/strip`; opt-in).
///
/// While the limiter look holds ([`Signals::limiter_held`], so a bounce off the limiter changes
/// nothing) every lamp is the alarm red, steady. The one or two lamps nearest the gear are dark
/// lenses with a white core in them, the only light that flashes: at 10 Hz on
/// [`Signals::on_limiter`] in Strobe, a 2 Hz swell in Breath, steady in Steady. At the shift point
/// those lamps are lit like the others.
///
/// [`ShiftLights::update_split`] keeps the build-up and the shift; hand it [`LimiterStyle::Steady`],
/// since nothing of its own strobe is drawn then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LimiterLamps {
    held: bool,
    clock: StrobeClock,
    light: f32,
    red: f32,
}

impl Default for LimiterLamps {
    fn default() -> Self {
        Self::with_red(LIMITER_RED)
    }
}

impl LimiterLamps {
    /// The look with its red at `share` of `warning`'s light. The dash's own render decides it: on its
    /// ground the red reads 3:1 or more at the glance, the white core 3:1 or more over the red, and
    /// the shift before it stays the brightest (RL11).
    #[must_use]
    pub fn with_red(share: f32) -> Self {
        Self {
            held: false,
            clock: StrobeClock::default(),
            light: 0.0,
            red: share,
        }
    }

    /// Advances with this frame's signals in the driver's limiter style.
    pub fn update(&mut self, sig: &Signals, dt: f32, style: impl Into<LimiterStyle>) {
        let style = style.into();
        self.held = sig.on_limiter || sig.limiter_held;
        let t = self.clock.update(sig.limiter_light_on(style), dt);
        self.light = Strobe::LIMITER.limiter_light(&self.clock, t + BREATH_LEAD, style);
    }

    /// True while the limiter look holds: the strip is red and the core's lamps are dark lenses.
    #[must_use]
    pub fn held(&self) -> bool {
        self.held
    }

    /// The core's light this frame: 0 dark, 1 full.
    #[must_use]
    pub fn light(&self) -> f32 {
        self.light
    }

    /// The red every lamp but the core's holds, or `None` off the limiter.
    #[must_use]
    pub fn red(&self, palette: &Palette) -> Option<Color> {
        self.held.then(|| palette.roles.warning.intensity(self.red))
    }

    /// The core's white at this frame's light, or `None` while it is dark.
    #[must_use]
    pub fn white(&self, palette: &Palette) -> Option<Color> {
        (self.light > 0.0).then(|| palette.roles.ink.intensity(self.light))
    }

    /// `red` as light inside a lens: brightest at the middle, no white in it.
    #[must_use]
    pub fn red_lens(red: Color, lens: Rect) -> Gradient {
        Gradient::radial(lens.center(), lens.width() * 0.5)
            .stop(0.0, red.intensity(1.25))
            .stop(0.5, red.intensity(1.1))
            .stop(1.0, red.intensity(0.75))
    }

    /// Draws the core with its middle at `at`: white-hot, fading to nothing inside
    /// [`LimiterCore::reach`]. Draw it outside every bloom layer, which would carry the flash past
    /// that, and over optical glass, which would stretch it into a block.
    pub fn draw_core(&self, p: &mut Painter<'_>, at: Vec2, core: &LimiterCore, palette: &Palette) {
        let Some(white) = self.white(palette) else { return };
        let hot = Rect::from_center_size(at, core.hot);
        p.glow(
            &Shape::round_rect(hot, hot.width().min(hot.height()) * 0.5),
            white,
            Glow {
                fill_inside: true,
                ..Glow::new(core.sigma, 1.0)
            },
        );
    }
}

/// The family's one steady limiter cue (§5): a 0..1 ramp that rises over `ramp_s` seconds once
/// the shift point is reached and falls back twice as fast when it is left. It never flashes; use it
/// to warm a rim, a meniscus or a wash. Because it never flashes it is steady in every
/// `LimiterStyle`, Steady included; only the strobing parts (the strip, the gear pulse) change
/// with the style.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LimiterCue {
    level: f32,
    held: f32,
}

impl LimiterCue {
    /// At rest.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances with the limiter itself (rev-limiter spec S2, opt-in): the cue rises while the
    /// limiter look holds ([`Signals::limiter_held`]: the limiter and half a second after its last
    /// frame), so [`LimiterCue::held`] counts time on the limiter, not time past the shift point
    /// (RL7), and a steady shift never warms it. It runs through an engine's bounce off the limiter:
    /// on [`Signals::on_limiter`] it would climb a quarter and drop back eight times a second, a
    /// flicker over everything it warms (RL13). It is the limiter look, not a shift cue, so
    /// [`Signals::no_shift_cue`] (RL17) leaves it as it is: the limiter state still shows in the top
    /// gear. A dash that drives the cue from the shift point ([`LimiterCue::update`]) passes `false`
    /// while `no_shift_cue` is set.
    pub fn update_on_limiter(&mut self, sig: &Signals, ramp_s: f32, dt: f32) {
        self.update(sig.on_limiter || sig.limiter_held, ramp_s, dt);
    }

    /// Advances: `over` is true while the cue's state holds. Today's dashes pass "at or above
    /// the shift point"; [`LimiterCue::update_on_limiter`] passes the limiter.
    pub fn update(&mut self, over: bool, ramp_s: f32, dt: f32) {
        let step = dt.max(0.0) / ramp_s.max(1e-3);
        if over {
            self.level = (self.level + step).min(1.0);
            self.held += dt.max(0.0);
        } else {
            self.level = (self.level - step * 2.0).max(0.0);
            self.held = 0.0;
        }
    }

    /// The steady cue level (0..1).
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// Seconds spent continuously on the limiter (the 2 Hz gear pulse may start after 0.5 s).
    #[must_use]
    pub fn held(&self) -> f32 {
        self.held
    }

    /// True while the ramp is moving.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.level > 0.0 && self.level < 1.0
    }
}

/// Draws a capsule-shaped strip track under a pod row (a faint rail so the unlit strip still
/// reads as hardware). Optional.
pub fn draw_rail(p: &mut Painter<'_>, rect: Rect, palette: &Palette) {
    let y = rect.center().y;
    p.fill(
        &Shape::Line {
            a: vec2(rect.min.x, y),
            b: vec2(rect.max.x, y),
            width_a: 1.0,
            width_b: 1.0,
            cap: Cap::Round,
        },
        palette.roles.hairline.fade(0.6),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{LimiterStyle, Tokens};

    const DT: f32 = 1.0 / 60.0;

    fn at(rpm: f32, on_limiter: bool) -> Signals {
        let (max, shift) = (8700.0, 8700.0 * 0.97);
        Signals {
            rpm,
            max_rpm: max,
            limiter_rpm: max,
            shift_rpm: shift,
            rpm_fraction: rpm / max,
            shift_fraction: rpm / shift,
            on_limiter,
            ..Signals::default()
        }
    }

    #[test]
    fn split_strip_is_steady_at_the_shift_point_and_strobes_only_on_the_limiter() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "liquidGlass");
        let lamp = pal.shift_lamp();
        let hyst = t.rev_stages.hysteresis_rpm;
        for reduced in [false, true] {
            let mut s = ShiftLights::new(15);
            // RL5 / RL7: 2 s at the shift point, under the limiter: every pod, every frame, the
            // steady lamp (no strobe, no breath).
            for i in 0..120 {
                let rpm = if i % 2 == 0 { 8450.0 } else { 8560.0 };
                s.update_split(&at(rpm, false), false, hyst, &pal, i as f32 * DT, DT, reduced);
                assert!(s.over_shift() && !s.strobing() && !s.animating(), "frame {i}");
                for pod in 0..15 {
                    assert_eq!(s.color_of(pod, &pal), Some(lamp), "frame {i} pod {pod}");
                }
            }
            // RL9: the limiter strobes, lit on its first frame, off within half a period.
            let mut lit = Vec::new();
            for i in 0..12 {
                s.update_split(&at(8680.0, true), true, hyst, &pal, 2.0 + i as f32 * DT, DT, reduced);
                lit.push(s.color_of(7, &pal).is_some());
                assert!(s.strobing() && s.animating());
            }
            assert!(lit[0], "lit on the first limiter frame");
            if !reduced {
                assert!(lit.iter().any(|l| !l), "the strip strobes on the limiter: {lit:?}");
            }
        }
    }

    #[test]
    fn split_strip_releases_120_rpm_under_the_shift_point() {
        // RL10.
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let hyst = t.rev_stages.hysteresis_rpm;
        let shift = 8700.0 * 0.97;
        let mut s = ShiftLights::new(10);
        s.update_split(&at(shift, false), false, hyst, &pal, 0.0, DT, false);
        assert!(s.over_shift(), "on at the crossing frame");
        s.update_split(&at(shift - 100.0, false), false, hyst, &pal, 0.0, DT, false);
        assert!(s.over_shift(), "held inside the hysteresis");
        s.update_split(&at(shift - 121.0, false), false, hyst, &pal, 0.0, DT, false);
        assert!(!s.over_shift(), "released on the frame it falls under shift - 120");
        // The limiter implies the shift, even inside its bounce band under the shift point.
        s.update_split(&at(shift - 200.0, false), true, hyst, &pal, 0.0, DT, false);
        assert!(s.over_shift() && s.strobing());
    }

    #[test]
    fn legacy_update_still_strobes_from_the_shift_point() {
        // Today's path is unchanged: dashes move to the split in their own threads.
        let t = Tokens::default();
        let pal = Palette::family(&t, "liquidGlass");
        let mut s = ShiftLights::new(15);
        s.update(&at(8460.0, false), &pal, 0.0, DT, false);
        assert!(s.over_shift() && s.strobing());
        assert_eq!(s.color_of(7, &pal), Some(pal.shift), "the plain shift role, lit first");
    }

    #[test]
    fn limiter_cue_on_the_limiter_counts_limiter_time_only() {
        let mut c = LimiterCue::new();
        for _ in 0..120 {
            c.update_on_limiter(&at(8500.0, false), 0.25, DT);
        }
        assert_eq!((c.level(), c.held()), (0.0, 0.0), "the shift point is not the limiter");
        for _ in 0..30 {
            c.update_on_limiter(&at(8680.0, true), 0.25, DT);
        }
        assert!(c.held() > 0.45 && c.level() > 0.99);
    }

    #[test]
    fn limiter_cue_runs_through_a_deep_bounce() {
        // The note under RL13: 4 frames on the limiter, 4 just under it. The cue climbs to full
        // and stays there; on the limiter state alone it would fall back to nothing every time.
        let mut c = LimiterCue::new();
        let mut last = 0.0;
        for i in 0..120 {
            let sig = Signals {
                limiter_held: true,
                ..at(if i % 8 < 4 { 8680.0 } else { 8350.0 }, i % 8 < 4)
            };
            c.update_on_limiter(&sig, 0.25, DT);
            assert!(c.level() >= last, "frame {i}: the cue dips");
            last = c.level();
        }
        assert_eq!(c.level(), 1.0);
        assert!(c.held() > 1.9, "one stay on the limiter");
    }

    #[test]
    fn the_breath_and_the_steady_strip_run_through_a_deep_bounce_in_the_top_gear() {
        // The top gear shows only the limiter (RL17), so a strip that followed the limiter state
        // would go dark with every bounce. The strobe's light still does; the breath runs on from
        // the first limiter frame, and the steady strip never changes.
        let t = Tokens::default();
        let pal = Palette::family(&t, "liquidGlass");
        let hyst = t.rev_stages.hysteresis_rpm;
        let bounce = |style: LimiterStyle| -> Vec<Option<Color>> {
            let mut s = ShiftLights::new(15);
            (0..120)
                .map(|i| {
                    let on = i % 8 < 4;
                    let sig = Signals {
                        top_gear: true,
                        no_shift_cue: true,
                        limiter_held: true,
                        ..at(if on { 8680.0 } else { 8350.0 }, on)
                    };
                    s.update_split(&sig, on, hyst, &pal, i as f32 * DT, DT, style);
                    s.color_of(7, &pal)
                })
                .collect()
        };
        assert!(bounce(LimiterStyle::Strobe).iter().any(Option::is_none));
        assert!(bounce(LimiterStyle::Steady)
            .iter()
            .all(|c| *c == Some(pal.shift_lamp())));
        let breath = bounce(LimiterStyle::Breath);
        for (i, w) in breath.windows(2).enumerate() {
            let (a, b) = (w[0].map_or(0.0, |c| c.a), w[1].map_or(0.0, |c| c.a));
            assert!(a >= 0.59 && b >= 0.59 && (a - b).abs() < 0.05, "frame {i}: {a} to {b}");
        }
    }

    #[test]
    fn strip_lights_outside_in_and_takes_the_shift_colour() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "liquidGlass");
        let mut s = ShiftLights::new(15);
        let sig = Signals {
            shift_fraction: 0.97,
            ..Signals::default()
        };
        s.update(&sig, &pal, 0.0, 1.0 / 60.0, false);
        assert!(s.color_of(0, &pal).is_some(), "outermost lit first");
        assert!(s.color_of(14, &pal).is_some());
        let over = Signals {
            shift_fraction: 1.02,
            ..Signals::default()
        };
        s.update(&over, &pal, 0.0, 1.0 / 60.0, false);
        assert!(s.over_shift());
        assert_eq!(s.color_of(7, &pal), Some(pal.shift));
    }

    #[test]
    fn limiter_cue_ramps_and_holds() {
        let mut c = LimiterCue::new();
        for _ in 0..30 {
            c.update(true, 0.25, 1.0 / 60.0);
        }
        assert!((c.level() - 1.0).abs() < 1e-6 && c.held() > 0.45);
        c.update(false, 0.25, 1.0 / 60.0);
        assert!(c.level() < 1.0 && c.held() == 0.0);
    }

    /// A shift-point approach then `hold` frames on the limiter, each pod's colour per frame.
    fn limiter_hold(split: bool, style: impl Into<LimiterStyle> + Copy, hold: usize) -> Vec<[Option<Color>; 15]> {
        let t = Tokens::default();
        let pal = Palette::family(&t, "liquidGlass");
        let hyst = t.rev_stages.hysteresis_rpm;
        let mut s = ShiftLights::new(15);
        let mut frames = Vec::new();
        let rpms = (0..30).map(|i| (6000.0 + i as f32 * 90.0, false));
        for (i, (rpm, limiter)) in rpms.chain((0..hold).map(|_| (8690.0, true))).enumerate() {
            let sig = at(rpm, limiter);
            let t_s = i as f32 * DT;
            if split {
                s.update_split(&sig, limiter, hyst, &pal, t_s, DT, style);
            } else {
                s.update(&sig, &pal, t_s, DT, style);
            }
            frames.push(std::array::from_fn(|pod| s.color_of(pod, &pal)));
        }
        frames
    }

    #[test]
    fn steady_lights_the_whole_strip_at_the_full_lamp_level_over_a_limiter_hold() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "liquidGlass");
        // Two seconds on the limiter (RL13's audit wants at least 21 frames).
        for (split, lamp) in [(true, pal.shift_lamp()), (false, pal.shift)] {
            let frames = limiter_hold(split, LimiterStyle::Steady, 120);
            for (i, frame) in frames[30..].iter().enumerate() {
                for (pod, c) in frame.iter().enumerate() {
                    assert_eq!(
                        *c,
                        Some(lamp),
                        "split {split}, limiter frame {i}, pod {pod}: no flash frame"
                    );
                }
            }
            // The build-up under the limiter is the same as the strobe's.
            assert_eq!(frames[..30], limiter_hold(split, LimiterStyle::Strobe, 120)[..30]);
        }
    }

    #[test]
    fn strobe_and_breath_are_the_old_flag_frame_for_frame() {
        // Byte-identical goldens: the style path is today's bool path for Strobe and Breath.
        for split in [true, false] {
            let strobe = limiter_hold(split, LimiterStyle::Strobe, 60);
            assert_eq!(
                strobe,
                limiter_hold(split, false, 60),
                "split {split}: Strobe is reduced_flash off"
            );
            assert!(
                strobe[30..].iter().any(|f| f[7].is_none()),
                "the strobe still has dark frames"
            );
            let breath = limiter_hold(split, LimiterStyle::Breath, 60);
            assert_eq!(
                breath,
                limiter_hold(split, true, 60),
                "split {split}: Breath is reduced_flash on"
            );
            assert!(breath[30..].iter().all(|f| f[7].is_some()), "the breath is never off");
            assert_ne!(
                breath[30..],
                limiter_hold(split, LimiterStyle::Steady, 60)[30..],
                "it breathes"
            );
        }
    }

    #[test]
    fn limiter_cue_is_steady_over_a_limiter_hold() {
        // The cue never flashes, so it is already steady in every style: it only rises, then holds.
        let mut c = LimiterCue::new();
        let mut last = 0.0;
        for i in 0..120 {
            c.update_on_limiter(&at(8690.0, true), 0.25, DT);
            assert!(c.level() >= last, "frame {i}: the cue never dips");
            last = c.level();
        }
        assert_eq!(c.level(), 1.0);
        assert!(!c.animating(), "settled: nothing moves on the limiter");
    }

    #[test]
    fn arc_centres_span_the_sweep() {
        let s = ShiftLights::new(15);
        let mut out = [Vec2::ZERO; 15];
        let n = s.arc_centers(Vec2::ZERO, 100.0, 0.0, std::f32::consts::PI, &mut out);
        assert_eq!(n, 15);
        assert!((out[0] - vec2(100.0, 0.0)).length() < 1e-3);
        assert!((out[14] - vec2(-100.0, 0.0)).length() < 1e-2);
    }
}
