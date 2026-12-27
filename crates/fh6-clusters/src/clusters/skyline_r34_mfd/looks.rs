//! The driver's options as pictures, for the look check: every page of the display, every preset, the
//! dash without its housing, and km/h. The shared preview tool draws a dash with its defaults only.
//!
//! `R34_LOOKS=<folder> cargo test -p fh6-clusters --lib skyline_r34_mfd::looks` writes them, on a graphics
//! card; without the variable the test ends at once.
use super::*;
use crate::review::{DriveContext, Driver, ReviewState, HELD_STATES, STATES};
use crate::{housing, placement, registry};
use fh6_core::telemetry::FH6TelemetryData;
use fh6_gpu::GpuContext;
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{Kit, View};
use std::path::{Path, PathBuf};

const SIZE: (u32, u32) = (3840, 2160);
/// The unit in the 4K frame, with 8 px round it.
const CROP: [u32; 4] = [1192, 1509, 1456, 532];
const DT: f32 = 1.0 / 60.0;

/// One picture: its name, the options in it, and whether the car drives all four wheels.
struct Look {
    name: &'static str,
    options: &'static [(&'static str, &'static str)],
    all_wheels: bool,
    housing: bool,
    state: ReviewState,
}

const fn look(name: &'static str, options: &'static [(&'static str, &'static str)], state: ReviewState) -> Look {
    Look {
        name,
        options,
        all_wheels: false,
        housing: true,
        state,
    }
}

fn looks() -> Vec<Look> {
    let [_, cruise, limiter, drift] = STATES;
    let shift = HELD_STATES[0];
    let awd = |l: Look| Look { all_wheels: true, ..l };
    let bare = |l: Look| Look { housing: false, ..l };
    vec![
        look("history_boost", &[("SkylineR34MfdPage", "History")], cruise),
        awd(look("history_boost_awd", &[("SkylineR34MfdPage", "History")], drift)),
        look(
            "history_torque",
            &[("SkylineR34MfdPage", "History"), ("SkylineR34MfdGraph", "Torque")],
            limiter,
        ),
        awd(look("page_g_awd", &[("SkylineR34MfdPage", "G")], drift)),
        look("preset_day", &[("SkylineR34MfdPreset", "StockDay")], cruise),
        look("preset_nismo_black", &[("SkylineR34MfdPreset", "NismoBlack")], cruise),
        look("preset_nismo_white", &[("SkylineR34MfdPreset", "NismoWhite")], cruise),
        look(
            "preset_nismo_white_shift",
            &[("SkylineR34MfdPreset", "NismoWhite")],
            shift,
        ),
        look("kmh", &[("SpeedUnit", "Kmh")], cruise),
        bare(look("housing_off", &[], cruise)),
        bare(look("housing_off_limiter", &[], limiter)),
    ]
}

/// Half a minute of driving that ends where `end` stands: pulls through the gears with the turbo coming
/// and going, and the G of a winding road.
fn half_a_minute(end: &FH6TelemetryData, k: u32, frames: u32) -> FH6TelemetryData {
    let left = (frames - k) as f32 * DT;
    let pull = (left / 3.7).fract();
    let load = if pull < 0.12 {
        0.1
    } else {
        (1.25 * (1.0 - pull)).clamp(0.25, 1.0)
    };
    let bend = (left * 0.9).sin() * (0.5 + 0.5 * (left * 0.23).cos());
    FH6TelemetryData {
        current_engine_rpm: 4200.0 + 3900.0 * (1.0 - pull),
        accel: (load * 255.0) as u8,
        boost_psi: 19.5 * load - 4.0,
        power_watts: 300_000.0 * load * (0.55 + 0.45 * (1.0 - pull)),
        acceleration_x: 9.0 * bend,
        acceleration_z: 5.5 * (load - 0.45),
        ..end.clone()
    }
}

/// The pictures' folder, if somebody asked for them.
fn folder() -> Option<PathBuf> {
    std::env::var_os("R34_LOOKS").map(PathBuf::from)
}

#[test]
fn the_options_as_pictures() {
    let Some(out) = folder() else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets = root.join("assets");
    let gpu = GpuContext::headless().expect("a graphics card");
    let tokens = Tokens::load(&root.join("data/design_tokens.json")).expect("the tokens");
    let mut kit = Kit::new(&gpu.device, &gpu.queue, tokens.clone()).expect("the kit");
    kit.fonts_mut().load_dir(&assets.join("fonts")).expect("the fonts");
    kit.bind_font_roles();
    let entry = registry::entry(ClusterTheme::SkylineR34Mfd).expect("in the registry");
    let palette = Palette::family(&tokens, entry.family.key());
    kit.set_palette(palette);
    let target = Offscreen::new(&gpu.device, SIZE.0, SIZE.1);
    std::fs::create_dir_all(&out).expect("the folder");
    for look in looks() {
        let mut cfg = AppConfig {
            custom_driver_name: "TJX".into(),
            ..AppConfig::default()
        };
        for &(key, value) in look.options {
            if key == "SpeedUnit" {
                cfg.speed_unit = value.parse().expect("a unit");
            } else {
                cfg.extra.insert(key.into(), value.into());
            }
        }
        housing::set(&mut cfg, ClusterTheme::SkylineR34Mfd, look.housing);
        let logo = Logo {
            custom_name: "TJX".into(),
            ..Logo::default()
        };
        let layout = placement::layout(ClusterTheme::SkylineR34Mfd, &cfg, &tokens, View::Cockpit, SIZE);
        let mut dash = (entry.make)(&mut kit.setup(&gpu.device, &gpu.queue, Some(&assets)));
        let ctx = DriveContext {
            config: &cfg,
            palette: &palette,
            tokens: &tokens,
            fonts: kit.font_choice(None),
            logo: &logo,
            view: View::Cockpit,
            limiter_style: LimiterStyle::Strobe,
        };
        let mut end = look.state.telemetry();
        end.drivetrain_type = if look.all_wheels { 2 } else { 1 };
        let mut driver = Driver::new();
        for k in 0..1800 {
            driver.step(dash.as_mut(), &half_a_minute(&end, k, 1800), &ctx, DT);
        }
        for _ in 0..=30 {
            driver.step(dash.as_mut(), &end, &ctx, DT);
        }
        let mut picture = None;
        for _ in 0..16 {
            dash.draw(&mut kit.begin_frame(&layout), &layout);
            let missing = kit.scene().missing_glyph_count();
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            kit.render(
                &gpu.device,
                &gpu.queue,
                &mut encoder,
                target.view(),
                OFFSCREEN_FORMAT,
                SIZE,
                1.0,
            );
            target.copy_out(&mut encoder);
            gpu.queue.submit(Some(encoder.finish()));
            picture = Some(target.read(&gpu.device).expect("the picture"));
            if missing == 0 {
                break;
            }
        }
        let picture: RgbaImage = picture.expect("drawn");
        let [x, y, w, h] = CROP;
        let file = out.join(format!("{}.png", look.name));
        picture.crop(x, y, w, h).over([0, 0, 0]).save_png(&file).expect("saved");
        println!("{}", file.display());
    }
}
