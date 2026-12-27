//! How much RAM the PC has free, for the build lane ([`crate::queue::View::pause`]).
//!
//! Windows says it through `typeperf`, which ships with it, so the tool still needs no `unsafe`
//! and no dependency. One reading takes from one to five seconds on a busy PC, so it runs on a
//! thread of its own, and only the run whose turn it is asks, while a build slot is free.

use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The time from one reading to the next.
const EVERY: Duration = Duration::from_secs(5);

/// A reading older than this says nothing about now.
const FRESH: Duration = Duration::from_secs(60);

/// How long a build that just started is given to take its memory, before free RAM is asked for
/// the next one.
const SETTLE_SECS: u64 = 90;

/// An amount of RAM for people, in GB with one decimal.
#[must_use]
pub fn gb(mb: u64) -> String {
    format!("{}.{} GB", mb / 1024, mb % 1024 * 10 / 1024)
}

/// The free RAM, as the run whose turn it is follows it.
#[derive(Debug, Default)]
pub struct Ram {
    /// Stands in for the PC in the tests (`GPU_LOCK_TEST_RAM`): a file with the free RAM in MB.
    /// With it there is one reading, and no time to settle.
    test_file: Option<PathBuf>,
    asking: Option<JoinHandle<Option<u64>>>,
    asked: Option<Instant>,
    /// The last two readings, the newest first.
    readings: [Option<(Instant, u64)>; 2],
}

impl Ram {
    /// The PC's RAM, or the tests' stand-in.
    #[must_use]
    pub fn from_env() -> Self {
        Self {
            test_file: std::env::var_os("GPU_LOCK_TEST_RAM")
                .filter(|file| !file.is_empty())
                .map(PathBuf::from),
            ..Self::default()
        }
    }

    /// Seconds a build that just started is given before the next one asks for RAM.
    #[must_use]
    pub fn settle_secs(&self) -> u64 {
        if self.test_file.is_some() {
            0
        } else {
            SETTLE_SECS
        }
    }

    /// The free RAM in MB: the lower of the last two readings, so that one lucky moment starts no
    /// build. `None` until there are two, and when Windows does not say.
    pub fn free_mb(&mut self) -> Option<u64> {
        if let Some(file) = &self.test_file {
            return std::fs::read_to_string(file).ok()?.trim().parse().ok();
        }
        if self.asking.as_ref().is_some_and(JoinHandle::is_finished) {
            let answer = self.asking.take().and_then(|thread| thread.join().ok()).flatten();
            self.note(Instant::now(), answer);
        }
        if self.asking.is_none() && self.asked.is_none_or(|at| at.elapsed() >= EVERY) {
            self.asked = Some(Instant::now());
            self.asking = std::thread::Builder::new().spawn(read).ok();
        }
        self.lower_of_two(Instant::now())
    }

    fn note(&mut self, at: Instant, answer: Option<u64>) {
        self.readings = [answer.map(|mb| (at, mb)), self.readings[0]];
    }

    fn lower_of_two(&self, now: Instant) -> Option<u64> {
        let fresh = |reading: Option<(Instant, u64)>| reading.filter(|(at, _)| now.duration_since(*at) < FRESH);
        let (newest, before) = (fresh(self.readings[0])?, fresh(self.readings[1])?);
        Some(newest.1.min(before.1))
    }
}

/// One reading of the PC's free RAM in MB, standby memory included.
#[cfg(windows)]
fn read() -> Option<u64> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let typeperf = std::env::var_os("SystemRoot").map_or_else(
        || PathBuf::from("typeperf.exe"),
        |root| PathBuf::from(root).join("System32").join("typeperf.exe"),
    );
    let out = Command::new(typeperf)
        .args([r"\Memory\Available MBytes", "-sc", "1"])
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    parse_typeperf(&String::from_utf8_lossy(&out.stdout))
}

/// One reading of the free RAM in MB.
#[cfg(not(windows))]
fn read() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = text.lines().find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let kb: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kb / 1024)
}

/// The number in `typeperf`'s answer: a header line, then `"<time>","<number>"`.
#[cfg_attr(not(windows), allow(dead_code, reason = "only Windows has typeperf"))]
fn parse_typeperf(text: &str) -> Option<u64> {
    let mut lines = text.lines().map(str::trim).filter(|line| line.starts_with('"'));
    let number = lines.next_back()?.rsplit('"').nth(1)?;
    number.split(['.', ',']).next()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_is_read_from_typeperfs_answer() {
        let answer = "\r\n\"(PDH-CSV 4.0)\",\"\\\\PC\\Memory\\Available MBytes\"\r\n\"12/22/2026 00:16:11.255\",\"7968.000000\"\r\nExiting, please wait...                         \r\nThe command completed successfully.\r\n";
        assert_eq!(parse_typeperf(answer), Some(7968));
        assert_eq!(parse_typeperf("\"x\",\"y\"\n\"t\",\"412,000000\""), Some(412));
        assert_eq!(parse_typeperf("Error: No valid counters.\r\n"), None);
        assert_eq!(parse_typeperf("\"(PDH-CSV 4.0)\",\"\\\\PC\\Memory\""), None);
        assert_eq!(parse_typeperf(""), None);
    }

    #[test]
    fn the_pc_says_how_much_ram_is_free() {
        assert!(read().is_some_and(|mb| mb > 0));
    }

    #[test]
    fn the_lower_of_the_last_two_fresh_readings_counts() {
        let start = Instant::now();
        let mut ram = Ram::default();
        assert_eq!(ram.lower_of_two(start), None);
        ram.note(start, Some(9_000));
        assert_eq!(ram.lower_of_two(start), None, "one reading may be a lucky moment");
        ram.note(start + EVERY, Some(2_000));
        assert_eq!(ram.lower_of_two(start + EVERY), Some(2_000));
        ram.note(start + EVERY * 2, Some(9_500));
        assert_eq!(ram.lower_of_two(start + EVERY * 2), Some(2_000));
        ram.note(start + EVERY * 3, Some(9_100));
        assert_eq!(ram.lower_of_two(start + EVERY * 3), Some(9_100));
        assert_eq!(ram.lower_of_two(start + EVERY * 3 + FRESH), None, "too old");
        ram.note(start + EVERY * 4, None);
        assert_eq!(ram.lower_of_two(start + EVERY * 4), None, "Windows did not say");
    }

    #[test]
    fn a_real_reading_arrives_without_keeping_the_caller_waiting() {
        let mut ram = Ram::default();
        let start = Instant::now();
        assert_eq!(ram.free_mb(), None);
        assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
        while ram.free_mb().is_none() {
            assert!(start.elapsed() < Duration::from_secs(60), "no two readings in a minute");
            std::thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(ram.settle_secs(), SETTLE_SECS);
    }
}
