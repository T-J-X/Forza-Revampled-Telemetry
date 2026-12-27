//! Headless 4K preview exporter on `fh6-kit`.
//!
//! For every dash, in the catalog's browse order (`fh6_clusters::catalog::in_browse_order`), and
//! each of the four review states it warms the cluster up through `update` with a real `dt` (springs settle, strobes run), renders
//! one 3840x2160 frame on the GPU exactly as the overlay would, and writes:
//! - `mockups/kit/<Cluster>/<state>.png`: the 4K frame over OLED black;
//! - `mockups/_thumbs/kit/<Cluster>/<state>.png`: a 960x540 box-downsample of that frame;
//! - `mockups/index.html`: a script-free gallery with badges computed from the renders (GPU time,
//!   draw calls, colour budget shares);
//! - `mockups/osd/`: the kit OSD (every tab, focus, slider, keyboard and remap states) with
//!   GPU timings, its 180-frame motion sequence (`sequence/`, half size) and its product page
//!   `index.html`; `--backdrop PNG` also writes each state composited over a game frame;
//! - the OEM scrim at 0/50/100% on the kit (`fit::scrims`).
//!
//! `--fit` renders only the Phase 8 cockpit fit review into `mockups/fit/` (see `fit.rs`).
//!
//! `--osd` renders only the OSD (states, sequence and page) into `mockups/osd/`; `--osd-state
//! <name>` renders only the states whose name contains `<name>`, without the sequence and the
//! page (both skip the clusters, the scrims and the gallery). With `--osd-state browse:LiquidGlass`
//! the host moves into the requested card, visits the next one and comes back. It also tries the
//! outside-frame switch in both positions where offered. `browse:all` does this for every selectable
//! dashboard. The final cards are written to `osd/<module>.png` and `_thumbs/osd/<module>.png`.
//!
//! `--cluster <Name>` renders only one catalog cluster's review set into `mockups/<Theme>/`
//! (4 states per view at 4K, crops, in-cockpit composites, the 60-frame sequence; `cluster.rs`),
//! plus the held rev-limiter review (rev-limiter spec S7): the held "at shift, under limiter" and
//! limiter states (`h1_shift_held`, `h2_limiter_held`) and the 96-frame held sequence
//! (`held_sequence/`). These are extra review renders; the four golden states are unchanged.
//! `--stills` leaves out both sequences and the page, for trying a look: in 27 sets the motion
//! frames took 88% of the time. The flash audit, the gate and the panel need the full set.
//! `--layers` also saves each still as `<state>_premul.png` with the GPU's premultiplied sRGB
//! bytes and original alpha. Composite these over dimmed dashboards with premultiplied over.
//! `--housing on|off` selects the OSD's frame on a dash that has the switch. Both options need
//! `--cluster NAME`. The housing choices have their own output folders unless `--out` is set.
//!
//! `--revs-motion` with `--cluster NAME` writes only the car-aware revs sequences
//! (`fh6_clusters::review::revs_sequence_frame`: a car with a learned limiter, shift point and
//! top gear) to `<out>/<Name>/revs_motion/`: every frame for a packet whose `EngineMaxRpm` is the
//! car's real limiter, the middle of each hold for one that says 8% more, every frame of an
//! engine that bounces off its limiter by 3, 5 and 8% and then falls in the same gear
//! (`revs_bounce_frame`), every frame of a two-second pull in first gear (`revs_pull_frame`), and
//! `key.csv` with each frame's rev signals; the hood view's folders start with `hood_`. With `--limiter-style breath` or `steady` the folder is
//! `revs_motion_breath/` or `revs_motion_steady/`.
//!
//! `--max-rpm RPM` sets the review car's `EngineMaxRpm` (default 8,700, the golden review car)
//! for a low- or high-rpm car: every state's rpm scale with it, and the output goes to
//! `mockups/max-rpm-<RPM>/` unless `--out` says otherwise.
//!
//! `--limiter-style strobe|breath|steady` sets the driver's limiter style (the config's
//! `LimiterStyle`; default Strobe, the golden one) for the dashes of the whole run and of
//! `--cluster`, so a review can see each style in motion (the sequences and the held sequence);
//! with another style than Strobe the output goes to `mockups/limiter-<style>/` unless `--out`
//! says otherwise. The OSD states set their own.
//!
//! `--face-light real|dim|dark` sets the driver's Face light (the config's `FaceLight`; default
//! Real, the golden one) for the dashes of the whole run, of `--cluster` and of `--fit`: how
//! bright a recreation dash shows its still print and metal
//! (`fh6_clusters::common::face_light`). With another choice than Real the output goes to
//! `mockups/face-<choice>/` unless `--out` says otherwise. The OSD states set their own, and
//! `--revs-motion` renders Real only.
//!
//! `--steer N` with `--cluster` holds the wheel at N, from -127 (full left) to 127 (full right), in
//! every state and sequence, for a dash whose parts turn with the wheel; the review states steer
//! straight ahead. The output goes to `mockups/steer-<N>/` unless `--out` says otherwise.
//!
//! `--frames N` sets the warm-up length (default 30 frames at 60 Hz).
//! Every logo zone shows TJX's own logo (`assets/logos/own/`), as the game does for the menu's
//! "TJX logo". `--car ORDINAL` shows that car's brand logo instead (0: no car, the custom name),
//! and `--logo-zone Brand|Name|Both|TJX` another choice of the config's `LogoZone`; the brand is
//! then that of `--car`, else of car 4122, the 2025 BMW M4 CS. A dial is loaded from
//! `assets/logos/` in one call (`LogoIndex::load_dial`; the app loads it on a worker thread).
//! `--car-colours` with `--cluster NAME` draws the dash in the colours the game gives the car of
//! `--car` (`Palette::for_car`, the default colour mode) instead of its family's: many brands'
//! first colour is close to the alarm red. Without `--car` they are those of car 3667, the 2021
//! Porsche 911 GT3, one of these brands. The output goes to `mockups/car-colours-<ORDINAL>/`
//! unless `--out` says otherwise.
//! `--no-assets` renders what a player without the asset folder sees: every dash and the OSD are
//! built with no assets (`assets: None`, as `fh6-app` does when `assets/` is missing), no pack
//! fonts are loaded, the OSD gets an empty car database and the logo zone shows only the custom
//! name. The reference backdrops still load. Its output goes to `mockups/no-assets/` unless
//! `--out` says otherwise, so the normal renders are not overwritten.
//! `--fonts` renders only the category type-set specimen sheets into `mockups/fonts/` (see
//! `fonts.rs` and `docs/design/fonts.md`).
//!
//! Worker threads finish and write the pictures while the next frame renders (`save.rs`); every
//! file is complete before the run ends.
mod cluster;
mod fit;
mod fonts;
mod gallery;
mod osd;
mod save;

use fh6_clusters::review::{DriveContext, Driver, STATES};
use fh6_clusters::{catalog, placement, registry};
use fh6_core::{AppConfig, CarDatabase, FaceLight, LimiterStyle, LogoZone};
use fh6_gpu::GpuContext;
use fh6_kit::logo::{BrandId, LogoIndex, OWN_BRAND};
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{Kit, Logo, Palette, Tokens, View};
use gallery::{Badges, Render};
use save::Saver;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const W: u32 = 3840;
const H: u32 = 2160;
const THUMB_FACTOR: u32 = 4;
const DT: f32 = 1.0 / 60.0;
/// Most frames a render is repeated while glyphs are still being added to the atlas.
const MAX_GLYPH_PASSES: usize = 16;
/// The car whose brand a logo zone shows when it asks for one and no `--car` names it (`--logo-zone
/// Both`, the OSD states that show a brand): the 2025 BMW M4 CS.
const BRAND_CAR: i32 = 4122;
/// The car whose colours `--car-colours` takes when no `--car` names one: the 2021 Porsche 911 GT3,
/// whose brand's first colour is close to the alarm red.
const COLOURS_CAR: i32 = 3667;
/// The driver's custom name in every preview config: what a dash's greeting says, and what the
/// logo zone falls back to.
pub(crate) const DRIVER_NAME: &str = "TJX";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug)]
struct Args {
    fit: bool,
    frames: u32,
    out: Option<PathBuf>,
    cluster: Option<String>,
    /// With `--cluster`: the states only, no motion sequences and no page.
    stills: bool,
    layers: bool,
    housing: Option<bool>,
    backdrop: Option<PathBuf>,
    osd: bool,
    osd_state: Option<String>,
    no_timing: bool,
    /// The car whose brand to show (`--car`; 0 for no car).
    car: Option<i32>,
    /// With `--cluster`: the car's own colours instead of the family's (`--car-colours`).
    car_colours: bool,
    no_assets: bool,
    /// What every logo zone shows (`--logo-zone`; the config's `LogoZone`). See [`Args::zone`].
    logo_zone: Option<LogoZone>,
    fonts: bool,
    /// The plate study's cars (`--plate-study FILE`, with `--fit`).
    plate_study: Option<PathBuf>,
    /// The review car's `EngineMaxRpm` (`--max-rpm`; default 8,700, the golden review car).
    max_rpm: f32,
    /// The driver's limiter style (`--limiter-style`; default Strobe, the golden one).
    limiter_style: LimiterStyle,
    /// The driver's Face light (`--face-light`; default Real, the golden one).
    face_light: FaceLight,
    /// Only the car-aware revs sequence of `--cluster` (`--revs-motion`).
    revs_motion: bool,
    /// Where the wheel is held (`--steer`; default 0, straight ahead).
    steer: i8,
}

/// `EngineMaxRpm` of the review car every golden state uses.
const REVIEW_MAX_RPM: f32 = 8700.0;

impl Args {
    /// True when `--max-rpm` asks for another car than the golden review car.
    fn other_car_rpm(&self) -> bool {
        self.max_rpm != REVIEW_MAX_RPM
    }

    /// True when `--limiter-style` asks for another style than the golden one (Strobe).
    fn other_limiter_style(&self) -> bool {
        self.limiter_style != LimiterStyle::Strobe
    }

    /// True when `--face-light` asks for another choice than the golden one (Real).
    fn other_face_light(&self) -> bool {
        self.face_light != FaceLight::Real
    }

    /// What the logo zones of the run show: `--logo-zone`, else the brand of `--car`, else TJX's
    /// own logo (TJX, 2026-12-22: "For all dashes instead of using Porsche use my logo").
    fn zone(&self) -> LogoZone {
        let unnamed = if self.car.is_some() {
            LogoZone::Brand
        } else {
            LogoZone::Tjx
        };
        self.logo_zone.unwrap_or(unnamed)
    }

    /// The car whose colours `--car-colours` gives the dash.
    fn colours_car(&self) -> i32 {
        self.car.unwrap_or(COLOURS_CAR)
    }
}

/// Reads the arguments after the program's name.
fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args> {
    let mut args = Args {
        fit: false,
        frames: 30,
        out: None,
        cluster: None,
        stills: false,
        layers: false,
        housing: None,
        backdrop: None,
        osd: false,
        osd_state: None,
        no_timing: false,
        car: None,
        car_colours: false,
        no_assets: false,
        logo_zone: None,
        fonts: false,
        plate_study: None,
        max_rpm: REVIEW_MAX_RPM,
        limiter_style: LimiterStyle::Strobe,
        face_light: FaceLight::Real,
        revs_motion: false,
        steer: 0,
    };
    while let Some(a) = it.next() {
        match a.as_str() {
            "--fit" => args.fit = true,
            "--plate-study" => {
                args.plate_study = Some(PathBuf::from(it.next().ok_or("--plate-study needs a file")?));
            }
            "--fonts" => args.fonts = true,
            "--no-assets" => args.no_assets = true,
            "--frames" => args.frames = it.next().ok_or("--frames needs a value")?.parse()?,
            "--out" => args.out = Some(PathBuf::from(it.next().ok_or("--out needs a value")?)),
            "--cluster" => args.cluster = Some(it.next().ok_or("--cluster needs a name")?),
            "--backdrop" => args.backdrop = Some(PathBuf::from(it.next().ok_or("--backdrop needs a value")?)),
            "--osd" => args.osd = true,
            "--no-timing" => args.no_timing = true,
            "--stills" => args.stills = true,
            "--layers" => args.layers = true,
            "--housing" => {
                args.housing = Some(match it.next().as_deref() {
                    Some("on") => true,
                    Some("off") => false,
                    _ => return Err("--housing needs on or off".into()),
                });
            }
            "--revs-motion" => args.revs_motion = true,
            "--car-colours" => args.car_colours = true,
            "--osd-state" => {
                args.osd = true;
                args.osd_state = Some(it.next().ok_or("--osd-state needs a name")?);
            }
            "--car" => {
                let value = it.next().ok_or("--car needs an ordinal")?;
                args.car = Some(value.parse().map_err(|e| format!("--car {value:?}: {e}"))?);
            }
            "--logo-zone" => {
                let value = it.next().ok_or("--logo-zone needs Brand, Name, Both or TJX")?;
                args.logo_zone = Some(value.parse().map_err(|e| format!("--logo-zone {value:?}: {e}"))?);
            }
            "--max-rpm" => {
                let value = it.next().ok_or("--max-rpm needs an rpm")?;
                let rpm: f32 = value.parse().map_err(|e| format!("--max-rpm {value:?}: {e}"))?;
                if !rpm.is_finite() || !(1000.0..=30000.0).contains(&rpm) {
                    return Err(format!("--max-rpm {value:?}: give 1000 to 30000").into());
                }
                args.max_rpm = rpm;
            }
            "--limiter-style" => {
                let value = it.next().ok_or("--limiter-style needs strobe, breath or steady")?;
                args.limiter_style = value.parse().map_err(|e| format!("--limiter-style {value:?}: {e}"))?;
            }
            "--face-light" => {
                let value = it.next().ok_or("--face-light needs real, dim or dark")?;
                args.face_light = value.parse().map_err(|e| format!("--face-light {value:?}: {e}"))?;
            }
            "--steer" => {
                let value = it.next().ok_or("--steer needs -127 to 127")?;
                args.steer = value.parse().map_err(|e| format!("--steer {value:?}: {e}"))?;
                if args.steer == i8::MIN {
                    return Err("--steer needs -127 to 127".into());
                }
            }
            "-h" | "--help" => {
                println!(
                    "preview-export [--fit] [--fonts] [--osd] [--osd-state NAME|browse:THEME|browse:all] [--no-timing] [--cluster NAME [--stills] [--layers] [--housing on|off]] [--frames N] [--out DIR] [--backdrop PNG] [--plate-study FILE] [--car ORDINAL] [--car-colours] [--max-rpm RPM] [--revs-motion] [--limiter-style strobe|breath|steady] [--face-light real|dim|dark] [--logo-zone Brand|Name|Both|TJX] [--steer N] [--no-assets]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other:?}").into()),
        }
    }
    if args.stills && args.cluster.is_none() {
        return Err("--stills needs --cluster NAME".into());
    }
    if args.steer != 0 && args.cluster.is_none() {
        return Err("--steer needs --cluster NAME".into());
    }
    if (args.layers || args.housing.is_some())
        && (args.cluster.is_none()
            || args.revs_motion
            || args.fit
            || args.fonts
            || args.osd
            || args.osd_state.is_some())
    {
        return Err("--layers and --housing are for the --cluster NAME review set".into());
    }
    if args.car_colours && (args.cluster.is_none() || args.car == Some(0) || args.no_assets) {
        return Err("--car-colours needs --cluster NAME and a car, and the assets".into());
    }
    Ok(args)
}

/// The checkout to work in: the nearest folder at or above the current one that holds the design
/// tokens and the fonts, so an exe built elsewhere (GitHub's `check` workflow) works in any
/// worktree. Without one, the checkout this exe was built from.
fn workspace_root() -> PathBuf {
    let is_repo = |d: &&Path| d.join("data/design_tokens.json").is_file() && d.join("assets/fonts").is_dir();
    if let Some(found) = std::env::current_dir()
        .ok()
        .as_deref()
        .and_then(|cwd| cwd.ancestors().find(is_repo))
    {
        return found.to_path_buf();
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("preview-export failed: {e}");
            let mut cause = e.source();
            while let Some(c) = cause {
                eprintln!("  caused by: {c}");
                cause = c.source();
            }
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    // GPU validation errors and font warnings arrive as tracing events: show them.
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_writer(std::io::stderr)
        .try_init();
    let args = parse_args(std::env::args().skip(1))?;
    let root = workspace_root();
    let default_out = if args.no_assets { "mockups/no-assets" } else { "mockups" };
    // Another car's rpm range, limiter style or Face light writes beside the review car's renders,
    // never over them.
    let out = args.out.clone().unwrap_or_else(|| {
        let mut base = root.join(default_out);
        if args.other_car_rpm() {
            base = base.join(format!("max-rpm-{:.0}", args.max_rpm));
        }
        if args.other_limiter_style() {
            base = base.join(format!("limiter-{}", args.limiter_style.name().to_ascii_lowercase()));
        }
        if args.other_face_light() {
            base = base.join(format!("face-{}", args.face_light.name().to_ascii_lowercase()));
        }
        if args.steer != 0 {
            base = base.join(format!("steer-{}", args.steer));
        }
        if let Some(on) = args.housing {
            base = base.join(if on { "housing-on" } else { "housing-off" });
        }
        if args.car_colours {
            base = base.join(format!("car-colours-{}", args.colours_car()));
        }
        base
    });
    if args.other_car_rpm() {
        println!("review car: EngineMaxRpm {:.0} (--max-rpm)", args.max_rpm);
    }
    if args.other_limiter_style() {
        println!(
            "limiter style: {} ({}; --limiter-style)",
            args.limiter_style,
            args.limiter_style.label()
        );
    }
    if args.other_face_light() {
        println!("Face light: {} (--face-light)", args.face_light);
    }
    if args.steer != 0 {
        println!("wheel held at {} of 127 (--steer)", args.steer);
    }
    fs::create_dir_all(&out)?;

    let tokens = Tokens::load(&root.join("data/design_tokens.json")).unwrap_or_else(|e| {
        eprintln!("tokens: {e}; using built-in defaults");
        Tokens::default()
    });
    let ctx = GpuContext::headless()?;
    println!("GPU: {}", ctx.adapter_summary());
    let mut kit = Kit::new(&ctx.device, &ctx.queue, tokens.clone())?;
    // `--no-timing` renders two frames per OSD state instead of 120 (software adapters).
    let timing = !args.no_timing && kit.set_gpu_timing(true);
    let asset_dir = root.join("assets");
    if args.fonts {
        let sheets = fonts::run(&ctx, &tokens, &asset_dir, &out)?;
        println!(
            "Type-set specimens: {} sheets in {}",
            sheets.len(),
            out.join("fonts").display()
        );
        return Ok(());
    }
    // What the dashes and the OSD are built with: the asset folder, or nothing (`--no-assets`).
    let assets = (!args.no_assets).then_some(asset_dir.as_path());
    // The dash blocker's carbon plate, for the scrim cards and any view that draws it.
    fh6_kit::scrim::load_plates(&mut kit.setup(&ctx.device, &ctx.queue, assets));
    if args.no_assets {
        println!("assets: none (--no-assets): no pack fonts, no images, no logos");
    } else if asset_dir.join("fonts").is_dir() {
        let faces = kit.fonts_mut().load_dir(&asset_dir.join("fonts"))?;
        println!(
            "fonts: {} faces from assets/fonts, {} roles bound",
            faces.len(),
            kit.bind_font_roles()
        );
    }
    let cfg = AppConfig {
        current_camera_index: 3,
        custom_driver_name: DRIVER_NAME.to_string(),
        limiter_style: args.limiter_style,
        face_light: args.face_light,
        ..Default::default()
    };
    // The whole run draws the OSD states, which need the car database; `--cluster` and `--fit`
    // use it only to name the car's brand.
    let whole_run = args.cluster.is_none() && !args.fit;
    let zone = args.zone();
    let cars = if args.no_assets {
        // The app's no-asset path: an empty database, so no brand palettes and no car names.
        whole_run.then(CarDatabase::default)
    } else if whole_run || args.car_colours || (zone != LogoZone::Tjx && args.car != Some(0)) {
        load_cars(&asset_dir, whole_run || args.car_colours)?
    } else {
        None
    };
    let logos = ReviewLogos::load(&ctx, &mut kit, &asset_dir, cars.as_ref(), &args, whole_run);
    let logo = logos.shown(zone, true);
    if !matches!(zone, LogoZone::Brand | LogoZone::Tjx) {
        println!("logo zone: {zone} (the custom name {DRIVER_NAME:?})");
    }
    // Whose colours the dash wears: the car's, as in the game, or the family's.
    let colours = cars
        .as_ref()
        .filter(|_| args.car_colours)
        .map(|cars| (cars, args.colours_car()));
    if args.revs_motion {
        let name = args.cluster.as_deref().ok_or("--revs-motion needs --cluster NAME")?;
        if args.other_face_light() {
            return Err("--revs-motion renders the Real face light only; leave out --face-light".into());
        }
        return cluster::run_revs(
            &ctx,
            &mut kit,
            &tokens,
            assets,
            &out,
            name,
            &logo,
            args.limiter_style,
            args.steer,
            colours,
        );
    }
    if let Some(name) = args.cluster.as_deref() {
        return cluster::run(
            &ctx,
            &mut kit,
            &tokens,
            &root,
            assets,
            &out,
            name,
            args.frames,
            args.stills,
            args.layers,
            args.housing,
            timing,
            &logo,
            args.max_rpm,
            args.limiter_style,
            args.face_light,
            args.steer,
            colours,
        );
    }
    if let (true, Some(file)) = (args.fit, &args.plate_study) {
        for f in fit::plate_study(&ctx, &mut kit, &tokens, assets, file, &out)? {
            println!("{f}");
        }
        println!("Plate study written to {}", out.join("plate-study").display());
        return Ok(());
    }
    if args.fit {
        fit::run(&ctx, &mut kit, &tokens, &root, assets, &out, args.frames, &logo)?;
        fit::scrims(&ctx, &mut kit, &tokens, assets, &out)?;
        if let Some(p) = &args.backdrop {
            let (width, height, pixels) = fh6_kit::images::decode_png(&fs::read(p)?)?;
            let bg = RgbaImage { width, height, pixels };
            for f in fit::plates_over(&ctx, &mut kit, &tokens, assets, &bg, &out)? {
                println!("{f}");
            }
        }
        println!("Fit review written to {}", out.join("fit").display());
        return Ok(());
    }
    let backdrop = match &args.backdrop {
        Some(p) => {
            let (width, height, pixels) = fh6_kit::images::decode_png(&fs::read(p)?)?;
            Some(RgbaImage { width, height, pixels })
        }
        None => None,
    };
    if args.osd {
        let only = args.osd_state.as_deref();
        let cars = cars.as_ref().ok_or("the car database was not read")?;
        let osd_renders = osd::render_all(
            &ctx,
            &mut kit,
            &tokens,
            assets,
            cars,
            &out,
            timing,
            backdrop.as_ref(),
            &logos,
            only,
        )?;
        if let (Some(name), true) = (only, osd_renders.is_empty()) {
            return Err(format!("--osd-state {name:?} matches no OSD state").into());
        }
        verify_osd(&out, &osd_renders)?;
        // The product page lists every state and plays the motion sequence, so a run of some
        // states leaves both alone.
        if only.is_none() {
            let reel = osd::render_sequence(&ctx, &mut kit, &tokens, assets, cars, &logos, &out)?;
            osd::write_page(&out, &osd_renders, &reel, ctx.adapter_summary().to_string().as_str())?;
        }
        println!(
            "OSD: {} states written to {}",
            osd_renders.len(),
            out.join("osd").display()
        );
        return Ok(());
    }
    let target = Offscreen::new(&ctx.device, W, H);
    let fonts = kit.font_choice(None);
    let mut renders = Vec::new();
    let saver = Saver::new()?;

    // The one browse order: category in TJX's order, then shelf.
    for cat in catalog::in_browse_order() {
        let entry = registry::resolve(cat.theme);
        let name = entry.theme.to_string();
        let layout = placement::layout(cat.theme, &cfg, &tokens, View::Cockpit, (W, H));
        let palette = Palette::family(&tokens, entry.family.key());
        for state in &STATES {
            let started = Instant::now();
            let mut cluster = {
                let mut setup = kit.setup(&ctx.device, &ctx.queue, assets);
                (entry.make)(&mut setup)
            };
            kit.set_palette(palette);
            let drive = DriveContext {
                config: &cfg,
                palette: &palette,
                tokens: &tokens,
                fonts,
                logo: &logo,
                view: View::Cockpit,
                limiter_style: cfg.limiter_style,
            };
            Driver::new().settle_for(cluster.as_mut(), state, &drive, args.frames, DT, args.max_rpm);
            // Repeat the frame until every glyph it uses is in the atlas (16 are added per frame).
            let mut img = RgbaImage {
                width: 0,
                height: 0,
                pixels: Vec::new(),
            };
            let mut stats = fh6_kit::FrameStats::default();
            let mut gpu_ms = None;
            let mut missing = 1;
            for _ in 0..MAX_GLYPH_PASSES {
                if missing == 0 {
                    break;
                }
                {
                    let mut p = kit.begin_frame(&layout);
                    cluster.draw(&mut p, &layout);
                }
                missing = kit.scene().missing_glyph_count();
                let mut encoder = ctx.device.create_command_encoder(&Default::default());
                stats = kit.render(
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
                img = target.read(&ctx.device)?;
                if timing {
                    gpu_ms = kit.gpu_time(&ctx.device).map(|d| d.as_secs_f64() * 1000.0);
                }
            }
            if ctx.has_failed() {
                return Err(format!("wgpu reported an error rendering {name} {}", state.name).into());
            }
            let full = out.join("kit").join(&name).join(format!("{}.png", state.name));
            let thumb = out.join("_thumbs/kit").join(&name).join(format!("{}.png", state.name));
            let crop_path = full.with_file_name(format!("{}_crop.png", state.name));
            let (full_rel, thumb_rel) = (rel(&out, &full), rel(&out, &thumb));
            let figure = cluster::figure_pixels(cat, cluster.as_ref(), &layout);
            let badges = Badges::compute(&img, &palette, &tokens, &stats, gpu_ms, figure);
            // A 1:1 crop around the cluster for close review.
            let (cx, cy) = (layout.anchor.x as u32, layout.anchor.y as u32);
            saver.save(move || {
                let shown = img.over([0, 0, 0]);
                save::png(&shown, &full)?;
                save::png(&shown.downsample(THUMB_FACTOR), &thumb)?;
                let crop = shown.crop(cx.saturating_sub(800), cy.saturating_sub(450), 1600, 760);
                save::png(&crop, &crop_path)
            })?;
            println!(
                "{name:<22} {:<18} {:>6.3} ms GPU  {:>3} draws  {:>4} instances  ({:.1} s)",
                state.name,
                gpu_ms.unwrap_or(f64::NAN),
                stats.draw_calls,
                stats.instances,
                started.elapsed().as_secs_f32()
            );
            renders.push(Render {
                cluster: name.clone(),
                display: format!("{} · {} · catalog row {}", cat.display, cat.category.label(), cat.row),
                state: state.name.to_string(),
                full: full_rel,
                thumb: thumb_rel,
                badges,
            });
        }
    }
    saver.finish()?;

    let cars = cars.as_ref().ok_or("the car database was not read")?;
    let osd_renders = osd::render_all(
        &ctx,
        &mut kit,
        &tokens,
        assets,
        cars,
        &out,
        timing,
        backdrop.as_ref(),
        &logos,
        None,
    )?;
    fit::scrims(&ctx, &mut kit, &tokens, assets, &out)?;
    let adapter = ctx.adapter_summary().to_string();
    gallery::write_index(&out, &renders, &osd_renders, &adapter)?;
    let reel = osd::render_sequence(&ctx, &mut kit, &tokens, assets, cars, &logos, &out)?;
    osd::write_page(&out, &osd_renders, &reel, &adapter)?;
    verify(&out, &renders, &osd_renders)?;
    println!("Export complete: {} kit renders in {}", renders.len(), out.display());
    Ok(())
}

/// The car database (`assets/car_brands/car_brands.json`), read once for the run. When the run
/// `needs` it (the whole run does, for the OSD states), a file that cannot be read ends the run
/// here, before any render. Otherwise the run carries on without it (`None`, with a note on
/// stderr), and the logo zone shows the custom name.
fn load_cars(assets: &Path, needs: bool) -> Result<Option<CarDatabase>> {
    match CarDatabase::load(assets.join("car_brands/car_brands.json")) {
        Ok(cars) => Ok(Some(cars)),
        Err(e) if needs => Err(e.into()),
        Err(e) => {
            eprintln!("cars: {}; the logo zone shows the custom name", with_cause(&e));
            Ok(None)
        }
    }
}

/// `e` and what caused it, on one line.
fn with_cause(e: &dyn Error) -> String {
    e.source()
        .map_or_else(|| e.to_string(), |cause| format!("{e}: {cause}"))
}

/// What a logo zone is asked to show, before any image is loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CarChoice {
    /// The car, as the "logo:" line names it: `car 3667 (2021 Porsche 911 GT3)`.
    car: String,
    /// The brand whose dial to load, when the car has one.
    dial: Option<BrandId>,
    /// The name the wordmark falls back to (empty: the custom name shows).
    brand_name: String,
    /// Why there is no dial to load, when there is none, as it follows the car in the "logo:"
    /// line.
    why_not: &'static str,
}

/// Picks `car`'s brand as the app does ([`LogoIndex::car_brand`]). `cars` and `index` are `None`
/// when their file could not be read.
fn choose(cars: Option<&CarDatabase>, index: Option<&LogoIndex>, car: i32) -> CarChoice {
    let Some(cars) = cars else {
        return CarChoice {
            car: format!("car {car}"),
            dial: None,
            brand_name: String::new(),
            why_not: ": car_brands.json was not read",
        };
    };
    let Some(model) = cars.car(car).map(|c| c.model_name.as_str()) else {
        return CarChoice {
            car: format!("car {car}"),
            dial: None,
            brand_name: String::new(),
            why_not: " is not in car_brands.json",
        };
    };
    // Without the index a car still has its brand palette's name.
    let no_index = LogoIndex::default();
    let brand = index.unwrap_or(&no_index).car_brand(cars, car);
    CarChoice {
        car: format!("car {car} ({model})"),
        dial: brand.logo,
        brand_name: brand.name,
        why_not: if index.is_some() {
            " has no brand logo"
        } else {
            ": logos.json was not read"
        },
    }
}

/// TJX's own logo, as the app picks it for a logo zone set to it ([`LogoIndex::zone_brand`]).
fn own_choice(index: Option<&LogoIndex>) -> CarChoice {
    let no_index = LogoIndex::default();
    let brand = index
        .unwrap_or(&no_index)
        .zone_brand(&CarDatabase::default(), 0, LogoZone::Tjx);
    CarChoice {
        car: "TJX's own".to_string(),
        dial: brand.logo,
        brand_name: brand.name,
        why_not: if index.is_some() {
            " is not in logos.json"
        } else {
            ": logos.json was not read"
        },
    }
}

/// The logos of a run: TJX's own, and the brand of the car that is driven.
pub(crate) struct ReviewLogos {
    /// What a logo zone shows until a review state sets its own ([`Args::zone`]).
    pub(crate) zone: LogoZone,
    /// TJX's own logo.
    own: Logo,
    /// The brand of the driven car, with the driver's custom name.
    car: Logo,
}

impl ReviewLogos {
    /// Loads what the run draws, before any cluster is built: the logo its zone asks for, and
    /// both when it draws the OSD states (`osd`), some of which set a zone of their own.
    fn load(
        ctx: &GpuContext,
        kit: &mut Kit,
        assets: &Path,
        cars: Option<&CarDatabase>,
        args: &Args,
        osd: bool,
    ) -> Self {
        let zone = args.zone();
        let names = |brand: &str| Logo {
            brand_name: brand.to_string(),
            custom_name: DRIVER_NAME.to_string(),
            ..Logo::default()
        };
        let mut logos = Self {
            zone,
            own: names(OWN_BRAND),
            car: names(""),
        };
        if args.no_assets {
            println!("logo: none (--no-assets), the name {DRIVER_NAME:?}");
            return logos;
        }
        let index = match LogoIndex::load(assets) {
            Ok(index) => Some(index),
            Err(e) => {
                eprintln!("logos: {e}; the logo zone shows names");
                None
            }
        };
        let index = index.as_ref();
        if osd || zone == LogoZone::Tjx {
            logos.own = load_logo(ctx, kit, assets, index, own_choice(index));
        }
        if osd || zone != LogoZone::Tjx {
            match args.car.unwrap_or(BRAND_CAR) {
                0 => println!("logo: no car, the custom name {DRIVER_NAME:?}"),
                car => logos.car = load_logo(ctx, kit, assets, index, choose(cars, index, car)),
            }
        }
        logos
    }

    /// A logo zone set to `zone`, as the app fills it (`LogoIndex::zone_brand`,
    /// `CarLogo::show`): `Name` empties the brand and `TJX` the custom name. Before a car is
    /// `driven` there is no brand, and TJX's own logo shows all the same.
    pub(crate) fn shown(&self, zone: LogoZone, driven: bool) -> Logo {
        let logo = match zone {
            LogoZone::Tjx => self.own.clone(),
            _ if driven => self.car.clone(),
            _ => Logo {
                custom_name: self.car.custom_name.clone(),
                ..Logo::default()
            },
        };
        logo.with_zone(zone)
    }
}

/// The "logo:" line for a car that shows a name instead of a logo: why ([`CarChoice::why_not`]),
/// and the wordmark the zone draws for `names` ([`fh6_kit::logo::wordmark`]: the brand's name,
/// else the custom name).
fn no_logo_line(car: &str, why: &str, names: &Logo) -> String {
    let mut buf = [0u8; 64];
    let shown = fh6_kit::logo::wordmark(names, &mut buf);
    format!("logo: {car}{why}; the wordmark shows {shown:?}")
}

/// The logo of `choice`: its dial image (loaded into `kit` once), the brand name it falls back to,
/// and the custom name. Every case prints one "logo:" line on stdout. A logo index that could not
/// be read, or a dial that cannot be loaded, leaves the names, with the reason on stderr; so does
/// a car database that could not be read ([`load_cars`] has said why).
fn load_logo(ctx: &GpuContext, kit: &mut Kit, assets: &Path, index: Option<&LogoIndex>, choice: CarChoice) -> Logo {
    let loaded = index.zip(choice.dial).map(|(index, id)| {
        let path = index.dial_path(id).unwrap_or_default();
        (
            index.load_dial(kit.images_mut(), &ctx.device, &ctx.queue, id),
            rel(assets, &path),
        )
    });
    let (image, why_not) = match loaded {
        Some((Ok(image), path)) => {
            println!("logo: {}, {path}", choice.car);
            (Some(image), None)
        }
        Some((Err(e), _)) => {
            eprintln!("logo of {}: {e}", choice.car);
            (None, Some(": its dial did not load"))
        }
        None => (None, Some(choice.why_not)),
    };
    let logo = Logo {
        image,
        brand_name: choice.brand_name,
        custom_name: DRIVER_NAME.to_string(),
        loading: false,
        zone: LogoZone::Brand,
    };
    if let Some(why) = why_not {
        println!("{}", no_logo_line(&choice.car, why, &logo));
    }
    logo
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn verify_osd(out: &Path, osd: &[osd::OsdRender]) -> Result<()> {
    for r in osd {
        for f in [&r.full, &r.thumb] {
            if !out.join(f).is_file() {
                return Err(format!("missing {f}").into());
            }
        }
    }
    Ok(())
}

fn verify(out: &Path, renders: &[Render], osd: &[osd::OsdRender]) -> Result<()> {
    verify_osd(out, osd)?;
    for r in renders {
        for f in [&r.full, &r.thumb] {
            let p = out.join(f);
            if !p.is_file() {
                return Err(format!("missing {}", p.display()).into());
            }
        }
        if r.badges.covered == 0 {
            return Err(format!("{} {} rendered nothing", r.cluster, r.state).into());
        }
    }
    for f in [
        "Scrim/OemScrim_0pct.png",
        "Scrim/OemScrim_50pct.png",
        "Scrim/OemScrim_100pct.png",
        "index.html",
    ] {
        if !out.join(f).is_file() {
            return Err(format!("missing {f}").into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Args> {
        parse_args(list.iter().map(|a| (*a).to_string()))
    }

    #[test]
    fn a_dash_can_be_drawn_in_its_cars_own_colours() {
        let a = args(&["--cluster", "AmgMbuxSupersport", "--car-colours"]).expect("--car-colours");
        assert!(a.car_colours && a.colours_car() == COLOURS_CAR);
        assert_eq!(a.zone(), LogoZone::Tjx, "a car's colours, and TJX's own logo");
        let named = args(&["--cluster", "AmgMbuxSupersport", "--car-colours", "--car", "4122"]).expect("a car");
        assert_eq!((named.colours_car(), named.zone()), (4122, LogoZone::Brand));
        assert!(!args(&["--cluster", "AmgMbuxSupersport"]).expect("a dash").car_colours);
        for without in [
            &["--car-colours"][..],
            &["--cluster", "BoschDdu", "--car-colours", "--car", "0"][..],
            &["--cluster", "BoschDdu", "--car-colours", "--no-assets"][..],
        ] {
            assert!(args(without).is_err(), "{without:?}");
        }
    }

    #[test]
    fn max_rpm_defaults_to_the_review_car_and_checks_its_range() {
        let a = args(&[]).expect("no arguments");
        assert_eq!(a.max_rpm, REVIEW_MAX_RPM);
        assert!(!a.other_car_rpm());
        let low = args(&["--cluster", "BoschDdu", "--max-rpm", "4500"]).expect("--max-rpm 4500");
        assert_eq!(low.max_rpm, 4500.0);
        assert!(low.other_car_rpm());
        assert!(args(&["--max-rpm", "abc"]).is_err());
        assert!(args(&["--max-rpm", "200"]).is_err());
        assert!(args(&["--max-rpm", "NaN"]).is_err());
        assert_eq!(
            args(&["--max-rpm"]).expect_err("no value").to_string(),
            "--max-rpm needs an rpm"
        );
    }

    #[test]
    fn limiter_style_defaults_to_the_strobe_and_takes_each_style() {
        let a = args(&[]).expect("no arguments");
        assert_eq!(a.limiter_style, LimiterStyle::Strobe, "the golden style");
        assert!(!a.other_limiter_style());
        for (name, style) in [
            ("strobe", LimiterStyle::Strobe),
            ("breath", LimiterStyle::Breath),
            ("Steady", LimiterStyle::Steady),
        ] {
            let a = args(&["--cluster", "LiquidGlass", "--limiter-style", name]).expect("a style");
            assert_eq!(a.limiter_style, style);
            assert_eq!(a.other_limiter_style(), style != LimiterStyle::Strobe);
        }
        let bad = args(&["--limiter-style", "off"]).expect_err("never off").to_string();
        assert!(bad.starts_with("--limiter-style \"off\": "), "{bad}");
        assert_eq!(
            args(&["--limiter-style"]).expect_err("no value").to_string(),
            "--limiter-style needs strobe, breath or steady"
        );
    }

    #[test]
    fn steer_defaults_to_straight_ahead_and_takes_both_locks_of_one_dash() {
        assert_eq!(args(&[]).expect("no arguments").steer, 0);
        for (value, steer) in [("-127", -127), ("40", 40)] {
            let a = args(&["--cluster", "KoenigseggGyro", "--steer", value]).expect("a lock");
            assert_eq!(a.steer, steer);
        }
        assert!(args(&["--cluster", "KoenigseggGyro", "--steer", "200"]).is_err());
        assert!(args(&["--cluster", "KoenigseggGyro", "--steer", "-128"]).is_err());
        assert!(args(&["--steer", "40"]).is_err(), "one dash only");
    }

    #[test]
    fn a_held_wheel_keeps_the_requested_layers_and_housing() {
        for value in ["-127", "127"] {
            let a = args(&[
                "--cluster",
                "ValkyrieLmp1",
                "--stills",
                "--layers",
                "--housing",
                "off",
                "--steer",
                value,
            ])
            .expect("combined review");
            assert_eq!(a.steer.to_string(), value);
            assert_eq!(a.housing, Some(false));
            assert!(a.layers && a.stills);
        }
    }

    #[test]
    fn face_light_defaults_to_real_and_takes_each_choice() {
        let a = args(&[]).expect("no arguments");
        assert_eq!(a.face_light, FaceLight::Real, "the golden choice");
        assert!(!a.other_face_light());
        for (name, light) in [
            ("real", FaceLight::Real),
            ("dim", FaceLight::Dim),
            ("Dark", FaceLight::Dark),
        ] {
            let a = args(&["--cluster", "KoenigseggGyro", "--face-light", name]).expect("a choice");
            assert_eq!(a.face_light, light);
            assert_eq!(a.other_face_light(), light != FaceLight::Real);
        }
        let bad = args(&["--face-light", "off"]).expect_err("never off").to_string();
        assert!(bad.starts_with("--face-light \"off\": "), "{bad}");
        assert_eq!(
            args(&["--face-light"]).expect_err("no value").to_string(),
            "--face-light needs real, dim or dark"
        );
    }

    #[test]
    fn car_takes_an_ordinal_and_names_a_bad_one() {
        assert_eq!(args(&[]).expect("no arguments").car, None);
        assert_eq!(args(&["--car", "0"]).expect("--car 0").car, Some(0));
        assert_eq!(args(&["--fit", "--car", "3595"]).expect("--car 3595").car, Some(3595));
        let bad = args(&["--car", "abc"]).expect_err("not a number").to_string();
        assert!(bad.starts_with("--car \"abc\": "), "{bad}");
        let none = args(&["--cluster", "PorscheAnalog", "--car"]).expect_err("no value");
        assert_eq!(none.to_string(), "--car needs an ordinal");
    }

    /// TJX, 2026-12-22: "For all dashes instead of using Porsche use my logo".
    #[test]
    fn every_picture_shows_tjx_s_own_logo_until_a_car_or_a_zone_is_named() {
        let zone = |list: &[&str]| args(list).expect("arguments").zone();
        assert_eq!(zone(&[]), LogoZone::Tjx);
        assert_eq!(zone(&["--cluster", "KoenigseggGyro"]), LogoZone::Tjx);
        assert_eq!(zone(&["--osd"]), LogoZone::Tjx);
        assert_eq!(zone(&["--car", "3595"]), LogoZone::Brand, "that car's own");
        assert_eq!(zone(&["--car", "0"]), LogoZone::Brand, "no car: the custom name");
        assert_eq!(zone(&["--logo-zone", "Both"]), LogoZone::Both);
        assert_eq!(zone(&["--logo-zone", "tjx", "--car", "3595"]), LogoZone::Tjx);
        let bad = args(&["--logo-zone"]).expect_err("no value").to_string();
        assert_eq!(bad, "--logo-zone needs Brand, Name, Both or TJX");
    }

    #[test]
    fn a_logo_zone_is_filled_as_the_app_fills_it() {
        let names = |brand: &str| Logo {
            brand_name: brand.into(),
            custom_name: DRIVER_NAME.into(),
            ..Logo::default()
        };
        let logos = ReviewLogos {
            zone: LogoZone::Tjx,
            own: names("own"),
            car: names("BMW M"),
        };
        for (zone, driven, brand, custom) in [
            (LogoZone::Tjx, true, "own", ""),
            (LogoZone::Tjx, false, "own", ""),
            (LogoZone::Brand, true, "BMW M", "TJX"),
            (LogoZone::Both, true, "BMW M", "TJX"),
            (LogoZone::Name, true, "", "TJX"),
            (LogoZone::Brand, false, "", "TJX"),
        ] {
            let logo = logos.shown(zone, driven);
            assert_eq!(
                (logo.brand_name.as_str(), logo.custom_name.as_str()),
                (brand, custom),
                "{zone}, a car is driven: {driven}"
            );
        }
        assert_eq!(logos.shown(LogoZone::Both, true).zone, LogoZone::Both);
    }

    #[test]
    fn tjx_s_own_logo_comes_from_its_own_folder() {
        let (_, index, assets) = shipped();
        let own = own_choice(Some(&index));
        assert_eq!((own.car.as_str(), own.brand_name.as_str()), ("TJX's own", "TJX"));
        let dial = own.dial.expect("the index has it");
        assert_eq!(
            rel(&assets, &index.dial_path(dial).expect("its file")),
            "logos/own/tjx_dial.png"
        );
        let unread = own_choice(None);
        assert_eq!(unread.dial, None);
        assert_eq!(
            line(&unread, unread.why_not),
            "logo: TJX's own: logos.json was not read; the wordmark shows \"TJX\""
        );
    }

    #[test]
    fn no_assets_is_off_unless_asked_and_combines_with_the_other_modes() {
        assert!(!args(&[]).expect("no arguments").no_assets);
        let a = args(&["--no-assets", "--cluster", "PorscheAnalog"]).expect("--no-assets --cluster");
        assert!(a.no_assets);
        assert_eq!(a.cluster.as_deref(), Some("PorscheAnalog"));
        assert!(args(&["--fit", "--no-assets"]).expect("--fit --no-assets").no_assets);
    }

    #[test]
    fn a_layer_review_uses_the_drivers_housing_switch() {
        let defaults = args(&["--cluster", "ValkyrieLmp1"]).expect("normal set");
        assert!(!defaults.layers);
        assert_eq!(defaults.housing, None);
        for (choice, state) in [("on", true), ("off", false)] {
            let a = args(&["--cluster", "ValkyrieLmp1", "--stills", "--layers", "--housing", choice])
                .expect("layer review");
            assert!(a.stills && a.layers);
            assert_eq!(a.housing, Some(state));
        }
        for invalid in [
            &["--layers"][..],
            &["--housing", "on"][..],
            &["--cluster", "ValkyrieLmp1", "--housing"][..],
            &["--cluster", "ValkyrieLmp1", "--housing", "yes"][..],
            &["--cluster", "ValkyrieLmp1", "--revs-motion", "--layers"][..],
            &["--cluster", "ValkyrieLmp1", "--fit", "--housing", "off"][..],
        ] {
            assert!(args(invalid).is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn stills_need_a_cluster() {
        assert!(!args(&["--cluster", "LiquidGlass"]).expect("the full set").stills);
        assert!(
            args(&["--stills", "--cluster", "LiquidGlass"])
                .expect("--stills")
                .stills
        );
        let bad = args(&["--stills"]).expect_err("no cluster").to_string();
        assert_eq!(bad, "--stills needs --cluster NAME");
    }

    /// The shipped car database and logo index, and the assets folder.
    fn shipped() -> (CarDatabase, LogoIndex, PathBuf) {
        let assets = workspace_root().join("assets");
        let cars = CarDatabase::load(assets.join("car_brands/car_brands.json")).expect("car_brands.json");
        let index = LogoIndex::load(&assets).expect("logos.json");
        (cars, index, assets)
    }

    #[test]
    fn a_car_with_a_brand_logo_gets_its_brands_dial() {
        let (cars, index, assets) = shipped();
        for (car, label, key, name, file) in [
            (
                3667,
                "car 3667 (2021 Porsche 911 GT3)",
                "PORSCHE",
                "Porsche",
                "logos/porsche_dial.png",
            ),
            (
                4122,
                "car 4122 (2025 BMW M4 CS)",
                "BMW_M",
                "BMW M Motorsport",
                "logos/bmw_m_dial.png",
            ),
        ] {
            let choice = choose(Some(&cars), Some(&index), car);
            assert_eq!((choice.car.as_str(), choice.brand_name.as_str()), (label, name));
            let dial = choice.dial.expect("the brand has a dial");
            assert_eq!(index.key(dial), Some(key));
            assert_eq!(rel(&assets, &index.dial_path(dial).expect("its file")), file);
        }
    }

    /// The "logo:" line of a choice that loads no dial.
    fn line(choice: &CarChoice, why: &str) -> String {
        let names = Logo {
            image: None,
            brand_name: choice.brand_name.clone(),
            custom_name: DRIVER_NAME.to_string(),
            loading: false,
            zone: LogoZone::Brand,
        };
        no_logo_line(&choice.car, why, &names)
    }

    #[test]
    fn a_car_without_a_logo_says_why_and_which_name_shows() {
        let (cars, index, _) = shipped();
        // A traffic car is in the database under the generic brand: the custom name shows.
        let truck = choose(Some(&cars), Some(&index), 2713);
        assert_eq!(truck.dial, None);
        assert_eq!(
            line(&truck, truck.why_not),
            "logo: car 2713 (2014 Box Truck (Traffic)) has no brand logo; the wordmark shows \"TJX\""
        );
        let unknown = choose(Some(&cars), Some(&index), 999_999);
        assert_eq!(unknown.dial, None);
        assert_eq!(
            line(&unknown, unknown.why_not),
            "logo: car 999999 is not in car_brands.json; the wordmark shows \"TJX\""
        );
        // A database that was not read knows no car, whatever the index says.
        let no_cars = choose(None, Some(&index), 3667);
        assert_eq!(no_cars.dial, None);
        assert_eq!(
            line(&no_cars, no_cars.why_not),
            "logo: car 3667: car_brands.json was not read; the wordmark shows \"TJX\""
        );
        // Without the index the car keeps its brand palette's name.
        let no_index = choose(Some(&cars), None, 3667);
        assert_eq!(no_index.dial, None);
        assert_eq!(
            line(&no_index, no_index.why_not),
            "logo: car 3667 (2021 Porsche 911 GT3): logos.json was not read; the wordmark shows \"PORSCHE\""
        );
        // A dial that fails to load leaves the brand's name, cut as the wordmark cuts it.
        let m4 = choose(Some(&cars), Some(&index), 4122);
        assert_eq!(
            line(&m4, ": its dial did not load"),
            "logo: car 4122 (2025 BMW M4 CS): its dial did not load; the wordmark shows \"BMW M\""
        );
    }

    #[test]
    fn a_car_database_error_is_printed_with_its_cause() {
        let missing = workspace_root().join("assets/car_brands/no_such_file.json");
        let error = CarDatabase::load(&missing).expect_err("no such file");
        let text = with_cause(&error);
        assert!(text.starts_with("reading "), "{text}");
        assert!(
            text.contains("no_such_file.json: "),
            "the cause follows the path: {text}"
        );
    }
}
