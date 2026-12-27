//! This run's turn at the PC's card.
//!
//! `gpu-lock run --early <asset-forge.exe>` starts this program while the job before it still uses
//! the card, so that meshes, start pictures and Blender's first scene are ready when the card
//! comes free (`tools/gpu-lock/README.md`). `GPU_LOCK_TURN` then names a file that appears with
//! the turn, and whatever uses the card waits for it: ComfyUI before it is asked for anything,
//! and Blender before its first picture. Without the variable the card is this run's from the
//! start.
use crate::error::{tool_err, Result};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Names the file. `gpu-lock` also looks for this name in the program: one without it would not
/// wait, so it is never started early.
const VARIABLE: &str = "GPU_LOCK_TURN";

/// The time between two looks for the file.
const LOOK: Duration = Duration::from_millis(100);

fn file() -> Option<PathBuf> {
    std::env::var_os(VARIABLE)
        .filter(|file| !file.is_empty())
        .map(PathBuf::from)
}

/// Whether the card is this run's.
pub fn here() -> bool {
    file().is_none_or(|turn| turn.exists())
}

/// Waits until the card is this run's.
pub fn wait() -> Result<()> {
    file().map_or(Ok(()), |turn| wait_for(&turn))
}

fn wait_for(turn: &Path) -> Result<()> {
    if turn.exists() {
        return Ok(());
    }
    println!("  the card: not this run's yet, so it works up to the first picture and waits there");
    let start = Instant::now();
    while !turn.exists() {
        if left_alone(turn) {
            return Err(tool_err(
                "gpu-lock",
                "the run that kept this job's place in line is gone",
            ));
        }
        std::thread::sleep(LOOK);
    }
    println!(
        "  the card: this run's turn, after {:.0} s",
        start.elapsed().as_secs_f32()
    );
    Ok(())
}

/// Whether the `gpu-lock` that started this program has died. While it lives it keeps the file
/// `<place>.live` beside the turn file locked.
fn left_alone(turn: &Path) -> bool {
    match File::open(turn.with_extension("live")) {
        Ok(live) => live.try_lock().is_ok(),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// Marks the scratch folder as in use until the returned file is dropped. Two runs in one folder
/// write the same files there, so a run that started early first waits for the other to end, or
/// for its own turn: from then on it goes ahead as a run without `--early` does.
pub fn use_folder(scratch: &Path) -> Option<File> {
    folder(scratch, file().as_deref())
}

fn folder(scratch: &Path, turn: Option<&Path>) -> Option<File> {
    std::fs::create_dir_all(scratch).ok()?;
    let mark = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(scratch.join("running.lock"))
        .ok()?;
    let mut told = false;
    loop {
        if mark.try_lock().is_ok() {
            return Some(mark);
        }
        turn.filter(|turn| !turn.exists() && !left_alone(turn))?;
        if !told {
            println!("  another asset-forge works in {}: waiting for it", scratch.display());
            told = true;
        }
        std::thread::sleep(LOOK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A queue place of its own, with the lock of its `.live` file, as a waiting `gpu-lock` has it.
    fn place(name: &str) -> (PathBuf, File) {
        let dir = std::env::temp_dir().join(format!("fh6-forge-turn-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let turn = dir.join("0001-0002.turn");
        let _ = std::fs::remove_file(&turn);
        let live = File::create(turn.with_extension("live")).unwrap();
        live.try_lock().unwrap();
        (turn, live)
    }

    #[test]
    fn a_run_waits_for_the_file_of_its_turn() {
        let (turn, _live) = place("comes");
        let comes = {
            let turn = turn.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                std::fs::write(turn, "").unwrap();
            })
        };
        let start = Instant::now();
        assert!(wait_for(&turn).is_ok());
        assert!(start.elapsed() >= Duration::from_millis(250), "{:?}", start.elapsed());
        comes.join().unwrap();
        assert!(wait_for(&turn).is_ok(), "the turn has come for good");
    }

    #[test]
    fn a_run_whose_gpu_lock_died_does_not_wait_for_ever() {
        let (turn, live) = place("gone");
        assert!(!left_alone(&turn));
        drop(live);
        assert!(wait_for(&turn).is_err());
        std::fs::remove_file(turn.with_extension("live")).unwrap();
        assert!(wait_for(&turn).is_err(), "somebody cleaned its place up");
    }

    #[test]
    fn an_early_run_leaves_the_folder_to_the_one_at_work_until_its_turn() {
        let (turn, _live) = place("folder");
        let scratch = turn.with_file_name("scratch");
        let first = folder(&scratch, None);
        assert!(first.is_some());
        assert!(
            folder(&scratch, None).is_none(),
            "a run at its turn goes ahead beside it"
        );
        let ends = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(first);
        });
        let start = Instant::now();
        let second = folder(&scratch, Some(&turn));
        assert!(second.is_some());
        assert!(start.elapsed() >= Duration::from_millis(250), "{:?}", start.elapsed());
        ends.join().unwrap();
        std::fs::write(&turn, "").unwrap();
        assert!(
            folder(&scratch, Some(&turn)).is_none(),
            "its turn is here: it does not wait"
        );
    }
}
