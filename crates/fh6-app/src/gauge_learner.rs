//! The gauge calibration's worker (Scrim v3, "Fit factory dash" in the OSD's Fit tab).
//!
//! The OSD arms it. Once the OSD is closed and the car is in the cockpit view with the race on
//! and the game in front, the render loop starts one worker thread. It captures a window around
//! the factory binnacle of the game window (Windows.Graphics.Capture, its own session on its own
//! thread) for about 3 s while the player blips the throttle, with the telemetry RPM beside each
//! frame. It finds the dials with [`fh6_core::gauge_learn::learn`] and saves the plate that covers
//! them and the instruments beside them ([`Stencil::binnacle_fill`]) in the car's profile in
//! `car_profiles.json`, which the config watcher then reloads. Nothing runs at drive time: the
//! capture stops when the learn ends.
//!
//! The render thread only calls [`GaugeLearner::tick`] and [`GaugeLearner::status`]. They wait
//! on nothing the worker does: the arm time and the status read are a `try_lock`, and a status
//! change takes the status lock, which every holder keeps only to copy one value.
use fh6_core::gauge_learn::{self, Frames, LearnParams};
use fh6_core::profiles::{CarProfilesFile, ProfilesError};
use fh6_core::stencil::{fill_half, ref_to_target, Stencil};
use fh6_core::udp::TelemetryReader;
use fh6_core::{AppConfig, CarDatabase};
use fh6_osd::{LearnFailure, LearnStatus};
use fh6_win::wgc::{self, CaptureFrame, CaptureRegion, Readback, WindowCapture};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// The search window around the factory binnacle, in 4K reference screen px. It holds every dial
/// of [`fh6_core::stencil::MEASURED_CARS`]: a low, wide binnacle runs to the screen's bottom edge.
pub const SEARCH_WINDOW: (f32, f32, f32, f32) = (1060.0, 1250.0, 2800.0, 2160.0);
/// Client pixels per captured sample, each way: a needle stays over a sample wide at 4K, and the
/// capture of the whole window stays under 64 MB.
const DOWNSCALE: u32 = 3;
/// Frames the learn wants (about 3 s at 30 Hz).
pub const FRAMES: usize = 90;
/// The wait between two captured frames.
const FRAME_GAP: Duration = Duration::from_millis(33);
/// The longest the capture may take before it gives up.
const CAPTURE_LIMIT: Duration = Duration::from_secs(8);
/// How long an armed learn waits for the cockpit view, from when the menu closes, before it is
/// dropped.
const ARMED_LIMIT: Duration = Duration::from_secs(120);

/// What the render loop knows this frame.
#[derive(Debug, Clone, Copy)]
pub struct TickInput {
    /// The OSD is closed.
    pub osd_closed: bool,
    /// The camera is in the cockpit view `[3]`.
    pub cockpit: bool,
    /// `IsRaceOn == 1` and the stream is fresh.
    pub race_on: bool,
    /// The game is the foreground window.
    pub foreground: bool,
    /// The car being driven, or the one last driven while the game is paused.
    pub car_ordinal: i32,
    /// The overlay's target size (the game's client size for a borderless game).
    pub target: (u32, u32),
}

#[derive(Debug)]
struct Shared {
    status: Mutex<LearnStatus>,
    /// The car that a result in `status` is about.
    result_car: AtomicI32,
    /// The car of the last tick.
    car: AtomicI32,
    armed_at: Mutex<Option<Instant>>,
    busy: AtomicBool,
}

/// The calibration's handle, shared by the OSD's fit backend and the render loop.
#[derive(Debug, Clone)]
pub struct GaugeLearner {
    shared: Arc<Shared>,
    reader: TelemetryReader,
    game_process: String,
    profiles_path: PathBuf,
}

impl GaugeLearner {
    /// A learner reading RPM from `reader`, capturing the window of `game_process` and saving
    /// to `profiles_path`.
    #[must_use]
    pub fn new(reader: TelemetryReader, game_process: String, profiles_path: PathBuf) -> Self {
        Self {
            shared: Arc::new(Shared {
                status: Mutex::new(LearnStatus::Idle),
                result_car: AtomicI32::new(0),
                car: AtomicI32::new(0),
                armed_at: Mutex::new(None),
                busy: AtomicBool::new(false),
            }),
            reader,
            game_process,
            profiles_path,
        }
    }

    /// Arms a learn (the OSD row). It starts when the OSD closes in the cockpit view.
    pub fn arm(&self) {
        if self.shared.busy.load(Ordering::Acquire) {
            return;
        }
        if let Ok(mut a) = self.shared.armed_at.try_lock() {
            *a = Some(Instant::now());
        }
        self.set(LearnStatus::Armed);
    }

    /// The state for the OSD row (never blocks: a busy lock reads as capturing). A result is about
    /// the car it ran in: in another car the row offers to run it.
    #[must_use]
    pub fn status(&self) -> LearnStatus {
        let Ok(status) = self.shared.status.try_lock() else {
            return LearnStatus::Capturing;
        };
        let car = self.shared.car.load(Ordering::Relaxed);
        match *status {
            LearnStatus::Saved | LearnStatus::Failed(_) if self.shared.result_car.load(Ordering::Relaxed) != car => {
                LearnStatus::Idle
            }
            status => status,
        }
    }

    /// Called once a frame by the render loop: starts the worker when armed and ready. `cars` says
    /// which car it is, whose plate may need more width.
    pub fn tick(&self, input: TickInput, cfg: &AppConfig, cars: &CarDatabase) {
        self.shared.car.store(input.car_ordinal, Ordering::Relaxed);
        let Ok(mut armed) = self.shared.armed_at.try_lock() else {
            return;
        };
        let Some(at) = *armed else { return };
        if !input.osd_closed {
            // Nothing can run before the menu closes, so the wait starts there.
            *armed = Some(Instant::now());
            return;
        }
        if at.elapsed() > ARMED_LIMIT {
            *armed = None;
            self.finish(input.car_ordinal, LearnStatus::Failed(LearnFailure::NoCockpit));
            return;
        }
        let ready = input.cockpit && input.race_on && input.foreground && input.car_ordinal > 0;
        if !ready || self.shared.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        *armed = None;
        drop(armed);
        self.set(LearnStatus::Capturing);
        let job = Job {
            learner: self.clone(),
            car_ordinal: input.car_ordinal,
            target: input.target,
            learned_under: learned_under(cfg),
            margin_px: cfg.oem_gauge_margin_px,
            fill_half: plate_half(cars, input.car_ordinal),
        };
        let spawned = thread::Builder::new()
            .name("gauge-learn".into())
            .spawn(move || job.run());
        if let Err(error) = spawned {
            tracing::warn!(%error, "the gauge calibration thread did not start");
            self.shared.busy.store(false, Ordering::Release);
            self.finish(input.car_ordinal, LearnStatus::Failed(LearnFailure::NoPicture));
        }
    }

    fn set(&self, s: LearnStatus) {
        if let Ok(mut status) = self.shared.status.lock() {
            *status = s;
        }
    }

    /// Sets what a learn came to, for the car it was about.
    fn finish(&self, car_ordinal: i32, result: LearnStatus) {
        self.shared.result_car.store(car_ordinal, Ordering::Relaxed);
        self.set(result);
    }
}

/// Half the width of the plate over `car_ordinal`'s dials, in dial heights ([`fill_half`]).
fn plate_half(cars: &CarDatabase, car_ordinal: i32) -> f32 {
    fill_half(cars.car(car_ordinal).map_or("", |car| &car.model_name))
}

/// The FOV and seat a learn ran under: another key means the binnacle moved, and the OSD offers
/// a re-fit.
#[must_use]
pub fn learned_under(cfg: &AppConfig) -> String {
    format!(
        "fov={:.1};seat={:.3}",
        cfg.wheel_less_cockpit_fov, cfg.driver_seat_height_m
    )
}

/// The search window in the game's client px for a `target`-sized client, and the reference px
/// one client px covers.
#[must_use]
pub fn search_region(target: (u32, u32)) -> (CaptureRegion, f32) {
    let (k, dx) = ref_to_target(target);
    let (x0, y0, x1, y1) = SEARCH_WINDOW;
    let region = CaptureRegion {
        x: (x0 * k + dx).round().max(0.0) as i32,
        y: (y0 * k).round().max(0.0) as i32,
        width: ((x1 - x0) * k).round().max(1.0) as u32,
        height: ((y1 - y0) * k).round().max(1.0) as u32,
    };
    (region, 1.0 / k.max(1e-3))
}

struct Job {
    learner: GaugeLearner,
    car_ordinal: i32,
    target: (u32, u32),
    learned_under: String,
    margin_px: f32,
    fill_half: f32,
}

impl Job {
    fn run(self) {
        let status = match self.capture_and_learn() {
            Ok(()) => LearnStatus::Saved,
            Err((why, reason)) => {
                tracing::warn!(reason, car = self.car_ordinal, "gauge calibration failed");
                LearnStatus::Failed(why)
            }
        };
        self.learner.finish(self.car_ordinal, status);
        self.learner.shared.busy.store(false, Ordering::Release);
    }

    /// Fits the plate and saves it, or says why not: for the row, and in words for the log.
    fn capture_and_learn(&self) -> Result<(), (LearnFailure, &'static str)> {
        let no_picture = |reason| (LearnFailure::NoPicture, reason);
        if !wgc::is_supported() {
            return Err(no_picture("screen capture is not supported"));
        }
        let hwnd =
            wgc::find_process_window(&self.learner.game_process).ok_or_else(|| no_picture("game window not found"))?;
        let (region, ref_per_client) = search_region(self.target);
        let max = (region.width.div_ceil(DOWNSCALE), region.height.div_ceil(DOWNSCALE));
        let mut capture = WindowCapture::start(hwnd, region, max).map_err(|error| {
            tracing::warn!(%error, "gauge calibration capture failed to start");
            no_picture("the capture did not start")
        })?;
        capture.set_readback(Readback::Blocking);
        let mut frame = CaptureFrame::with_capacity(region.width, region.height);
        let mut luma: Vec<f32> = Vec::new();
        let mut rpm: Vec<f32> = Vec::with_capacity(FRAMES);
        let mut size = None;
        let started = Instant::now();
        while rpm.len() < FRAMES && started.elapsed() < CAPTURE_LIMIT {
            thread::sleep(FRAME_GAP);
            match capture.latest(&mut frame) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(error) => {
                    tracing::warn!(%error, "gauge calibration capture failed");
                    return Err(no_picture("the capture failed"));
                }
            }
            let (w, h) = (frame.width as usize, frame.height as usize);
            if *size.get_or_insert((w, h)) != (w, h) {
                return Err(no_picture("the game window changed size"));
            }
            if luma.is_empty() {
                luma.reserve_exact(w * h * FRAMES);
            }
            let Some(px) = frame.pixels.get(..w * h * 4) else {
                return Err(no_picture("a frame was too short"));
            };
            luma.extend(px.chunks_exact(4).map(|p| linear_luma(p[0], p[1], p[2])));
            rpm.push(self.learner.reader.latest().data.current_engine_rpm);
        }
        drop(capture);
        let Some((w, h)) = size else {
            return Err(no_picture("no frames captured"));
        };
        let (x0, y0, _, _) = SEARCH_WINDOW;
        let frames = Frames {
            w,
            h,
            luma: &luma,
            rpm: &rpm,
            origin: (x0, y0),
            // Each sample is the client region downscaled to fit `max`.
            px_per_sample: ref_per_client * region.width as f32 / w.max(1) as f32,
        };
        let learned = gauge_learn::learn(&frames, &LearnParams::default()).map_err(|error| {
            tracing::warn!(%error, "gauge calibration found no dials");
            (LearnFailure::NoDials, "no dials found")
        })?;
        if learned.confidence < MIN_CONFIDENCE {
            return Err((LearnFailure::Unsure, "not sure enough"));
        }
        // The revs show the rev counter, not the dials beside it: the plate takes them in too.
        let plate = learned
            .stencil
            .binnacle_fill(self.fill_half, learned.recess_px)
            .ok_or((LearnFailure::NoRoundDial, "no round dial"))?;
        self.save(&learned, plate).map_err(|error| {
            tracing::warn!(%error, "gauge calibration could not save the car profile");
            (LearnFailure::NotWritten, "could not save")
        })?;
        tracing::info!(
            car = self.car_ordinal,
            shapes = learned.stencil.shapes().len(),
            confidence = learned.confidence,
            margin = learned.margin_px,
            cowl = learned.cowl_luma,
            recess = learned.recess_px,
            "gauge calibration saved"
        );
        Ok(())
    }

    fn save(&self, learned: &gauge_learn::Learned, plate: Stencil) -> std::io::Result<()> {
        let path = &self.learner.profiles_path;
        // A file that exists but does not parse is never overwritten: that would lose every other
        // car's profile.
        let mut file = match CarProfilesFile::try_load(path) {
            Ok(file) => file,
            Err(ProfilesError::Read { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
                CarProfilesFile::default()
            }
            Err(error) => return Err(std::io::Error::other(error.to_string())),
        };
        let mut profile = file.get(self.car_ordinal).cloned().unwrap_or_default();
        profile.car_ordinal = self.car_ordinal;
        profile.oem_gauge_shapes = Some(plate);
        // The player's own margin wins over the measured one when it is larger.
        profile.oem_gauge_margin_px = Some(learned.margin_px.max(self.margin_px));
        profile.oem_gauge_confidence = Some(learned.confidence);
        profile.oem_gauge_learned_under = Some(self.learned_under.clone());
        profile.oem_cowl_luma = (learned.cowl_luma > 0.0).then_some(learned.cowl_luma);
        file.upsert(profile);
        file.save(path)
    }
}

/// The lowest confidence the learn's shapes are saved at.
pub const MIN_CONFIDENCE: f32 = 0.5;

/// Linear luminance of an sRGB8 pixel.
fn linear_luma(r: u8, g: u8, b: u8) -> f32 {
    let lin = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_window_maps_to_client_pixels() {
        let (r, s) = search_region((3840, 2160));
        assert_eq!((r.x, r.y, r.width, r.height), (1060, 1250, 1740, 910));
        assert!((s - 1.0).abs() < 1e-6);
        let (r, s) = search_region((1920, 1080));
        assert_eq!((r.x, r.y, r.width, r.height), (530, 625, 870, 455));
        assert!((s - 2.0).abs() < 1e-6);
        // An ultrawide keeps the window on the centre line.
        let (r, _) = search_region((5120, 2160));
        assert_eq!(r.x, 1060 + 640);
    }

    #[test]
    fn the_search_window_holds_every_measured_dial() {
        let (x0, y0, x1, y1) = SEARCH_WINDOW;
        for (car, dials, _) in fh6_core::stencil::MEASURED_CARS {
            for (dx0, dy0, dx1, dy1) in dials.iter().map(|d| d.bounds()) {
                // The highest recess the calibration measures over a dial ends in the window too.
                let cowl = dy0 - gauge_learn::RECESS_MOST * (dy1 - dy0);
                assert!(cowl >= y0, "{car}: a recess up to {cowl}");
                // Clear of the window's outer ring, which samples the cowl, too. The screen ends
                // where the window does.
                assert!(dx0 >= x0 + 40.0 && dx1 <= x1 - 40.0, "{car}: x {dx0} to {dx1}");
                assert!(dy0 >= y0 + 40.0 && dy1 <= y1, "{car}: y {dy0} to {dy1}");
            }
        }
        let (r, _) = search_region((3840, 2160));
        let samples = (r.width.div_ceil(DOWNSCALE) * r.height.div_ceil(DOWNSCALE)) as usize;
        assert!(
            samples * FRAMES * size_of::<f32>() < 64 << 20,
            "{samples} samples a frame"
        );
    }

    #[test]
    fn luma_is_linear() {
        assert_eq!(linear_luma(0, 0, 0), 0.0);
        assert!((linear_luma(255, 255, 255) - 1.0).abs() < 1e-5);
        assert!((linear_luma(188, 188, 188) - 0.5).abs() < 0.01);
    }

    /// The menu is open over the game, which stands in the cockpit view.
    const IN_THE_MENU: TickInput = TickInput {
        osd_closed: false,
        cockpit: true,
        race_on: true,
        foreground: true,
        car_ordinal: 3781,
        target: (3840, 2160),
    };

    fn learner() -> GaugeLearner {
        GaugeLearner::new(TelemetryReader::new(), "none.exe".into(), PathBuf::from("unused.json"))
    }

    /// The state the row shows after a frame with `input`.
    fn tick(learner: &GaugeLearner, input: TickInput) -> LearnStatus {
        learner.tick(input, &AppConfig::default(), &CarDatabase::default());
        learner.status()
    }

    fn let_the_wait_run_out(learner: &GaugeLearner) {
        let asked = Instant::now().checked_sub(ARMED_LIMIT + Duration::from_secs(1));
        *learner.shared.armed_at.lock().expect("the lock") = asked;
    }

    #[test]
    fn an_armed_learn_waits_for_the_cockpit_view_from_when_the_menu_closes() {
        let learner = learner();
        assert_eq!(learner.status(), LearnStatus::Idle);
        learner.arm();
        assert_eq!(tick(&learner, IN_THE_MENU), LearnStatus::Armed);
        // Two minutes on the sliders below the row: the driver is in the cockpit view all along.
        let_the_wait_run_out(&learner);
        assert_eq!(
            tick(&learner, IN_THE_MENU),
            LearnStatus::Armed,
            "the menu is still open"
        );
        // The menu closes in another view. Two minutes there, and the row asks for the cockpit.
        let hood = TickInput {
            osd_closed: true,
            cockpit: false,
            ..IN_THE_MENU
        };
        assert_eq!(tick(&learner, hood), LearnStatus::Armed, "the wait has only begun");
        let_the_wait_run_out(&learner);
        assert_eq!(tick(&learner, hood), LearnStatus::Failed(LearnFailure::NoCockpit));
    }

    #[test]
    fn a_result_shows_in_its_own_car_alone() {
        // "The plate now fits this car's own dash" is not true of the next car.
        let learner = learner();
        let next = TickInput {
            car_ordinal: 3667,
            ..IN_THE_MENU
        };
        for result in [LearnStatus::Saved, LearnStatus::Failed(LearnFailure::NoRoundDial)] {
            learner.finish(IN_THE_MENU.car_ordinal, result);
            assert_eq!(tick(&learner, IN_THE_MENU), result);
            assert_eq!(tick(&learner, next), LearnStatus::Idle, "nothing ran in this car");
            assert_eq!(tick(&learner, IN_THE_MENU), result, "back in the first car");
        }
        // One that is asked for runs in whichever car is driven when the menu closes.
        learner.arm();
        assert_eq!(tick(&learner, next), LearnStatus::Armed);
    }

    #[test]
    fn a_911_gets_the_plate_its_five_dials_need() {
        use fh6_core::stencil::{FILL_HALF, FILL_HALF_911};
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/car_brands/car_brands.json");
        let cars = CarDatabase::load(file).expect("the car database");
        // The 2023 911 GT3 RS and the 2021 911 GT3; a car the database does not have.
        assert_eq!(plate_half(&cars, 3781), FILL_HALF_911);
        assert_eq!(plate_half(&cars, 3667), FILL_HALF_911);
        assert_eq!(plate_half(&cars, -1), FILL_HALF);
        let wide = (0..10_000).filter(|ordinal| plate_half(&cars, *ordinal) > FILL_HALF);
        assert!(wide.count() < 20, "only the 911s");
    }
}
