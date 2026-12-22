//! Glue between a render loop and the OSD: navigation state, motion, the cockpit-fit backend
//! and the carousel's live thumbnail clusters. The overlay and `preview-export` both drive it.
//!
//! Once, when the kit is ready: [`OsdHost::load_assets`], so the first open does not decode the
//! studio and the driving-position layers mid-session. After the kit is replaced (a lost
//! device), [`OsdHost::device_changed`] and then `load_assets` again.
//!
//! While nothing is on the screen: [`OsdHost::warm`], so the first open finds the dashes of its card.
//!
//! Per frame, while the OSD is open:
//! 1. [`OsdHost::step`] with the controller input (edits land in the working config).
//! 2. [`OsdHost::prepare`] before `Kit::begin_frame` (builds the Cluster card's pictures, one
//!    a frame, in the frames after the card moved; nothing on other frames).
//! 3. [`OsdHost::update`] with the frame input the live cluster got.
//! 4. `kit.begin_frame(&host.live_layout(..))`, then [`draw::backdrop`], the live cluster,
//!    then [`OsdHost::draw`].
use crate::anim::{AnimTargets, OsdAnim};
use crate::draw::{self, DrawInput, Frame, LiveStatus, Thumb};
use crate::drive::{self, DriveImages};
use crate::dyno::DynoShow;
use crate::fit::CockpitFit;
use crate::model::{self, RowId, Tab};
use crate::nav::{Mode, NavInput, NavOutput, OsdController};
use crate::revs::{NoRevs, RevsBackend, RevsNow, RevsView};
use fh6_clusters::clusters::liquid_glass;
use fh6_clusters::placement;
use fh6_core::{oled_care, AppConfig, ClusterTheme, ScrimFit};
use fh6_kit::tokens::LayoutTokens;
use fh6_kit::{wgpu, Awaited, CarRevs, Cluster, Color, FrameInput, ImageId, Kit, Layout, Painter, Pools, Tokens, View};
use std::path::Path;
use std::time::Duration;

/// Thumbnails the Cluster card shows: the selected dash and the shipped dash either side.
const THUMBS: usize = 3;
/// Thumbnail clusters kept alive (the three shown plus a few recent ones).
const THUMB_CACHE: usize = 7;

/// A dash of the Cluster card, drawn small.
struct Small {
    theme: ClusterTheme,
    cluster: Box<dyn Cluster>,
    /// What is on its way for it ([`Kit::awaiting`]).
    awaited: Awaited,
    /// It has every picture and letter it shows: until then its card stays empty.
    ready: bool,
    /// [`fh6_kit::Fonts::times_dropped`] when that was found.
    dropped: u32,
}

impl Small {
    fn thumb(&self) -> Thumb<'_> {
        Thumb {
            theme: self.theme,
            cluster: &*self.cluster,
        }
    }

    /// Looks whether the dash has what it shows, and asks for the letters it lacks. Call it after
    /// the dash's `update`.
    fn get_ready(&mut self, kit: &mut Kit, frame: Frame) {
        let dropped = kit.fonts().times_dropped();
        if self.ready && self.dropped == dropped {
            return;
        }
        self.dropped = dropped;
        let thumb = Thumb {
            theme: self.theme,
            cluster: &*self.cluster,
        };
        self.ready = draw::rehearse_thumb(kit, &mut self.awaited, &thumb, frame) && !self.awaited.has_failed();
        if self.ready {
            tracing::debug!(theme = %self.theme, "small dash complete");
        }
    }

    /// Whether something it shows is still on its way.
    fn waits(&self) -> bool {
        !self.ready && !self.awaited.is_empty()
    }
}

/// The OSD as a render loop sees it.
pub struct OsdHost {
    /// Navigation and editing state.
    pub ctl: OsdController,
    /// Motion.
    pub anim: OsdAnim,
    fit: Box<dyn CockpitFit>,
    /// The car-aware revs backend behind the current car's rows ([`NoRevs`] hides them).
    revs: Box<dyn RevsBackend>,
    /// The live cluster's engine speed in the last frame (the rev map's fill).
    live_rpm: f32,
    thumbs: Vec<Small>,
    order: [Option<ClusterTheme>; THUMBS],
    /// Frames since the card last moved ([`OsdHost::prepare`]).
    still: u8,
    last_tab: Tab,
    /// The studio the OSD's glass mirrors (the Liquid Glass cluster's, so both look like one
    /// material); `None` falls back to the kit's analytic studio.
    env: Option<ImageId>,
    /// The driving position's rendered layers; `None` draws its line drawing.
    drive: Option<DriveImages>,
    /// What of both is on its way.
    awaited: Awaited,
    /// The studio and the driving position have been loaded ([`OsdHost::load_assets`]), found
    /// or not: a missing file is not looked for again every frame.
    loaded: bool,
    /// The accent of last resort ([`draw::fallback_accent`]), read from the tokens once.
    fallback_accent: Color,
    /// The view anchors, for the dashes that sit above their view's own ([`placement::offset`]).
    anchors: LayoutTokens,
    /// When an allowed button last woke the OSD (the [`NavInput::now`] clock); `None` until the
    /// first step after opening.
    last_input: Option<Duration>,
}

impl std::fmt::Debug for OsdHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OsdHost")
            .field("tab", &self.ctl.tab())
            .field("mode", &self.ctl.mode())
            .field("thumbs", &self.thumbs.len())
            .finish_non_exhaustive()
    }
}

/// The dashes the Cluster card shows for `view`: the chosen one between the shipped ones beside it.
fn card(cfg: &AppConfig, view: View) -> [Option<ClusterTheme>; THUMBS] {
    let selected = model::theme_for_view(cfg, view);
    let [before, after] = [-1, 1].map(|step| model::theme_step(selected, step));
    [Some(before), Some(selected), Some(after)]
}

impl OsdHost {
    /// A closed OSD using `fit` for camera changes and the scrim rows.
    #[must_use]
    pub fn new(tokens: &Tokens, fit: Box<dyn CockpitFit>) -> Self {
        Self {
            ctl: OsdController::new(),
            anim: OsdAnim::new(tokens),
            fit,
            revs: Box::new(NoRevs),
            live_rpm: 0.0,
            thumbs: Vec::with_capacity(THUMB_CACHE + THUMBS),
            order: [None; THUMBS],
            still: 0,
            last_tab: Tab::Cluster,
            env: None,
            drive: None,
            awaited: Awaited::default(),
            loaded: false,
            fallback_accent: draw::fallback_accent(tokens),
            anchors: tokens.layout,
            last_input: None,
        }
    }

    /// The cockpit-fit backend.
    #[must_use]
    pub fn fit(&self) -> &dyn CockpitFit {
        &*self.fit
    }

    /// Uses `revs` for the current car's rows (the overlay's car-aware revs, or a preview's
    /// fixed car), and reads it at once.
    pub fn set_revs(&mut self, revs: Box<dyn RevsBackend>) {
        self.revs = revs;
        self.ctl.edit.revs = self.revs.view();
    }

    /// The current car's revs as the rows show them.
    #[must_use]
    pub fn revs(&self) -> RevsView {
        self.ctl.edit.revs
    }

    /// Tells the revs backend what the host knows of the current car this frame, and reads the
    /// rows again ([`RevsBackend::sync`]).
    pub fn sync_revs(&mut self, now: &RevsNow<'_>) {
        self.revs.sync(now);
        self.ctl.edit.revs = self.revs.view();
    }

    /// The current car's revs for the live dyno's frames, edits not yet saved included
    /// ([`RevsBackend::car_revs`]).
    #[must_use]
    pub fn car_revs(&self) -> Option<CarRevs> {
        self.revs.car_revs()
    }

    /// The engine the live dyno should sweep, (idle, redline) in rpm, once there is a current
    /// car: its idle and the redline the dash uses now, so the live view runs on the car's revs
    /// ([`RevsBackend::engine`]). `None` keeps the dyno's sample engine.
    #[must_use]
    pub fn dyno_engine(&self) -> Option<(f32, f32)> {
        self.revs
            .engine()
            .filter(|(idle, redline)| idle.is_finite() && redline.is_finite() && *redline > idle + 500.0)
            .map(|(idle, redline)| (idle.max(0.0), redline))
    }

    /// What the live dyno shows for the focused row: the dash on its limiter on the Limiter
    /// light row, near the top on one of the current car's rows, so the shift lights show, and
    /// the ordinary sweep on every other.
    #[must_use]
    pub fn dyno_show(&self, cfg: &AppConfig) -> DynoShow {
        if self.ctl.mode() != Mode::Browse {
            return DynoShow::Sweep;
        }
        match self.ctl.focused_row(cfg, &*self.fit) {
            Some(RowId::LimiterStyle) => DynoShow::Limiter(cfg.limiter_style),
            Some(row) if model::is_revs_row(row) => DynoShow::Dwell,
            _ => DynoShow::Sweep,
        }
    }

    /// Jumps to `tab` and focuses `row` there (previews, tests); false when the tab does not
    /// show that row with this config.
    pub fn focus_row(&mut self, tab: Tab, row: crate::model::RowId, cfg: &AppConfig) -> bool {
        self.ctl.focus_row(tab, row, cfg, &*self.fit)
    }

    /// Focuses `row` on the tab that lists it.
    #[cfg(test)]
    fn focus(&mut self, row: RowId, cfg: &AppConfig) -> bool {
        Tab::ALL.into_iter().any(|tab| self.focus_row(tab, row, cfg))
    }

    /// Whether a dash-blocker row has focus (the live view then shows the real blocker under
    /// the cluster, see [`draw::live_backing`]).
    #[must_use]
    pub fn blocker_focused(&self, cfg: &AppConfig) -> bool {
        matches!(
            self.ctl.focused_row(cfg, &*self.fit),
            Some(crate::model::RowId::Scrim(_) | crate::model::RowId::BlockerStyle)
        )
    }

    /// Tells the OSD what the live view really shows. `base` is the config being edited (the
    /// global `config.json`); `effective` is `base` with the current car's profile applied
    /// (pass `base` twice when there is none). When the focused row reads differently in the
    /// two, its help line says the car's profile overrides it. No allocation.
    pub fn note_profile(&mut self, base: &AppConfig, effective: &AppConfig) {
        let fit = &*self.fit;
        let overridden = self.ctl.focused_row(base, fit).is_some_and(|row| {
            let (mut global, mut car) = (model::Line::new(), model::Line::new());
            model::format_value(row, self.ctl.ctx(base, fit), &mut global);
            model::format_value(row, self.ctl.ctx(effective, fit), &mut car);
            global.as_str() != car.as_str()
                || model::toggle_value(row, base, self.ctl.edit.view)
                    != model::toggle_value(row, effective, self.ctl.edit.view)
        });
        self.ctl.edit.profile_override = overridden;
        self.ctl.edit.live_anchor_y = Some(self.default_y(effective));
        self.ctl.edit.live_dash = Some(model::theme_for_view(effective, self.ctl.edit.view));
    }

    /// Where `cfg` puts the edited view's dash at height offset 0 (4K px down the screen): the
    /// view's anchor, or above it for a raised head-up display.
    fn default_y(&self, cfg: &AppConfig) -> f32 {
        let view = self.ctl.edit.view;
        let anchor = match view {
            View::Cockpit => cfg.cockpit_anchor_y,
            View::Hood => cfg.bonnet_anchor_y,
            View::Chase => cfg.chase_anchor_y,
        };
        anchor as f32 + placement::offset(cfg.theme(view.fit_view()), &self.anchors, view).y
    }

    /// Sets the font families the Font row offers (from the loaded faces).
    pub fn set_fonts(&mut self, fonts: Vec<String>) {
        self.ctl.edit.fonts = fonts;
    }

    /// The OSD opened: browse mode, editing `view`; the cluster glides from `anchor_x_4k`.
    pub fn open(&mut self, cfg: &AppConfig, view: View, anchor_x_4k: f32) {
        self.closed();
        self.ctl.open(cfg, view);
        // The camera rows say from the start whether the camera patch will write them.
        self.ctl.edit.camera = self.fit.camera_changed(cfg);
        self.anim.reset(anchor_x_4k);
        self.last_tab = self.ctl.tab();
        self.last_input = None;
    }

    /// The OSD closed: what Left could still bring back is final. Opening it does the same, for a
    /// host that never said so.
    pub fn closed(&mut self) {
        self.revs.settle();
        self.ctl.edit.revs = self.revs.view();
    }

    /// The view the live cluster should show (the one being edited).
    #[must_use]
    pub fn edit_view(&self) -> View {
        self.ctl.edit.view
    }

    /// Feeds one frame of controller input; edits land in `cfg`.
    pub fn step(&mut self, input: &NavInput, cfg: &mut AppConfig) -> NavOutput {
        if self.last_input.is_none() || oled_care::wakes_osd(input.held | input.pressed) {
            self.last_input = Some(input.now);
        }
        // The car can change while the menu is open (a car profile loads, a cut is learned).
        self.ctl.edit.revs = self.revs.view();
        let out = self.ctl.step(input, cfg, &mut *self.fit, &mut *self.revs);
        if out.changed || out.revs {
            self.anim.energise();
        }
        if self.ctl.tab() != self.last_tab {
            self.last_tab = self.ctl.tab();
            self.anim.tab_changed();
        }
        out
    }

    /// The Cluster card shows: its row has focus (unfocused it is one line, with no thumbnails).
    fn carousel_visible(&self, cfg: &AppConfig) -> bool {
        self.ctl.tab() == Tab::Cluster
            && self.ctl.mode() == Mode::Browse
            && self.ctl.focused_row(cfg, &*self.fit) == Some(RowId::Cluster)
    }

    /// Loads the studio the glass mirrors and the driving position's layers, once. They are
    /// files to read and decode (the studio is a 4096 px map), so a render loop calls this when
    /// its kit is ready and the first open stays smooth; [`OsdHost::prepare`] loads them if this
    /// was never called.
    pub fn load_assets(&mut self, kit: &mut Kit, device: &wgpu::Device, queue: &wgpu::Queue, assets: Option<&Path>) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        let (pictures, awaited) = kit.awaiting(|kit| {
            let mut setup = kit.setup(device, queue, assets);
            (liquid_glass::load_studio(&mut setup), drive::load(&mut setup))
        });
        (self.env, self.drive) = pictures;
        self.awaited = awaited;
    }

    /// Forgets everything that was made for a kit: the carousel's clusters, the studio and the
    /// driving position's layers. Call when the kit is replaced (a lost device): their images
    /// and fonts belong to the old one. The next [`OsdHost::load_assets`] or
    /// [`OsdHost::prepare`] makes them again.
    pub fn device_changed(&mut self) {
        self.thumbs.clear();
        self.order = [None; THUMBS];
        self.env = None;
        self.drive = None;
        self.awaited = Awaited::default();
        self.loaded = false;
    }

    /// Loads the OSD's assets if [`OsdHost::load_assets`] has not, and builds the Cluster card's
    /// pictures while its row has focus: the chosen dash and the shipped one at either side. Call
    /// before `begin_frame`.
    ///
    /// Building a dash can take many refreshes, and a press must show at once. So the frame in
    /// which the card moves builds nothing: it shows the new name and count. The next frame is the
    /// live view's, which builds the chosen dash then, and after it each picture that is missing
    /// has a frame of its own. Steps that come faster than that show their names alone. The menu
    /// opens on this card and fades in first: a dash that [`OsdHost::warm`] did not build waits
    /// until the menu stands.
    ///
    /// With a kit that loads beside the frames ([`Kit::load_in_background`]) the dashes at either
    /// side wait until the chosen one has all it shows: what that one needs comes first.
    ///
    /// Returns true while a picture may be missing; a preview calls it until it is false.
    pub fn prepare(
        &mut self,
        kit: &mut Kit,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        assets: Option<&Path>,
        cfg: &AppConfig,
    ) -> bool {
        // A thread finds out that a file is damaged after its picture was handed out. Asked again,
        // the kit says so, and the menu draws what it draws without the picture.
        kit.follow(&mut self.awaited);
        self.loaded &= !self.awaited.has_failed();
        self.load_assets(kit, device, queue, assets);
        if !self.carousel_visible(cfg) {
            return false;
        }
        let order = card(cfg, self.ctl.edit.view);
        if order != self.order {
            self.order = order;
            self.still = 0;
            return true;
        }
        self.still = self.still.saturating_add(1);
        let Some(theme) = self.missing(order) else {
            return false;
        };
        let beside = Some(theme) != order[1];
        let first_waits = || {
            self.thumbs
                .iter()
                .any(|small| Some(small.theme) == order[1] && small.waits())
        };
        if self.anim.opening() || (beside && (self.still == 1 || first_waits())) {
            return true;
        }
        self.build(theme, order, kit, device, queue, assets);
        true
    }

    /// The dash of `order` to build next: the chosen one, then its neighbours. One that waits for a
    /// picture that cannot be read is built again: it is told so then, and does without.
    fn missing(&self, [before, selected, after]: [Option<ClusterTheme>; THUMBS]) -> Option<ClusterTheme> {
        let built = |theme: &ClusterTheme| {
            let is_whole = |small: &Small| small.theme == *theme && !small.awaited.has_failed();
            self.thumbs.iter().any(is_whole)
        };
        [selected, after, before]
            .into_iter()
            .flatten()
            .find(|theme| !built(theme))
    }

    /// Builds `theme` small. A full cache drops one that `order` does not show.
    fn build(
        &mut self,
        theme: ClusterTheme,
        order: [Option<ClusterTheme>; THUMBS],
        kit: &mut Kit,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        assets: Option<&Path>,
    ) {
        let (cluster, awaited) =
            kit.awaiting(|kit| fh6_clusters::registry::create(theme, &mut kit.setup(device, queue, assets)));
        self.thumbs.retain(|small| small.theme != theme);
        self.thumbs.push(Small {
            theme,
            cluster,
            awaited,
            ready: false,
            dropped: 0,
        });
        while self.thumbs.len() > THUMB_CACHE {
            match self.thumbs.iter().position(|small| !order.contains(&Some(small.theme))) {
                Some(i) => {
                    self.thumbs.remove(i);
                }
                None => break,
            }
        }
    }

    /// Builds one of the dashes the Cluster card shows when the menu opens on `view`. A dash seen for
    /// the first time takes 0.2 to 1.2 s to load, so a render loop calls this while nothing is on
    /// the screen, and the first opening finds them. True while one was missing.
    pub fn warm(
        &mut self,
        kit: &mut Kit,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        assets: Option<&Path>,
        cfg: &AppConfig,
        view: View,
    ) -> bool {
        let order = card(cfg, view);
        let Some(theme) = self.missing(order) else {
            return false;
        };
        self.build(theme, order, kit, device, queue, assets);
        true
    }

    /// Advances motion and the thumbnail clusters with the frame the live cluster got. Call it
    /// before `begin_frame`: a new dash is rehearsed ([`Kit::rehearse`]) until it has every letter.
    pub fn update(&mut self, input: &FrameInput<'_>, kit: &mut Kit, frame: Frame, cfg: &AppConfig) {
        self.live_rpm = input.telemetry.current_engine_rpm;
        let to = self.targets(input, kit, frame, cfg);
        self.anim.update(&to, input.dt);
        if self.carousel_visible(cfg) {
            for small in &mut self.thumbs {
                if self.order.contains(&Some(small.theme)) {
                    // Its time begins when it shows.
                    small.cluster.update(&if small.ready { *input } else { input.held() });
                    small.get_ready(kit, frame);
                }
            }
        }
    }

    /// Snaps motion to its targets and warms the thumbnails (previews).
    pub fn settle(&mut self, input: &FrameInput<'_>, kit: &mut Kit, frame: Frame, cfg: &AppConfig) {
        self.live_rpm = input.telemetry.current_engine_rpm;
        let to = self.targets(input, kit, frame, cfg);
        self.anim.settle(&to);
        for small in &mut self.thumbs {
            for _ in 0..30 {
                small.cluster.update(input);
            }
            small.get_ready(kit, frame);
        }
    }

    /// Where motion heads this frame, with the live cluster's revs, which the focus platter's
    /// light breathes with.
    fn targets(&self, input: &FrameInput<'_>, kit: &Kit, frame: Frame, cfg: &AppConfig) -> AnimTargets {
        // The Limiter light row holds the dash on its limiter, and red under a menu row for that
        // long reads as a warning: its light keeps the accent.
        let held = self.ctl.focused_row(cfg, &*self.fit) == Some(RowId::LimiterStyle);
        AnimTargets {
            rev: input.signals.rpm_fraction,
            at_shift: input.signals.shift_fraction >= 1.0 && !held,
            ..draw::targets(&self.ctl, cfg, &*self.fit, kit.fonts(), frame)
        }
    }

    /// The layout the live cluster is drawn with while the OSD is open.
    #[must_use]
    pub fn live_layout(&self, base: &Layout, frame: Frame) -> Layout {
        draw::live_layout(base, &self.anim, frame)
    }

    /// The soft black pools under the OSD for this frame. The host passes them to
    /// `Kit::set_pools` before it renders, and an empty slice once the OSD is closed. `layout`
    /// is the live cluster's ([`OsdHost::live_layout`]); `cfg` is the config being edited (the
    /// driving position's pool follows its seat height); `blocker` is the real dash blocker while
    /// the host draws it under the cluster ([`draw::live_backing`]).
    #[must_use]
    pub fn pools(&self, layout: &Layout, frame: Frame, cfg: &AppConfig, blocker: Option<&ScrimFit>) -> Pools {
        draw::pools(&self.anim, frame, layout, cfg, blocker)
    }

    /// Draws the OSD (after the backdrop and the live cluster). `layout` is the live cluster's
    /// ([`OsdHost::live_layout`]). Its black pools are not part of this: see
    /// [`OsdHost::pools`].
    #[allow(clippy::too_many_arguments, reason = "the host's per-frame inputs, each one plain")]
    pub fn draw(
        &self,
        p: &mut Painter<'_>,
        layout: &Layout,
        cfg: &AppConfig,
        frame: Frame,
        now: Duration,
        live_name: &'static str,
        status: LiveStatus,
    ) {
        let mut thumbs: [Option<Thumb<'_>>; THUMBS] = [None; THUMBS];
        if self.carousel_visible(cfg) {
            for (slot, theme) in thumbs.iter_mut().zip(self.order) {
                let Some(theme) = theme else { continue };
                let ready = |small: &&Small| small.theme == theme && small.ready;
                *slot = self.thumbs.iter().find(ready).map(Small::thumb);
            }
        }
        draw::ui(
            p,
            &DrawInput {
                live_rpm: self.live_rpm,
                ctl: &self.ctl,
                cfg,
                fit: &*self.fit,
                anim: &self.anim,
                frame,
                now,
                live_name,
                status,
                thumbs: &thumbs,
                env: self.env,
                drive: self.drive,
                live: *layout,
                fallback_accent: self.fallback_accent,
                default_y: self.ctl.edit.live_anchor_y.unwrap_or_else(|| self.default_y(cfg)),
                idle_dim: self.idle_dim(now, cfg),
            },
        );
    }

    /// How bright the open OSD is shown at `now` (the [`NavInput::now`] clock), on the scale of
    /// an opacity: 1 while it is in use, down to `OledDimmerMinAlpha` after
    /// [`oled_care::OSD_IDLE_BEFORE_DIM`] without an allowed button (OLED care: the OSD is a still
    /// screen). The next allowed button wakes it at once.
    #[must_use]
    pub fn idle_dim(&self, now: Duration, cfg: &AppConfig) -> f32 {
        let idle = self.last_input.map_or(Duration::ZERO, |t| now.saturating_sub(t));
        oled_care::osd_idle_dim(cfg.oled_idle_dimmer_enabled, cfg.oled_dimmer_min_alpha, idle)
    }

    /// What the captured game is seen through behind the OSD's glass: the underlay without the
    /// idle dim, which the frame itself already applies to the glass.
    #[must_use]
    pub fn world_veil(&self) -> f32 {
        draw::underlay(self.anim.open.progress())
    }

    /// The black underlay alpha behind the OSD at `now`: [`draw::underlay`], deepened by the
    /// idle dim so the paused game dims with the menu.
    #[must_use]
    pub fn underlay(&self, now: Duration, cfg: &AppConfig) -> f32 {
        draw::underlay_dimmed(self.anim.open.progress(), self.idle_dim(now, cfg))
    }

    /// True while something in the OSD still moves.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.anim.open.running() || self.anim.tab_fade.running()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fit::{ConfigOnlyFit, SCRIM_ROWS};
    use crate::model::{RowId, PROFILE_OVERRIDE_NOTE};
    use crate::nav::RIGHT;
    use crate::revs::FixedRevs;
    use fh6_core::LimiterStyle;

    /// The review car, its revs learned or not.
    fn gt3(learned: bool) -> Box<FixedRevs> {
        let revs = learned.then_some((9000.0, 8900.0));
        Box::new(FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, revs))
    }

    /// Right pressed at `t_ms` and let go; what the press did.
    fn press_right(host: &mut OsdHost, cfg: &mut AppConfig, t_ms: u64) -> NavOutput {
        let press = NavInput {
            held: RIGHT,
            pressed: RIGHT,
            released: 0,
            now: Duration::from_millis(t_ms),
            toggle_mask: cfg.osd_toggle_mask,
            hold_ms: cfg.osd_hold_ms,
        };
        let out = host.step(&press, cfg);
        let release = NavInput {
            held: 0,
            pressed: 0,
            released: RIGHT,
            now: Duration::from_millis(t_ms + 16),
            ..press
        };
        host.step(&release, cfg);
        out
    }

    #[test]
    fn only_the_limiter_light_row_holds_the_dash_on_its_limiter() {
        let mut host = OsdHost::new(&Tokens::default(), Box::new(ConfigOnlyFit));
        let mut cfg = AppConfig::default();
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        host.set_revs(gt3(true));
        let (mut dwell, mut limiter) = (Vec::new(), Vec::new());
        for tab in Tab::ALL {
            let rows = model::rows(tab, host.ctl.ctx(&cfg, &ConfigOnlyFit));
            for row in rows.as_slice() {
                assert!(host.focus_row(tab, *row, &cfg), "{row:?}");
                match host.dyno_show(&cfg) {
                    DynoShow::Sweep => {}
                    DynoShow::Dwell => dwell.push(*row),
                    DynoShow::Limiter(style) => {
                        assert_eq!(style, cfg.limiter_style, "it carries the row's value");
                        limiter.push(*row);
                    }
                }
            }
        }
        assert_eq!(limiter, [RowId::LimiterStyle]);
        assert_eq!(
            dwell,
            [
                RowId::Revs,
                RowId::Redline,
                RowId::CarShift,
                RowId::ShiftLights,
                RowId::Relearn
            ]
        );

        // Right changes the light, and the dyno hears of it.
        assert!(host.focus_row(Tab::Cluster, RowId::LimiterStyle, &cfg));
        assert!(press_right(&mut host, &mut cfg, 16).changed);
        assert_eq!(host.dyno_show(&cfg), DynoShow::Limiter(LimiterStyle::Breath));

        // The keyboard covers the rows.
        host.ctl.start_keyboard(&cfg);
        assert_eq!(host.dyno_show(&cfg), DynoShow::Sweep);
    }

    #[test]
    fn relearn_keeps_its_row_until_the_menu_closes() {
        // Left there brings the car's revs back (board Fewer presses r1, 5). The next opening has
        // no such row, and nobody chose the one that takes its focus: Right on the Shift lights
        // above it turns them off in this car, and the Limiter light under it makes the dash flash.
        let mut cfg = AppConfig::default();
        let mut host = OsdHost::new(&Tokens::default(), Box::new(ConfigOnlyFit));
        host.set_revs(gt3(true));
        host.open(&cfg, View::Cockpit, 1920.0);
        assert!(host.focus(RowId::Relearn, &cfg));
        assert!(press_right(&mut host, &mut cfg, 16).revs);
        let row = |host: &OsdHost, cfg: &AppConfig| host.ctl.focused_row(cfg, &ConfigOnlyFit);
        assert_eq!(row(&host, &cfg), Some(RowId::Relearn));

        let before = (host.revs(), cfg.clone());
        let again = press_right(&mut host, &mut cfg, 400);
        assert!(!again.revs && !again.changed, "a second press: {again:?}");
        assert_eq!((host.revs(), cfg.clone()), before);

        host.closed();
        host.open(&cfg, View::Cockpit, 1920.0);
        assert_eq!(row(&host, &cfg), Some(RowId::CarShift));
        assert_eq!(host.dyno_show(&cfg), DynoShow::Dwell);
        assert_eq!(
            host.revs().car().map(|c| (c.learned(), c.forgotten)),
            Some((false, false))
        );
    }

    #[test]
    fn a_new_palette_is_kept_once_the_menu_closes() {
        let mut cfg = AppConfig {
            color_mode: fh6_core::ColorMode::Random,
            ..AppConfig::default()
        };
        let mut host = OsdHost::new(&Tokens::default(), Box::new(ConfigOnlyFit));
        host.open(&cfg, View::Cockpit, 1920.0);
        assert!(host.focus(RowId::Reroll, &cfg));
        assert!(press_right(&mut host, &mut cfg, 16).changed);
        let says = |host: &OsdHost| model::help(RowId::Reroll, &host.ctl.edit);
        assert_eq!(says(&host), Some("New palette \u{b7} Left brings the last one back"));
        host.closed();
        host.open(&cfg, View::Cockpit, 1920.0);
        assert_eq!(says(&host), Some("Right rolls a new palette and keeps it"));
    }

    #[test]
    fn the_focus_keeps_its_row_when_the_rows_change_while_the_menu_is_closed() {
        let mut cfg = AppConfig::default();
        let mut host = OsdHost::new(&Tokens::default(), Box::new(ConfigOnlyFit));
        // Left on the Limiter light; then the car is learned, and Relearn comes above that row.
        host.set_revs(gt3(false));
        host.open(&cfg, View::Cockpit, 1920.0);
        assert!(host.focus_row(Tab::Cluster, RowId::LimiterStyle, &cfg));
        host.set_revs(gt3(true));
        host.open(&cfg, View::Cockpit, 1920.0);
        let row = host.ctl.focused_row(&cfg, &ConfigOnlyFit);
        assert_eq!(row, Some(RowId::LimiterStyle));
        let out = press_right(&mut host, &mut cfg, 16);
        assert!(
            out.changed && !out.revs,
            "Right sets the light and forgets nothing: {out:?}"
        );
        assert_eq!(host.revs().car().map(|c| c.learned()), Some(true));

        // Left on Relearn; the next car has nothing to forget. Its menu does not open on the
        // Limiter light, which would flash unasked.
        assert!(host.focus_row(Tab::Cluster, RowId::Relearn, &cfg));
        host.set_revs(gt3(false));
        host.open(&cfg, View::Cockpit, 1920.0);
        let row = host.ctl.focused_row(&cfg, &ConfigOnlyFit);
        assert_eq!(row, Some(RowId::CarShift));
        assert_eq!(host.dyno_show(&cfg), DynoShow::Dwell);
    }

    #[test]
    fn the_limiter_light_row_speaks_of_the_dash_in_the_live_view() {
        // A car's profile can have its own dash, which the live view shows and the row does not.
        const NONE: &str = "For your other clusters; this one stays lit on the limiter";
        const STROBE: &str = "Flashes ten times a second on the limiter";
        let global = AppConfig::default();
        let own = AppConfig {
            cockpit_hud_style: ClusterTheme::AmgMbuxSupersport,
            ..global.clone()
        };
        let mut host = OsdHost::new(&Tokens::default(), Box::new(ConfigOnlyFit));
        host.open(&global, View::Cockpit, 1920.0);
        assert!(host.focus_row(Tab::Cluster, RowId::LimiterStyle, &global));
        for (rows, live, help) in [
            (&global, &own, NONE),
            (&own, &global, STROBE),
            (&global, &global, STROBE),
            (&own, &own, NONE),
        ] {
            host.note_profile(rows, live);
            let mut line = model::Line::new();
            let row = host.ctl.ctx(rows, host.fit());
            assert!(model::help_line(RowId::LimiterStyle, row, &mut line));
            assert_eq!(line.as_str(), help, "the live view shows {:?}", live.cockpit_hud_style);
        }
    }

    #[test]
    fn a_row_the_car_profile_overrides_says_so() {
        let mut host = OsdHost::new(&Tokens::default(), Box::new(ConfigOnlyFit));
        let base = AppConfig::default();
        host.open(&base, View::Cockpit, base.cockpit_anchor_x as f32);
        // The car's profile sets its own blocker opacity and binnacle anchor.
        let car = AppConfig {
            oem_dash_opaque_pct: 95,
            cockpit_anchor_y: 1820,
            ..base.clone()
        };
        let opacity = SCRIM_ROWS
            .iter()
            .position(|r| r.label == "Blocker strength")
            .map(|i| RowId::Scrim(i as u8));
        let opacity = opacity.expect("opacity row");
        assert!(host.focus_row(Tab::Fit, opacity, &base));

        host.note_profile(&base, &car);
        assert_eq!(model::help(opacity, &host.ctl.edit), Some(PROFILE_OVERRIDE_NOTE));
        assert_eq!(
            host.ctl.edit.live_anchor_y,
            Some(1820.0),
            "the default-height marker follows the car"
        );

        // A row the profile leaves alone keeps its own help; no profile, no note.
        assert!(host.focus_row(Tab::Fit, RowId::ClusterScale, &base));
        host.note_profile(&base, &car);
        assert_eq!(model::help(RowId::ClusterScale, &host.ctl.edit), Some("Applies now"));
        assert!(host.focus_row(Tab::Fit, opacity, &base));
        host.note_profile(&base, &base);
        assert_ne!(model::help(opacity, &host.ctl.edit), Some(PROFILE_OVERRIDE_NOTE));
        assert_eq!(host.ctl.edit.live_anchor_y, Some(1835.0));

        // The raised head-up display's default height is on the sightline, on top of the car's
        // own anchor. On the bonnet it sits where every other dash does.
        let hud = |cfg: &AppConfig| AppConfig {
            cockpit_hud_style: ClusterTheme::WindshieldHud,
            bonnet_hud_style: ClusterTheme::WindshieldHud,
            ..cfg.clone()
        };
        host.note_profile(&hud(&base), &hud(&car));
        assert_eq!(host.ctl.edit.live_anchor_y, Some(1580.0));
        host.note_profile(&base, &hud(&base));
        assert_eq!(
            host.ctl.edit.live_anchor_y,
            Some(1595.0),
            "the car's own dash counts, not the edited one"
        );
        host.ctl.edit.view = View::Hood;
        host.note_profile(&hud(&base), &hud(&base));
        assert_eq!(host.ctl.edit.live_anchor_y, Some(1760.0));
        host.ctl.edit.view = View::Cockpit;

        // A toggle the profile flips is caught too.
        let auto = AppConfig {
            camera_patch_auto: true,
            ..base.clone()
        };
        assert!(host.focus(RowId::CameraPatch, &base));
        host.note_profile(&base, &auto);
        assert_eq!(
            model::help(RowId::CameraPatch, &host.ctl.edit),
            Some(PROFILE_OVERRIDE_NOTE)
        );
    }
}

/// The OSD on wgpu's no-op device (no GPU, no lock): it loads, updates and records frames as on
/// a real one.
#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod gates {
    use super::*;
    use crate::fit::ConfigOnlyFit;
    use crate::model::RowId;
    use crate::nav::{LB, RIGHT, VIEW};
    use crate::LiveDynoGenerator;
    use fh6_core::{ColorMode, FH6TelemetryData};
    use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
    use fh6_kit::{FontChoice, Logo, Painter, Palette, SignalSmoother, Signals};
    use std::cell::Cell;
    use std::future::Future;
    use std::path::PathBuf;
    use std::pin::pin;
    use std::rc::Rc;
    use std::task::{Context, Poll, Waker};
    use std::time::Duration;

    const TARGET: (u32, u32) = (3840, 2160);
    const DT: f32 = 1.0 / 60.0;

    fn block_on<F: Future>(f: F) -> F::Output {
        let mut f = pin!(f);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return v;
            }
            std::thread::yield_now();
        }
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    struct NoopKit {
        device: wgpu::Device,
        queue: wgpu::Queue,
        kit: Kit,
        tokens: Tokens,
        target: Offscreen,
    }

    impl NoopKit {
        fn new() -> Self {
            let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
            desc.backends = wgpu::Backends::NOOP;
            desc.backend_options.noop.enable = true;
            let instance = wgpu::Instance::new(desc);
            let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .expect("wgpu no-op adapter (is the `noop` feature on?)");
            let (device, queue) =
                block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("no-op device");
            let tokens = Tokens::load(&repo_root().join("data/design_tokens.json")).expect("tokens");
            let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("kit");
            kit.fonts_mut()
                .load_dir(&repo_root().join("assets/fonts"))
                .expect("fonts");
            kit.bind_font_roles();
            let target = Offscreen::new(&device, TARGET.0, TARGET.1);
            Self {
                device,
                queue,
                kit,
                tokens,
                target,
            }
        }

        /// Renders the recorded frame (the no-op device discards it), which generates the
        /// glyphs the frame missed.
        fn render(&mut self) {
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            self.kit.render(
                &self.device,
                &self.queue,
                &mut encoder,
                self.target.view(),
                OFFSCREEN_FORMAT,
                TARGET,
                1.0,
            );
            self.queue.submit([encoder.finish()]);
            self.kit.frame_submitted();
        }
    }

    /// An assets folder that holds small stand-ins for the files the OSD loads: the code paths
    /// are those of the real files, without decoding a 4096 px studio map in a debug build.
    fn stand_in_assets(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fh6-osd-gates-{}-{name}", std::process::id()));
        let image = RgbaImage {
            width: 4,
            height: 4,
            pixels: vec![128; 64],
        };
        let files = [
            "clusters/liquid_glass/studio_env.png",
            "osd/drive_dash.png",
            "osd/drive_wheel.png",
            "osd/drive_wheel_rim.png",
            "osd/drive_seat.png",
            "osd/drive_seat_rim.png",
        ];
        for file in files {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("temp folder");
            image.save_png(&path).expect("stand-in image");
        }
        dir
    }

    /// Counts what a live revs backend saves.
    #[derive(Debug, Clone, Default)]
    struct Saves(std::sync::Arc<std::sync::atomic::AtomicUsize>);

    impl crate::revs::RevsStore for Saves {
        fn save(&self, _ordinal: i32, _revs: fh6_core::shift_learn::RevOverrides) {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }

        fn relearn(&self, _ordinal: i32) {}
    }

    #[test]
    fn the_live_revs_rows_are_reached_from_the_top_and_save_an_edit() {
        // As the overlay does: a live backend synced to a learned car, the OSD opened, D-pad up
        // from the first row (it wraps to the last) to Revs, and right for Manual.
        let saves = Saves::default();
        let mut host = OsdHost::new(&Tokens::default(), Box::new(ConfigOnlyFit));
        host.set_revs(Box::new(crate::revs::LiveRevs::new(saves.clone())));
        let learned = fh6_core::shift_learn::LearnedRevs {
            car_ordinal: 3781,
            cut_rpm: 9050.0,
            ..Default::default()
        };
        let mut cfg = AppConfig::default();
        let now = RevsNow {
            car_ordinal: 3781,
            car_name: "2023 Porsche 911 GT3 RS",
            engine_max_rpm: 9000.0,
            engine_idle_rpm: 950.0,
            learned: &learned,
            profile: None,
            profiles_enabled: true,
            every_car_pct: None,
        };
        host.sync_revs(&now);
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        host.sync_revs(&now);
        let rows = model::rows(Tab::Cluster, host.ctl.ctx(&cfg, host.fit()));
        let at = |id| rows.as_slice().iter().position(|r| *r == id).expect("the row");
        // The menu opens on the Cluster card; Up past the first row comes round to the last.
        let ups = at(RowId::Cluster) + rows.as_slice().len() - at(RowId::Revs);
        let mut t = 1000;
        for _ in 0..ups {
            press(&mut host, &mut cfg, t, crate::nav::UP, crate::nav::UP);
            press(&mut host, &mut cfg, t + 100, 0, 0);
            host.sync_revs(&now);
            t += 400;
        }
        assert_eq!(host.ctl.focused_row(&cfg, host.fit()), Some(RowId::Revs), "{ups} ups");
        press(&mut host, &mut cfg, t, crate::nav::RIGHT, crate::nav::RIGHT);
        press(&mut host, &mut cfg, t + 100, 0, 0);
        assert_eq!(saves.0.load(std::sync::atomic::Ordering::Relaxed), 1, "Manual saved");
        assert_eq!(host.revs().car().map(|c| c.mode), Some(crate::revs::RevsMode::Manual));
    }

    fn press(host: &mut OsdHost, cfg: &mut AppConfig, t_ms: u64, held: u16, pressed: u16) {
        let input = NavInput {
            held,
            pressed,
            released: 0,
            now: Duration::from_millis(t_ms),
            toggle_mask: cfg.osd_toggle_mask,
            hold_ms: cfg.osd_hold_ms,
        };
        host.step(&input, cfg);
    }

    type State = (&'static str, fn(&mut OsdHost, &mut AppConfig) -> Duration);

    /// One state per kind of row and per mode: what `preview-export --osd` renders.
    const STATES: [State; 10] = [
        ("the carousel", |h, c| {
            assert!(h.focus_row(Tab::Cluster, RowId::Cluster, c));
            Duration::ZERO
        }),
        ("the category row", |h, c| {
            assert!(h.focus_row(Tab::Cluster, RowId::Category, c));
            Duration::ZERO
        }),
        ("a hue slider", |h, c| {
            c.color_mode = ColorMode::Custom;
            assert!(h.focus_row(Tab::Colour, RowId::Hue, c));
            Duration::ZERO
        }),
        ("the font stepper", |h, c| {
            assert!(h.focus_row(Tab::Type, RowId::Font, c));
            Duration::ZERO
        }),
        ("the cockpit FOV and the driving position", |h, c| {
            assert!(h.focus(RowId::FovCockpit, c));
            Duration::ZERO
        }),
        ("the seat height", |h, c| {
            c.driver_seat_height_m = 0.020;
            assert!(h.focus(RowId::SeatHeight, c));
            Duration::ZERO
        }),
        ("the cluster height and its default line", |h, c| {
            c.cockpit_height_offset_px = 64.0;
            assert!(h.focus_row(Tab::Fit, RowId::ClusterHeight, c));
            Duration::ZERO
        }),
        ("a dash-blocker row", |h, c| {
            assert!(h.focus_row(Tab::Fit, RowId::Scrim(1), c));
            Duration::ZERO
        }),
        ("the keyboard", |h, c| {
            assert!(h.focus_row(Tab::Type, RowId::CustomName, c));
            h.ctl.start_keyboard(c);
            press(h, c, 0, 0, LB);
            press(h, c, 20, RIGHT, RIGHT);
            Duration::from_millis(100)
        }),
        ("the remapper mid-capture", |h, c| {
            assert!(h.focus_row(Tab::Controls, RowId::OsdButton, c));
            h.ctl.start_remap(Duration::ZERO);
            press(h, c, 0, VIEW | 0x0040, VIEW | 0x0040);
            press(h, c, 600, VIEW | 0x0040, 0);
            Duration::from_millis(600)
        }),
    ];

    /// Frames before the measured ones: the scene's buffers reach their size, the thumbnail
    /// clusters exist, every glyph is in the atlas and the springs have moved.
    const WARM_FRAMES: u32 = 40;
    const MEASURED_FRAMES: u32 = 8;

    /// Heap allocations of the OSD's own share of a warm frame, at their worst over
    /// [`MEASURED_FRAMES`]: `prepare`, `update`, the pools, and `draw` into a begun frame.
    fn warm_allocations(nk: &mut NoopKit, assets: Option<&Path>, state: &State) -> u64 {
        let mut cfg = AppConfig::default();
        let mut host = OsdHost::new(&nk.tokens, Box::new(ConfigOnlyFit));
        host.set_fonts(nk.kit.fonts().families());
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        let now = (state.1)(&mut host, &mut cfg);
        let view = host.edit_view();
        let frame = Frame::new(TARGET);
        let base = placement::layout(cfg.theme(view.fit_view()), &cfg, &nk.tokens, view, TARGET);
        let palette = Palette::family(&nk.tokens, "liquidGlass");
        nk.kit.set_palette(palette);
        let logo = Logo::default();
        let fonts = nk.kit.font_choice(None);
        let mut smoother = SignalSmoother::new();
        let mut dyno = LiveDynoGenerator::new();
        let mut worst = 0;
        for i in 0..WARM_FRAMES + MEASURED_FRAMES {
            let data = dyno.tick(DT);
            let signals = smoother.update(&data, &cfg, &nk.tokens, DT);
            let input = FrameInput {
                telemetry: &data,
                signals: &signals,
                dt: DT,
                t: i as f32 * DT,
                config: &cfg,
                palette: &palette,
                tokens: &nk.tokens,
                fonts,
                logo: &logo,
                view,
                limiter_style: cfg.limiter_style,
                reduced_flash: cfg.limiter_style.reduced_flash(),
            };
            let info = allocation_counter::measure(|| {
                host.prepare(&mut nk.kit, &nk.device, &nk.queue, assets, &cfg);
                host.update(&input, &mut nk.kit, frame, &cfg);
                let layout = host.live_layout(&base, frame);
                std::hint::black_box(host.pools(&layout, frame, &cfg, None).as_slice());
                let mut p = nk.kit.begin_frame(&layout);
                draw::live_backing(&mut p, None);
                host.draw(&mut p, &layout, &cfg, frame, now, "Live", LiveStatus::Dyno);
            });
            if i >= WARM_FRAMES {
                worst = worst.max(info.count_total);
            }
            nk.render();
        }
        assert_eq!(
            nk.kit.scene().dropped(),
            0,
            "{}: the frame fits the kit's limits",
            state.0
        );
        assert_eq!(
            nk.kit.scene().missing_glyph_count(),
            0,
            "{}: every glyph is ready",
            state.0
        );
        worst
    }

    #[test]
    fn a_warm_osd_frame_allocates_nothing() {
        let mut nk = NoopKit::new();
        let dir = stand_in_assets("frames");
        let mut failures = Vec::new();
        // With the rendered layers and the studio map, and with neither (the line drawing and
        // the kit's analytic studio).
        for assets in [Some(dir.as_path()), None] {
            for state in &STATES {
                let count = warm_allocations(&mut nk, assets, state);
                if count > 0 {
                    let with = if assets.is_some() { "with" } else { "without" };
                    failures.push(format!("{} ({with} assets): {count} allocations", state.0));
                }
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(failures.is_empty(), "allocating OSD frames:\n{}", failures.join("\n"));
    }

    /// The gate above is only as good as the counter: it must see an allocation on this thread.
    #[test]
    fn the_allocation_counter_sees_allocations() {
        let info = allocation_counter::measure(|| {
            std::hint::black_box(vec![0u8; 64]);
        });
        assert!(info.count_total >= 1, "allocation-counter is not the global allocator");
    }

    #[test]
    fn the_limiter_light_row_keeps_its_colour_on_the_limiter() {
        // Lead · Design, 2026-12-22: red under a menu row reads as a warning, and this row holds
        // the dash on its limiter for as long as it has focus.
        let mut nk = NoopKit::new();
        let cfg = AppConfig::default();
        let mut host = OsdHost::new(&nk.tokens, Box::new(ConfigOnlyFit));
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        let data = FH6TelemetryData {
            engine_max_rpm: 9000.0,
            engine_idle_rpm: 950.0,
            current_engine_rpm: 9000.0,
            gear: 3,
            ..Default::default()
        };
        let signals = SignalSmoother::new().update(&data, &cfg, &nk.tokens, DT);
        let palette = Palette::family(&nk.tokens, "liquidGlass");
        let logo = Logo::default();
        let input = FrameInput {
            telemetry: &data,
            signals: &signals,
            dt: DT,
            t: 0.0,
            config: &cfg,
            palette: &palette,
            tokens: &nk.tokens,
            fonts: nk.kit.font_choice(None),
            logo: &logo,
            view: View::Cockpit,
            limiter_style: cfg.limiter_style,
            reduced_flash: cfg.limiter_style.reduced_flash(),
        };
        for (row, colour) in [(RowId::ShiftPoint, 1.0), (RowId::LimiterStyle, 0.0)] {
            assert!(host.focus_row(Tab::Cluster, row, &cfg));
            for _ in 0..120 {
                host.update(&input, &mut nk.kit, Frame::new(TARGET), &cfg);
            }
            let (tint, light) = (host.anim.shift_tint.value(), host.anim.breath.value());
            assert!((tint - colour).abs() < 0.01, "{row:?}: {tint} of the shift colour");
            assert!(light > 0.95, "{row:?}: lit by the revs: {light}");
        }
    }

    /// The menu on its Cluster card, with a kit that loads beside the frames.
    struct OnTheCard {
        nk: NoopKit,
        host: OsdHost,
        cfg: AppConfig,
        chosen: ClusterTheme,
        assets: Option<PathBuf>,
        data: FH6TelemetryData,
        signals: Signals,
        palette: Palette,
        logo: Logo,
        fonts: FontChoice,
        since: std::time::Instant,
    }

    impl OnTheCard {
        fn new(chosen: ClusterTheme, assets: Option<PathBuf>) -> Self {
            let mut nk = NoopKit::new();
            nk.kit.load_in_background(&nk.device, &nk.queue);
            let mut cfg = AppConfig::default();
            let mut host = OsdHost::new(&nk.tokens, Box::new(ConfigOnlyFit));
            host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
            model::set_theme_for_view(&mut cfg, View::Cockpit, chosen);
            assert!(host.focus_row(Tab::Cluster, RowId::Cluster, &cfg));
            let data = LiveDynoGenerator::new().tick(DT);
            Self {
                signals: SignalSmoother::new().update(&data, &cfg, &nk.tokens, DT),
                palette: Palette::family(&nk.tokens, "liquidGlass"),
                logo: Logo::default(),
                fonts: nk.kit.font_choice(None),
                since: std::time::Instant::now(),
                nk,
                host,
                cfg,
                chosen,
                assets,
                data,
            }
        }

        /// A frame of the menu, in which nothing comes in.
        fn frame(&mut self) {
            let (nk, assets) = (&mut self.nk, self.assets.as_deref());
            self.host.prepare(&mut nk.kit, &nk.device, &nk.queue, assets, &self.cfg);
            let input = FrameInput {
                telemetry: &self.data,
                signals: &self.signals,
                dt: DT,
                t: 0.0,
                config: &self.cfg,
                palette: &self.palette,
                tokens: &nk.tokens,
                fonts: self.fonts,
                logo: &self.logo,
                view: View::Cockpit,
                limiter_style: self.cfg.limiter_style,
                reduced_flash: self.cfg.limiter_style.reduced_flash(),
            };
            self.host.update(&input, &mut nk.kit, Frame::new(TARGET), &self.cfg);
        }

        /// What the next frame takes in.
        fn arrive(&mut self) {
            assert!(self.since.elapsed().as_secs() < 60, "a dash never got complete");
            self.nk.kit.arrive(&self.nk.device, &self.nk.queue, f64::MAX);
        }

        /// The chosen dash, once it is built.
        fn first(&mut self) -> Option<&mut Small> {
            self.host.thumbs.iter_mut().find(|small| small.theme == self.chosen)
        }

        /// Frames until the chosen dash has all it shows.
        fn until_the_first_is_ready(&mut self) {
            while self.first().is_none_or(|small| !small.ready) {
                self.arrive();
                self.frame();
            }
        }

        /// What a frame of the menu draws.
        fn drawn(&mut self) -> usize {
            let frame = Frame::new(TARGET);
            let theme = model::theme_for_view(&self.cfg, View::Cockpit);
            let base = placement::layout(theme, &self.cfg, &self.nk.tokens, View::Cockpit, TARGET);
            let layout = self.host.live_layout(&base, frame);
            let mut p = self.nk.kit.begin_frame(&layout);
            self.host.draw(
                &mut p,
                &layout,
                &self.cfg,
                frame,
                Duration::ZERO,
                "Live",
                LiveStatus::Dyno,
            );
            self.nk.kit.scene().instance_count()
        }
    }

    /// What a dash needs for the first time comes in beside the frames, and the dashes beside it ask
    /// for nothing before the chosen one is complete.
    #[test]
    fn the_chosen_small_dash_comes_first() {
        let mut card = OnTheCard::new(ClusterTheme::AmgMbuxSupersport, Some(repo_root().join("assets")));
        let mut waited = 0;
        while card.host.thumbs.len() < THUMBS || card.host.thumbs.iter().any(|small| !small.ready) {
            card.frame();
            let built = card.host.thumbs.len();
            if let Some(first) = card.first() {
                waited += u32::from(!first.ready);
                assert!(first.ready || built == 1, "another dash asks for its files first");
            }
            card.arrive();
        }
        assert!(waited > 0, "its files were loaded while the frame waited");
    }

    /// Something is nearly always on its way while the driver steps through the list: the live view's
    /// dash, a face of the Font row. The dashes beside the chosen one wait for that one alone.
    #[test]
    fn the_dashes_beside_the_chosen_one_wait_for_nothing_else() {
        let mut card = OnTheCard::new(ClusterTheme::BoschDdu, None);
        card.until_the_first_is_ready();
        let face = card.nk.kit.fonts().find("Orbitron", 600, false).expect("in the pack");
        card.nk.kit.fonts_mut().ensure_preloaded(face);
        // From here on no frame takes anything in.
        assert!(card.nk.kit.is_loading());
        for _ in 0..THUMBS {
            card.frame();
        }
        assert_eq!(card.host.thumbs.len(), THUMBS);
    }

    /// A PNG that says it is 1 x 1, and whose one row is damaged.
    const BROKEN_PNG: [u8; 49] = [
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, // the signature
        0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0, 0x3a, 0x7e, 0x9b, 0x55, //
        0, 0, 0, 4, b'I', b'D', b'A', b'T', 0, 0, 0, 0, 0xea, 0x23, 0xe7, 0x07,
    ];

    #[test]
    fn a_small_dash_whose_picture_cannot_be_read_is_built_again_without_it() {
        // BoschDdu draws its housing from its own shapes when the render did not load.
        let dir = std::env::temp_dir().join(format!("fh6-osd-broken-{}", std::process::id()));
        let housing = dir.join("clusters/bosch_ddu/housing_0.png");
        std::fs::create_dir_all(housing.parent().expect("a folder")).expect("temp folder");
        std::fs::write(&housing, BROKEN_PNG).expect("a broken picture");
        let mut card = OnTheCard::new(ClusterTheme::BoschDdu, Some(dir.clone()));
        card.until_the_first_is_ready();
        let _ = std::fs::remove_dir_all(&dir);
        let whole = card.first().is_some_and(|small| !small.awaited.has_failed());
        assert!(whole, "it shows with a hole where its housing is");
    }

    /// Such a file has a whole header, so the menu gets its picture and learns only later that nothing
    /// comes: its glass mirrored a hole until the app was started again.
    #[test]
    fn the_menu_does_without_a_picture_of_its_own_that_cannot_be_read() {
        let dir = stand_in_assets("damaged");
        for file in ["clusters/liquid_glass/studio_env.png", "osd/drive_seat.png"] {
            std::fs::write(dir.join(file), BROKEN_PNG).expect("a broken picture");
        }
        let mut card = OnTheCard::new(ClusterTheme::BoschDdu, Some(dir.clone()));
        card.frame();
        let has = |card: &OnTheCard| (card.host.env.is_some(), card.host.drive.is_some());
        assert_eq!(has(&card), (true, true), "nobody knows yet");
        while card.nk.kit.is_loading() {
            card.arrive();
            card.frame();
        }
        card.frame();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(has(&card), (false, false), "the studio and the driving position");
        assert!(card.host.loaded, "and they are not looked for in every frame");
    }

    /// Adds up the seconds of its frames.
    struct Timed(Rc<Cell<f32>>);

    impl Cluster for Timed {
        fn update(&mut self, input: &FrameInput<'_>) {
            self.0.set(self.0.get() + input.dt);
        }

        fn draw(&self, _: &mut Painter<'_>, _: &Layout) {}
    }

    /// Glass that grows in had done so before its card was filled.
    #[test]
    fn the_time_of_a_small_dash_begins_when_it_shows() {
        let mut card = OnTheCard::new(ClusterTheme::BoschDdu, None);
        while card.first().is_none() {
            card.frame();
        }
        let time = Rc::new(Cell::new(0.0));
        card.first().expect("built").cluster = Box::new(Timed(Rc::clone(&time)));
        for _ in 0..20 {
            card.frame();
        }
        assert!(card.first().is_some_and(|small| !small.ready), "nothing came in");
        assert_eq!(time.get(), 0.0, "nobody saw it");
        card.first().expect("built").ready = true;
        card.frame();
        assert_eq!(time.get(), DT);
    }

    /// The driver steps through the Font row, the atlas makes room, and what is not drawn loses its
    /// letters: back on the Cluster card its dashes showed without them.
    #[test]
    fn a_small_dash_that_lost_its_letters_waits_for_them_again() {
        let mut card = OnTheCard::new(ClusterTheme::BoschDdu, None);
        card.until_the_first_is_ready();
        card.frame();
        assert!(card.first().is_some_and(|small| small.ready));
        card.nk.kit.fonts_mut().forget_glyphs();
        card.frame();
        assert!(card.first().is_some_and(|small| !small.ready), "it shows without them");
        card.until_the_first_is_ready();
    }

    #[test]
    fn the_card_of_a_dash_stays_empty_until_the_dash_is_complete() {
        let mut card = OnTheCard::new(ClusterTheme::BoschDdu, None);
        for _ in 0..40 {
            card.frame();
        }
        assert!(
            card.first().is_some_and(|small| !small.ready),
            "built, and its letters have not come in"
        );
        card.until_the_first_is_ready();
        let whole = card.drawn();
        card.first().expect("built").ready = false;
        let empty = card.drawn();
        assert!(whole > empty + 50, "{whole} of {empty}: the small dash itself");
    }

    #[test]
    fn the_menu_stands_before_it_builds_the_dashes_of_its_card() {
        // It opens on the Cluster card. A dash seen for the first time takes 0.2 to 1.2 s to load,
        // and a menu that stops half faded in looks like one that did not open.
        let mut nk = NoopKit::new();
        let cfg = AppConfig::default();
        let mut host = OsdHost::new(&nk.tokens, Box::new(ConfigOnlyFit));
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        let palette = Palette::family(&nk.tokens, "liquidGlass");
        let logo = Logo::default();
        let fonts = nk.kit.font_choice(None);
        let data = LiveDynoGenerator::new().tick(DT);
        let signals = SignalSmoother::new().update(&data, &cfg, &nk.tokens, DT);
        let input = FrameInput {
            telemetry: &data,
            signals: &signals,
            dt: DT,
            t: 0.0,
            config: &cfg,
            palette: &palette,
            tokens: &nk.tokens,
            fonts,
            logo: &logo,
            view: View::Cockpit,
            limiter_style: cfg.limiter_style,
            reduced_flash: cfg.limiter_style.reduced_flash(),
        };
        let mut open_at_each = Vec::new();
        for _ in 0..30 {
            let had = host.thumbs.len();
            host.prepare(&mut nk.kit, &nk.device, &nk.queue, None, &cfg);
            if host.thumbs.len() > had {
                open_at_each.push(host.anim.open.progress());
            }
            host.update(&input, &mut nk.kit, Frame::new(TARGET), &cfg);
        }
        assert_eq!(open_at_each, [1.0; THUMBS]);
    }

    #[test]
    fn a_menu_finds_the_dashes_that_were_built_while_it_was_closed() {
        let mut nk = NoopKit::new();
        let cfg = AppConfig::default();
        let mut host = OsdHost::new(&nk.tokens, Box::new(ConfigOnlyFit));
        // One at a time: the dash itself may have to come up in between.
        let mut calls = 0;
        while host.warm(&mut nk.kit, &nk.device, &nk.queue, None, &cfg, View::Cockpit) {
            calls += 1;
            assert_eq!(host.thumbs.len(), calls);
        }
        assert_eq!(calls, THUMBS);
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        while host.prepare(&mut nk.kit, &nk.device, &nk.queue, None, &cfg) {}
        assert!(host.order.iter().all(Option::is_some), "the card shows them");
        assert_eq!(host.thumbs.len(), THUMBS, "none was missing");
    }

    #[test]
    fn a_step_on_the_cluster_card_shows_its_name_before_a_dash_is_built() {
        // Lead · Design, 2026-12-22: a dash that comes late shows its name and count at once. The
        // card draws both itself, so the frame of a step builds nothing; the live view then has
        // the next frame, and each picture that is missing has one of its own.
        let mut nk = NoopKit::new();
        let mut cfg = AppConfig::default();
        let mut host = OsdHost::new(&nk.tokens, Box::new(ConfigOnlyFit));
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        assert!(host.focus_row(Tab::Cluster, RowId::Cluster, &cfg));
        // The dashes each of the next `frames` frames builds, and whether the last one leaves some.
        let mut frames = |host: &mut OsdHost, cfg: &AppConfig, frames: usize| {
            let mut built = Vec::new();
            let mut more = true;
            for _ in 0..frames {
                let had: Vec<ClusterTheme> = host.thumbs.iter().map(|small| small.theme).collect();
                more = host.prepare(&mut nk.kit, &nk.device, &nk.queue, None, cfg);
                let new = host.thumbs.iter().map(|small| small.theme).filter(|t| !had.contains(t));
                built.push(new.collect::<Vec<_>>());
            }
            (built, more)
        };
        let dash = |cfg: &AppConfig, step| model::theme_step(model::theme_for_view(cfg, View::Cockpit), step);

        // The row takes the focus: the names, then the chosen dash with the live view's, then
        // the ones beside it.
        let (built, more) = frames(&mut host, &cfg, 5);
        assert_eq!(
            built,
            [
                vec![],
                vec![dash(&cfg, 0)],
                vec![dash(&cfg, 1)],
                vec![dash(&cfg, -1)],
                vec![]
            ]
        );
        assert!(!more, "all there");

        // One step to the right: the chosen dash's picture is there, only the next one is new.
        let mut t = 1000;
        press(&mut host, &mut cfg, t, RIGHT, RIGHT);
        press(&mut host, &mut cfg, t + 50, 0, 0);
        let (built, more) = frames(&mut host, &cfg, 4);
        assert_eq!(built, [vec![], vec![], vec![dash(&cfg, 1)], vec![]]);
        assert!(!more, "all there");

        // Steps that come faster than that show their names and build nothing.
        for _ in 0..3 {
            t += 1000;
            press(&mut host, &mut cfg, t, RIGHT, RIGHT);
            press(&mut host, &mut cfg, t + 50, 0, 0);
            assert_eq!(frames(&mut host, &cfg, 1), (vec![vec![]], true));
        }
        // Then the chosen dash comes first.
        let (built, _) = frames(&mut host, &cfg, 1);
        assert_eq!(built, [vec![dash(&cfg, 0)]]);
    }

    #[test]
    fn a_new_kit_gets_its_own_assets_and_thumbnails() {
        let dir = stand_in_assets("device");
        let assets = Some(dir.as_path());
        let cfg = AppConfig::default();
        let mut old = NoopKit::new();
        let mut host = OsdHost::new(&old.tokens, Box::new(ConfigOnlyFit));
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        assert!(host.focus_row(Tab::Cluster, RowId::Cluster, &cfg));

        // At start-up, before the OSD has ever opened.
        host.load_assets(&mut old.kit, &old.device, &old.queue, assets);
        let loaded = (host.env, host.drive);
        assert!(loaded.0.is_some() && loaded.1.is_some(), "the stand-in files load");
        // `prepare` finds them loaded and reads nothing again; it builds the Cluster card: the
        // selected dash and its neighbours (fewer while fewer than three dashes have shipped).
        let shown = fh6_clusters::catalog::shipped().len().clamp(1, THUMBS);
        while host.prepare(&mut old.kit, &old.device, &old.queue, assets, &cfg) {}
        assert_eq!((host.env, host.drive), loaded);
        assert_eq!(host.thumbs.len(), shown);

        // The device is lost: nothing made for the old kit is kept.
        host.device_changed();
        assert!(host.env.is_none() && host.drive.is_none() && !host.loaded);
        assert!(host.thumbs.is_empty() && host.order == [None; THUMBS]);

        // The new kit gets its own images and its own carousel.
        let mut new = NoopKit::new();
        while host.prepare(&mut new.kit, &new.device, &new.queue, assets, &cfg) {}
        let env = host.env.expect("the studio loads into the new kit");
        let drive = host.drive.expect("the layers load into the new kit");
        for image in [
            env,
            drive.dash,
            drive.wheel,
            drive.wheel_rim,
            drive.seat,
            drive.seat_rim,
        ] {
            assert_eq!(new.kit.images().size(image), Some((4, 4)));
        }
        assert_eq!(host.thumbs.len(), shown);

        // Without an assets folder nothing loads, and nothing is looked for again each frame.
        host.device_changed();
        host.load_assets(&mut new.kit, &new.device, &new.queue, None);
        assert!(host.loaded && host.env.is_none() && host.drive.is_none());

        // Only the focused Cluster row shows its card: with another row focused no thumbnail is
        // made, and the card's three come when the row takes focus.
        assert!(host.focus_row(Tab::Cluster, RowId::Category, &cfg));
        assert!(!host.prepare(&mut new.kit, &new.device, &new.queue, None, &cfg));
        assert!(host.thumbs.is_empty() && host.order == [None; THUMBS]);
        assert!(host.focus_row(Tab::Cluster, RowId::Cluster, &cfg));
        while host.prepare(&mut new.kit, &new.device, &new.queue, None, &cfg) {}
        assert_eq!(host.thumbs.len(), shown);
        let selected = model::theme_for_view(&cfg, View::Cockpit);
        assert_eq!(
            host.order,
            [-1, 0, 1].map(|d| Some(model::theme_step(selected, d))),
            "the previous, the selected and the next shipped dash"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
