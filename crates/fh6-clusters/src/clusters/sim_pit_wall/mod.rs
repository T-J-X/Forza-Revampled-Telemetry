//! Sim Pit Wall (`ClusterTheme::SimPitWall`), catalog row 65. Motorsport category, Race Dash
//! family, cockpit.
//!
//! The pit wall's two pen recorders, built as one machine on the steering column, and they write
//! down what this car really does. The rev recorder learns the engine's power curve from full
//! throttle, fills it up to the revs in the colours of the rev stages, and marks where the revs
//! land after an upshift. The g-g recorder dots down the tyres' work in the last corners, and an
//! edge moves out only when the car has held more than before. Between them stand the gear and the
//! speed, and the channel report beside them reads each channel now and at its best.
//!
//! [`session`] holds everything that is learned or moves, and never draws; the `*_view` modules draw
//! it, at the places in [`geom`], in the colours and type of [`ink`], on the Blender parts of
//! [`hardware`].
mod channels;
mod curve;
mod geom;
mod gg;
mod gg_view;
mod hardware;
mod hero_view;
mod ink;
mod motion;
mod report_view;
mod rev_view;
mod revs;
mod session;
#[cfg(test)]
mod stint;

use crate::common::VirtualLight;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Axis, Cluster, Color, FrameInput, Layout, LimiterStyle, Logo, Painter, Palette, Rect, SegmentedBar, Shape,
};
use gg_view::Total;
use hardware::{Hardware, Light};
use ink::{FaceChoice, Faces, Inks};
use rev_view::RevFlag;
use revs::Stage;
use session::{Session, StageRule};

/// The longest step one frame may advance (s).
const MAX_STEP_S: f32 = 0.25;

/// The Sim Pit Wall dash.
#[derive(Debug, Clone)]
pub struct SimPitWall {
    session: Session,
    rev_flag: RevFlag,
    total: Total,
    light: VirtualLight,
    hardware: Hardware,
    faces: FaceChoice,
    /// The colours, worked out again only when the palette changes.
    inks: Inks,
    palette: Palette,
    logo: Logo,
    limiter_style: LimiterStyle,
}

impl SimPitWall {
    /// Builds the cluster, with its pictures and its faces loaded.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let palette = Palette::family(setup.tokens, ink::FAMILY);
        Self {
            session: Session::new(setup.tokens),
            rev_flag: RevFlag::default(),
            total: Total::default(),
            light: VirtualLight::new(setup.tokens),
            hardware: Hardware::load(setup),
            faces: FaceChoice::new(setup.fonts),
            inks: Inks::new(&palette, setup.tokens),
            palette,
            logo: Logo::default(),
            limiter_style: LimiterStyle::default(),
        }
    }
}

impl Cluster for SimPitWall {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, MAX_STEP_S)
        } else {
            0.0
        };
        if self.palette != *input.palette {
            self.palette = *input.palette;
            self.inks = Inks::new(&self.palette, input.tokens);
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        self.faces.choose(input.fonts);
        self.limiter_style = input.limiter_style;

        let rule = StageRule {
            starts: input.palette.stages,
            release_rpm: input.tokens.rev_stages.hysteresis_rpm,
            limiter: input.limiter_style,
        };
        self.session.update(input.signals, input.telemetry, rule, dt);
        self.rev_flag.update(&self.session, dt);
        self.total.update(&self.session, dt);
        self.light.update(input.signals.g_lat, dt);
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let (k, offset) = geom::fit(layout.envelope);
        let frame = Frame {
            session: &self.session,
            hardware: &self.hardware,
            inks: &self.inks,
            faces: self.faces.faces(p.fonts()),
            light: Light::new(self.light.angle()),
            limiter_style: self.limiter_style,
        };
        p.scoped(|p| {
            p.translate(offset);
            p.scale(k);
            self.hardware.plate(p, &self.inks, &frame.light);
            rev_view::draw(p, &frame, &self.rev_flag);
            gg_view::draw(p, &frame, &self.total);
            report_view::draw(p, &frame);
            hero_view::draw(p, &frame, &self.logo);
        });
    }

    fn animating(&self) -> bool {
        self.session.animating()
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(SimPitWall::new(setup))
}

/// What every part of the dash is drawn from on one frame.
struct Frame<'a> {
    session: &'a Session,
    hardware: &'a Hardware,
    inks: &'a Inks,
    faces: Faces,
    light: Light,
    limiter_style: LimiterStyle,
}

impl Frame<'_> {
    /// The ink of what rides on the revs. It gets its full light with the first rev stage, so that
    /// nothing on the rev recorder is bright while it asks nothing of the driver.
    fn mark_ink(&self) -> Color {
        let revs = &self.session.revs;
        if revs.stage() > Stage::Rest || revs.near() {
            self.inks.live
        } else {
            self.inks.live_at_rest
        }
    }
}

/// How many dashes of `on` px with `off` px between them fit into `length`, and how long they are
/// together.
fn dash_count(length: f32, [on, off]: [f32; 2]) -> (u32, f32) {
    let count = ((length + off) / (on + off)).floor().max(0.0);
    (count as u32, (count * (on + off) - off).max(0.0))
}

/// Draws a dashed line along `area`, from its left or upper end.
fn dashes(p: &mut Painter<'_>, area: Rect, axis: Axis, dash: [f32; 2], ink: Color) {
    let (count, length) = match axis {
        Axis::Horizontal => dash_count(area.width(), dash),
        Axis::Vertical => dash_count(area.height(), dash),
    };
    if count == 0 {
        return;
    }
    let end = match axis {
        Axis::Horizontal => vec2(area.min.x + length, area.max.y),
        Axis::Vertical => vec2(area.max.x, area.min.y + length),
    };
    let line = SegmentedBar {
        rect: Rect::from_points(area.min, end),
        count,
        gap: dash[1],
        lit: count as f32,
        radius: 0.0,
        unlit: Color::TRANSPARENT,
        axis,
    };
    p.fill(&Shape::Bar(line), ink);
}

/// The black flag behind a live figure, so that no curve or fill can strike through it.
fn flag(p: &mut Painter<'_>, inks: &Inks, area: Rect) {
    p.fill(&Shape::round_rect(area, 4.0), inks.metal(0.03));
    p.fill(&Shape::round_rect(area.inset(1.0), 3.2), inks.black);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashes_fill_a_line_without_running_past_it() {
        assert_eq!(dash_count(72.0, [2.0, 4.0]), (12, 68.0));
        assert_eq!(dash_count(70.0, [6.0, 4.0]), (7, 66.0));
        assert_eq!(dash_count(6.0, [6.0, 4.0]), (1, 6.0));
        assert_eq!(dash_count(5.0, [6.0, 4.0]).0, 0);
        assert_eq!(dash_count(0.0, [6.0, 4.0]).0, 0);
    }
}
