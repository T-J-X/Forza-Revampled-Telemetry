//! GPU lanes, each with its lock files next to the tools (`SKILLS.md`, section 5). `local` is
//! this PC's card and runs one job at a time (`gpu.lock`). `cloud` is the pool of rented pods
//! driven by [`crate::cloud`]: up to five pods with two seats each, so up to ten jobs at a time,
//! one for each of its lock files (`gpu-cloud.lock`, then `gpu-cloud-2.lock` to
//! `gpu-cloud-10.lock`). This module also finds the Google Drive masters folder
//! and copies a job's 4K outputs into it when a run asks for that with `--masters`.
use crate::error::{io_err, tool_err, ForgeError, Result};
use std::path::{Path, PathBuf};

/// The Google Drive folder that holds every dash's 4K masters.
pub const MASTERS_FOLDER: &str = "FH6 WheelDash v2 - 4K Masters";

/// ComfyUI outputs at least this long on one side count as masters (the 4x upscales).
pub const MASTER_MIN_SIDE: u32 = 2048;

/// Which GPU a run uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lane {
    /// The card in this PC: the ComfyUI portable install and `blender.exe`.
    #[default]
    Local,
    /// The rented pod, reached over SSH.
    Cloud,
}

impl Lane {
    /// Parses `local` or `cloud` (an empty string means local).
    pub fn parse(text: &str) -> Result<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "" | "local" => Ok(Self::Local),
            "cloud" => Ok(Self::Cloud),
            other => Err(ForgeError::Usage(format!(
                "the lane must be local or cloud, not {other}"
            ))),
        }
    }

    /// The lane's name, as typed after `--lane`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Cloud => "cloud",
        }
    }

    /// The lane's lock file names inside the tools folder, one for each job the lane can run at
    /// the same time.
    #[must_use]
    pub fn lock_names(self) -> &'static [&'static str] {
        match self {
            Self::Local => &["gpu.lock"],
            Self::Cloud => &[
                "gpu-cloud.lock",
                "gpu-cloud-2.lock",
                "gpu-cloud-3.lock",
                "gpu-cloud-4.lock",
                "gpu-cloud-5.lock",
                "gpu-cloud-6.lock",
                "gpu-cloud-7.lock",
                "gpu-cloud-8.lock",
                "gpu-cloud-9.lock",
                "gpu-cloud-10.lock",
            ],
        }
    }
}

/// The lock file `gpu-lock` holds for this run: it names it in `GPU_LOCK_SLOT` for the command it
/// runs. `None` for a lock taken by hand, or by `take`.
fn own_slot() -> Option<String> {
    std::env::var("GPU_LOCK_SLOT").ok().map(|slot| slot.trim().to_owned())
}

/// Refuses this PC's ComfyUI and Blender to a run that `gpu-lock` started on another lane (`light`,
/// `build`): one of their jobs fills the card, so it needs the card's own lock file.
pub fn require_card() -> Result<()> {
    card_slot(own_slot().as_deref())
}

/// [`require_card`] with this run's own lock file (`own`) passed in.
fn card_slot(own: Option<&str>) -> Result<()> {
    match own {
        Some(slot) if !slot.is_empty() && !Lane::Local.lock_names().contains(&slot) => Err(tool_err(
            "gpu-lock",
            format!("ComfyUI and Blender fill the card, and this run only holds {slot}: start it with --lane local"),
        )),
        _ => Ok(()),
    }
}

/// A lane's lock file as the threads write it: `thread:`, `started:` and `job:` lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Lock {
    /// The thread that holds the lane.
    pub thread: String,
    /// When it took the lane (UTC, as written).
    pub started: String,
    /// What it is running.
    pub job: String,
}

impl Lock {
    /// Reads the three fields; unknown lines are ignored and missing ones stay empty.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut lock = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim().to_owned();
            match key.trim().to_ascii_lowercase().as_str() {
                "thread" => lock.thread = value,
                "started" => lock.started = value,
                "job" => lock.job = value,
                _ => {}
            }
        }
        lock
    }

    /// The lane's lock, or `None` when nobody holds it. A run that `gpu-lock` started reads the
    /// one lock file it holds; otherwise, when several threads hold the lane's lock files, their
    /// names are joined with ` + `.
    #[must_use]
    pub fn read(tools: &Path, lane: Lane) -> Option<Self> {
        Self::read_with(tools, lane, own_slot().as_deref())
    }

    /// [`Lock::read`] with this run's own lock file (`own`) passed in.
    fn read_with(tools: &Path, lane: Lane, own: Option<&str>) -> Option<Self> {
        if let Some(name) = own.filter(|own| lane.lock_names().contains(own)) {
            if let Ok(text) = std::fs::read_to_string(tools.join(name)) {
                return Some(Self::parse(&text));
            }
        }
        let held: Vec<Self> = lane
            .lock_names()
            .iter()
            .filter_map(|name| std::fs::read_to_string(tools.join(name)).ok())
            .map(|text| Self::parse(&text))
            .collect();
        let join = |field: fn(&Self) -> &str| {
            held.iter()
                .map(field)
                .filter(|v| !v.is_empty())
                .collect::<Vec<_>>()
                .join(" + ")
        };
        (!held.is_empty()).then(|| Self {
            thread: join(|l| l.thread.as_str()),
            started: join(|l| l.started.as_str()),
            job: join(|l| l.job.as_str()),
        })
    }

    /// The lane's lock, or an error that says how to take it.
    pub fn require(tools: &Path, lane: Lane) -> Result<Self> {
        Self::read(tools, lane).ok_or_else(|| {
            let files: Vec<String> = lane
                .lock_names()
                .iter()
                .map(|name| tools.join(name).display().to_string())
                .collect();
            tool_err(
                lane.name(),
                format!(
                    "the {} lane is not locked: no {} is held. Queue the job with gpu-lock, which holds the lock while it runs: `gpu-lock run --lane {} --thread <name> --job <what> -- <this command>` (SKILLS.md, section 5)",
                    lane.name(),
                    files.join(" or "),
                    lane.name()
                ),
            )
        })
    }
}

/// True for a dash's `snake_name` or `shared`: lowercase letters, digits and underscores.
#[must_use]
pub fn valid_masters_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The folder at the root of the FH6 drive (the external disk with the volume label `FH6`) that
/// holds every dash's research, boards, masters and renders.
pub const FH6_DRIVE_FOLDER: &str = "FH6";

/// Finds the Google Drive masters folder: `FH6_MASTERS_DIR`, or
/// `<drive>:\My Drive\<MASTERS_FOLDER>` on the first drive letter that has it (the Google Drive
/// desktop app picks the letter). It is the fallback store, used when the FH6 drive is absent
/// ([`fh6_drive_root`]).
#[must_use]
pub fn masters_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("FH6_MASTERS_DIR").map(PathBuf::from) {
        return dir.is_dir().then_some(dir);
    }
    (b'D'..=b'Z')
        .map(|letter| PathBuf::from(format!("{}:\\My Drive\\{MASTERS_FOLDER}", letter as char)))
        .find(|dir| dir.is_dir())
}

/// Finds the FH6 drive's folder: `FH6_DRIVE_DIR`, or `<drive>:\FH6` on the first drive letter
/// where it holds a `dashes` folder (the disk is on USB, so it can be absent).
#[must_use]
pub fn fh6_drive_root() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("FH6_DRIVE_DIR").map(PathBuf::from) {
        return is_fh6_root(&dir).then_some(dir);
    }
    (b'D'..=b'Z')
        .map(|letter| PathBuf::from(format!("{}:\\{FH6_DRIVE_FOLDER}", letter as char)))
        .find(|dir| is_fh6_root(dir))
}

/// True when `dir` is laid out as the FH6 drive's folder: it holds `dashes`.
fn is_fh6_root(dir: &Path) -> bool {
    dir.join("dashes").is_dir()
}

/// Where the masters of `name` go, given the stores that are present. The FH6 drive comes first:
/// `<fh6>\dashes\<name>\masters` for a dash that has its folder there, `<fh6>\shared\masters` for
/// `shared`, and `<fh6>\shared\<name>\masters` for any other name (the OSD's set). Without the
/// FH6 drive it is `<drive>\<name>` in the Google Drive folder. `forced_drive` is true when
/// `FH6_MASTERS_DIR` names the Google Drive folder by hand, which wins over the FH6 drive.
#[must_use]
pub fn masters_path(name: &str, forced_drive: bool, fh6: Option<&Path>, drive: Option<&Path>) -> Option<PathBuf> {
    if forced_drive {
        return drive.map(|root| root.join(name));
    }
    let Some(root) = fh6 else {
        return drive.map(|root| root.join(name));
    };
    let dash = root.join("dashes").join(name);
    Some(if name == "shared" {
        root.join("shared").join("masters")
    } else if dash.is_dir() {
        dash.join("masters")
    } else {
        root.join("shared").join(name).join("masters")
    })
}

/// The folder for files every dash shares (the cloud spend log): `<fh6>\shared`, else `shared`
/// in the Google Drive folder. `None` when neither store is present.
#[must_use]
pub fn shared_dir() -> Option<PathBuf> {
    fh6_drive_root().or_else(masters_root).map(|root| root.join("shared"))
}

/// The masters folder of one dash (`name` is its `snake_name`, or `shared`), created if it is
/// missing: on the FH6 drive when that is connected, else in the Google Drive folder
/// ([`masters_path`]).
pub fn masters_dir(name: &str) -> Result<PathBuf> {
    if !valid_masters_name(name) {
        return Err(ForgeError::Usage(format!(
            "--masters takes a dash's snake_name or shared, not {name}"
        )));
    }
    let forced = std::env::var_os("FH6_MASTERS_DIR").is_some();
    let dir = masters_path(name, forced, fh6_drive_root().as_deref(), masters_root().as_deref()).ok_or_else(|| {
        tool_err(
            "masters",
            format!(
                "no masters store: the FH6 drive (<drive>:\\{FH6_DRIVE_FOLDER}\\dashes) is not connected and the Drive folder {MASTERS_FOLDER} is not mounted (connect the disk, set FH6_DRIVE_DIR or FH6_MASTERS_DIR, or start the Google Drive app)"
            ),
        )
    })?;
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    Ok(dir)
}

/// Keeps letters, digits, `.`, `-` and `_`; everything else becomes `_`. Used for folder and
/// file names that go to the pod or to the masters folder.
#[must_use]
pub fn safe_name(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.trim_matches(|c| c == '.' || c == '_').is_empty() {
        "job".to_owned()
    } else {
        cleaned
    }
}

/// Width and height from a PNG's header, or `None` when the bytes are not a PNG.
#[must_use]
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || !bytes.starts_with(SIGNATURE) || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let be = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    Some((be(16), be(20)))
}

/// Copies every file in `out` (not its sub-folders) into `<masters>/<job>/`. Returns how many
/// files were copied.
pub fn sink_dir(masters: &Path, job: &str, out: &Path) -> Result<usize> {
    let dest = masters.join(safe_name(job));
    let entries = std::fs::read_dir(out).map_err(|e| io_err(out, e))?;
    let mut copied = 0;
    for entry in entries {
        let path = entry.map_err(|e| io_err(out, e))?.path();
        // The fingerprint stamps (`.fp`) are bookkeeping, not outputs.
        if !path.is_file() || path.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".fp")) {
            continue;
        }
        let Some(name) = path.file_name() else { continue };
        std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
        let to = dest.join(name);
        std::fs::copy(&path, &to).map_err(|e| io_err(&to, e))?;
        copied += 1;
    }
    Ok(copied)
}

/// Writes ComfyUI output images of master size into `<masters>/comfyui/`. `names` are the file
/// names ComfyUI gave them. Returns how many were written.
pub fn sink_images(masters: &Path, names: &[String], images: &[Vec<u8>]) -> Result<usize> {
    let dest = masters.join("comfyui");
    let mut written = 0;
    for (name, bytes) in names.iter().zip(images) {
        let big = png_size(bytes).is_some_and(|(w, h)| w.max(h) >= MASTER_MIN_SIDE);
        if !big {
            continue;
        }
        std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
        let to = dest.join(safe_name(name));
        std::fs::write(&to, bytes).map_err(|e| io_err(&to, e))?;
        written += 1;
    }
    Ok(written)
}

/// Writes a `<job>_<stem>_preview.png` (at most 1024 px wide, flattened on black) for every
/// master into `dir`, and into the Drive masters folder `sub` when it is mounted (the tracker
/// shows them). `<job>` is the master's folder name. Returns how many were written.
pub fn write_previews(masters: &[(PathBuf, String)], dir: &Path, sub: &str) -> Result<usize> {
    use crate::img::{self, Img};
    let drive = masters_dir(sub).ok();
    let mut n = 0;
    for (path, _) in masters {
        let src = match img::load(path) {
            Ok(src) => src,
            Err(e) => {
                eprintln!("  preview of {} skipped: {e}", path.display());
                continue;
            }
        };
        let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
        let (w, h) = (
            ((src.w as f32 * scale).round() as usize).max(1),
            ((src.h as f32 * scale).round() as usize).max(1),
        );
        let small = src.resize(w, h, false);
        let flat = Img::from_fn(w, h, 3, |x, y| {
            let a = if small.c > 3 { small.get(x, y, 3) } else { 1.0 };
            [
                small.get(x, y, 0) * a,
                small.get(x, y, 1) * a,
                small.get(x, y, 2) * a,
                1.0,
            ]
        });
        let stem = path
            .file_stem()
            .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
        let job = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(String::new, |s| format!("{}_", s.to_string_lossy()));
        let name = format!("{job}{stem}_preview.png");
        img::save_png(&flat, &dir.join(&name), false, true)?;
        if let Some(d) = &drive {
            if let Err(e) = std::fs::copy(dir.join(&name), d.join(&name)) {
                eprintln!("  preview {name} not copied to Drive: {e}");
            }
        }
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masters_go_to_the_fh6_drive_first_and_to_google_drive_without_it() {
        let base = std::env::temp_dir().join(format!("forge_lane_masters_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (fh6, drive) = (base.join("FH6"), base.join("drive"));
        std::fs::create_dir_all(fh6.join("dashes").join("retro_cyber")).unwrap();
        std::fs::create_dir_all(&drive).unwrap();
        // A dash with its folder on the FH6 drive.
        assert_eq!(
            masters_path("retro_cyber", false, Some(&fh6), Some(&drive)),
            Some(fh6.join("dashes").join("retro_cyber").join("masters"))
        );
        // `shared`, and a name that is not a dash folder (the OSD's set).
        assert_eq!(
            masters_path("shared", false, Some(&fh6), Some(&drive)),
            Some(fh6.join("shared").join("masters"))
        );
        assert_eq!(
            masters_path("osd", false, Some(&fh6), None),
            Some(fh6.join("shared").join("osd").join("masters"))
        );
        // The disk is unplugged: the Google Drive folder is the fallback.
        assert_eq!(
            masters_path("retro_cyber", false, None, Some(&drive)),
            Some(drive.join("retro_cyber"))
        );
        // FH6_MASTERS_DIR names the Google Drive folder by hand and wins.
        assert_eq!(
            masters_path("retro_cyber", true, Some(&fh6), Some(&drive)),
            Some(drive.join("retro_cyber"))
        );
        assert_eq!(masters_path("retro_cyber", true, Some(&fh6), None), None);
        // Neither store.
        assert_eq!(masters_path("retro_cyber", false, None, None), None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_folder_is_the_fh6_drive_only_with_its_dashes_folder() {
        let base = std::env::temp_dir().join(format!("forge_lane_fh6_root_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        assert!(!is_fh6_root(&base));
        std::fs::create_dir_all(base.join("dashes")).unwrap();
        assert!(is_fh6_root(&base));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn lane_parses_both_names_and_rejects_others() {
        assert_eq!(Lane::parse("cloud").ok(), Some(Lane::Cloud));
        assert_eq!(Lane::parse(" Local ").ok(), Some(Lane::Local));
        assert_eq!(Lane::parse("").ok(), Some(Lane::Local));
        assert!(Lane::parse("moon").is_err());
    }

    #[test]
    fn each_lane_has_its_own_lock_files() {
        assert_eq!(Lane::Local.lock_names(), ["gpu.lock"]);
        assert_eq!(Lane::Cloud.lock_names().len(), 10);
        assert_eq!(Lane::Cloud.lock_names()[..2], ["gpu-cloud.lock", "gpu-cloud-2.lock"]);
        assert_eq!(Lane::Cloud.lock_names()[5], "gpu-cloud-6.lock");
        assert_eq!(Lane::Cloud.lock_names()[9], "gpu-cloud-10.lock");
        // Two lock files for each pod the pool may run.
        assert_eq!(
            Lane::Cloud.lock_names().len(),
            crate::cloud::MAX_PODS as usize * crate::cloud::SEATS_PER_POD
        );
    }

    #[test]
    fn a_run_on_another_lane_does_not_get_the_card() {
        for slot in ["light-1.lock", "light-2.lock", "build-1.lock", "gpu-cloud.lock"] {
            let err = card_slot(Some(slot)).map_err(|e| e.to_string());
            assert!(
                err.as_ref()
                    .is_err_and(|e| e.contains(slot) && e.contains("--lane local")),
                "{slot}: {err:?}"
            );
        }
        assert!(card_slot(Some("gpu.lock")).is_ok());
        // A run that gpu-lock did not start.
        assert!(card_slot(None).is_ok() && card_slot(Some("")).is_ok());
    }

    #[test]
    fn a_run_that_gpu_lock_started_reads_its_own_lock_file() {
        let dir = std::env::temp_dir().join(format!("forge_lane_own_slot_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("gpu-cloud.lock"),
            "thread: A
started: t1
job: a
",
        )
        .unwrap();
        std::fs::write(
            dir.join("gpu-cloud-4.lock"),
            "thread: B
started: t2
job: b
",
        )
        .unwrap();
        let own = Lock::read_with(&dir, Lane::Cloud, Some("gpu-cloud-4.lock")).unwrap();
        assert_eq!((own.thread.as_str(), own.job.as_str()), ("B", "b"));
        // A slot of another lane, or one that is not held, falls back to every holder.
        let all = Lock::read_with(&dir, Lane::Cloud, Some("gpu.lock")).unwrap();
        assert_eq!(all.thread, "A + B");
        let all = Lock::read_with(&dir, Lane::Cloud, Some("gpu-cloud-10.lock")).unwrap();
        assert_eq!(all.thread, "A + B");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn either_cloud_lock_file_unlocks_the_lane_and_both_holders_are_named() {
        let dir = std::env::temp_dir().join(format!("forge_lane_two_slots_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(Lock::read(&dir, Lane::Cloud).is_none());
        std::fs::write(
            dir.join("gpu-cloud-2.lock"),
            "thread: PorscheAnalog\nstarted: t2\njob: plates\n",
        )
        .unwrap();
        let one = Lock::require(&dir, Lane::Cloud).unwrap();
        assert_eq!((one.thread.as_str(), one.job.as_str()), ("PorscheAnalog", "plates"));
        std::fs::write(
            dir.join("gpu-cloud.lock"),
            "thread: LiquidGlass\nstarted: t1\njob: studio\n",
        )
        .unwrap();
        let both = Lock::require(&dir, Lane::Cloud).unwrap();
        assert_eq!(both.thread, "LiquidGlass + PorscheAnalog");
        assert_eq!(both.job, "studio + plates");
        // The local lane still has one file only.
        assert!(Lock::read(&dir, Lane::Local).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lock_reads_the_three_lines_the_threads_write() {
        let lock = Lock::parse("thread: Set up cloud GPU lane\nstarted: 2026-11-27T14:00:00Z\njob: cloud selftest\n");
        assert_eq!(lock.thread, "Set up cloud GPU lane");
        assert_eq!(lock.started, "2026-11-27T14:00:00Z");
        assert_eq!(lock.job, "cloud selftest");
        assert_eq!(Lock::parse("nonsense"), Lock::default());
    }

    #[test]
    fn a_missing_lock_is_an_error_that_names_the_files() {
        let dir = std::env::temp_dir().join(format!("forge_lane_no_lock_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let err = Lock::require(&dir, Lane::Cloud).map(|_| ()).unwrap_err().to_string();
        assert!(err.contains("gpu-cloud.lock or "), "{err}");
        assert!(err.contains("gpu-cloud-2.lock"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn masters_names_are_snake_case_only() {
        assert!(valid_masters_name("liquid_glass"));
        assert!(valid_masters_name("shared"));
        assert!(!valid_masters_name("Liquid Glass"));
        assert!(!valid_masters_name("..\\elsewhere"));
        assert!(!valid_masters_name(""));
    }

    #[test]
    fn safe_name_keeps_plain_names_and_replaces_the_rest() {
        assert_eq!(safe_name("hero_bezel-01.png"), "hero_bezel-01.png");
        assert_eq!(safe_name("a b/c:d"), "a_b_c_d");
        assert_eq!(safe_name(".."), "job");
    }

    #[test]
    fn png_size_reads_the_header() {
        let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec();
        png.extend_from_slice(&4096u32.to_be_bytes());
        png.extend_from_slice(&2160u32.to_be_bytes());
        assert_eq!(png_size(&png), Some((4096, 2160)));
        assert_eq!(png_size(b"not a png"), None);
    }

    #[test]
    fn only_master_sized_images_reach_the_masters_folder() {
        let dir = std::env::temp_dir().join("forge_lane_sink_images");
        let _ = std::fs::remove_dir_all(&dir);
        let header = |w: u32, h: u32| {
            let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec();
            png.extend_from_slice(&w.to_be_bytes());
            png.extend_from_slice(&h.to_be_bytes());
            png
        };
        let names = vec!["base_00001_.png".to_owned(), "upscaled_00001_.png".to_owned()];
        let images = vec![header(1024, 1024), header(4096, 4096)];
        assert_eq!(sink_images(&dir, &names, &images).ok(), Some(1));
        assert!(dir.join("comfyui").join("upscaled_00001_.png").is_file());
        assert!(!dir.join("comfyui").join("base_00001_.png").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_job_folder_is_copied_without_its_stamps() {
        let root = std::env::temp_dir().join("forge_lane_sink_dir");
        let _ = std::fs::remove_dir_all(&root);
        let out = root.join("out");
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("beauty_0.png"), b"x").unwrap();
        std::fs::write(out.join("data.exr"), b"y").unwrap();
        std::fs::write(out.join(".fp"), b"stamp").unwrap();
        let masters = root.join("masters");
        assert_eq!(sink_dir(&masters, "hero bezel", &out).ok(), Some(2));
        assert!(masters.join("hero_bezel").join("beauty_0.png").is_file());
        assert!(!masters.join("hero_bezel").join(".fp").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
