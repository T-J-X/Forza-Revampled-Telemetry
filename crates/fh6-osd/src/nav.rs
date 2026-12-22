//! The OSD's input state machine: browse rows, type a name, or capture a new OSD button.
//!
//! Input is the controller's held buttons plus the press and release edges latched since the
//! last frame, so a tap shorter than a frame still registers and every input shows on the next
//! frame. A, B, X and Y are stripped before anything looks at the buttons.
//!
//! - D-pad up/down moves the focus (wraps on a press, stops at the ends while held); left/right
//!   adjusts. Held directions repeat after 280 ms, every 65 ms, then every 25 ms after 900 ms;
//!   sliders also take bigger steps the longer they are held (×4 after 1.2 s, ×10 after 2.5 s).
//! - LB / RB switch tabs.
//! - View or Menu goes back (closes the OSD). A button that is part of the OSD toggle acts on
//!   release when it was held for less than the hold time, so holding it still closes the OSD
//!   through the hold toggle and never does both.
use crate::fit::CockpitFit;
use crate::keyboard::{KeyOutcome, Keyboard};
use crate::model::{self, Ctx, EditState, RowId, RowKind, RowList, Tab};
use crate::remap::{RemapCapture, RemapOutcome};
use crate::revs::RevsBackend;
use fh6_core::config::MASK_MANUAL_LOCK;
use fh6_core::AppConfig;
use fh6_kit::View;
use std::time::Duration;

/// D-pad up.
pub const UP: u16 = 0x0001;
/// D-pad down.
pub const DOWN: u16 = 0x0002;
/// D-pad left.
pub const LEFT: u16 = 0x0004;
/// D-pad right.
pub const RIGHT: u16 = 0x0008;
/// Menu / Start.
pub const MENU: u16 = 0x0010;
/// View / Back.
pub const VIEW: u16 = 0x0020;
/// Left bumper.
pub const LB: u16 = 0x0100;
/// Right bumper.
pub const RB: u16 = 0x0200;
const DPAD: u16 = UP | DOWN | LEFT | RIGHT;

/// First repeat after this long.
pub const REPEAT_DELAY: Duration = Duration::from_millis(280);
/// Repeat interval until [`REPEAT_FAST_AFTER`].
pub const REPEAT_SLOW: Duration = Duration::from_millis(65);
/// Repeat interval after [`REPEAT_FAST_AFTER`].
pub const REPEAT_FAST: Duration = Duration::from_millis(25);
/// When repeats speed up.
pub const REPEAT_FAST_AFTER: Duration = Duration::from_millis(900);

/// One frame of controller input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NavInput {
    /// Buttons held now.
    pub held: u16,
    /// Buttons pressed since the last frame.
    pub pressed: u16,
    /// Buttons released since the last frame.
    pub released: u16,
    /// Monotonic time.
    pub now: Duration,
    /// The OSD toggle mask (`OsdToggleMask`).
    pub toggle_mask: u16,
    /// The OSD hold time (`OsdHoldMs`).
    pub hold_ms: u32,
}

/// What a frame of input did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NavOutput {
    /// The working config changed (save it, swap the live config).
    pub changed: bool,
    /// Close the OSD.
    pub close: bool,
    /// Suspend the OSD hold toggle (typing, capturing, or waiting for buttons to lift).
    pub settings_focus: bool,
    /// Anything visible changed (focus, tab, mode).
    pub moved: bool,
    /// The current car's revs changed (the revs backend saves them, not `config.json`).
    pub revs: bool,
}

/// What the D-pad did this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fire {
    /// The direction bit, or 0.
    pub dir: u16,
    /// Steps to apply (0 when nothing fired).
    pub count: u32,
    /// True for the press itself (not a repeat).
    pub first: bool,
    /// How long the direction has been held.
    pub held_for: Duration,
}

/// Hold-to-repeat for the D-pad, with acceleration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Repeater {
    dir: u16,
    since: Duration,
    next: Duration,
}

impl Repeater {
    /// Feeds one frame; returns what fired.
    pub fn update(&mut self, held: u16, pressed: u16, now: Duration) -> Fire {
        let fresh = pressed & DPAD;
        if fresh != 0 {
            let dir = [UP, DOWN, LEFT, RIGHT]
                .into_iter()
                .find(|b| fresh & b != 0)
                .unwrap_or(0);
            self.dir = dir;
            self.since = now;
            self.next = now + REPEAT_DELAY;
            if held & dir == 0 {
                // Pressed and released within one frame: one step, no repeat.
                self.dir = 0;
            }
            return Fire {
                dir,
                count: 1,
                first: true,
                held_for: Duration::ZERO,
            };
        }
        if self.dir == 0 || held & self.dir == 0 {
            self.dir = 0;
            return Fire::default();
        }
        let mut count = 0;
        while now >= self.next && count < 6 {
            count += 1;
            let step = if self.next.saturating_sub(self.since) < REPEAT_FAST_AFTER {
                REPEAT_SLOW
            } else {
                REPEAT_FAST
            };
            self.next += step;
        }
        if now >= self.next {
            // Far behind (a stalled frame): drop the backlog instead of jumping.
            self.next = now + REPEAT_FAST;
        }
        Fire {
            dir: self.dir,
            count,
            first: false,
            held_for: now.saturating_sub(self.since),
        }
    }
}

/// Slider step multiplier for a direction held for `held_for`.
#[must_use]
pub fn accel(held_for: Duration) -> i32 {
    match held_for.as_millis() {
        0..=1199 => 1,
        1200..=2499 => 4,
        _ => 10,
    }
}

/// The controller's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Moving between rows and adjusting them.
    #[default]
    Browse,
    /// The on-screen keyboard (custom name).
    Keyboard,
    /// Capturing a new OSD button.
    Remap,
}

/// A short message shown in the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Notice {
    /// The text.
    pub text: &'static str,
    /// Shown until.
    pub until: Duration,
}

/// How long notices stay up.
pub const NOTICE_TIME: Duration = Duration::from_millis(2200);

/// Which row of a tab has focus: the row itself, which keeps the focus when others come or go,
/// and its place in the list.
#[derive(Debug, Clone, Copy, Default)]
struct Focus {
    at: usize,
    row: Option<RowId>,
}

impl Focus {
    fn on(rows: &RowList, at: usize) -> Self {
        Self { at, row: rows.get(at) }
    }

    /// Its place in `rows`. Where its row is gone it keeps the place, but Relearn hands it to the
    /// car's Shift point: a second press on Right would turn the car's shift lights off on the row
    /// above, and make the dash flash on the one below.
    fn place(self, rows: &RowList) -> usize {
        let find = |row| rows.as_slice().iter().position(|r| *r == row);
        let gone = |row| find(RowId::CarShift).filter(|_| row == RowId::Relearn);
        let at = self.row.and_then(|row| find(row).or_else(|| gone(row)));
        at.unwrap_or(self.at).min(rows.len().saturating_sub(1))
    }

    /// Settles on the row it has in `rows`.
    fn follow(&mut self, rows: &RowList) {
        *self = Self::on(rows, self.place(rows));
    }
}

/// The OSD's navigation and editing state.
#[derive(Debug, Clone)]
pub struct OsdController {
    tab: Tab,
    focus: [Focus; 5],
    mode: Mode,
    /// Edit state shared with the rows.
    pub edit: EditState,
    keyboard: Keyboard,
    remap: RemapCapture,
    repeater: Repeater,
    back_down: [Option<Duration>; 2],
    release_guard: bool,
    notice: Option<Notice>,
}

impl Default for OsdController {
    fn default() -> Self {
        Self::new()
    }
}

impl OsdController {
    /// A controller on the first tab.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tab: Tab::Cluster,
            focus: [Focus::default(); 5],
            mode: Mode::Browse,
            edit: EditState::default(),
            keyboard: Keyboard::default(),
            remap: RemapCapture::default(),
            repeater: Repeater::default(),
            back_down: [None; 2],
            release_guard: false,
            notice: None,
        }
    }

    /// Called when the OSD opens: back to browsing, edits the view the camera is in. The tab
    /// and focus are kept from last time.
    pub fn open(&mut self, cfg: &AppConfig, view: View) {
        self.mode = Mode::Browse;
        self.edit.view = view;
        self.edit.load_colours(cfg);
        self.repeater = Repeater::default();
        self.back_down = [None; 2];
        self.release_guard = false;
        self.notice = None;
    }

    /// The active tab.
    #[must_use]
    pub fn tab(&self) -> Tab {
        self.tab
    }

    /// Jumps to a tab (previews, tests).
    pub fn set_tab(&mut self, tab: Tab) {
        self.tab = tab;
    }

    /// The focused row's index in `rows`, the active tab's rows now.
    #[must_use]
    pub fn focus_index(&self, rows: &RowList) -> usize {
        self.focus[self.tab.index()].place(rows)
    }

    /// Jumps to `tab` and focuses `row` there (previews, tests). Returns false, focusing the
    /// first row, when the tab does not show that row with this config.
    pub fn focus_row(&mut self, tab: Tab, row: RowId, cfg: &AppConfig, fit: &dyn CockpitFit) -> bool {
        self.tab = tab;
        let rows = model::rows(tab, self.ctx(cfg, fit));
        let found = rows.as_slice().iter().position(|r| *r == row);
        self.focus[tab.index()] = Focus::on(&rows, found.unwrap_or(0));
        found.is_some()
    }

    /// The focused row.
    #[must_use]
    pub fn focused_row(&self, cfg: &AppConfig, fit: &dyn CockpitFit) -> Option<RowId> {
        let rows = model::rows(self.tab, self.ctx(cfg, fit));
        rows.get(self.focus_index(&rows))
    }

    /// The mode.
    #[must_use]
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The keyboard (meaningful in [`Mode::Keyboard`]).
    #[must_use]
    pub fn keyboard(&self) -> &Keyboard {
        &self.keyboard
    }

    /// The capture (meaningful in [`Mode::Remap`]).
    #[must_use]
    pub fn remap(&self) -> &RemapCapture {
        &self.remap
    }

    /// The current notice, if one is showing at `now`.
    #[must_use]
    pub fn notice(&self, now: Duration) -> Option<&'static str> {
        self.notice.filter(|n| now < n.until).map(|n| n.text)
    }

    /// Opens the keyboard on `cfg`'s name (previews, tests).
    pub fn start_keyboard(&mut self, cfg: &AppConfig) {
        self.keyboard.open(&cfg.custom_driver_name);
        self.mode = Mode::Keyboard;
    }

    /// Starts a capture at `now` (previews, tests).
    pub fn start_remap(&mut self, now: Duration) {
        self.remap = RemapCapture::start(now);
        self.mode = Mode::Remap;
    }

    /// The row context for `cfg`.
    #[must_use]
    pub fn ctx<'a>(&'a self, cfg: &'a AppConfig, fit: &'a dyn CockpitFit) -> Ctx<'a> {
        Ctx {
            cfg,
            edit: &self.edit,
            fit,
        }
    }

    fn say(&mut self, text: &'static str, now: Duration) {
        self.notice = Some(Notice {
            text,
            until: now + NOTICE_TIME,
        });
    }

    /// Feeds one frame of input. `cfg` is the working config; edits land in it directly. The
    /// current car's rows edit through `revs`.
    pub fn step(
        &mut self,
        input: &NavInput,
        cfg: &mut AppConfig,
        fit: &mut dyn CockpitFit,
        revs: &mut dyn RevsBackend,
    ) -> NavOutput {
        let held = input.held & !MASK_MANUAL_LOCK;
        let pressed = input.pressed & !MASK_MANUAL_LOCK;
        let released = input.released & !MASK_MANUAL_LOCK;
        let now = input.now;
        let mut out = NavOutput::default();
        match self.mode {
            Mode::Browse => self.browse(input, held, pressed, released, cfg, fit, revs, &mut out),
            Mode::Keyboard => self.type_name(held, pressed, now, cfg, &mut out),
            Mode::Remap => match self.remap.update(held, now) {
                RemapOutcome::Pending => {}
                RemapOutcome::Committed(mask) => {
                    cfg.osd_toggle_mask = mask;
                    self.mode = Mode::Browse;
                    self.release_guard = true;
                    self.say("OSD button saved", now);
                    out.changed = true;
                    out.moved = true;
                }
                RemapOutcome::Cancelled => {
                    self.mode = Mode::Browse;
                    self.release_guard = true;
                    self.say("No change: the OSD button is as it was", now);
                    out.moved = true;
                }
                RemapOutcome::TimedOut => {
                    self.mode = Mode::Browse;
                    self.release_guard = true;
                    self.say("No change: time ran out", now);
                    out.moved = true;
                }
            },
        }
        if self.release_guard && held & !DPAD == 0 {
            self.release_guard = false;
        }
        out.settings_focus = self.mode != Mode::Browse || self.release_guard;
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn browse(
        &mut self,
        input: &NavInput,
        held: u16,
        pressed: u16,
        released: u16,
        cfg: &mut AppConfig,
        fit: &mut dyn CockpitFit,
        revs: &mut dyn RevsBackend,
        out: &mut NavOutput,
    ) {
        let now = input.now;
        if pressed & LB != 0 {
            self.tab = self.tab.step(-1);
            out.moved = true;
        }
        if pressed & RB != 0 {
            self.tab = self.tab.step(1);
            out.moved = true;
        }
        for (i, bit) in [VIEW, MENU].into_iter().enumerate() {
            let in_toggle = input.toggle_mask & bit != 0;
            if pressed & bit != 0 {
                if in_toggle {
                    self.back_down[i] = Some(now);
                } else {
                    out.close = true;
                }
            }
            if released & bit != 0 {
                if let Some(down) = self.back_down[i].take() {
                    if now.saturating_sub(down) < Duration::from_millis(u64::from(input.hold_ms)) {
                        out.close = true;
                    }
                }
            }
        }
        let fire = self.repeater.update(held, pressed, now);
        let rows = model::rows(self.tab, self.ctx(cfg, &*fit));
        let ti = self.tab.index();
        self.focus[ti].follow(&rows);
        let n = rows.len();
        if fire.count == 0 || n == 0 {
            return;
        }
        let cur = self.focus[ti].at;
        match fire.dir {
            UP | DOWN => {
                let d: i64 = if fire.dir == UP { -1 } else { 1 };
                let mut f = cur as i64;
                for _ in 0..fire.count {
                    f += d;
                    if fire.first {
                        f = f.rem_euclid(n as i64);
                    } else {
                        f = f.clamp(0, n as i64 - 1);
                    }
                }
                self.focus[ti] = Focus::on(&rows, f as usize);
                out.moved = true;
            }
            LEFT | RIGHT => {
                let Some(row) = rows.get(cur) else { return };
                let dir = if fire.dir == LEFT { -1 } else { 1 };
                let kind = model::kind(row, self.ctx(cfg, &*fit));
                let (times, mult) = match kind {
                    RowKind::Slider(_) => (1, fire.count as i32 * accel(fire.held_for)),
                    RowKind::Carousel => (fire.count, 1),
                    _ if fire.first => (1, 1),
                    _ => (0, 1),
                };
                for _ in 0..times {
                    let e = model::adjust_with(row, dir, mult, cfg, &mut self.edit, fit, revs);
                    out.changed |= e.changed;
                    out.revs |= e.revs;
                    out.moved = true;
                    if e.keyboard {
                        self.start_keyboard(cfg);
                    }
                    if e.remap {
                        self.start_remap(now);
                    }
                    if e.rows {
                        let rows = model::rows(self.tab, self.ctx(cfg, &*fit));
                        self.focus[ti].follow(&rows);
                    }
                }
            }
            _ => {}
        }
    }

    fn type_name(&mut self, held: u16, pressed: u16, now: Duration, cfg: &mut AppConfig, out: &mut NavOutput) {
        let fire = self.repeater.update(held, pressed, now);
        for _ in 0..fire.count {
            match fire.dir {
                UP => self.keyboard.move_focus(0, -1),
                DOWN => self.keyboard.move_focus(0, 1),
                LEFT => self.keyboard.move_focus(-1, 0),
                RIGHT => self.keyboard.move_focus(1, 0),
                _ => {}
            }
            out.moved = true;
        }
        let mut done = pressed & MENU != 0;
        if pressed & RB != 0 && self.keyboard.press() == KeyOutcome::Done {
            done = true;
        }
        if pressed & LB != 0 {
            self.keyboard.backspace();
        }
        out.moved |= pressed & (RB | LB | MENU | VIEW) != 0;
        if done {
            let name = self.keyboard.result();
            if cfg.custom_driver_name != name {
                cfg.custom_driver_name = name.to_string();
                out.changed = true;
            }
            self.mode = Mode::Browse;
            self.release_guard = true;
            self.say("Name saved", now);
        } else if pressed & VIEW != 0 {
            self.mode = Mode::Browse;
            self.release_guard = true;
            self.say("Name unchanged", now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fit::ConfigOnlyFit;
    use crate::model::RowId;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    struct Rig {
        ctl: OsdController,
        cfg: AppConfig,
        fit: ConfigOnlyFit,
        revs: Box<dyn RevsBackend>,
        held: u16,
    }

    impl Rig {
        fn new() -> Self {
            let cfg = AppConfig::default();
            let mut ctl = OsdController::new();
            ctl.open(&cfg, View::Cockpit);
            Self {
                ctl,
                cfg,
                fit: ConfigOnlyFit,
                revs: Box::new(crate::revs::NoRevs),
                held: 0,
            }
        }

        /// A rig that shows every slider of the menu: the custom colour's, and those of a
        /// 9,000 rpm car with revs of its own.
        fn with_every_slider() -> Self {
            let mut r = Self::new();
            r.cfg.color_mode = fh6_core::config::ColorMode::Custom;
            let mut revs = crate::revs::FixedRevs::car("Test car", 900.0, 9000.0, None);
            revs.apply(crate::revs::RevsEdit::Mode(crate::revs::RevsMode::Manual));
            r.ctl.edit.revs = revs.view();
            r.revs = Box::new(revs);
            r
        }

        fn sliders(&self) -> Vec<(Tab, RowId, model::SliderSpec)> {
            let ctx = self.ctl.ctx(&self.cfg, &self.fit);
            let mut out = Vec::new();
            for tab in Tab::ALL {
                for row in model::rows(tab, ctx).as_slice() {
                    if let RowKind::Slider(spec) = model::kind(*row, ctx) {
                        out.push((tab, *row, spec));
                    }
                }
            }
            out
        }

        /// Focuses the slider `row` with its value at one end: the low one for `dir` RIGHT.
        fn at_the_far_end_from(&mut self, tab: Tab, row: RowId, dir: u16) {
            assert!(self.ctl.focus_row(tab, row, &self.cfg, &self.fit));
            let away = if dir == RIGHT { -1 } else { 1 };
            model::adjust_with(
                row,
                away,
                100_000,
                &mut self.cfg,
                &mut self.ctl.edit,
                &mut self.fit,
                &mut *self.revs,
            );
        }

        fn value(&self, row: RowId) -> f32 {
            model::slider_value(row, self.ctl.ctx(&self.cfg, &self.fit))
        }

        /// The focused row's place in the list.
        fn at(&self) -> usize {
            let rows = model::rows(self.ctl.tab(), self.ctl.ctx(&self.cfg, &self.fit));
            self.ctl.focus_index(&rows)
        }

        fn frame(&mut self, t: u64, press: u16, release: u16) -> NavOutput {
            self.frame_at(MS(t), press, release)
        }

        fn frame_at(&mut self, now: Duration, press: u16, release: u16) -> NavOutput {
            self.held = (self.held | press) & !release;
            let input = NavInput {
                held: self.held,
                pressed: press,
                released: release,
                now,
                toggle_mask: self.cfg.osd_toggle_mask,
                hold_ms: self.cfg.osd_hold_ms,
            };
            self.ctl.step(&input, &mut self.cfg, &mut self.fit, &mut *self.revs)
        }

        fn tap(&mut self, t: u64, b: u16) -> NavOutput {
            let mut o = self.frame(t, b, 0);
            let r = self.frame(t + 16, 0, b);
            o.changed |= r.changed;
            o.close |= r.close;
            o
        }
    }

    #[test]
    fn bumpers_switch_tabs_and_wrap() {
        let mut r = Rig::new();
        r.tap(0, RB);
        assert_eq!(r.ctl.tab(), Tab::Colour);
        r.tap(100, LB);
        r.tap(200, LB);
        assert_eq!(r.ctl.tab(), Tab::Controls);
    }

    #[test]
    fn up_wraps_on_press_and_clamps_while_held() {
        let mut r = Rig::new();
        let last = model::rows(Tab::Cluster, r.ctl.ctx(&r.cfg, &r.fit)).len() - 1;
        r.tap(0, UP);
        assert_eq!(r.at(), last, "wrapped to the last Cluster row");
        // Hold down: first press moves, repeats clamp at the end.
        r.frame(100, DOWN, 0);
        assert_eq!(r.at(), 0, "press wraps from the last row");
        for t in (116..2000).step_by(16) {
            r.frame(t, 0, 0);
        }
        assert_eq!(r.at(), last, "repeats stop at the end");
    }

    /// The time of frame `i` at `fps`.
    fn frame_time(i: u32, fps: u32) -> Duration {
        Duration::from_secs(1) * i / fps
    }

    /// Holds `button` for `secs` and returns the times (s) at which `seen` changed.
    fn changes<T: PartialEq>(r: &mut Rig, button: u16, fps: u32, secs: u32, seen: impl Fn(&Rig) -> T) -> Vec<f32> {
        let mut last = seen(r);
        let mut out = Vec::new();
        for i in 0..fps * secs {
            r.frame_at(frame_time(i, fps), if i == 0 { button } else { 0 }, 0);
            let now = seen(r);
            if now != last {
                out.push(frame_time(i, fps).as_secs_f32());
                last = now;
            }
        }
        r.frame_at(frame_time(fps * secs, fps), 0, button);
        out
    }

    /// The press at once, the first repeat after 280 ms, then one every `every` seconds, each
    /// on the frame it falls due.
    fn assert_steady(times: &[f32], every: f32, fps: u32, what: &str) {
        let frame = 1.0 / fps as f32 + 1e-3;
        assert!(times.len() > 3 && times[0] == 0.0, "{what}: {times:?}");
        for (i, t) in times.iter().enumerate().skip(1) {
            let due = 0.28 + (i - 1) as f32 * every;
            assert!(
                (due - 1e-3..=due + frame).contains(t),
                "{what}: step {i} at {t} s, due at {due} s"
            );
        }
    }

    #[test]
    fn a_held_slider_stands_near_where_the_thumb_let_go() {
        // An eye and a thumb take about 250 ms from "there" to letting go.
        let all = Rig::with_every_slider().sliders();
        for row in [
            RowId::ShiftPoint,
            RowId::Redline,
            RowId::CarShift,
            RowId::Hue,
            RowId::FovCockpit,
            RowId::Scrim(0),
            RowId::HoldTime,
        ] {
            assert!(all.iter().any(|(_, r, _)| *r == row), "{row:?} is a slider");
        }
        for (tab, row, spec) in all {
            for (dir, fps) in [(RIGHT, 60), (RIGHT, 120), (LEFT, 60), (LEFT, 120)] {
                let gone = |r: &Rig| {
                    let share = spec.fraction(r.value(row));
                    if dir == RIGHT {
                        share
                    } else {
                        1.0 - share
                    }
                };
                let mut r = Rig::with_every_slider();
                r.at_the_far_end_from(tab, row, dir);
                assert!(gone(&r) < 1e-3, "{row:?} starts at its end");
                let mut middle = None;
                let mut i = 0;
                while middle.is_none_or(|m| frame_time(i, fps) <= m + MS(250)) {
                    r.frame_at(frame_time(i, fps), if i == 0 { dir } else { 0 }, 0);
                    if middle.is_none() && gone(&r) >= 0.5 {
                        middle = Some(frame_time(i, fps));
                    }
                    i += 1;
                    assert!(i < fps * 6, "{row:?} never reaches its middle");
                }
                let stands = gone(&r);
                assert!(
                    stands <= 0.625 + 1e-4,
                    "{row:?} at {fps} fps: let go at the middle, it stands at {stands}"
                );
                // It still gets to the other end while you wait.
                while gone(&r) < 0.999 {
                    r.frame_at(frame_time(i, fps), 0, 0);
                    i += 1;
                    assert!(i < fps * 7 / 2, "{row:?} at {fps} fps: not at its end after 3.5 s");
                }
            }
        }
    }

    #[test]
    fn a_held_slider_rests_on_its_default_and_goes_on() {
        let default = AppConfig::default().wheel_less_cockpit_fov;
        for (dir, fps) in [(RIGHT, 60), (LEFT, 60), (RIGHT, 120), (LEFT, 120)] {
            let mut r = Rig::new();
            r.at_the_far_end_from(Tab::Fit, RowId::FovCockpit, dir);
            let mut stood = 0;
            for i in 0..fps * 4 {
                r.frame_at(frame_time(i, fps), if i == 0 { dir } else { 0 }, 0);
                stood += u32::from(r.value(RowId::FovCockpit) == default);
            }
            let rest = stood as f32 / fps as f32;
            assert!((0.28..=0.36).contains(&rest), "it stood on {default} for {rest} s");
            assert_eq!(
                r.value(RowId::FovCockpit),
                if dir == RIGHT { 110.0 } else { 40.0 },
                "then it went on"
            );
        }
        // Single presses walk straight through it, however quick.
        let mut r = Rig::new();
        assert!(r.ctl.focus_row(Tab::Fit, RowId::FovCockpit, &r.cfg, &r.fit));
        r.cfg.wheel_less_cockpit_fov = default - 1.0;
        for (i, want) in [default, default + 1.0, default + 2.0].into_iter().enumerate() {
            r.tap(i as u64 * 40, RIGHT);
            assert_eq!(r.value(RowId::FovCockpit), want);
        }
        // Off the default a hold leaves at once: the press, and the first repeat after 280 ms.
        let mut r = Rig::new();
        assert!(r.ctl.focus_row(Tab::Fit, RowId::FovCockpit, &r.cfg, &r.fit));
        let times = changes(&mut r, RIGHT, 120, 1, |r| r.value(RowId::FovCockpit).to_bits());
        assert!(times[0] == 0.0 && (0.279..0.29).contains(&times[1]), "{times:?}");
    }

    #[test]
    fn a_held_list_goes_a_row_every_tenth_of_a_second() {
        for fps in [60, 120] {
            for (tab, dir) in [(Tab::Fit, DOWN), (Tab::Cluster, DOWN)] {
                let mut r = Rig::with_every_slider();
                r.ctl.set_tab(tab);
                let times = changes(&mut r, dir, fps, 3, Rig::at);
                assert_steady(&times, 0.1, fps, "down the list");
                let last = model::rows(tab, r.ctl.ctx(&r.cfg, &r.fit)).len() - 1;
                assert_eq!(
                    (r.at(), times.len()),
                    (last, last),
                    "one row at a time, to the last one"
                );
            }
        }
    }

    #[test]
    fn a_held_cluster_card_shows_each_dash_for_a_moment() {
        for fps in [60, 120] {
            let mut r = Rig::new();
            assert!(r.ctl.focus_row(Tab::Cluster, RowId::Cluster, &r.cfg, &r.fit));
            let times = changes(&mut r, RIGHT, fps, 3, |r| model::theme_for_view(&r.cfg, View::Cockpit));
            assert_steady(&times, 0.3, fps, "the Cluster card");
        }
    }

    #[test]
    fn a_held_direction_on_the_keyboard_goes_a_key_every_tenth_of_a_second() {
        for fps in [60, 120] {
            let mut r = Rig::new();
            r.ctl.start_keyboard(&r.cfg);
            let times = changes(&mut r, RIGHT, fps, 1, |r| r.ctl.keyboard().focused());
            assert_steady(&times, 0.1, fps, "the keyboard");
        }
    }

    #[test]
    fn a_stalled_frame_never_makes_a_hold_jump() {
        // Hold down the list for half a second, then a frame that comes 700 ms late.
        let mut r = Rig::new();
        r.ctl.set_tab(Tab::Fit);
        for i in 0..30 {
            r.frame_at(frame_time(i, 60), if i == 0 { DOWN } else { 0 }, 0);
        }
        let before = r.at();
        r.frame(1200, 0, 0);
        assert!(r.at() <= before + 1, "from row {before} to row {}", r.at());
        // The same on the longest slider, at its full speed.
        let mut r = Rig::with_every_slider();
        r.at_the_far_end_from(Tab::Colour, RowId::Hue, RIGHT);
        for i in 0..90 {
            r.frame_at(frame_time(i, 60), if i == 0 { RIGHT } else { 0 }, 0);
        }
        let before = r.value(RowId::Hue);
        r.frame(2200, 0, 0);
        assert!(
            r.value(RowId::Hue) - before <= 358.0 / 8.0,
            "from {before} to {}",
            r.value(RowId::Hue)
        );
    }

    #[test]
    fn view_tap_closes_but_a_hold_does_not_double_fire() {
        let mut r = Rig::new();
        assert!(r.tap(0, VIEW).close);
        // Held past the hold time: the hold toggle closes the OSD, so release is not a back.
        let mut r = Rig::new();
        r.frame(0, VIEW, 0);
        assert!(!r.frame(500, 0, VIEW).close);
        // Menu is not in the default toggle mask: it acts on press.
        let mut r = Rig::new();
        assert!(r.frame(0, MENU, 0).close);
    }

    #[test]
    fn release_of_the_opening_hold_is_ignored() {
        let mut r = Rig::new();
        // View was pressed before the OSD opened (the hold that opened it).
        r.held = VIEW;
        assert!(!r.frame(0, 0, VIEW).close);
    }

    #[test]
    fn abxy_never_does_anything() {
        let mut r = Rig::new();
        let before = r.cfg.clone();
        for (i, b) in [0x1000u16, 0x2000, 0x4000, 0x8000, 0xF000].into_iter().enumerate() {
            let o = r.tap(i as u64 * 100, b);
            assert_eq!(o, NavOutput::default(), "{b:#06x}");
        }
        assert_eq!(r.ctl.tab(), Tab::Cluster);
        assert_eq!(r.at(), 0);
        assert_eq!(r.cfg, before);
        // ABXY held together with the D-pad: only the D-pad counts.
        r.frame(1000, DOWN | 0x1000, 0);
        assert_eq!(r.at(), 1);
    }

    #[test]
    fn the_gearbox_row_pictures_the_face_buttons_and_binds_nothing() {
        let mut r = Rig::new();
        let rows = model::rows(Tab::Controls, r.ctl.ctx(&r.cfg, &r.fit));
        assert_eq!(
            rows.as_slice().last(),
            Some(&RowId::FaceButtons),
            "the Controls tab ends on it"
        );
        assert_eq!(
            model::kind(RowId::FaceButtons, r.ctl.ctx(&r.cfg, &r.fit)),
            RowKind::Info
        );
        assert_eq!(model::section(RowId::FaceButtons, &r.ctl.edit), Some("Gearbox"));
        // Focused, nothing on the pad changes anything: left and right have nothing to adjust,
        // and A, B, X and Y are stripped before any input is read.
        assert!(r.ctl.focus_row(Tab::Controls, RowId::FaceButtons, &r.cfg, &r.fit));
        let before = r.cfg.clone();
        for (i, b) in [LEFT, RIGHT, 0x1000, 0x2000, 0x4000, 0x8000, 0xF000]
            .into_iter()
            .enumerate()
        {
            let o = r.tap(i as u64 * 100, b);
            assert!(!o.changed && !o.close, "{b:#06x}");
            assert_eq!(r.ctl.mode(), Mode::Browse);
        }
        assert_eq!(r.cfg, before);
        // No row of any tab binds a face button: the one binding (the OSD button) keeps them out,
        // whatever is held while it is captured.
        assert_eq!(r.cfg.osd_toggle_mask & MASK_MANUAL_LOCK, 0);
        assert!(r.ctl.focus_row(Tab::Controls, RowId::OsdButton, &r.cfg, &r.fit));
        r.tap(1000, RIGHT);
        assert_eq!(r.ctl.mode(), Mode::Remap);
        r.frame(1100, 0xF000 | 0x0080, 0);
        for t in (1116..2400).step_by(16) {
            r.frame(t, 0, 0);
        }
        assert_eq!(r.cfg.osd_toggle_mask, 0x0080, "R3 alone is bound");
        assert_eq!(r.cfg.osd_toggle_mask & MASK_MANUAL_LOCK, 0);
    }

    #[test]
    fn right_on_custom_name_opens_the_keyboard_and_menu_saves() {
        let mut r = Rig::new();
        assert!(r.ctl.focus_row(Tab::Type, RowId::CustomName, &r.cfg, &r.fit));
        let o = r.tap(0, RIGHT);
        assert!(!o.changed);
        assert_eq!(r.ctl.mode(), Mode::Keyboard);
        assert!(r.frame(100, 0, 0).settings_focus);
        // Clear the name with LB, type "Q" with RB, Menu = done.
        for i in 0..20 {
            r.tap(200 + i * 40, LB);
        }
        r.tap(2000, RB);
        let o = r.tap(2100, MENU);
        assert!(o.changed);
        assert!(!o.close, "Menu is done in the keyboard, not back");
        assert_eq!(r.cfg.custom_driver_name, "Q");
        assert_eq!(r.ctl.mode(), Mode::Browse);
    }

    #[test]
    fn view_cancels_the_keyboard() {
        let mut r = Rig::new();
        let name = r.cfg.custom_driver_name.clone();
        r.ctl.start_keyboard(&r.cfg);
        r.tap(0, RB);
        let o = r.tap(100, VIEW);
        assert!(!o.close && !o.changed);
        assert_eq!(r.cfg.custom_driver_name, name);
    }

    #[test]
    fn remap_saves_a_sanitised_mask_and_guards_the_release() {
        let mut r = Rig::new();
        r.ctl.set_tab(Tab::Controls);
        r.tap(0, RIGHT);
        assert_eq!(r.ctl.mode(), Mode::Remap);
        // Holding ABXY + View + L3: only View + L3 is bound.
        r.frame(100, 0xF000 | VIEW | 0x0040, 0);
        let mut changed = false;
        for t in (116..1300).step_by(16) {
            let o = r.frame(t, 0, 0);
            changed |= o.changed;
            assert!(o.settings_focus, "toggle suspended while capturing");
            assert!(!o.close, "View inside a capture is not back");
        }
        assert!(changed);
        assert_eq!(r.cfg.osd_toggle_mask, VIEW | 0x0040);
        assert!(r.frame(1400, 0, 0).settings_focus, "still held: guard stays");
        let o = r.frame(1416, 0, 0xF000 | VIEW | 0x0040);
        assert!(!o.close, "the release after a capture is not a back");
        assert!(!r.frame(1432, 0, 0).settings_focus);
    }

    #[test]
    fn a_cancelled_remap_and_a_timed_out_one_say_different_things() {
        let mut r = Rig::new();
        let mask = r.cfg.osd_toggle_mask;
        r.ctl.set_tab(Tab::Controls);
        r.tap(0, RIGHT);
        assert_eq!(r.ctl.mode(), Mode::Remap);
        r.frame(200, LEFT, 0);
        assert_eq!(r.ctl.mode(), Mode::Browse);
        assert_eq!(r.ctl.notice(MS(216)), Some("No change: the OSD button is as it was"));
        assert_eq!(r.cfg.osd_toggle_mask, mask);

        let mut r = Rig::new();
        r.ctl.set_tab(Tab::Controls);
        r.tap(0, RIGHT);
        // A lone bumper is refused, so nothing commits and the capture runs out.
        r.frame(100, RB, 0);
        r.frame(30_000, 0, 0);
        r.frame(60_100, 0, 0);
        assert_eq!(r.ctl.mode(), Mode::Browse);
        assert_eq!(r.ctl.notice(MS(60_116)), Some("No change: time ran out"));
        assert_eq!(r.cfg.osd_toggle_mask, mask);
    }

    #[test]
    fn edit_view_category_and_carousel_follow_each_other() {
        let mut r = Rig::new();
        r.tap(0, RIGHT); // Edit view: Hood
        assert_eq!(r.ctl.edit.view, View::Hood);
        r.tap(100, DOWN);
        assert_eq!(r.ctl.focused_row(&r.cfg, &r.fit), Some(RowId::Category));
        let before = model::theme_for_view(&r.cfg, View::Hood);
        let o = r.tap(200, RIGHT);
        assert!(o.changed);
        let picked = model::category_step(before, 1);
        assert_eq!(model::theme_for_view(&r.cfg, View::Hood), picked);
        r.tap(300, DOWN);
        assert_eq!(r.ctl.focused_row(&r.cfg, &r.fit), Some(RowId::Cluster));
        let o = r.tap(400, RIGHT);
        assert!(o.changed);
        assert_eq!(model::theme_for_view(&r.cfg, View::Hood), model::theme_step(picked, 1));
    }

    #[test]
    fn the_category_row_steps_once_per_press() {
        let mut r = Rig::new();
        assert!(r.ctl.focus_row(Tab::Cluster, RowId::Category, &r.cfg, &r.fit));
        let before = model::theme_for_view(&r.cfg, View::Cockpit);
        // Held past the repeat delay, a choice row still steps once.
        r.frame(0, RIGHT, 0);
        for t in (16..1000).step_by(16) {
            assert!(!r.frame(t, 0, 0).changed, "no repeat at {t} ms");
        }
        assert_eq!(
            model::theme_for_view(&r.cfg, View::Cockpit),
            model::category_step(before, 1)
        );
        // A, B, X and Y never step it.
        r.frame(1016, 0, RIGHT);
        let now = model::theme_for_view(&r.cfg, View::Cockpit);
        for (i, b) in [0x1000u16, 0x2000, 0x4000, 0x8000].into_iter().enumerate() {
            assert!(!r.tap(1100 + i as u64 * 100, b).changed);
        }
        assert_eq!(model::theme_for_view(&r.cfg, View::Cockpit), now);
    }

    #[test]
    fn the_face_light_steps_once_per_press_and_never_on_a_gearbox_button() {
        let mut r = Rig::new();
        r.cfg.cockpit_hud_style = fh6_core::ClusterTheme::T50Floodlit;
        r.ctl.open(&r.cfg, View::Cockpit);
        assert!(r.ctl.focus_row(Tab::Cluster, RowId::FaceLight, &r.cfg, &r.fit));
        assert!(r.frame(0, RIGHT, 0).changed);
        assert_eq!(r.cfg.face_light, fh6_core::FaceLight::Dim);
        for t in (16..1000).step_by(16) {
            assert!(!r.frame(t, 0, 0).changed, "still held at {t} ms");
        }
        r.frame(1016, 0, RIGHT);
        for (i, b) in [0x1000u16, 0x2000, 0x4000, 0x8000, 0xF000].into_iter().enumerate() {
            assert!(!r.tap(1100 + i as u64 * 100, b).changed, "button {b:#06x}");
        }
        assert_eq!(r.cfg.face_light, fh6_core::FaceLight::Dim);
    }

    #[test]
    fn weather_choice_steps_once_per_press_and_ignores_abxy() {
        let mut r = Rig::new();
        r.cfg.cockpit_hud_style = fh6_core::ClusterTheme::AmgMbuxSuperscreen;
        r.ctl.open(&r.cfg, View::Cockpit);
        assert!(r.ctl.focus_row(Tab::Cluster, RowId::Weather, &r.cfg, &r.fit));
        assert_eq!(r.cfg.weather(), fh6_core::WeatherMode::Auto);

        // Hold RIGHT well past REPEAT_DELAY: RowKind::Choice must step once (fire.first guard).
        let o = r.frame(0, RIGHT, 0);
        assert!(o.changed);
        assert_eq!(r.cfg.weather(), fh6_core::WeatherMode::Clear);
        for t in (16..1000).step_by(16) {
            let o = r.frame(t, 0, 0);
            assert!(!o.changed, "held repeat at {t}ms must not step Choice");
        }
        assert_eq!(r.cfg.weather(), fh6_core::WeatherMode::Clear);
        r.frame(1016, 0, RIGHT);

        // Manual-transmission lock bits (0xF000 = A/B/X/Y) never alter cfg.weather.
        for (i, b) in [0x1000u16, 0x2000, 0x4000, 0x8000, 0xF000].into_iter().enumerate() {
            let o = r.tap(1100 + i as u64 * 100, b);
            assert!(!o.changed, "button {b:#06x} must not change weather");
            assert_eq!(r.cfg.weather(), fh6_core::WeatherMode::Clear);
        }

        // ABXY held with RIGHT: only RIGHT counts, and still steps once without repeat.
        let o = r.frame(2000, RIGHT | 0xF000, 0);
        assert!(o.changed);
        assert_eq!(r.cfg.weather(), fh6_core::WeatherMode::Rain);
        for t in (2016..2600).step_by(16) {
            assert!(!r.frame(t, 0, 0).changed);
        }
        assert_eq!(r.cfg.weather(), fh6_core::WeatherMode::Rain);
    }
}
