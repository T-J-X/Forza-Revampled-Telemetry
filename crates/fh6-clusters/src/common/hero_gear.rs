//! HeroGear (COMPONENTS.md §1, rank 1): the gear glyph with its state colours and the tokens'
//! gear-change motion, plus the timing a family needs for its own gear-change flourish.
//!
//! - `1..10` in `ink`, `N` in `ink` at 72%, `R` in `warning`; never hidden.
//! - Change: the new glyph enters from 1.12 with a 24 px slide (up for an upshift) on the
//!   `fast` spring, with a 1-frame 60% rim flash ([`HeroGear::flash`]).
//! - Limiter: an optional 2 Hz pulse after 0.5 s on the limiter ([`HeroGear::pulse`]).
//!   Updated with [`HeroGear::update_on_limiter`] (rev-limiter spec S4, opt-in), the gear counts
//!   its own time on [`fh6_kit::Signals::on_limiter`], and [`HeroGear::draw`] and
//!   [`HeroGear::draw_with`] draw the pulse at the tokens' `heroGearPulse` depth (25%).
//!   [`HeroGear::update`] keeps today's behaviour: the pulse is computed but not drawn.
//!   [`HeroGear::update_on_limiter_styled`] takes the driver's limiter style: with Steady the
//!   glyph holds steady on the limiter and nothing pulses.
use super::GearGlyph;
use fh6_kit::{Color, FontId, Gear, LimiterStyle, Painter, Palette, Tokens, Vec2};

/// The hero gear state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroGear {
    glyph: GearGlyph,
    gear: Gear,
    since_change: f32,
    upshift: bool,
    flash: f32,
    limiter_held: f32,
    pulse_t: f32,
    /// Seconds on the limiter before the pulse starts (tokens `heroGearPulse.afterMsOnLimiter`).
    pulse_after: f32,
    /// How far the pulse dims the glyph at its peak (tokens `heroGearPulse.depthPct`).
    pulse_depth: f32,
    /// True when updated with [`HeroGear::update_on_limiter`]: the draws show the pulse.
    draw_pulse: bool,
}

fn rank(g: Gear) -> i32 {
    match g {
        Gear::Reverse => -1,
        Gear::Neutral => 0,
        Gear::Forward(n) => i32::from(n),
    }
}

impl HeroGear {
    /// In neutral, settled.
    #[must_use]
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            glyph: GearGlyph::new(tokens),
            gear: Gear::Neutral,
            since_change: 10.0,
            upshift: false,
            flash: 0.0,
            limiter_held: 0.0,
            pulse_t: 0.0,
            pulse_after: tokens.limiter_strobe.hero_gear_pulse_after_s,
            pulse_depth: tokens.limiter_strobe.hero_gear_pulse_depth.clamp(0.0, 1.0),
            draw_pulse: false,
        }
    }

    /// Advances with the gear and how long the limiter has been held (seconds, 0 when off; see
    /// `common::shift::LimiterCue::held`). Today's behaviour: the pulse is computed
    /// ([`HeroGear::pulse`]) but the draws do not show it.
    pub fn update(&mut self, gear: Gear, limiter_held: f32, dt: f32) {
        self.draw_pulse = false;
        self.advance(gear, limiter_held, dt);
    }

    /// Advances with the gear and the limiter state itself (normally
    /// [`fh6_kit::Signals::on_limiter`]; rev-limiter spec S4, opt-in): the gear counts its own
    /// time on the limiter (never time past the shift point), and from now on
    /// [`HeroGear::draw`] and [`HeroGear::draw_with`] draw the 2 Hz pulse at the tokens' depth
    /// once the limiter has been held for the tokens' 0.5 s. Leaving the limiter ends the pulse
    /// on that frame.
    pub fn update_on_limiter(&mut self, gear: Gear, on_limiter: bool, dt: f32) {
        self.update_on_limiter_styled(gear, on_limiter, LimiterStyle::Strobe, dt);
    }

    /// [`HeroGear::update_on_limiter`] in the driver's limiter style (`FrameInput::limiter_style`):
    /// the 2 Hz pulse shows with [`LimiterStyle::Strobe`] and [`LimiterStyle::Breath`] (as
    /// [`HeroGear::update_on_limiter`] does), and with [`LimiterStyle::Steady`] the glyph holds
    /// steady on the limiter: nothing pulses ([`HeroGear::pulse`] still counts).
    pub fn update_on_limiter_styled(&mut self, gear: Gear, on_limiter: bool, style: LimiterStyle, dt: f32) {
        let held = if on_limiter {
            self.limiter_held + fh6_kit::math::finite_or(dt, 0.0).max(0.0)
        } else {
            0.0
        };
        self.draw_pulse = style != LimiterStyle::Steady;
        self.advance(gear, held, dt);
    }

    fn advance(&mut self, gear: Gear, limiter_held: f32, dt: f32) {
        let dt = dt.max(0.0);
        self.flash = 0.0;
        if gear != self.gear {
            self.upshift = rank(gear) > rank(self.gear);
            self.gear = gear;
            self.since_change = 0.0;
            self.flash = 0.6;
        } else {
            self.since_change += dt;
        }
        self.glyph.update(gear, dt);
        self.limiter_held = limiter_held.max(0.0);
        self.pulse_t = if self.limiter_held > self.pulse_after {
            self.pulse_t + dt
        } else {
            0.0
        };
    }

    /// The glyph's entry motion now: px below its rest place (negative above) and its scale.
    #[must_use]
    pub fn entry(&self) -> (f32, f32) {
        self.glyph.entry()
    }

    /// Takes `gear` as the gear already on screen: no entry motion, no rim flash and no change
    /// to report. The app builds a cluster again on every view change, mid-race, and its first
    /// frame must not play a gear change that did not happen.
    pub fn snap(&mut self, gear: Gear) {
        self.gear = gear;
        self.since_change = 10.0;
        self.upshift = false;
        self.flash = 0.0;
        self.glyph.snap(gear);
    }

    /// The gear shown.
    #[must_use]
    pub fn gear(&self) -> Gear {
        self.gear
    }

    /// Seconds since the last gear change (large when none happened yet).
    #[must_use]
    pub fn since_change(&self) -> f32 {
        self.since_change
    }

    /// True if the last change was an upshift.
    #[must_use]
    pub fn was_upshift(&self) -> bool {
        self.upshift
    }

    /// The 1-frame rim flash (0.6 on the frame of a change, else 0).
    #[must_use]
    pub fn flash(&self) -> f32 {
        self.flash
    }

    /// The optional 2 Hz limiter pulse, 0..1 (0 until the limiter has been held for 0.5 s).
    #[must_use]
    pub fn pulse(&self) -> f32 {
        if self.pulse_t <= 0.0 {
            return 0.0;
        }
        0.5 - 0.5 * (self.pulse_t * std::f32::consts::TAU * 2.0).cos()
    }

    /// The glyph colour for the current gear.
    #[must_use]
    pub fn color(&self, palette: &Palette) -> Color {
        match self.gear {
            Gear::Reverse => palette.roles.warning,
            Gear::Neutral => palette.roles.ink.fade(0.72),
            Gear::Forward(_) => palette.roles.ink,
        }
    }

    /// True while the entry motion or the pulse runs.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.glyph.animating() || self.pulse_t > 0.0
    }

    /// `color` as drawn this frame: dimmed by the limiter pulse at the tokens' depth when the
    /// gear is updated with [`HeroGear::update_on_limiter`], else unchanged.
    #[must_use]
    pub fn pulsed(&self, color: Color) -> Color {
        if self.draw_pulse && self.pulse_t > 0.0 {
            color.fade(1.0 - self.pulse_depth * self.pulse())
        } else {
            color
        }
    }

    /// Draws the glyph centred at `center` (cap middle) with cap height `cap` in its state
    /// colour (with the limiter pulse, see [`HeroGear::pulsed`]). Put it in a bloom layer
    /// (rank 1).
    pub fn draw(&self, p: &mut Painter<'_>, center: Vec2, font: FontId, cap: f32, palette: &Palette) {
        self.glyph.draw(p, center, font, cap, self.pulsed(self.color(palette)));
    }

    /// Draws the glyph in an explicit colour (for keylines, engraved or chromatic copies), with
    /// the limiter pulse (see [`HeroGear::pulsed`]).
    pub fn draw_with(&self, p: &mut Painter<'_>, center: Vec2, font: FontId, cap: f32, color: Color) {
        self.glyph.draw(p, center, font, cap, self.pulsed(color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{Palette, Tokens};

    #[test]
    fn change_flashes_one_frame_and_knows_its_direction() {
        let t = Tokens::default();
        let mut g = HeroGear::new(&t);
        g.update(Gear::Forward(3), 0.0, 1.0 / 60.0);
        assert!(g.was_upshift() && g.flash() > 0.5 && g.since_change() == 0.0);
        g.update(Gear::Forward(3), 0.0, 1.0 / 60.0);
        assert_eq!(g.flash(), 0.0);
        g.update(Gear::Forward(2), 0.0, 1.0 / 60.0);
        assert!(!g.was_upshift());
    }

    #[test]
    fn snap_shows_the_gear_at_rest_with_no_change() {
        let t = Tokens::default();
        let mut g = HeroGear::new(&t);
        g.snap(Gear::Forward(4));
        g.update(Gear::Forward(4), 0.0, 1.0 / 60.0);
        assert_eq!(g.gear(), Gear::Forward(4));
        assert!(g.since_change() > 0.0, "no change, so no upshift moment starts");
        assert_eq!(g.flash(), 0.0);
        assert!(!g.animating(), "no entry slide");
    }

    #[test]
    fn state_colours_and_pulse() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "liquidGlass");
        let mut g = HeroGear::new(&t);
        g.update(Gear::Reverse, 0.0, 0.016);
        assert_eq!(g.color(&pal), pal.roles.warning);
        g.update(Gear::Forward(5), 0.2, 0.016);
        assert_eq!(g.pulse(), 0.0, "no pulse before 0.5 s on the limiter");
        for _ in 0..20 {
            g.update(Gear::Forward(5), 0.8, 0.0125);
        }
        assert!(g.pulse() > 0.0);
        // Today's path computes the pulse but never draws it.
        assert_eq!(g.pulsed(pal.roles.ink), pal.roles.ink);
    }

    #[test]
    fn on_the_limiter_the_pulse_is_drawn_at_the_tokens_depth() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let ink = pal.roles.ink;
        let mut g = HeroGear::new(&t);
        g.snap(Gear::Forward(4));
        // Past the shift point but not on the limiter: no pulse, however long.
        for _ in 0..120 {
            g.update_on_limiter(Gear::Forward(4), false, 1.0 / 60.0);
            assert_eq!(g.pulsed(ink), ink);
        }
        // On the limiter: nothing for the first 0.5 s, then a 2 Hz pulse no deeper than 25%.
        let mut lowest = 1.0f32;
        for i in 0..90 {
            g.update_on_limiter(Gear::Forward(4), true, 1.0 / 60.0);
            let k = g.pulsed(ink).luminance() * g.pulsed(ink).to_array()[3] / ink.luminance();
            if i < 28 {
                assert_eq!(g.pulsed(ink), ink, "frame {i}: not yet 0.5 s");
            }
            lowest = lowest.min(k);
            assert!(k >= 0.75 - 1e-4, "frame {i}: deeper than 25%: {k}");
        }
        assert!(lowest < 0.80, "the pulse reaches its depth: {lowest}");
        assert!(g.animating());
        // Leaving the limiter ends it on that frame.
        g.update_on_limiter(Gear::Forward(4), false, 1.0 / 60.0);
        assert_eq!(g.pulsed(ink), ink);
        assert_eq!(g.pulse(), 0.0);
    }

    #[test]
    fn a_steady_limiter_style_holds_the_gear_steady_and_the_others_keep_the_pulse() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "raceDash");
        let ink = pal.roles.ink;
        for style in LimiterStyle::ALL {
            let mut g = HeroGear::new(&t);
            g.snap(Gear::Forward(4));
            let mut lowest = 1.0f32;
            // 1.5 s on the limiter: past the 0.5 s the pulse waits for.
            for _ in 0..90 {
                g.update_on_limiter_styled(Gear::Forward(4), true, style, 1.0 / 60.0);
                let k = g.pulsed(ink).luminance() * g.pulsed(ink).to_array()[3] / ink.luminance();
                lowest = lowest.min(k);
            }
            assert!(g.pulse() > 0.0, "{style}: the pulse still counts");
            if style == LimiterStyle::Steady {
                assert_eq!(lowest, 1.0, "Steady: no frame dims the gear");
            } else {
                assert!(lowest < 0.80, "{style}: the 2 Hz pulse as before: {lowest}");
            }
        }
    }
}
