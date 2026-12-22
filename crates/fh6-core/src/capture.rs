//! Records the raw Data Out packets to `.bin` files, one 324-byte file per packet, the way
//! `tests/golden/packets/` stores them (`--capture-packets DIR`). Check C of the rev-limiter audit
//! reads them to learn what the real game sends.
//!
//! The receive thread hands each published packet to a bounded channel with `try_send`: a copy of
//! 324 bytes into a fixed array, no allocation, and it never waits. A writer thread of its own
//! writes the files. When the channel is full (a stalled disk) the packet is dropped and counted,
//! so recording never holds up the telemetry or the frame loop. The newest `max_files` files are
//! kept: past that, each new file removes the oldest one of the session.
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io, thread};

use crate::telemetry::PACKET_LEN;

/// How many files a session keeps by default: about 33 minutes of packets at 60 Hz (39 MB).
pub const DEFAULT_MAX_FILES: u64 = 120_000;

/// Packets that may wait for the writer (about 17 s at 60 Hz).
const QUEUE: usize = 1024;

/// How often the writer logs its progress, in packets (a minute at 60 Hz).
const LOG_EVERY: u64 = 3600;

/// The receive threads' end of a capture: cheap to clone, never blocks.
#[derive(Clone)]
pub struct PacketTap {
    tx: SyncSender<[u8; PACKET_LEN]>,
    dropped: Arc<AtomicU64>,
}

impl fmt::Debug for PacketTap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PacketTap")
            .field("dropped", &self.dropped())
            .finish_non_exhaustive()
    }
}

impl PacketTap {
    /// Hands one packet to the writer. A packet that is not exactly [`PACKET_LEN`] bytes, or that
    /// finds the queue full, is not recorded (the second is counted in [`PacketTap::dropped`]).
    pub fn offer(&self, bytes: &[u8]) {
        let Ok(packet) = <[u8; PACKET_LEN]>::try_from(bytes) else {
            return;
        };
        if let Err(TrySendError::Full(_)) = self.tx.try_send(packet) {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Packets dropped because the writer had fallen behind.
    #[must_use]
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

/// A capture that is running: where its files go and the tap that feeds it.
#[derive(Debug, Clone)]
pub struct PacketCapture {
    /// The session folder, `DIR/session-<unix seconds>/`.
    pub session: PathBuf,
    /// Hand this to [`crate::TelemetryEngine::with_tap`].
    pub tap: PacketTap,
}

/// The file name of packet `seq` (1-based): `0000001.bin`. Sorting by name is arrival order.
#[must_use]
pub fn file_name(seq: u64) -> String {
    format!("{seq:07}.bin")
}

/// Creates `dir/session-<unix seconds>/` and starts the writer thread.
///
/// # Errors
/// The folder cannot be created, or the thread cannot be started.
pub fn start(dir: &Path, max_files: u64) -> io::Result<PacketCapture> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    start_in(dir.join(format!("session-{stamp}")), max_files)
}

fn start_in(session: PathBuf, max_files: u64) -> io::Result<PacketCapture> {
    fs::create_dir_all(&session)?;
    let (tx, rx) = mpsc::sync_channel(QUEUE);
    let dropped = Arc::new(AtomicU64::new(0));
    let writer = Writer {
        session: session.clone(),
        max_files: max_files.max(1),
        dropped: Arc::clone(&dropped),
    };
    thread::Builder::new()
        .name("fh6-capture".into())
        .spawn(move || writer.run(&rx))?;
    tracing::info!(session = %session.display(), max_files, "recording telemetry packets");
    Ok(PacketCapture {
        session,
        tap: PacketTap { tx, dropped },
    })
}

struct Writer {
    session: PathBuf,
    max_files: u64,
    dropped: Arc<AtomicU64>,
}

impl Writer {
    /// Writes until every tap has been dropped.
    fn run(self, rx: &Receiver<[u8; PACKET_LEN]>) {
        let mut seq = 0u64;
        let mut failed = false;
        while let Ok(packet) = rx.recv() {
            seq += 1;
            if let Err(err) = fs::write(self.session.join(file_name(seq)), packet) {
                if !failed {
                    tracing::warn!(error = %err, session = %self.session.display(), "packet not recorded");
                    failed = true;
                }
                continue;
            }
            if seq > self.max_files {
                let _ = fs::remove_file(self.session.join(file_name(seq - self.max_files)));
            }
            if seq.is_multiple_of(LOG_EVERY) {
                let dropped = self.dropped.load(Ordering::Relaxed);
                tracing::info!(packets = seq, dropped, "telemetry recording");
            }
        }
        tracing::info!(packets = seq, "telemetry recording ended");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fh6-capture-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .map(|it| {
                it.filter_map(Result::ok)
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    #[test]
    fn writes_one_file_per_packet_and_keeps_the_newest() {
        let dir = scratch("roll");
        let capture = start_in(dir.clone(), 3).expect("start");
        for i in 0..5u8 {
            let mut packet = [0u8; PACKET_LEN];
            packet[0] = i;
            capture.tap.offer(&packet);
        }
        capture.tap.offer(&[0u8; 10]);
        // Dropping the last tap ends the writer once the queue is empty.
        drop(capture.tap);
        let until = Instant::now() + Duration::from_secs(5);
        while names_in(&dir) != ["0000003.bin", "0000004.bin", "0000005.bin"] && Instant::now() < until {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(names_in(&dir), ["0000003.bin", "0000004.bin", "0000005.bin"]);
        let last = fs::read(dir.join(file_name(5))).expect("read");
        assert_eq!(last.len(), PACKET_LEN);
        assert_eq!(last[0], 4, "the fifth packet, the short one was not recorded");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_session_folder_is_made_under_the_chosen_dir() {
        let dir = scratch("session");
        let capture = start(&dir, DEFAULT_MAX_FILES).expect("start");
        assert!(capture.session.starts_with(&dir));
        assert!(capture.session.is_dir());
        assert!(capture
            .session
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("session-")));
        assert_eq!(capture.tap.dropped(), 0);
        let _ = fs::remove_dir_all(&dir);
    }
}
