//! Keeps `data/shift_points.json` (car-aware revs, `fh6_core::shift_learn`): a thread of its own
//! looks at the receive thread's learned table every 2 s and, when its revision has moved, stores
//! it, writes the file (UTF-8 without a BOM, atomically) and publishes it to the learner's store.
//! It also carries out the OSD's "relearn this car" ([`ShiftPointsHandle::request_forget`]).
//! Nothing here runs on the render thread or under the receive lock.
use std::io;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fh6_core::shift_learn::{BuildSignature, ShiftPointsFile, ShiftPointsHandle};
use fh6_core::TelemetryReader;

/// How often the table is looked at. The learner recomputes at most twice a second, so a save
/// is at most one every 2 s, and only after something changed.
const EVERY: Duration = Duration::from_secs(2);

/// Loads the stored tables (and the seed file) for `path`. The handle always exists; `None` for
/// the path when the file exists but cannot be parsed, so the saver never overwrites it.
#[must_use]
pub fn load(path: PathBuf, seed: PathBuf) -> (ShiftPointsHandle, Option<PathBuf>) {
    match ShiftPointsFile::load_with_seed(&path, Some(&seed)) {
        Ok(file) => {
            tracing::info!(path = %path.display(), cars = file.cars.len(), "shift points loaded");
            (ShiftPointsHandle::new(file), Some(path))
        }
        Err(err) => {
            tracing::warn!(error = %err, "shift points not loaded; learning goes on, but nothing is saved");
            (ShiftPointsHandle::default(), None)
        }
    }
}

/// Starts the saver thread. With no `path` (a file that did not load) it is not started.
///
/// # Errors
/// The I/O error if the thread cannot be spawned.
pub fn spawn(reader: TelemetryReader, store: ShiftPointsHandle, path: Option<PathBuf>) -> io::Result<()> {
    let Some(path) = path else {
        return Ok(());
    };
    thread::Builder::new()
        .name("fh6-shift-save".into())
        .spawn(move || {
            let mut saved: Option<(i32, BuildSignature, u32)> = None;
            let mut forgot = store.forget_request().0;
            loop {
                thread::sleep(EVERY);
                // An OSD "relearn this car": the learner has dropped it; drop it from the file.
                let (generation, ordinal) = store.forget_request();
                if generation != forgot {
                    forgot = generation;
                    let mut file = (*store.current()).clone();
                    if file.forget(ordinal) {
                        match file.save(&path) {
                            Ok(()) => {
                                tracing::info!(car_ordinal = ordinal, "shift points forgotten (relearn)");
                                store.publish(file);
                            }
                            Err(err) => tracing::warn!(error = %err, path = %path.display(), "shift points not saved"),
                        }
                    }
                }
                let learned = reader.latest().learned;
                let key = (learned.car_ordinal, learned.build, learned.revision);
                if !learned.is_worth_saving() || saved == Some(key) {
                    continue;
                }
                let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
                let mut file = (*store.current()).clone();
                if file
                    .get(learned.car_ordinal, learned.build)
                    .map(|e| e.to_learned(learned.car_ordinal))
                    == Some(fh6_core::LearnedRevs { revision: 0, ..learned })
                {
                    // Already stored as it is (a car seeded from the file): nothing to write.
                    saved = Some(key);
                    continue;
                }
                file.upsert(&learned, now);
                match file.save(&path) {
                    Ok(()) => {
                        tracing::info!(
                            car_ordinal = learned.car_ordinal,
                            cut_rpm = learned.cut_rpm,
                            top_gear = learned.top_gear,
                            "shift points saved"
                        );
                        store.publish(file);
                        saved = Some(key);
                    }
                    Err(err) => tracing::warn!(error = %err, path = %path.display(), "shift points not saved"),
                }
            }
        })
        .map(|_| ())
}
