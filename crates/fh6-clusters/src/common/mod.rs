//! Components shared by the kit clusters (tokens `components`, `docs/design/COMPONENTS.md`).
//!
//! Each component keeps its own animation state (`update`) and draws with the kit (`draw`), so a
//! cluster composes them in a few lines and every family gets the same token behaviour.
pub mod adas_road;
pub mod bezel;
pub mod charm;
pub mod face_light;
pub mod gball;
pub mod glass_plate;
pub mod gt7;
pub mod hero_gear;
pub mod label;
pub mod lap;
pub mod liquid;
pub mod needle_dial;
pub mod race;
pub mod ribbon;
pub mod scaffold;
pub mod seg7;
pub mod shift;
pub mod signed_bar;
pub mod speed;
pub mod tach;
pub mod type_sets;
pub mod tyre_slip;
pub mod wide_digits;

use fh6_kit::{
    vec2, Align, Color, FontId, Gear, LayerOptions, LimiterStyle, Painter, Palette, Rect, Shape, Signals, Spring,
    SpringSpec, Strobe, StrobeClock, TextStyle, Tokens, VAlign,
};

/// Sequential shift lights (tokens `colorRoles.revStages`, `motion.shiftLights`,
/// `motion.limiterStrobe`): fill outside-in onto the centre pod, 0 ms attack, <= 50 ms release,
/// unlit pods neutral, the limiter strobes 10 Hz on the strip only.
///
/// The limiter light follows the driver's [`LimiterStyle`] (`FrameInput::limiter_style`): the
/// 10 Hz strobe, the 2 Hz breath (RL14), or steady at the full shift-lamp level. Never off.
///
/// Two update paths:
/// - [`ShiftLights::update`] (today's behaviour, kept for every dash that has not moved yet):
///   shift and limiter are one state, and the strip strobes from the shift point.
/// - [`ShiftLights::update_split`] (rev-limiter spec S2, opt-in): the shift point lights the
///   whole strip in a steady [`Palette::shift_lamp`] that releases 120 rpm (tokens
///   `revStages.hysteresisRpm`) under the shift rpm, and only [`Signals::on_limiter`] strobes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShiftLights {
    /// Number of pods. Odd counts land on one centre pod; even counts (the Liquid Glass 16-pill
    /// strip) land on the two centre pods together.
    pub count: u32,
    level: f32,
    over_shift: bool,
    /// True while the strobe's state holds: the shift point on [`ShiftLights::update`], the
    /// limiter on [`ShiftLights::update_split`].
    limiter: bool,
    /// True when updated with [`ShiftLights::update_split`]: the steady shift takes the lamp.
    split: bool,
    strobe_on: bool,
    breath: f32,
    /// Time on the limiter: the strobe starts lit the moment the limiter is reached.
    strobe_clock: StrobeClock,
    /// Release time constant (s): [`RELEASE_TAU`] unless [`ShiftLights::with_release`] sets it;
    /// 0 drops a stage on the frame the rpm leaves it.
    release: f32,
}

/// Release time constant of the shift lights (tokens: release <= 50 ms).
const RELEASE_TAU: f32 = 0.025;

/// The release lands on its target once it is this close: an exponential approach in `f32`
/// stalls at the smallest subnormal above the target (round to nearest keeps it there), which
/// left the outermost pods lit and `animating()` true for good after the first build-up
/// (FaradayMandala v17g panel, U1).
const RELEASE_SNAP: f32 = 1e-4;

/// Under the first stage the strip is dark from here down: what is left of a full strip after the
/// tokens' `releaseMaxMs` (50 ms, two time constants). The outermost pods burn at any level above
/// 0, so without it they stay at full light for 230 ms after an upshift (RL10). It is under 1/7,
/// where their neighbours go out on the widest strip in use (16 pods), so only they change.
const RELEASE_DARK: f32 = 0.14;

impl ShiftLights {
    /// A strip of `count` pods.
    #[must_use]
    pub fn new(count: u32) -> Self {
        Self {
            count: count.max(2),
            level: 0.0,
            over_shift: false,
            limiter: false,
            split: false,
            strobe_on: false,
            breath: 1.0,
            strobe_clock: StrobeClock::default(),
            release: RELEASE_TAU,
        }
    }

    /// The strip with release time constant `tau` (s; 0 or less, or not finite, releases at once:
    /// a lamp goes out on the frame its stage is left, as a real LED does).
    #[must_use]
    pub fn with_release(mut self, tau: f32) -> Self {
        self.release = if tau.is_finite() { tau.max(0.0) } else { 0.0 };
        self
    }

    /// Moves the fill level toward `target`: 0 ms attack, the short release.
    fn follow(&mut self, target: f32, dt: f32) {
        if target >= self.level || self.release <= 0.0 {
            self.level = target;
        } else {
            let k = 1.0 - (-dt.max(0.0) / self.release).exp();
            self.level += (target - self.level) * k;
            let left = self.level - target;
            if left < RELEASE_SNAP || (target <= 0.0 && left < RELEASE_DARK) {
                self.level = target;
            }
        }
    }

    /// Runs the strobe clock on `strobing` and reads the limiter light in `style`: the 10 Hz
    /// strobe, the reduced-flash breath, or steady at the full lamp level (no strobe, no breath).
    fn run_strobe(&mut self, strobing: bool, t: f32, dt: f32, style: LimiterStyle) {
        self.strobe_clock.update(strobing, dt);
        self.strobe_on = Strobe::LIMITER.lit(&self.strobe_clock);
        self.breath = Strobe::breath(t);
        match style {
            LimiterStyle::Strobe => self.breath = 1.0,
            LimiterStyle::Breath => self.strobe_on = true,
            LimiterStyle::Steady => {
                self.strobe_on = true;
                self.breath = 1.0;
            }
        }
    }

    /// Advances with this frame's signals (today's behaviour: the strip strobes from the shift
    /// point; see [`ShiftLights::update_split`] for the split the tokens ask for).
    ///
    /// `style` is the driver's limiter style (`FrameInput::limiter_style`); a dash that still
    /// passes the old `FrameInput::reduced_flash` gets the breath for `true` and the strobe for
    /// `false`, as before.
    pub fn update(&mut self, sig: &Signals, palette: &Palette, t: f32, dt: f32, style: impl Into<LimiterStyle>) {
        let style = style.into();
        let start = palette.stages[0];
        let target = ((sig.shift_fraction - start) / (1.0 - start).max(1e-3)).clamp(0.0, 1.0);
        self.follow(target, dt);
        self.split = false;
        self.over_shift = sig.shift_fraction >= 1.0;
        self.limiter = self.over_shift;
        self.run_strobe(self.limiter, t, dt, style);
    }

    /// Advances with this frame's signals, with the shift and the limiter split (rev-limiter
    /// spec S2, tokens `revStages.doc`): from the shift rpm the whole strip shows the steady
    /// shift lamp (no strobe, no breath), released only once the rpm falls `hysteresis_rpm`
    /// (tokens `revStages.hysteresisRpm`) under the shift rpm; only `on_limiter` (normally
    /// [`Signals::on_limiter`]) strobes, lit on its first frame, and it implies the shift.
    /// With [`Signals::no_shift_cue`] set (the top gear, or a car with no shift cue; RL17) the
    /// strip shows no build-up stage and no shift lamp, only the limiter. On the limiter `style`
    /// (`FrameInput::limiter_style`, or the old `FrameInput::reduced_flash`) picks the 10 Hz
    /// strobe, the 2 Hz breath or the steady lamp at its full level; the breath and the steady lamp
    /// also hold while [`Signals::limiter_held`] does ([`Signals::limiter_light_on`]), so an engine
    /// that bounces off its limiter neither starts the breath again nor flashes the strip.
    /// Between two bounces the strobe style shows the steady shift lamp
    /// ([`Signals::shift_look_holds`]), not the build-up stages.
    #[allow(clippy::too_many_arguments)]
    pub fn update_split(
        &mut self,
        sig: &Signals,
        on_limiter: bool,
        hysteresis_rpm: f32,
        palette: &Palette,
        t: f32,
        dt: f32,
        style: impl Into<LimiterStyle>,
    ) {
        let style = style.into();
        let on_limiter = on_limiter || (style != LimiterStyle::Strobe && sig.limiter_held);
        let shift_rpm = fh6_kit::math::finite_or(sig.shift_rpm, 0.0);
        let rpm = fh6_kit::math::finite_or(sig.rpm, 0.0);
        let hysteresis = fh6_kit::math::finite_or(hysteresis_rpm, 0.0).max(0.0);
        self.split = true;
        self.limiter = on_limiter;
        if sig.no_shift_cue {
            // RL17: no gear to shift to (the top gear, or a car with no shift cue). No build-up
            // stage and no steady shift lamp; the limiter still lights and strobes the strip
            // (`Signals::no_shift_cue`: "the limiter state still shows"). It goes dark at once: a
            // release would run back through the build-up's stages.
            self.over_shift = on_limiter;
            self.level = if on_limiter { 1.0 } else { 0.0 };
            self.run_strobe(self.limiter, t, dt, style);
            return;
        }
        self.over_shift = if shift_rpm < 1.0 {
            on_limiter
        } else if on_limiter || rpm >= shift_rpm || sig.shift_look_holds() {
            true
        } else if rpm < shift_rpm - hysteresis {
            false
        } else {
            self.over_shift
        };
        let start = palette.stages[0];
        let fraction = if shift_rpm >= 1.0 { rpm / shift_rpm } else { 0.0 };
        let target = if self.over_shift {
            1.0
        } else {
            ((fraction - start) / (1.0 - start).max(1e-3)).clamp(0.0, 1.0)
        };
        self.follow(target, dt);
        self.run_strobe(self.limiter, t, dt, style);
    }

    /// True while the limiter strobe runs (the host keeps rendering between packets).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.limiter || (self.level > 0.0 && self.level < 1.0)
    }

    /// The colour of pod `i`, or `None` when it is unlit (or strobed off).
    fn pod_color(&self, i: usize, palette: &Palette) -> Option<Color> {
        let half = (self.count.saturating_sub(1)) as f32 * 0.5;
        let k = (i as f32 - half).abs();
        // Distance of the centre pod(s) from the middle: 0 (odd count) or 0.5 (even count).
        let k_min = if self.count.is_multiple_of(2) { 0.5 } else { 0.0 };
        // 0 for the outermost pods, 1 for the centre pod(s): pods light outside-in.
        let rank = 1.0 - (k - k_min) / (half - k_min).max(0.5);
        let lit = self.level > 0.0 && self.level >= rank - 1e-4;
        if !lit {
            return None;
        }
        if self.over_shift {
            if !self.split {
                return self.strobe_on.then(|| palette.shift.fade(self.breath));
            }
            let lamp = palette.shift_lamp();
            if self.limiter {
                return self.strobe_on.then(|| lamp.fade(self.breath));
            }
            return Some(lamp);
        }
        let start = palette.stages[0];
        Some(palette.rev_stage(start + rank * (1.0 - start)))
    }

    /// Draws the strip in `rect` (pods are pills; lit pods bloom).
    pub fn draw(&self, p: &mut Painter<'_>, rect: Rect, palette: &Palette) {
        let n = self.count as usize;
        let gap = rect.height() * 0.45;
        let w = (rect.width() - gap * (n as f32 - 1.0)) / n as f32;
        let r = rect.height() * 0.5;
        for i in 0..n {
            let pod = Rect::from_xywh(rect.min.x + i as f32 * (w + gap), rect.min.y, w, rect.height());
            match self.pod_color(i, palette) {
                Some(color) => p.layer(LayerOptions::bloom(), |p| p.fill(&Shape::round_rect(pod, r), color)),
                None => p.fill(&Shape::round_rect(pod, r), palette.roles.ink_ghost),
            }
        }
    }

    /// Draws the pods as a sequential shift ring: arc segments around `center` from `start`
    /// over `sweep` (radians, clockwise).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_arc(
        &self,
        p: &mut Painter<'_>,
        center: fh6_kit::Vec2,
        radius: f32,
        thickness: f32,
        start: f32,
        sweep: f32,
        palette: &Palette,
    ) {
        let n = self.count as usize;
        let step = sweep / n as f32;
        let seg = step * 0.72;
        for i in 0..n {
            let a = start + step * i as f32 + (step - seg) * 0.5;
            let shape = Shape::arc(center, radius, thickness, a, seg, fh6_kit::Cap::Butt);
            match self.pod_color(i, palette) {
                Some(color) => p.layer(LayerOptions::bloom(), |p| p.fill(&shape, color)),
                None => p.fill(&shape, palette.roles.ink_ghost),
            }
        }
    }
}

/// The hero gear glyph with the tokens' gear-change motion: the new glyph enters from 1.12 with
/// a 24 px slide (up for an upshift) on the `fast` spring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GearGlyph {
    gear: Gear,
    slide: Spring,
}

impl GearGlyph {
    /// A glyph for the `fast` spring of `tokens`.
    #[must_use]
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            gear: Gear::Neutral,
            slide: Spring::new(tokens.springs.fast, 0.0),
        }
    }

    fn rank(g: Gear) -> i32 {
        match g {
            Gear::Reverse => -1,
            Gear::Neutral => 0,
            Gear::Forward(n) => i32::from(n),
        }
    }

    /// Advances; starts the entry motion when the gear changes.
    pub fn update(&mut self, gear: Gear, dt: f32) {
        if gear != self.gear {
            let up = Self::rank(gear) > Self::rank(self.gear);
            self.slide.reset(if up { 1.0 } else { -1.0 });
            self.gear = gear;
        }
        self.slide.update(0.0, dt);
    }

    /// Shows `gear` at rest, with no entry motion (a cluster built while the car is in gear).
    pub fn snap(&mut self, gear: Gear) {
        self.gear = gear;
        self.slide.reset(0.0);
    }

    /// True while the entry motion runs.
    #[must_use]
    pub fn animating(&self) -> bool {
        !self.slide.settled(0.0, 1e-3)
    }

    /// The entry motion now: how far below its rest place the glyph sits (px, negative above)
    /// and its scale. Both are 0 and 1 once it has settled.
    #[must_use]
    pub fn entry(&self) -> (f32, f32) {
        let s = self.slide.value();
        (24.0 * s, 1.0 + 0.12 * s.abs())
    }

    /// Draws the gear centred at `center` with cap height `cap`.
    pub fn draw(&self, p: &mut Painter<'_>, center: fh6_kit::Vec2, font: FontId, cap: f32, color: Color) {
        let (dy, scale) = self.entry();
        let pos = vec2(center.x, center.y + dy);
        p.scoped(|p| {
            p.translate(pos);
            p.scale(scale);
            let style = TextStyle::new(font, cap)
                .paint(color)
                .align(Align::Center, VAlign::CapMiddle);
            p.text(vec2(0.0, 0.0), self.gear.label(), &style);
        });
    }
}

/// A tabular speed readout: fixed cells, ghost 8s in empty cells (tokens `type.tabular`), and
/// the 0.6 hysteresis so the last digit never flickers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedReadout {
    shown: fh6_kit::Hysteresis,
    value: i64,
}

impl Default for SpeedReadout {
    fn default() -> Self {
        Self::new()
    }
}

impl SpeedReadout {
    /// Starts at 0.
    #[must_use]
    pub fn new() -> Self {
        Self {
            shown: fh6_kit::Hysteresis::new(0.0, 0.6),
            value: 0,
        }
    }

    /// Feeds the speed in display units.
    pub fn update(&mut self, speed: f32) {
        self.value = self.shown.update(speed).clamp(0, 999);
    }

    /// The integer shown.
    #[must_use]
    pub fn value(&self) -> i64 {
        self.value
    }

    /// Draws 3 cells centred at `center`.
    pub fn draw(&self, p: &mut Painter<'_>, center: fh6_kit::Vec2, font: FontId, cap: f32, ink: Color, ghost: Color) {
        let style = TextStyle::new(font, cap)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        p.number(center, self.value, 3, &style, Some(ghost.into()));
    }
}

/// The virtual light (tokens `light`): azimuth `-135° + 25° x clamp(gLat / 1.5)` on the `light`
/// spring. Glass rims and specular highlights read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VirtualLight {
    azimuth: Spring,
}

impl VirtualLight {
    /// At rest (lateral G = 0).
    #[must_use]
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            azimuth: Spring::new(SpringSpec { ..tokens.springs.light }, fh6_kit::deg(-135.0)),
        }
    }

    /// Advances with the smoothed lateral G.
    pub fn update(&mut self, g_lat: f32, dt: f32) {
        let target = fh6_kit::deg(-135.0 + 25.0 * (g_lat / 1.5).clamp(-1.0, 1.0));
        self.azimuth.update(target, dt);
    }

    /// The light direction angle (radians, screen convention), for `Glass::light_angle`.
    #[must_use]
    pub fn angle(&self) -> f32 {
        self.azimuth.value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Tokens;

    fn signals(shift_fraction: f32) -> Signals {
        Signals {
            shift_fraction,
            ..Signals::default()
        }
    }

    #[test]
    fn shift_lights_attack_instantly_and_release_fast() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let mut s = ShiftLights::new(15);
        s.update(&signals(0.95), &pal, 0.0, 1.0 / 120.0, false);
        let lit = s.level;
        assert!(lit > 0.7, "same-frame attack: {lit}");
        // 50 ms later at idle, the strip is (almost) dark.
        for _ in 0..6 {
            s.update(&signals(0.2), &pal, 0.0, 1.0 / 120.0, false);
        }
        assert!(s.level < 0.15 * lit, "release within 50 ms: {}", s.level);
    }

    #[test]
    fn shift_lights_go_fully_dark_at_rest() {
        // The exponential release must land on 0, not stall at a subnormal that keeps the
        // outermost pods lit and the host redrawing (FaradayMandala v17g panel, U1).
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut s = ShiftLights::new(11);
            s.update(&signals(0.95), &pal, 0.0, 1.0 / hz, false);
            for _ in 0..(hz as usize) {
                s.update(&signals(0.2), &pal, 0.0, 1.0 / hz, false);
            }
            assert_eq!(s.level, 0.0, "{hz} Hz: level {}", s.level);
            assert!(!s.animating(), "{hz} Hz: still animating");
            assert!(
                (0..11).all(|i| s.color_of(i, &pal).is_none()),
                "{hz} Hz: a pod stays lit"
            );
        }
    }

    #[test]
    fn every_pod_is_dark_50_ms_after_the_rpm_leaves_the_first_stage() {
        // RL10 and the tokens' `releaseMaxMs`: an upshift off the limiter drops the rpm under the
        // first stage, and the outermost pods go out with the rest of the strip.
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        for count in [6_u32, 10, 11, 15, 16] {
            for frames in [3_usize, 6] {
                let dt = 0.05 / frames as f32;
                let mut s = ShiftLights::new(count);
                s.update(&signals(1.0), &pal, 0.0, dt, false);
                let lit = |s: &ShiftLights| (0..count as usize).filter(|&i| s.color_of(i, &pal).is_some()).count();
                assert_eq!(lit(&s), count as usize, "{count} pods: all lit at the shift point");
                for f in 1..=frames {
                    assert!(lit(&s) > 0, "{count} pods, frame {f} of {frames}: still releasing");
                    s.update(&signals(0.2), &pal, 0.0, dt, false);
                }
                assert_eq!(lit(&s), 0, "{count} pods, {frames} frames: level {}", s.level);
            }
        }
    }

    #[test]
    fn a_zero_release_drops_the_stage_on_the_same_frame() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let mut s = ShiftLights::new(11).with_release(0.0);
        s.update(&signals(0.97), &pal, 0.0, 1.0 / 60.0, false);
        let lit = (0..11).filter(|&i| s.color_of(i, &pal).is_some()).count();
        s.update(&signals(0.9), &pal, 0.0, 1.0 / 60.0, false);
        let after = (0..11).filter(|&i| s.color_of(i, &pal).is_some()).count();
        let mut fresh = ShiftLights::new(11);
        fresh.update(&signals(0.9), &pal, 0.0, 1.0 / 60.0, false);
        let settled = (0..11).filter(|&i| fresh.color_of(i, &pal).is_some()).count();
        assert!(lit > after, "the drop changes the count: {lit} -> {after}");
        assert_eq!(after, settled, "the frame after the drop shows the settled stage");
        assert!(ShiftLights::new(3).with_release(f32::NAN).release == 0.0);
    }

    #[test]
    fn gear_glyph_slides_up_on_upshift() {
        let t = Tokens::default();
        let mut g = GearGlyph::new(&t);
        g.update(Gear::Forward(3), 0.0);
        assert!(g.slide.value() > 0.9);
        for _ in 0..60 {
            g.update(Gear::Forward(3), 1.0 / 60.0);
        }
        assert!(!g.animating());
        g.update(Gear::Forward(2), 0.0);
        assert!(g.slide.value() < -0.9, "downshift enters from below");
    }

    #[test]
    fn speed_hysteresis() {
        let mut s = SpeedReadout::new();
        s.update(117.6);
        assert_eq!(s.value(), 118);
        s.update(118.3);
        assert_eq!(s.value(), 118);
        s.update(1500.0);
        assert_eq!(s.value(), 999);
    }

    #[test]
    fn rl17_no_shift_cue_shows_no_stage_and_no_shift_lamp_but_the_limiter() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let at = |rpm: f32, no_shift_cue: bool| Signals {
            rpm,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8439.0,
            shift_fraction: rpm / 8439.0,
            no_shift_cue,
            ..Signals::default()
        };
        let hyst = t.rev_stages.hysteresis_rpm;
        for rpm in [6500.0, 7800.0, 8450.0, 8560.0] {
            let mut s = ShiftLights::new(15);
            s.update_split(&at(rpm, true), false, hyst, &pal, 0.0, 1.0 / 60.0, false);
            assert!(
                !s.over_shift && (0..15).all(|i| s.pod_color(i, &pal).is_none()),
                "{rpm}"
            );
            let mut cued = ShiftLights::new(15);
            cued.update_split(&at(rpm, false), false, hyst, &pal, 0.0, 1.0 / 60.0, false);
            assert!(
                (0..15).any(|i| cued.pod_color(i, &pal).is_some()),
                "{rpm} lights with a cue"
            );
        }
        // On the limiter the strip still strobes, lit on its first frame.
        let mut s = ShiftLights::new(15);
        s.update_split(&at(8680.0, true), true, hyst, &pal, 0.0, 1.0 / 60.0, false);
        assert!(s.over_shift && s.animating());
        assert_eq!(s.pod_color(7, &pal), Some(pal.shift_lamp()));
        // The frame after it every pod is dark: no stage lights up on the way down.
        s.update_split(&at(8500.0, true), false, hyst, &pal, 0.0, 1.0 / 60.0, false);
        assert!((0..15).all(|i| s.pod_color(i, &pal).is_none()) && !s.animating());
    }
}
