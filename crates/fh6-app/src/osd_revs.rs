//! The OSD's per-car revs rows in the overlay (board OSD revs round 1d; TJX 2026-12-16: "can we
//! please make revs normal on all cars with the option to customise"): `fh6_osd::LiveRevs` reads
//! the car-aware revs of `fh6_core::shift_learn`, and this store writes its edits.
//!
//! An edit becomes the rev fields of the car's profile in `car_profiles.json`, written on a
//! thread of its own (debounced, so a held slider writes once; UTF-8 without a BOM, atomically;
//! never over a file that does not parse), and the config watcher reloads it. "Relearn this car"
//! goes to the learner and the shift-points saver through the store handle, without I/O here.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use fh6_core::profiles::ProfilesError;
use fh6_core::shift_learn::{RevOverrides, ShiftPointsHandle};
use fh6_core::{CarProfile, CarProfilesFile};
use fh6_osd::RevsStore;

/// Quiet time before pending edits are written (as the OSD's config saver).
pub const DEBOUNCE: Duration = Duration::from_millis(350);

/// Saves the OSD's revs edits to `car_profiles.json`, and passes a relearn to the learner.
/// Sending never blocks the render thread.
#[derive(Debug)]
pub struct ProfileRevsStore {
    tx: Sender<(i32, RevOverrides)>,
    shift: ShiftPointsHandle,
}

impl ProfileRevsStore {
    /// Starts the writer for the profiles file at `path`; a relearn goes to `shift`.
    ///
    /// # Errors
    /// The I/O error if the thread cannot be spawned.
    pub fn spawn(path: PathBuf, shift: ShiftPointsHandle) -> io::Result<Self> {
        let (tx, rx) = mpsc::channel::<(i32, RevOverrides)>();
        thread::Builder::new().name("fh6-revs-saver".into()).spawn(move || {
            let mut pending: BTreeMap<i32, RevOverrides> = BTreeMap::new();
            loop {
                let msg = if pending.is_empty() {
                    rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
                } else {
                    rx.recv_timeout(DEBOUNCE)
                };
                match msg {
                    Ok((ordinal, revs)) => {
                        pending.insert(ordinal, revs);
                    }
                    Err(RecvTimeoutError::Timeout) => write(&path, &mut pending),
                    Err(RecvTimeoutError::Disconnected) => {
                        write(&path, &mut pending);
                        break;
                    }
                }
            }
        })?;
        Ok(Self { tx, shift })
    }
}

impl RevsStore for ProfileRevsStore {
    fn save(&self, ordinal: i32, revs: RevOverrides) {
        if ordinal > 0 {
            let _ = self.tx.send((ordinal, revs));
        }
    }

    fn relearn(&self, ordinal: i32) {
        if ordinal > 0 {
            self.shift.request_forget(ordinal);
        }
    }
}

/// Writes `revs` as the rev fields of `profile`, keeping every other field.
pub fn apply_revs(profile: &mut CarProfile, revs: &RevOverrides) {
    profile.limiter_rpm = revs.limiter_rpm;
    profile.shift_rpm = revs.shift_rpm;
    profile.shift_point_pct = revs.shift_point_pct;
    // The per-gear list up to its last gear with a point (0 = none for that gear).
    let used = revs
        .shift_rpm_by_gear
        .iter()
        .rposition(|s| *s > 0.0)
        .map_or(0, |i| i + 1);
    profile.shift_rpm_by_gear = revs
        .shift_rpm_by_gear
        .get(..used)
        .filter(|list| !list.is_empty())
        .map(<[f32]>::to_vec);
    profile.gear_count = revs.gear_count;
    profile.no_shift_cue = revs.no_shift_cue.then_some(true);
}

/// Writes the pending edits into the profiles file at `path` and clears them. A file that
/// exists but does not load is left as it is (its edits are dropped with a warning).
fn write(path: &Path, pending: &mut BTreeMap<i32, RevOverrides>) {
    if pending.is_empty() {
        return;
    }
    let mut file = match CarProfilesFile::try_load(path) {
        Ok(file) => file,
        Err(ProfilesError::Read { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
            CarProfilesFile::default()
        }
        Err(err) => {
            tracing::warn!(error = %err, "car revs not saved: the profiles file does not load, so it is left as it is");
            pending.clear();
            return;
        }
    };
    for (ordinal, revs) in pending.iter() {
        let mut profile = file.get(*ordinal).cloned().unwrap_or_else(|| CarProfile {
            car_ordinal: *ordinal,
            ..CarProfile::default()
        });
        apply_revs(&mut profile, revs);
        file.upsert(profile);
    }
    match file.save(path) {
        Ok(()) => tracing::info!(path = %path.display(), cars = pending.len(), "car revs saved"),
        Err(err) => tracing::warn!(error = %err, path = %path.display(), "car revs not saved"),
    }
    pending.clear();
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fh6_osd_revs_{tag}_{}", std::process::id()));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn edits_land_in_the_cars_profile_and_keep_its_other_fields() {
        let dir = temp_dir("save");
        let path = dir.join("car_profiles.json");
        let mut file = CarProfilesFile::default();
        file.upsert(CarProfile {
            car_ordinal: 3667,
            cockpit_anchor_y: Some(1820),
            gear_count: Some(7),
            shift_rpm_by_gear: Some(vec![8000.0, 8100.0]),
            ..CarProfile::default()
        });
        file.save(&path).expect("saves");
        let store = ProfileRevsStore::spawn(path.clone(), ShiftPointsHandle::default()).expect("spawns");
        let revs = RevOverrides {
            limiter_rpm: Some(8800.0),
            shift_rpm: Some(8600.0),
            no_shift_cue: true,
            gear_count: Some(7),
            ..RevOverrides::default()
        };
        store.save(3667, revs);
        store.save(4122, RevOverrides::default());
        drop(store); // the writer flushes what is pending and ends
        let mut back = None;
        for _ in 0..100 {
            thread::sleep(Duration::from_millis(20));
            if let Ok(f) = CarProfilesFile::try_load(&path) {
                if f.get(4122).is_some() {
                    back = Some(f);
                    break;
                }
            }
        }
        let back = back.expect("written");
        let gt3 = back.get(3667).expect("the car's profile");
        assert_eq!(gt3.cockpit_anchor_y, Some(1820), "other fields kept");
        assert_eq!((gt3.limiter_rpm, gt3.shift_rpm), (Some(8800.0), Some(8600.0)));
        assert_eq!(gt3.shift_rpm_by_gear, None, "the per-gear list the edit replaced");
        assert_eq!((gt3.gear_count, gt3.no_shift_cue), (Some(7), Some(true)));
        assert_eq!(RevOverrides::from_profile(gt3), revs, "it reads back as written");
        let bytes = fs::read(&path).expect("reads");
        assert!(!bytes.starts_with(&[0xEF, 0xBB, 0xBF]), "no BOM");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_file_that_does_not_load_is_never_overwritten() {
        let dir = temp_dir("broken");
        let path = dir.join("car_profiles.json");
        fs::write(&path, "{ not json").expect("writes");
        let mut pending = BTreeMap::from([(3667, RevOverrides::default())]);
        write(&path, &mut pending);
        assert_eq!(fs::read_to_string(&path).expect("reads"), "{ not json");
        assert!(pending.is_empty());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_per_gear_list_is_written_up_to_its_last_point() {
        let mut by_gear = [0.0; fh6_core::shift_learn::MAX_GEARS];
        by_gear[0] = 8000.0;
        by_gear[2] = 8200.0;
        let mut p = CarProfile::default();
        apply_revs(
            &mut p,
            &RevOverrides {
                shift_rpm_by_gear: by_gear,
                ..RevOverrides::default()
            },
        );
        assert_eq!(p.shift_rpm_by_gear, Some(vec![8000.0, 0.0, 8200.0]));
        assert_eq!(p.no_shift_cue, None, "absent, not false");
    }

    #[test]
    fn a_relearn_reaches_the_learners_store() {
        let shift = ShiftPointsHandle::default();
        let store = ProfileRevsStore::spawn(temp_dir("relearn").join("p.json"), shift.clone()).expect("spawns");
        store.relearn(3667);
        assert_eq!(shift.forget_request(), (1, 3667));
        store.relearn(0);
        assert_eq!(shift.forget_request().0, 1, "no car, no request");
    }
}
