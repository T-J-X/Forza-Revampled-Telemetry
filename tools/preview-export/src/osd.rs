//! 4K kit renders of the OSD: every tab, focus and slider states, the keyboard and the
//! remapper, plus GPU timings for `docs/perf/osd.md`, two motion runs (`osd/sequence/` and
//! `osd/keyboard_hold/`, `frame_NNN.png` each, for `visual-review flash` and `motion`) and the
//! OSD's product page (`osd/index.html`, no script). The OSD is driven through the same `OsdHost`
//! the overlay uses, with the live dyno feeding the live cluster and the carousel.
use crate::cluster::{inline_html, PAGE_CSS};
use crate::save::{self, Saver};
use crate::{rel, Result, ReviewLogos, DT, H, MAX_GLYPH_PASSES, THUMB_FACTOR, W};
use fh6_clusters::binnacle;
use fh6_clusters::common::charm::{CharmDecl, CharmLane, Pendant};
use fh6_clusters::placement;
use fh6_clusters::registry;
use fh6_clusters::review::trip_so_far;
use fh6_core::{AppConfig, CarDatabase, CharmId, ClusterTheme, ColorMode, LimiterStyle, LogoZone, ScrimStyle};
use fh6_gpu::GpuContext;
use fh6_kit::scrim::{self, PlateLook, Wash};
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{Cluster, FontChoice, FrameInput, Kit, Logo, Palette, SignalSmoother, Tokens, View};
use fh6_osd::model::{self, RowId, Tab};
use fh6_osd::nav::{NavInput, DOWN, LB, RB, RIGHT, VIEW};
use fh6_osd::{
    draw, CameraApply, CockpitFit, ConfigOnlyFit, DynoShow, FixedRevs, Frame, LearnFailure, LearnStatus,
    LiveDynoGenerator, LiveStatus, OsdHost, RevsBackend as _, RevsEdit, RevsMode, RevsView,
};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

mod browse;

/// Frames rendered back to back before a state's timed frames, so the GPU is at full clocks.
const WARM_UP: u32 = 100;
/// The same for the first timed state, which starts from an idle GPU.
const FIRST_WARM_UP: u32 = 600;
/// Frames timed one by one after the warm-up (their median and minimum are reported).
const TIMED_FRAMES: u32 = 20;

/// One OSD review state.
struct OsdState {
    name: &'static str,
    caption: &'static str,
    /// The state shows the driving position; the product page features a 1:1 crop of it.
    drive: bool,
    setup: fn(&mut OsdHost, &mut AppConfig) -> Duration,
}

/// The 1:1 crop of the live zone the product page shows for the driving-position states (4K
/// px: x, y, width, height): the lifted echo and the view under it, at 16:9.
const DRIVE_CROP: [u32; 4] = [630, 400, 1120, 1060];
/// The OSD's GPU budget for a whole frame at 4K (ms).
const BUDGET_MS: f64 = 1.5;

/// A motion run at 60 fps, from the frame the menu opens on.
struct Motion {
    /// Its folder under `osd/`.
    dir: &'static str,
    /// The row the menu opens on; the custom name's comes with the keyboard open.
    row: RowId,
    /// The driver's name in the config.
    driver: &'static str,
    /// The buttons, as `(frame, held from that frame on)`.
    steps: &'static [(u32, u16)],
    /// How many frames it has.
    frames: u32,
}

/// The motion sequence (3 s): the menu opens on the cockpit FOV row, right is held for a second
/// (hold-to-repeat, the WCAG flash test's span), released, focus moves down a row, and RB changes
/// the tab.
const SEQUENCE: Motion = Motion {
    dir: "sequence",
    row: RowId::FovCockpit,
    driver: crate::DRIVER_NAME,
    steps: &[(0, 0), (24, RIGHT), (84, 0), (108, DOWN), (112, 0), (144, RB), (148, 0)],
    frames: 180,
};

/// LB held on the keyboard for 1.25 s: the press takes one letter, and from 0.4 s on ten more go
/// in a second, back to the name alone.
const KEYBOARD_HOLD: Motion = Motion {
    dir: "keyboard_hold",
    row: RowId::CustomName,
    driver: "TJX WHEELDASH",
    steps: &[(0, 0), (24, LB), (99, 0)],
    frames: 132,
};

/// The runs' frames are the 4K frame at half size (`visual-review flash --scale 2`).
const SEQUENCE_FACTOR: u32 = 2;
/// The product page's reel plays every `REEL_STEP`th frame as a thumbnail, at half speed.
const REEL_STEP: u32 = 2;

impl Motion {
    /// The buttons held at `frame`.
    fn held(&self, frame: u32) -> u16 {
        self.steps
            .iter()
            .rev()
            .find(|(at, _)| *at <= frame)
            .map_or(0, |(_, held)| *held)
    }

    /// The controller's state at `frame`.
    fn input(&self, frame: u32, cfg: &AppConfig) -> NavInput {
        let held = self.held(frame);
        let before = frame.checked_sub(1).map_or(0, |f| self.held(f));
        NavInput {
            held,
            pressed: held & !before,
            released: before & !held,
            now: Duration::from_secs_f32(frame as f32 * DT),
            toggle_mask: cfg.osd_toggle_mask,
            hold_ms: cfg.osd_hold_ms,
        }
    }

    /// The config the run starts from.
    fn config(&self) -> AppConfig {
        AppConfig {
            custom_driver_name: self.driver.into(),
            ..review_config()
        }
    }

    /// Opens the menu on the run's row.
    fn open(&self, host: &mut OsdHost, cfg: &AppConfig) {
        host.open(cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        focus(host, cfg, self.row);
        if self.row == RowId::CustomName {
            host.ctl.start_keyboard(cfg);
        }
    }
}

/// The config alone, with "Fit factory dash" on offer as in the overlay, in the given state.
#[derive(Default)]
struct ReviewFit(LearnStatus);

impl CockpitFit for ReviewFit {
    fn camera_changed(&mut self, cfg: &AppConfig) -> CameraApply {
        ConfigOnlyFit.camera_changed(cfg)
    }

    fn can_learn(&self) -> bool {
        true
    }

    fn learn_status(&self) -> LearnStatus {
        self.0
    }
}

/// The OSD as the overlay runs it, for a review state or a motion run.
fn review_host(tokens: &Tokens) -> OsdHost {
    OsdHost::new(tokens, Box::new(ReviewFit::default()))
}

/// Focuses `row` on the tab that lists it.
fn focus(host: &mut OsdHost, cfg: &AppConfig, row: RowId) {
    if !Tab::ALL.into_iter().any(|tab| host.focus_row(tab, row, cfg)) {
        eprintln!("OSD preview: no tab lists {row:?} with this config");
    }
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

/// A custom palette whose primary and accent are both `hex`, with the colour-mode row focused.
fn custom_accent(host: &mut OsdHost, cfg: &mut AppConfig, hex: &str) -> Duration {
    cfg.color_mode = ColorMode::Custom;
    cfg.primary_hex = hex.into();
    cfg.accent_hex = hex.into();
    // Opened again, as the overlay would with this config, so the colour rows read it.
    host.open(cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
    focus(host, cfg, RowId::ColourMode);
    Duration::ZERO
}

/// The revs review states' car, learned at a 9,000 rpm redline with its shift point at 8,900; or
/// not learned yet, on the game's 9,000.
fn review_car(learned: bool) -> FixedRevs {
    FixedRevs::car(
        "2021 Porsche 911 GT3",
        950.0,
        9000.0,
        learned.then_some((9000.0, 8900.0)),
    )
}

/// Gives the OSD `revs` for the current car and focuses `row` on the Cluster tab.
fn revs_state(host: &mut OsdHost, cfg: &AppConfig, revs: FixedRevs, row: RowId) -> Duration {
    host.set_revs(Box::new(revs));
    focus(host, cfg, row);
    Duration::ZERO
}

/// Focuses the Blocker style row with `style` picked, so the live view shows the cover.
fn blocker_state(host: &mut OsdHost, cfg: &mut AppConfig, style: ScrimStyle) -> Duration {
    cfg.oem_dash_style = style;
    focus(host, cfg, RowId::BlockerStyle);
    Duration::ZERO
}

/// Focuses the Blocker strength row at `percent`, on a dash with a case of its own.
fn strength_state(host: &mut OsdHost, cfg: &mut AppConfig, percent: i32) -> Duration {
    cfg.cockpit_hud_style = ClusterTheme::BoschDdu;
    cfg.oem_dash_opaque_pct = percent;
    focus(host, cfg, RowId::Scrim(0));
    Duration::ZERO
}

/// "Fit factory dash" in the state `status`, with the menu opened on it.
fn fit_row_state(host: &mut OsdHost, cfg: &AppConfig, status: LearnStatus) -> Duration {
    *host = OsdHost::new(&Tokens::default(), Box::new(ReviewFit(status)));
    host.open(cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
    focus(host, cfg, RowId::LearnGauges);
    Duration::ZERO
}

/// The charm review states' stand-in declaration: the outboard-left cockpit lane, over OLED
/// black. No dash declares a lane yet (`charm::declaration` gives none for all 74), so the Charm
/// rows would never show; the review states hand this to one dash through the preview-only
/// override (`EditState::charm_override`, `Pendant::with_declaration`). It is not a CH2-checked
/// placement and declares no glance zones.
const REVIEW_CHARM: CharmDecl = CharmDecl {
    cockpit: Some(CharmLane::CockpitLeft),
    ..CharmDecl::NONE
};

/// Makes `theme` the cockpit dash, opens the OSD again with it (as the overlay would) and focuses
/// the Cluster row, so its card shows `theme` with its neighbours.
fn cluster_card_state(host: &mut OsdHost, cfg: &mut AppConfig, theme: ClusterTheme) -> Duration {
    cfg.cockpit_hud_style = theme;
    host.open(cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
    focus(host, cfg, RowId::Cluster);
    Duration::ZERO
}

/// Gives `theme` the review lane, turns its charm on with `style`, and focuses `row`.
fn charm_state(host: &mut OsdHost, cfg: &mut AppConfig, theme: ClusterTheme, style: CharmId, row: RowId) {
    cfg.cockpit_hud_style = theme;
    cfg.set_charm(theme, true);
    cfg.set_charm_style(theme, style);
    host.ctl.edit.charm_override = Some((theme, REVIEW_CHARM));
    focus(host, cfg, row);
}

const STATES: &[OsdState] = &[
    OsdState {
        name: "01_cluster_carousel",
        caption: "Cluster tab · the Cluster card focused (three live thumbnails, the count within the category)",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::Cluster);
            Duration::ZERO
        },
    },
    OsdState {
        name: "02_cluster_hood_view",
        caption: "Cluster tab · editing the Hood view (live view follows)",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::EditView);
            press(h, c, 0, RIGHT, RIGHT);
            Duration::from_millis(100)
        },
    },
    OsdState {
        name: "03_colour_custom_hue",
        caption: "Colour tab · custom palette, hue slider focused",
        drive: false,
        setup: |h, c| {
            c.color_mode = ColorMode::Custom;
            focus(h, c, RowId::Hue);
            Duration::ZERO
        },
    },
    OsdState {
        name: "04_colour_random",
        caption: "Colour tab · random palette with re-roll and lock",
        drive: false,
        setup: |h, c| {
            c.color_mode = ColorMode::Random;
            c.palette_seed = Some(4242);
            focus(h, c, RowId::Reroll);
            Duration::ZERO
        },
    },
    OsdState {
        name: "05_type_logo",
        caption: "Type & logo tab · font choice focused",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::Font);
            Duration::ZERO
        },
    },
    OsdState {
        name: "06_fit_fov",
        caption: "Camera tab · cockpit FOV: the echo lifts over the rendered driving position",
        drive: true,
        setup: |h, c| {
            focus(h, c, RowId::FovCockpit);
            Duration::ZERO
        },
    },
    OsdState {
        name: "07_fit_cluster_height",
        caption: "Fit tab · cluster height slider and default-height marker",
        drive: false,
        setup: |h, c| {
            c.cockpit_height_offset_px = 64.0;
            focus(h, c, RowId::ClusterHeight);
            Duration::ZERO
        },
    },
    OsdState {
        name: "08_fit_dash_blocker",
        caption: "Fit tab · the sliders of the frosted carbon plate (scrolled)",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::Scrim(1));
            Duration::ZERO
        },
    },
    OsdState {
        name: "09_controls",
        caption: "Controls tab · hold time slider",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::HoldTime);
            Duration::ZERO
        },
    },
    OsdState {
        name: "10_keyboard",
        caption: "On-screen keyboard for the custom name",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::CustomName);
            h.ctl.start_keyboard(c);
            press(h, c, 0, 0, LB);
            press(h, c, 20, RIGHT, RIGHT);
            Duration::from_millis(100)
        },
    },
    OsdState {
        name: "11_remap",
        caption: "OSD button remapper mid-capture (View + L3 held)",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::OsdButton);
            h.ctl.start_remap(Duration::ZERO);
            press(h, c, 0, VIEW | 0x0040, VIEW | 0x0040);
            press(h, c, 600, VIEW | 0x0040, 0);
            Duration::from_millis(600)
        },
    },
    OsdState {
        name: "12_fit_seat_height",
        caption: "Camera tab · seat height raised 20 mm: the seat lit from its rim, the eye off its default ring",
        drive: true,
        setup: |h, c| {
            c.driver_seat_height_m = 0.020;
            focus(h, c, RowId::SeatHeight);
            Duration::ZERO
        },
    },
    OsdState {
        name: "13_fit_wheel_offset",
        caption: "Camera tab · wheel offset lowered to -70 mm: the wheel lit from its rim",
        drive: true,
        setup: |h, c| {
            c.steering_wheel_offset_y_m = -0.070;
            focus(h, c, RowId::WheelOffset);
            Duration::ZERO
        },
    },
    OsdState {
        name: "14_accent_navy",
        caption: "Colour tab · a navy custom palette: the OSD falls back to sapphire, never a slate box",
        drive: false,
        setup: |h, c| custom_accent(h, c, "#1E3A8A"),
    },
    OsdState {
        name: "15_accent_violet",
        caption: "Colour tab · a violet custom palette: it falls back like navy",
        drive: false,
        setup: |h, c| custom_accent(h, c, "#8B5CF6"),
    },
    OsdState {
        name: "16_accent_pale",
        caption: "Colour tab · a pale mint custom palette: the light inside the glass keeps its colour",
        drive: false,
        setup: |h, c| custom_accent(h, c, "#A7F3D0"),
    },
    OsdState {
        name: "17_cluster_housing",
        caption: "Cluster tab · an AMG MBUX dash: its Outside frame row, off (the cluster floats on black)",
        drive: false,
        setup: |h, c| {
            c.cockpit_hud_style = ClusterTheme::AmgMbuxSuperscreen;
            h.open(c, View::Cockpit, c.cockpit_anchor_x as f32);
            focus(h, c, RowId::Housing);
            Duration::ZERO
        },
    },
    OsdState {
        name: "18_cluster_weather",
        caption: "Cluster tab · the AMG MBUX Superscreen: its Weather row (Auto, Clear or Rain), set to Rain",
        drive: false,
        setup: |h, c| {
            c.cockpit_hud_style = ClusterTheme::AmgMbuxSuperscreen;
            c.weather = fh6_core::WeatherMode::Rain;
            h.open(c, View::Cockpit, c.cockpit_anchor_x as f32);
            focus(h, c, RowId::Weather);
            Duration::ZERO
        },
    },
    OsdState {
        name: "19_type_logo_name",
        caption: "Type & logo tab · Logo shows: Name (the custom name replaces the brand in the live dash)",
        drive: false,
        setup: |h, c| {
            c.logo_zone = LogoZone::Name;
            focus(h, c, RowId::LogoZone);
            Duration::ZERO
        },
    },
    OsdState {
        name: "20_type_logo_both",
        caption: "Type & logo tab · Logo shows: Brand + name (the driven car's logo with the custom name under it)",
        drive: false,
        setup: |h, c| {
            c.logo_zone = LogoZone::Both;
            focus(h, c, RowId::LogoZone);
            Duration::ZERO
        },
    },
    OsdState {
        name: "21_idle_dimmed",
        caption: "OLED care · the open OSD after 200 s with no button: dimmed to the idle floor, live cluster and paused game included",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::EditView);
            // The last allowed button at 0 s; the frame is drawn 200 s later, 20 s into the dim.
            press(h, c, 0, 0, 0);
            Duration::from_secs(200)
        },
    },
    OsdState {
        name: "21_charm_on",
        caption: "Cluster tab · Charm on for Liquid Glass (preview-only lane: no dash declares one yet), Sapphire drop on the live cluster, swing Calm",
        drive: false,
        setup: |h, c| {
            charm_state(h, c, ClusterTheme::LiquidGlass, CharmId::SapphireDrop, RowId::Charm);
            Duration::ZERO
        },
    },
    OsdState {
        name: "22_charm_picker",
        caption: "Cluster tab · Charm style focused on AMG MBUX Superscreen (preview-only lane): its two charms only, the brand fob chosen and showing the car's brand",
        drive: false,
        setup: |h, c| {
            charm_state(h, c, ClusterTheme::AmgMbuxSuperscreen, CharmId::BrandFob, RowId::CharmStyle);
            Duration::ZERO
        },
    },
    OsdState {
        name: "23_cluster_category",
        caption: "Cluster tab · the Category row focused: left and right pick a category with a shipped dash, the Cluster row under it one line",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::Category);
            Duration::ZERO
        },
    },
    OsdState {
        name: "24_cluster_card_same_category",
        caption: "Cluster tab · Bosch DDU: its neighbours in the same category, the count within the category",
        drive: false,
        setup: |h, c| cluster_card_state(h, c, ClusterTheme::BoschDdu),
    },
    OsdState {
        name: "25_cluster_card_wrap",
        caption: "Cluster tab · the first shipped dash: its left neighbour wraps round to the last category, named over a divider",
        drive: false,
        setup: |h, c| {
            let first = fh6_clusters::catalog::shipped()
                .first()
                .map_or(ClusterTheme::LiquidGlass, |e| e.theme);
            cluster_card_state(h, c, first)
        },
    },
    OsdState {
        name: "26_cluster_card_long_names",
        caption: "Cluster tab · AMG MBUX Supersport: the longest names, the side names on two lines",
        drive: false,
        setup: |h, c| cluster_card_state(h, c, ClusterTheme::AmgMbuxSupersport),
    },
    OsdState {
        name: "27_controls_gearbox",
        caption: "Controls tab · the Gearbox row focused: what each face button does in the car (pictures only; the OSD never reads A, B, X or Y)",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::FaceButtons);
            Duration::ZERO
        },
    },
    OsdState {
        name: "28_controls_stats",
        caption: "Controls tab · Stats overlay focused: the Gearbox row unfocused under it",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::Stats);
            Duration::ZERO
        },
    },
    OsdState {
        name: "29_revs_auto_learned",
        caption: "Cluster tab · This car: Revs in Auto, the car's redline and shift point learned; the echo maps them",
        drive: false,
        setup: |h, c| revs_state(h, c, review_car(true), RowId::Revs),
    },
    OsdState {
        name: "30_revs_manual_shift",
        caption: "Cluster tab · This car in Manual: the Shift point slider focused at 8,700 rpm (learned 8,900)",
        drive: false,
        setup: |h, c| {
            let mut revs = review_car(true);
            revs.apply(RevsEdit::Mode(RevsMode::Manual));
            revs.apply(RevsEdit::Shift(8700.0));
            revs_state(h, c, revs, RowId::CarShift)
        },
    },
    OsdState {
        name: "31_revs_auto_redline_focus",
        caption: "Cluster tab · This car in Auto: the learned Redline focused, its help says how to change it",
        drive: false,
        setup: |h, c| revs_state(h, c, review_car(true), RowId::Redline),
    },
    OsdState {
        name: "32_revs_auto_learning",
        caption: "Cluster tab · This car in Auto, not learned yet: the game's redline and the default shift point",
        drive: false,
        setup: |h, c| revs_state(h, c, review_car(false), RowId::Revs),
    },
    OsdState {
        name: "33_revs_no_car",
        caption: "Cluster tab · This car before a car is driven: quiet rows and the dyno's sample engine",
        drive: false,
        setup: |h, c| revs_state(h, c, FixedRevs::no_car(), RowId::Revs),
    },
    OsdState {
        name: "34_revs_every_car",
        caption: "Cluster tab · Every car: the Shift point slider at Auto, its stop below 80%",
        drive: false,
        setup: |h, c| revs_state(h, c, review_car(true), RowId::ShiftPoint),
    },
    OsdState {
        name: "35_revs_ev_no_shift_cue",
        caption: "Cluster tab · an EV: the Shift point row says No shift cue (EV), the rev map has no shift stage",
        drive: false,
        setup: |h, c| {
            let ev = FixedRevs::car("2020 Porsche Taycan Turbo S", 0.0, 16000.0, None).ev();
            revs_state(h, c, ev, RowId::CarShift)
        },
    },
    OsdState {
        name: "36_revs_shift_lights_off",
        caption: "Cluster tab · Shift lights Off on this car: no shift cue, the limiter still shows",
        drive: false,
        setup: |h, c| {
            let mut gt3 = review_car(true);
            gt3.apply(RevsEdit::ShiftLights(false));
            revs_state(h, c, gt3, RowId::ShiftLights)
        },
    },
    OsdState {
        name: "37_limiter_light_breath",
        caption: "Cluster tab · Limiter light at 2 Hz breath: the live view holds the dash on its limiter",
        drive: false,
        setup: |h, c| {
            c.limiter_style = LimiterStyle::Breath;
            revs_state(h, c, review_car(true), RowId::LimiterStyle)
        },
    },
    OsdState {
        name: "38_limiter_light_strobe",
        caption: "Cluster tab · Limiter light at 10 Hz strobe, in its lit half: the live view holds the dash on its limiter",
        drive: false,
        setup: |h, c| revs_state(h, c, review_car(true), RowId::LimiterStyle),
    },
    OsdState {
        name: "40_cluster_face_light",
        caption: "Cluster tab · a dash that copies a car's lit dial: its Face light row (Real, Dim or Dark), set to Dark",
        drive: false,
        setup: |h, c| {
            c.cockpit_hud_style = ClusterTheme::T50Floodlit;
            c.face_light = fh6_core::FaceLight::Dark;
            h.open(c, View::Cockpit, c.cockpit_anchor_x as f32);
            focus(h, c, RowId::FaceLight);
            Duration::ZERO
        },
    },
    OsdState {
        name: "41_blocker_carbon",
        caption: "Fit tab · Blocker style: the frosted carbon plate",
        drive: false,
        setup: |h, c| blocker_state(h, c, ScrimStyle::CarbonFrosted),
    },
    OsdState {
        name: "42_blocker_carbon_shadow",
        caption: "Fit tab · Blocker style: the carbon plate with a soft shadow round it",
        drive: false,
        setup: |h, c| blocker_state(h, c, ScrimStyle::CarbonShadow),
    },
    OsdState {
        name: "43_blocker_black_oled",
        caption: "Fit tab · Blocker style: a panel of pure black",
        drive: false,
        setup: |h, c| blocker_state(h, c, ScrimStyle::BlackOled),
    },
    OsdState {
        name: "44_blocker_soft_shadow",
        caption: "Fit tab · Blocker style: black with a soft edge",
        drive: false,
        setup: |h, c| blocker_state(h, c, ScrimStyle::SoftShadow),
    },
    OsdState {
        name: "62_blocker_strength",
        caption: "Fit tab · Blocker strength at 100%: the cluster stands on the plate",
        drive: false,
        setup: |h, c| strength_state(h, c, 100),
    },
    OsdState {
        name: "63_blocker_strength_dimmed",
        caption: "Fit tab · Blocker strength at 70%: plain black over the factory dash, without the plate",
        drive: false,
        setup: |h, c| strength_state(h, c, 70),
    },
    OsdState {
        name: "45_controls_units",
        caption: "Controls tab · the two unit rows under a heading of their own",
        drive: false,
        setup: |h, c| {
            focus(h, c, RowId::SpeedUnit);
            Duration::ZERO
        },
    },
    OsdState {
        name: "46_colour_rolled",
        caption: "Colour tab · a palette just rolled: Left brings the last one back until the menu closes",
        drive: false,
        setup: |h, c| {
            c.color_mode = ColorMode::Random;
            c.palette_seed = Some(4242);
            focus(h, c, RowId::Reroll);
            press(h, c, 0, RIGHT, RIGHT);
            // The roll is random, and two exports of one build have to be equal.
            c.palette_seed = Some(2112);
            Duration::from_millis(400)
        },
    },
    OsdState {
        name: "47_revs_forgotten",
        caption: "Cluster tab · the car's revs just forgotten: Left brings them back until the menu closes",
        drive: false,
        setup: |h, c| {
            revs_state(h, c, review_car(true), RowId::Relearn);
            press(h, c, 0, RIGHT, RIGHT);
            Duration::from_millis(400)
        },
    },
    OsdState {
        name: "48_fit_row_run",
        caption: "Fit tab · Fit factory dash: at rest",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Idle),
    },
    OsdState {
        name: "49_fit_row_ready",
        caption: "Fit tab · Fit factory dash: after Right",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Armed),
    },
    OsdState {
        name: "50_fit_row_running",
        caption: "Fit tab · Fit factory dash: while it looks at the dials",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Capturing),
    },
    OsdState {
        name: "51_fit_row_saved",
        caption: "Fit tab · Fit factory dash: it worked",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Saved),
    },
    OsdState {
        name: "52_fit_row_no_dials",
        caption: "Fit tab · Fit factory dash: it saw no dials",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Failed(LearnFailure::NoDials)),
    },
    OsdState {
        name: "53_fit_row_unsure",
        caption: "Fit tab · Fit factory dash: it was not sure of the dials",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Failed(LearnFailure::Unsure)),
    },
    OsdState {
        name: "54_fit_row_no_round_dial",
        caption: "Fit tab · Fit factory dash: the car has no round dial",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Failed(LearnFailure::NoRoundDial)),
    },
    OsdState {
        name: "55_fit_row_no_cockpit",
        caption: "Fit tab · Fit factory dash: the cockpit view never came",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Failed(LearnFailure::NoCockpit)),
    },
    OsdState {
        name: "56_fit_row_no_picture",
        caption: "Fit tab · Fit factory dash: it could not read the game's picture",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Failed(LearnFailure::NoPicture)),
    },
    OsdState {
        name: "57_fit_row_not_written",
        caption: "Fit tab · Fit factory dash: it could not write the car's file",
        drive: false,
        setup: |h, c| fit_row_state(h, c, LearnStatus::Failed(LearnFailure::NotWritten)),
    },
    OsdState {
        name: "58_blocker_own_glass",
        caption: "Fit tab · Blocker style: Cluster's own, on a screen: one pane of black glass",
        drive: false,
        setup: |h, c| {
            c.cockpit_hud_style = ClusterTheme::AmgMbuxSupersport;
            blocker_state(h, c, ScrimStyle::ClusterOwn)
        },
    },
    OsdState {
        name: "59_blocker_own_carbon",
        caption: "Fit tab · Blocker style: Cluster's own, on a display with a case: the carbon plate",
        drive: false,
        setup: |h, c| {
            c.cockpit_hud_style = ClusterTheme::BoschDdu;
            blocker_state(h, c, ScrimStyle::ClusterOwn)
        },
    },
    OsdState {
        name: "60_type_logo_tjx",
        caption: "Type & logo tab · Logo shows: TJX logo (in its own colours, whatever car is driven)",
        drive: false,
        setup: |h, c| {
            c.logo_zone = LogoZone::Tjx;
            focus(h, c, RowId::LogoZone);
            Duration::ZERO
        },
    },
    OsdState {
        name: "61_type_logo_brand",
        caption: "Type & logo tab · Logo shows: Brand (the driven car's logo)",
        drive: false,
        setup: |h, c| {
            c.logo_zone = LogoZone::Brand;
            focus(h, c, RowId::LogoZone);
            Duration::ZERO
        },
    },
];

/// One OSD render for the gallery and the perf report.
pub struct OsdRender {
    /// State file stem.
    pub name: &'static str,
    /// Gallery caption.
    pub caption: &'static str,
    /// Full render (relative to the output folder).
    pub full: String,
    /// Thumbnail.
    pub thumb: String,
    /// The frame over the game capture and its thumbnail (with `--backdrop`).
    pub over: Option<(String, String)>,
    /// The 1:1 crop of the driving position (the states that show it).
    pub drive: Option<String>,
    /// Median GPU time of the whole OSD frame (live cluster included), ms.
    pub gpu_ms: Option<f64>,
    /// Fastest of the timed frames (closest to an uncontended GPU), ms.
    pub gpu_min_ms: Option<f64>,
    /// Draw calls.
    pub draws: u32,
}

/// Resizes `bg` to the render size (bilinear) for the over-the-game composites.
pub(crate) fn fit_backdrop(bg: &RgbaImage) -> RgbaImage {
    let mut out = vec![0u8; (W * H * 4) as usize];
    let (sw, sh) = (bg.width.max(1) as f32, bg.height.max(1) as f32);
    for y in 0..H {
        let fy = ((y as f32 + 0.5) * sh / H as f32 - 0.5).clamp(0.0, sh - 1.0);
        let (y0, ty) = (fy.floor() as u32, fy.fract());
        let y1 = (y0 + 1).min(bg.height - 1);
        for x in 0..W {
            let fx = ((x as f32 + 0.5) * sw / W as f32 - 0.5).clamp(0.0, sw - 1.0);
            let (x0, tx) = (fx.floor() as u32, fx.fract());
            let x1 = (x0 + 1).min(bg.width - 1);
            let px = |xx, yy| bg.pixel(xx, yy).unwrap_or([0, 0, 0, 255]);
            let (a, b, c, d) = (px(x0, y0), px(x1, y0), px(x0, y1), px(x1, y1));
            let i = ((y * W + x) * 4) as usize;
            for ch in 0..3 {
                let top = f32::from(a[ch]) * (1.0 - tx) + f32::from(b[ch]) * tx;
                let bot = f32::from(c[ch]) * (1.0 - tx) + f32::from(d[ch]) * tx;
                out[i + ch] = (top * (1.0 - ty) + bot * ty).round() as u8;
            }
            out[i + 3] = 255;
        }
    }
    RgbaImage {
        width: W,
        height: H,
        pixels: out,
    }
}

/// Attaches `bg` (already the render size) to the kit as the captured game frame, as the
/// overlay's refraction capture does with `"GlassRefraction": true`: the OSD's glass then bends it.
/// The texture must outlive the renders; [`clear_backing`] detaches it.
pub(crate) fn attach_world(ctx: &GpuContext, kit: &mut Kit, bg: &RgbaImage) -> fh6_kit::wgpu::Texture {
    use fh6_kit::wgpu;
    let size = wgpu::Extent3d {
        width: bg.width,
        height: bg.height,
        depth_or_array_layers: 1,
    };
    let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("preview-export world (backdrop)"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        // As the overlay's capture: encoded sRGB, decoded to light when sampled.
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    ctx.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bg.pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(bg.width * 4),
            rows_per_image: Some(bg.height),
        },
        size,
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    kit.set_refraction_source(Some((
        view,
        fh6_kit::Rect::from_xywh(0.0, 0.0, bg.width as f32, bg.height as f32),
    )));
    texture
}

/// The overlay frame composited over an opaque backdrop (premultiplied over).
pub(crate) fn over_image(fg: &RgbaImage, bg: &RgbaImage) -> RgbaImage {
    let mut pixels = bg.pixels.clone();
    for (o, f) in pixels.chunks_exact_mut(4).zip(fg.pixels.chunks_exact(4)) {
        let a = f32::from(f[3]) / 255.0;
        for c in 0..3 {
            o[c] = (f32::from(f[c]) + f32::from(o[c]) * (1.0 - a))
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    RgbaImage {
        width: fg.width,
        height: fg.height,
        pixels,
    }
}

/// The live cluster under the OSD and what drives it, as the overlay's render loop holds them.
struct Live {
    cluster: Box<dyn Cluster>,
    /// The charm pendant, as the overlay's render loop holds it next to the cluster.
    charm: Pendant,
    palette: Palette,
    logo: Logo,
    fonts: FontChoice,
    smoother: SignalSmoother,
    dyno: LiveDynoGenerator,
    view: View,
    /// The cluster's name, for the live zone's header.
    name: &'static str,
    t: f32,
}

impl Live {
    /// The cluster `cfg` selects for `view`, with its palette set on the kit, and its charm
    /// pendant (with the review states' preview-only declaration when `charm_override` names it).
    #[allow(clippy::too_many_arguments)]
    fn new(
        ctx: &GpuContext,
        kit: &mut Kit,
        tokens: &Tokens,
        assets: Option<&Path>,
        cars: &CarDatabase,
        logo: Logo,
        cfg: &AppConfig,
        view: View,
        charm_override: Option<(ClusterTheme, CharmDecl)>,
    ) -> Self {
        let theme = model::theme_for_view(cfg, view);
        let entry = registry::resolve(theme);
        let mut charm = Pendant::new(theme);
        if let Some((_, decl)) = charm_override.filter(|(t, _)| *t == theme) {
            charm = charm.with_declaration(decl);
        }
        let cluster = {
            let mut setup = kit.setup(&ctx.device, &ctx.queue, assets);
            charm.load_sprites(&mut setup);
            (entry.make)(&mut setup)
        };
        let palette = Palette::from_config(tokens, cfg, cars, 0, entry.family.key());
        kit.set_palette(palette);
        let mut dyno = LiveDynoGenerator::new();
        dyno.phase = 2.6;
        Self {
            cluster,
            charm,
            palette,
            logo,
            fonts: kit.font_choice(None),
            smoother: SignalSmoother::new(),
            dyno,
            view,
            name: model::theme_label(theme),
            t: 0.0,
        }
    }

    /// One frame of the dyno and the live cluster's `update`, then `then` with the frame the
    /// cluster got (the OSD's own `update` or `settle`).
    fn tick(&mut self, tokens: &Tokens, cfg: &AppConfig, then: impl FnOnce(&FrameInput<'_>)) {
        let data = self.dyno.tick(DT);
        let mut signals = self.smoother.update(&data, cfg, tokens, DT);
        signals.trip = trip_so_far(&data);
        signals.dyno = true;
        let input = FrameInput {
            telemetry: &data,
            signals: &signals,
            dt: DT,
            t: self.t,
            config: cfg,
            palette: &self.palette,
            tokens,
            fonts: self.fonts,
            logo: &self.logo,
            view: self.view,
            limiter_style: cfg.limiter_style,
            reduced_flash: cfg.limiter_style.reduced_flash(),
        };
        self.cluster.update(&input);
        self.charm.update(&input);
        then(&input);
        self.t += DT;
    }
}

/// The config every OSD render starts from.
fn review_config() -> AppConfig {
    AppConfig {
        current_camera_index: 3,
        cockpit_hud_style: ClusterTheme::LiquidGlass,
        custom_driver_name: crate::DRIVER_NAME.into(),
        ..AppConfig::default()
    }
}

/// Renders every OSD state into `out/osd/` (with `only`, the states whose name contains it).
#[allow(clippy::too_many_arguments)]
pub fn render_all(
    ctx: &GpuContext,
    kit: &mut Kit,
    tokens: &Tokens,
    assets: Option<&Path>,
    cars: &CarDatabase,
    out: &Path,
    timing: bool,
    backdrop: Option<&RgbaImage>,
    logos: &ReviewLogos,
    only: Option<&str>,
) -> Result<Vec<OsdRender>> {
    let target = Offscreen::new(&ctx.device, W, H);
    let frame = Frame::new((W, H));
    let backdrop = backdrop.map(|bg| Arc::new(fit_backdrop(bg)));
    // With a backdrop the glass bends it, as it bends the captured game in the overlay; the
    // over-black renders then show the backdrop inside the glass too.
    let _world = backdrop.as_ref().map(|bg| attach_world(ctx, kit, bg));
    let mut renders = Vec::new();
    let saver = Saver::new()?;
    // The first timed state also brings the GPU up from idle (about a second of frames), so every
    // state is timed at the clocks it runs at while the menu is open.
    let mut warm_up = FIRST_WARM_UP;
    for request in browse::requests(only)? {
        let mut cfg = AppConfig {
            logo_zone: logos.zone,
            ..review_config()
        };
        let mut host = review_host(tokens);
        host.set_fonts(kit.fonts().families());
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        let (id, caption, drive, now) = match request {
            browse::Request::State(s) => (s.name, s.caption, s.drive, (s.setup)(&mut host, &mut cfg)),
            browse::Request::Browse(entry) => (
                entry.snake,
                entry.display,
                false,
                browse::select(&mut host, &mut cfg, entry)?,
            ),
        };
        let view = host.edit_view();
        while host.prepare(kit, &ctx.device, &ctx.queue, assets, &cfg) {}
        let charm_override = host.ctl.edit.charm_override;
        let logo = logos.shown(cfg.logo_zone, host.revs() != RevsView::NoCar);
        let mut live = Live::new(ctx, kit, tokens, assets, cars, logo, &cfg, view, charm_override);
        // As the overlay does: the dyno runs on the current car's revs, near the top while a
        // revs row has focus and on the limiter while the Limiter light row has it. That row is
        // rendered 0.73 s after a press: from the other light to this one, on the limiter at once.
        let show = host.dyno_show(&cfg);
        if let DynoShow::Limiter(style) = show {
            live.dyno
                .set_engine(host.dyno_engine(), DynoShow::Limiter(style.step(1)));
        }
        live.dyno.set_engine(host.dyno_engine(), show);
        let palette = live.palette;
        let theme = model::theme_for_view(&cfg, view);
        let own = placement::layout(theme, &cfg, tokens, view, (W, H));
        let placed = binnacle::place(theme, &cfg, own);
        let base = placed.layout;
        for i in 0..45 {
            live.tick(tokens, &cfg, |input| {
                if i == 44 {
                    host.settle(input, kit, frame, &cfg);
                } else {
                    host.update(input, kit, frame, &cfg);
                }
            });
        }
        let layout = host.live_layout(&base, frame);
        let name = live.name;
        // As in the overlay: the real cover under the live cluster while a blocker row has focus
        // (Hood and chase resolve to opacity 0, so the soft pool stays).
        let fit = scrim::pinned(placement::scrim(theme, &cfg, tokens, view, (W, H)), &base);
        let blocker = Some(placed.scrim(fit))
            .filter(|fit| host.blocker_focused(&cfg) && fit.visible())
            .map(|fit| (fit, Wash::from_config(&cfg, palette.primary)));
        let mut img = RgbaImage {
            width: 0,
            height: 0,
            pixels: Vec::new(),
        };
        let mut gpu = Vec::new();
        let mut draws = 0;
        let mut passes = 0;
        let mut segments = 0;
        // Frame 1 queues missing glyphs; later frames are steady state and timed.
        // Timing: `warm_up` frames back to back (the GPU clocks up), then 20 timed frames.
        // Without timing: until every glyph is in the atlas, two frames at least.
        let frames = if timing {
            warm_up + TIMED_FRAMES
        } else {
            MAX_GLYPH_PASSES as u32
        };
        for f in 0..frames {
            {
                let mut p = kit.begin_frame(&layout);
                let backing = blocker.as_ref().map(|(fit, wash)| (fit, *wash));
                draw::live_backing(&mut p, backing);
                if let Some(seat) = placed.seat.as_ref().filter(|_| backing.is_some()) {
                    scrim::draw_seat(&mut p, seat, PlateLook::DEFAULT);
                }
                live.cluster.draw(&mut p, &layout);
                live.charm.draw(&mut p, &live.logo);
                host.draw(&mut p, &layout, &cfg, frame, now, name, LiveStatus::Dyno);
            }
            kit.set_underlay(host.underlay(now, &cfg));
            kit.set_world_veil(host.world_veil());
            kit.set_bloom(host.idle_dim(now, &cfg) >= 1.0);
            kit.set_pools(
                host.pools(&layout, frame, &cfg, blocker.as_ref().map(|(fit, _)| fit))
                    .as_slice(),
            );
            let mut encoder = ctx.device.create_command_encoder(&Default::default());
            let stats = kit.render(
                &ctx.device,
                &ctx.queue,
                &mut encoder,
                target.view(),
                OFFSCREEN_FORMAT,
                (W, H),
                1.0,
            );
            draws = stats.draw_calls;
            passes = stats.passes;
            segments = kit.scene().segment_count();
            let complete = !timing && f > 0 && kit.scene().missing_glyph_count() == 0;
            let last = complete || f + 1 == frames;
            if last {
                target.copy_out(&mut encoder);
            }
            ctx.queue.submit(Some(encoder.finish()));
            if last {
                img = target.read(&ctx.device)?;
            }
            if timing && f >= warm_up {
                if let Some(d) = kit.gpu_time(&ctx.device) {
                    gpu.push(d.as_secs_f64() * 1000.0);
                }
            }
            if last {
                break;
            }
        }
        if ctx.has_failed() {
            return Err(format!("wgpu reported an error rendering OSD {id}").into());
        }
        warm_up = WARM_UP;
        gpu.sort_by(f64::total_cmp);
        let gpu_ms = gpu.get(gpu.len() / 2).copied();
        let gpu_min_ms = gpu.first().copied();
        let full = out.join("osd").join(format!("{id}.png"));
        let thumb = out.join("_thumbs/osd").join(format!("{id}.png"));
        let over_game = backdrop.as_ref().map(|bg| {
            let file = format!("{id}_over_game.png");
            let (full, thumb) = (out.join("osd").join(&file), out.join("_thumbs/osd").join(&file));
            (Arc::clone(bg), full, thumb)
        });
        let drive_path = drive.then(|| out.join("osd").join(format!("{id}_drive.png")));
        let render = OsdRender {
            name: id,
            caption,
            full: rel(out, &full),
            thumb: rel(out, &thumb),
            over: over_game
                .as_ref()
                .map(|(_, full, thumb)| (rel(out, full), rel(out, thumb))),
            drive: drive_path.as_deref().map(|path| rel(out, path)),
            gpu_ms,
            gpu_min_ms,
            draws,
        };
        saver.save(move || {
            let shown = img.over([0, 0, 0]);
            save::png(&shown, &full)?;
            save::png(&shown.downsample(THUMB_FACTOR), &thumb)?;
            let mut seen = shown;
            if let Some((bg, full, thumb)) = over_game {
                seen = over_image(&img, &bg);
                save::png(&seen, &full)?;
                save::png(&seen.downsample(THUMB_FACTOR), &thumb)?;
            }
            if let Some(path) = drive_path {
                let [x, y, w, h] = DRIVE_CROP;
                save::png(&seen.crop(x, y, w, h), &path)?;
            }
            Ok(())
        })?;
        println!(
            "OSD {:<24} {:>6.3} ms GPU median  {:>6.3} min  {:>3} draws  {:>2} passes  {:>2} segments",
            id,
            gpu_ms.unwrap_or(f64::NAN),
            gpu_min_ms.unwrap_or(f64::NAN),
            draws,
            passes,
            segments
        );
        renders.push(render);
    }
    saver.finish()?;
    clear_backing(kit);
    Ok(renders)
}

/// Takes the OSD's dim and pools off the kit, so what is rendered next (the scrim sheets, a
/// cluster) does not get them.
pub(crate) fn clear_backing(kit: &mut Kit) {
    kit.set_underlay(0.0);
    kit.set_pools(&[]);
    kit.set_refraction_source(None);
}

/// Renders both motion runs, and returns the product page's reel: the [`SEQUENCE`]'s.
#[allow(clippy::too_many_arguments)]
pub fn render_sequence(
    ctx: &GpuContext,
    kit: &mut Kit,
    tokens: &Tokens,
    assets: Option<&Path>,
    cars: &CarDatabase,
    logos: &ReviewLogos,
    out: &Path,
) -> Result<Vec<String>> {
    render_motion(ctx, kit, tokens, assets, cars, logos, out, &KEYBOARD_HOLD)?;
    render_motion(ctx, kit, tokens, assets, cars, logos, out, &SEQUENCE)
}

/// Renders `run` over OLED black into its folder, every frame at half size, and returns every
/// [`REEL_STEP`]th frame as a thumbnail (paths relative to `out`). The OSD is stepped as the
/// overlay's render loop steps it: input, `prepare`, the live cluster's `update`, the OSD's
/// `update`, then the draw.
#[allow(clippy::too_many_arguments)]
fn render_motion(
    ctx: &GpuContext,
    kit: &mut Kit,
    tokens: &Tokens,
    assets: Option<&Path>,
    cars: &CarDatabase,
    logos: &ReviewLogos,
    out: &Path,
    run: &Motion,
) -> Result<Vec<String>> {
    let target = Offscreen::new(&ctx.device, W, H);
    let frame = Frame::new((W, H));
    let mut cfg = AppConfig {
        logo_zone: logos.zone,
        ..run.config()
    };
    let view = View::Cockpit;
    let logo = logos.shown(cfg.logo_zone, true);
    let mut live = Live::new(ctx, kit, tokens, assets, cars, logo, &cfg, view, None);
    // The dash is already running when the menu opens.
    for _ in 0..45 {
        live.tick(tokens, &cfg, |_| {});
    }
    let mut host = review_host(tokens);
    host.set_fonts(kit.fonts().families());
    // The overlay builds the first card's dashes while it is hidden.
    while host.warm(kit, &ctx.device, &ctx.queue, assets, &cfg, view) {}
    run.open(&mut host, &cfg);
    let base = placement::layout(model::theme_for_view(&cfg, view), &cfg, tokens, view, (W, H));
    let dir = out.join("osd").join(run.dir);
    let thumbs = out.join("_thumbs/osd").join(run.dir);
    std::fs::create_dir_all(&dir)?;
    std::fs::create_dir_all(&thumbs)?;
    let saver = Saver::new()?;
    let mut reel = Vec::new();
    for f in 0..run.frames {
        let input = run.input(f, &cfg);
        let now = input.now;
        host.step(&input, &mut cfg);
        host.prepare(kit, &ctx.device, &ctx.queue, assets, &cfg);
        live.tick(tokens, &cfg, |input| host.update(input, kit, frame, &cfg));
        let layout = host.live_layout(&base, frame);
        {
            let mut p = kit.begin_frame(&layout);
            live.cluster.draw(&mut p, &layout);
            live.charm.draw(&mut p, &live.logo);
            host.draw(&mut p, &layout, &cfg, frame, now, live.name, LiveStatus::Dyno);
        }
        kit.set_underlay(host.underlay(now, &cfg));
        kit.set_world_veil(host.world_veil());
        kit.set_pools(host.pools(&layout, frame, &cfg, None).as_slice());
        let mut encoder = ctx.device.create_command_encoder(&Default::default());
        kit.render(
            &ctx.device,
            &ctx.queue,
            &mut encoder,
            target.view(),
            OFFSCREEN_FORMAT,
            (W, H),
            1.0,
        );
        target.copy_out(&mut encoder);
        ctx.queue.submit(Some(encoder.finish()));
        let img = target.read(&ctx.device)?;
        let file = format!("frame_{f:03}.png");
        let path = dir.join(&file);
        let thumb = (f % REEL_STEP == 0).then(|| thumbs.join(&file));
        reel.extend(thumb.as_deref().map(|thumb| rel(out, thumb)));
        saver.save(move || {
            let shown = img.over([0, 0, 0]);
            save::png(&shown.downsample(SEQUENCE_FACTOR), &path)?;
            thumb.map_or(Ok(()), |thumb| save::png(&shown.downsample(THUMB_FACTOR), &thumb))
        })?;
    }
    saver.finish()?;
    clear_backing(kit);
    if ctx.has_failed() {
        return Err(format!("wgpu reported an error rendering the OSD's {}", run.dir).into());
    }
    println!(
        "OSD {}: {} frames at 60 fps written to {}",
        run.dir,
        run.frames,
        dir.display()
    );
    Ok(reel)
}

/// A path relative to the export folder, as `osd/index.html` links it.
fn from_page(p: &str) -> String {
    p.strip_prefix("osd/").map_or_else(|| format!("../{p}"), str::to_owned)
}

/// `s` with its first letter in upper case (a state's caption after its tab, as a card title).
fn capitalised(s: &str) -> String {
    let mut chars = s.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// Writes `osd/index.html`: the OSD's product page (no script). A hero with the OSD over the
/// game, the motion sequence as a looping reel (`reel`, from [`render_sequence`]), the driving
/// position the camera rows show, every state as a card, and the GPU table.
pub fn write_page(out: &Path, renders: &[OsdRender], reel: &[String], adapter: &str) -> std::io::Result<()> {
    let ms = |v: Option<f64>| v.map_or_else(|| "n/a".to_string(), |v| format!("{v:.3} ms"));
    let worst = renders.iter().filter_map(|r| r.gpu_ms).reduce(f64::max);
    let shown = |r: &OsdRender| match &r.over {
        Some((full, thumb)) => (from_page(full), from_page(thumb)),
        None => (from_page(&r.full), from_page(&r.thumb)),
    };
    let hero = renders.first().map(shown).unwrap_or_default();
    let mut h = String::new();
    let _ = write!(
        h,
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>Liquid Glass OSD · FH6 WheelDash</title><style>{PAGE_CSS}\
         .grid3{{display:grid;grid-template-columns:repeat(3,1fr);gap:20px}}\
         @media (max-width:1200px){{.grid3{{grid-template-columns:1fr}}}}\
         .reel.osd img{{animation-name:osdreel;animation-duration:{reel_s}s;\
         animation-delay:calc(var(--i)*{reel_s}s/{reel_n})}}\
         @keyframes osdreel{{0%{{opacity:1}}{reel_pct:.4}%{{opacity:0}}100%{{opacity:0}}}}</style></head><body>\
         <header class=\"bar\"><span class=\"mark\">FH6 WHEELDASH</span>\
         <span class=\"crumb\">Settings menu</span><span class=\"pill\">Liquid Glass</span></header><main>\
         <section class=\"hero\"><div><p class=\"eyebrow\">Settings menu · controller first</p>\
         <h1>Liquid Glass OSD</h1><p class=\"lede\">Hold View to open it over the paused game: the live \
         cluster on the left, six tabs of clear synthetic sapphire on the right, and every change lands on the \
         live view at once. It reads the D-pad, LB, RB, View and Menu only; A, B, X and Y stay with your \
         gearbox.</p><dl class=\"facts\">\
         <div><dt>GPU at 4K</dt><dd>{worst}</dd><dd class=\"sub\">slowest of {n} states · budget {BUDGET_MS} ms</dd></div>\
         <div><dt>Tabs</dt><dd>{tabs}</dd></div><div><dt>Opens with</dt><dd>View, held</dd></div></dl></div>\
         <a class=\"stage\" href=\"{full}\"><img src=\"{thumb}\" alt=\"The OSD over the paused game\"></a></section>",
        worst = ms(worst),
        n = renders.len(),
        tabs = Tab::ALL.len(),
        full = hero.0,
        thumb = hero.1,
        // Half speed: each reel frame stands for `REEL_STEP` frames of 1/60 s.
        reel_s = reel.len() as f32 * REEL_STEP as f32 * DT * 2.0,
        reel_n = reel.len().max(1),
        reel_pct = 100.0 / reel.len().max(1) as f32,
    );
    if !reel.is_empty() {
        h.push_str(
            "<section><h2>In motion</h2><p class=\"note\">At half speed: the menu opens on the cockpit FOV row, \
             right is held for a second, focus moves down a row, and RB changes the tab. The glass forms by \
             thickness, the platter stretches toward the next row and settles, and nothing flashes.</p>\
             <div class=\"reel osd\">",
        );
        for (i, frame) in reel.iter().enumerate() {
            let _ = write!(
                h,
                "<img style=\"--i:{i}\" src=\"{src}\" alt=\"{alt}\">",
                src = from_page(frame),
                alt = if i == 0 { "the OSD's motion sequence" } else { "" },
            );
        }
        h.push_str("</div></section>");
    }
    let drives: Vec<&OsdRender> = renders.iter().filter(|r| r.drive.is_some()).collect();
    if !drives.is_empty() {
        h.push_str(
            "<section><h2>Driving position</h2><p class=\"note\">On the camera rows the focus echo lifts and \
             the driving position comes up under it: Blender renders of a carbon bucket seat, the wheel and the \
             dash, at your seat height and wheel offset, with your eye, the default eye and the cockpit FOV&#8217;s \
             fan. The part the focused row moves lights along its edges in the accent. These crops are 1:1.</p>\
             <div class=\"grid3\">",
        );
        for r in drives {
            let _ = write!(
                h,
                "<figure><a href=\"{full}\"><img src=\"{crop}\" alt=\"{cap}\"></a>\
                 <figcaption><b>{cap}</b></figcaption></figure>",
                full = shown(r).0,
                crop = r.drive.as_deref().map(from_page).unwrap_or_default(),
                cap = inline_html(&capitalised(r.caption.split(" · ").nth(1).unwrap_or(r.caption))),
            );
        }
        h.push_str("</div></section>");
    }
    h.push_str("<section><h2>States</h2><div class=\"grid\">");
    for r in renders {
        let (full, thumb) = shown(r);
        let _ = write!(
            h,
            "<figure><a href=\"{full}\"><img src=\"{thumb}\" alt=\"{cap}\"></a>\
             <figcaption><b>{cap}</b><span>{gpu}</span></figcaption></figure>",
            cap = inline_html(r.caption),
            gpu = ms(r.gpu_ms),
        );
    }
    h.push_str(
        "</div></section><section><h2>Review data</h2><details><summary>GPU per state (whole frame, live \
         cluster included)</summary><table><tr><th>State</th><th>GPU median</th><th>GPU min</th><th>Draws</th></tr>",
    );
    for r in renders {
        let ok = r
            .gpu_ms
            .map(|g| if g < BUDGET_MS { "ok" } else { "bad" })
            .unwrap_or_default();
        let _ = write!(
            h,
            "<tr><td>{name}</td><td class=\"{ok}\">{gpu}</td><td>{min}</td><td>{draws}</td></tr>",
            name = r.name,
            gpu = ms(r.gpu_ms),
            min = ms(r.gpu_min_ms),
            draws = r.draws,
        );
    }
    let _ = writeln!(
        h,
        "</table></details><p class=\"note\" style=\"margin-top:18px\">Spec: <code>docs/design/OSD.md</code>. \
         Rendered on {adapter} at 3840 × 2160; GPU times count only from a real GPU.</p></section></main></body></html>",
        adapter = inline_html(adapter),
    );
    let page = out.join("osd").join("index.html");
    std::fs::write(&page, h).map_err(|e| std::io::Error::new(e.kind(), format!("{}: {e}", page.display())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_links_files_from_its_own_folder() {
        assert_eq!(from_page("osd/06_fit_fov.png"), "06_fit_fov.png");
        assert_eq!(from_page("_thumbs/osd/06_fit_fov.png"), "../_thumbs/osd/06_fit_fov.png");
    }

    #[test]
    fn a_card_title_starts_with_a_capital() {
        assert_eq!(
            capitalised("cockpit FOV: the echo lifts"),
            "Cockpit FOV: the echo lifts"
        );
        assert_eq!(capitalised("éclat"), "Éclat");
        assert_eq!(capitalised(""), "");
    }

    #[test]
    fn the_sequence_holds_right_for_a_full_second_and_ends_released() {
        assert_eq!(SEQUENCE.held(0), 0);
        let held = (0..SEQUENCE.frames).filter(|f| SEQUENCE.held(*f) == RIGHT).count();
        assert_eq!(held, 60, "WCAG's count test needs one second of the held state");
        assert_eq!(SEQUENCE.held(110), DOWN);
        assert_eq!(SEQUENCE.held(146), RB);
        for run in [&SEQUENCE, &KEYBOARD_HOLD] {
            assert_eq!(run.held(run.frames - 1), 0, "{}", run.dir);
            assert!(
                run.steps.windows(2).all(|w| w[0].0 < w[1].0),
                "{}: steps are in frame order",
                run.dir
            );
        }
    }

    #[test]
    fn lb_held_on_the_keyboard_goes_back_to_the_name() {
        // One letter at once, none before 0.4 s, then ten a second.
        let mut cfg = KEYBOARD_HOLD.config();
        let mut host = review_host(&Tokens::default());
        KEYBOARD_HOLD.open(&mut host, &cfg);
        let mut names = Vec::new();
        for f in 0..KEYBOARD_HOLD.frames {
            host.step(&KEYBOARD_HOLD.input(f, &cfg), &mut cfg);
            names.push(host.ctl.keyboard().result().to_owned());
        }
        assert_eq!(names[23], "TJX WHEELDASH");
        assert_eq!(names[24], "TJX WHEELDAS", "the press takes one at once");
        assert_eq!(names[47], "TJX WHEELDAS", "a press of under 0.4 s takes no second");
        assert_eq!(names[49], "TJX WHEELDA");
        assert_eq!(names[98], "TJX", "then ten a second");
        assert_eq!(names.last().map(String::as_str), Some("TJX"));
    }

    #[test]
    fn the_fit_tab_is_rendered_with_the_row_the_overlay_has() {
        // The overlay can learn where a car's own dash stands, so it offers "Fit factory dash".
        let cfg = review_config();
        let mut host = review_host(&Tokens::default());
        host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
        assert!(host.focus_row(Tab::Fit, RowId::LearnGauges, &cfg));
        // And in each state it can be in, one picture each.
        let shown: Vec<LearnStatus> = STATES
            .iter()
            .filter(|s| s.name.contains("_fit_row_"))
            .map(|s| {
                (s.setup)(&mut host, &mut review_config());
                host.fit().learn_status()
            })
            .collect();
        assert_eq!(shown, LearnStatus::ALL);
    }

    #[test]
    fn the_logo_shows_row_has_a_picture_of_each_choice() {
        let mut shown = Vec::new();
        for state in STATES.iter().filter(|s| s.name.contains("_type_logo_")) {
            let mut cfg = review_config();
            let mut host = review_host(&Tokens::default());
            host.open(&cfg, View::Cockpit, cfg.cockpit_anchor_x as f32);
            (state.setup)(&mut host, &mut cfg);
            shown.push(cfg.logo_zone);
        }
        shown.sort_by_key(|z| LogoZone::ALL.iter().position(|a| a == z));
        assert_eq!(shown, LogoZone::ALL);
    }

    #[test]
    fn the_drive_states_are_the_camera_rows_that_show_it() {
        let drive: Vec<&str> = STATES.iter().filter(|s| s.drive).map(|s| s.name).collect();
        assert_eq!(drive, ["06_fit_fov", "12_fit_seat_height", "13_fit_wheel_offset"]);
        let [x, y, w, h] = DRIVE_CROP;
        assert!(x + w <= W && y + h <= H);
    }
}
