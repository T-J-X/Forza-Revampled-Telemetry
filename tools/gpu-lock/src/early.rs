//! A job that starts before its turn: `run --early <program>`.
//!
//! A plate job meshes its parts, computes its start pictures and builds its scene on the
//! processor before the card has anything to do: on 2026-12-22 that was 30% of the time plate
//! jobs held the card. With `--early` the run that is next in line starts its command while the
//! job before it still uses the card. The variable `GPU_LOCK_TURN` then names a file that is not
//! there yet. It appears the moment the run has the lock, and `<program>` waits for it before it
//! touches the card.
//!
//! A program that does not know the file would use the card beside the holder, so `gpu-lock`
//! looks for the variable's name in `<program>` first. Without the name, with too little RAM or
//! behind a measurement the command starts at its turn, as it does without `--early`.

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus};
use std::time::SystemTime;

use crate::queue::View;
use crate::ram::Ram;

/// Names the turn file to the command, and marks a program that waits for it.
pub const VARIABLE: &str = "GPU_LOCK_TURN";

/// The free RAM in MB that an early start needs, because two jobs are then in memory at once.
const NEEDS_MB: u64 = 5 * 1024;

/// The command of a run that waits in line, and may start before its turn.
#[derive(Debug)]
pub struct Early {
    program: PathBuf,
    /// The program's size and time when it was last looked into, and whether it waits.
    looked: Option<(u64, SystemTime, bool)>,
    ram: Ram,
    /// Whether it was started, or tried to: a command that does not start says so at its turn.
    tried: bool,
    child: Option<Child>,
    ended: Option<ExitStatus>,
}

impl Early {
    /// `program` is the file named after `--early`.
    #[must_use]
    pub fn new(program: &str) -> Self {
        Self {
            program: PathBuf::from(program),
            looked: None,
            ram: Ram::from_env(),
            tried: false,
            child: None,
            ended: None,
        }
    }

    /// One look at the line while the run waits. When the place `id` is next, no other early
    /// command is at work, the holder does not measure, the program can wait and the RAM is there,
    /// `start` starts the command (it is told the free RAM in MB). The look breaks the wait off
    /// when the command has ended before its turn: then there is nothing to hold the card for.
    pub fn look(
        &mut self,
        view: &View,
        id: &str,
        measuring: impl FnOnce() -> bool,
        start: impl FnOnce(u64) -> Option<Child>,
    ) -> ControlFlow<()> {
        if let Some(child) = &mut self.child {
            if let Ok(Some(status)) = child.try_wait() {
                self.ended = Some(status);
                return ControlFlow::Break(());
            }
            return ControlFlow::Continue(());
        }
        let next = view.place_of(id) == Some(1) && !view.waiting().any(|ticket| ticket.early);
        if self.tried || !next || measuring() || !self.program_waits() {
            return ControlFlow::Continue(());
        }
        if let Some(free) = self.ram.free_mb().filter(|&free| free >= NEEDS_MB) {
            self.tried = true;
            self.child = start(free);
        }
        ControlFlow::Continue(())
    }

    /// Whether the program waits for its turn. It is looked into again when it has changed: a
    /// job may be in line before its build has finished.
    fn program_waits(&mut self) -> bool {
        let Some((size, written)) = stamp(&self.program) else {
            return false;
        };
        if let Some((_, _, waits)) = self.looked.filter(|&(s, w, _)| (s, w) == (size, written)) {
            return waits;
        }
        let waits = std::fs::read(&self.program).is_ok_and(|bytes| names_the_turn(&bytes));
        self.looked = Some((size, written, waits));
        waits
    }

    /// The command, when it was started early: the run has the lock now.
    #[must_use]
    pub fn into_child(self) -> Option<Child> {
        self.child
    }

    /// The run leaves the line without the lock. How the command ended, or `None` when it had not
    /// started or had to be stopped.
    #[must_use]
    pub fn leave(self) -> Option<ExitStatus> {
        if let (None, Some(mut child)) = (self.ended, self.child) {
            crate::stop_tree(&mut child);
        }
        self.ended
    }
}

/// A file's size and when it was written.
fn stamp(path: &Path) -> Option<(u64, SystemTime)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()?))
}

fn names_the_turn(bytes: &[u8]) -> bool {
    bytes.windows(VARIABLE.len()).any(|part| part == VARIABLE.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_is_looked_into_again_when_it_has_changed() {
        let file = std::env::temp_dir().join(format!("gpu-lock-early-{}", std::process::id()));
        let mut early = Early::new(&file.display().to_string());
        assert!(!early.program_waits(), "it is not built yet");
        std::fs::write(&file, "an older asset-forge").unwrap();
        assert!(!early.program_waits());
        std::fs::write(&file, format!("a newer asset-forge, which reads {VARIABLE}")).unwrap();
        assert!(early.program_waits());
        std::fs::remove_file(&file).unwrap();
        assert!(!early.program_waits());
    }
}
