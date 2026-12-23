//! The queue's files.
//!
//! The lock files (the lane's *slots*) are where they have always been, in `Dash_Tools\`:
//! `gpu.lock` for the PC's card, `light-1.lock` to `light-3.lock` for the jobs that hardly use it
//! and run beside its own, `gpu-cloud.lock` then `gpu-cloud-2.lock` to `gpu-cloud-10.lock` for the
//! cloud pool (up to five pods, two jobs on each; asset-forge picks the pod), `penpot-1.lock` to
//! `penpot-10.lock` for the local Penpot MCP copies, and `build-1.lock` to `build-3.lock` for the
//! cargo builds of the threads (two or three at a time, so the PC keeps its memory). Their first
//! three lines (`thread`, `started`, `job`) are the ones asset-forge reads; the queue adds
//! `ticket`, `took_unix`, `until`, `until_unix`, `kind` and `pid`, and the holder touches the file
//! every 10 s as its heartbeat.
//!
//! Each lane has a folder, `Dash_Tools\gpu-queue\<lane>\`, with one *place* for every run that
//! waits for a slot or holds one:
//!
//! - `<id>.ticket`: who waits, for what, since when (text, read by everyone);
//! - `<id>.live`: locked by the run's process for as long as it lives, so a run whose process
//!   dies, whatever killed it, leaves the queue and frees its slot at once;
//! - `<id>.release`: asks the run to let go (`release`, `cancel`, or the next in line taking
//!   over the slot of a holder that is hung past its time limit);
//! - `<id>.waits`: the run waits for something else before it can use a slot, so the next in line
//!   goes ahead of it ([`Ticket::waits`]). An older `gpu-lock` does not know the file and waits
//!   behind that run;
//! - `<id>.early`: the run's command has started before its turn ([`crate::early`]), so no other
//!   one does;
//! - `<id>.turn`: tells that command that its turn has come.
//!
//! A run that is `--alone` ([`wait_alone`]) needs the card and every light slot. While it is the
//! first in line for the card it goes to the front of the light line, so no light job starts any
//! more, and only when it has all of them does it take the card. Until then the next card job
//! goes first. The light jobs already in line go before it ([`LightLine`]). So the card never
//! stands idle for it while somebody else could use it: on 2026-12-22 measurements took the card
//! first and then held it idle for up to 13 minutes, waiting for light jobs. It gives the light
//! slots back when a merge job goes ahead of it, when the job on the card needs one itself, and
//! when one job keeps the card for [`LIGHT_HELD`] after it had them all.
//!
//! An id is the time the run joined in nanoseconds, then its process id, both zero-padded, so
//! the names sort in the order the runs joined. Each place has a class ([`Priority`], the
//! ticket's `priority:` line): every `merge` waiter is in line ahead of every `normal` one, and
//! within a class the order is the order they joined. Only the first waiting run in that line
//! takes a free slot, so the lock goes to whoever asked first in the highest class, within one
//! poll of its release. A holder is never pre-empted: the class only orders the waiters.
//!
//! The build lane has three rules more (2026-12-22): a third build starts only while enough RAM
//! is free, a normal build needs some free RAM to start beside another one ([`View::pause`]), and
//! at most two golden runs go at once, so the next other build goes ahead of a third one
//! ([`View::turn`]). The light lane has the first of them: two jobs run at once, and a third with
//! enough RAM. Nothing of this is written in the files: an older `gpu-lock` still waiting
//! does not know the rules and takes a free slot when it is first in line. One that measures
//! holds only the two light slots it knows, so no light job starts beside it.
//!
//! A waiting run glances whether anybody joined, left, or took or freed a slot ([`glance`]), and
//! looks at the whole queue only then, or when it has not for a while. The further back it is,
//! the less often it glances ([`pace`]): every [`POLL`] when its turn may be next, then a second
//! longer for each run ahead of it, up to [`SLOWEST_GLANCE`]. So by the time its turn comes it
//! looks often, and a long line costs next to nothing: with 56 runs in line, looking at
//! everything five times a second took 1.2 processor cores (2026-12-22).
//!
//! The `priority:` line is new (2026-12-09); a ticket or lock file without it, written by an
//! older `gpu-lock`, is `normal`. An older `gpu-lock` ignores the line and keeps its own
//! first-come order, so while one still waits, it and the first `merge` waiter may both reach for
//! a free slot; the lock file is made with `create_new`, so exactly one of them gets it, and
//! somebody always does (README, "Merge priority").
//!
//! The process that waits is the process that holds: `run` holds while its command runs, and
//! `take` holds until `release`. Nothing is left running in the background, which matters on
//! Windows, where a process started from another inherits its open handles, and a leftover
//! holder would keep the caller's output pipe open.

use std::cell::Cell;
use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::clock;
use crate::ram::{self, Ram};

/// How often a holder looks at its slot, and a waiting run whose turn may be next glances at the
/// queue.
pub const POLL: Duration = Duration::from_millis(200);

/// How often a run that waits for RAM looks at the queue. A run further back glances at it this
/// much less often for every run it is behind ([`pace`]).
const GLANCE: Duration = Duration::from_secs(1);

/// The longest a waiting run goes between two glances, before its spread.
const SLOWEST_GLANCE: Duration = Duration::from_secs(5);

/// How often a run whose turn may be next looks at the whole queue although its glances saw no
/// change: a glance does not see that a holder died.
const NEAR_LOOK: Duration = Duration::from_secs(2);

/// The same for a run further back.
const FULL_LOOK: Duration = Duration::from_secs(30);

/// How long a run that is `--alone` holds the light slots while one job keeps the card, before it
/// gives them back until the card changes hands. The longest card job on 2026-12-22 took 19 min.
const LIGHT_HELD: Duration = Duration::from_secs(20 * 60);

/// How long a run that is `--alone` lets the light jobs go first that were in line before it. In
/// the afternoon of 2026-12-22 three card jobs in ten were measurements. Played back, all runs
/// together wait almost twice as long when each of those closes the light lane at once.
const LIGHT_LINE_FIRST: Duration = Duration::from_secs(10 * 60);

/// How long the place of a run that gave up waiting (`--wait-minutes`) is kept for its thread.
pub const KEPT_SECS: u64 = 15 * 60;

/// Builds, and light jobs, that may run at once however short RAM is.
const AT_ONCE_WHEN_SHORT: usize = 2;

/// Free RAM in MB for one build more than [`AT_ONCE_WHEN_SHORT`]. Of 241 builds on 2026-12-22 one in
/// ten had more than 1.9 GB of RAM at once, and one in a hundred more than 4.1 GB. The workspace
/// gates, which take about 6 GB, run on GitHub.
const THIRD_BUILD_MB: u64 = 5 * 1024;

/// Free RAM in MB for a normal build to start beside another one.
const NORMAL_BUILD_MB: u64 = 3 * 1024;

/// Free RAM in MB for one light job more than [`AT_ONCE_WHEN_SHORT`]. Of 70 light jobs on 2026-12-22
/// half had more than 1.1 GB in use at once, one in ten more than 1.8 GB, and none more than 2.3 GB.
const THIRD_LIGHT_MB: u64 = 3 * 1024;

/// Seconds a light job that just started is given to take its memory. It has it with its first
/// picture, where a build goes on taking more for minutes.
const LIGHT_SETTLE_SECS: u64 = 20;

/// Golden runs the build lane has at once: they share one WSL machine.
const GOLDENS_AT_ONCE: usize = 2;

/// A lock file made by hand (no ticket) counts as held until it is this old.
pub const HAND_MADE_STALE_SECS: u64 = 15 * 60;

/// A holder touches its lock file this often, as its heartbeat.
pub const BEAT_SECS: u64 = 10;

/// A lock file whose heartbeat is this old belongs to a holder that hung or froze.
pub const NO_BEAT_STALE_SECS: u64 = 120;

/// A holder this far past its time limit is taken to be hung, and the next in line takes over.
pub const PAST_LIMIT_GRACE_SECS: u64 = 120;

/// The PC's card with its light jobs, the cloud GPUs, the Penpot writers, and the cargo builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// The PC's card: one job at a time.
    Local,
    /// The jobs that hardly use the PC's card, two at a time beside the `local` one and a third with
    /// enough RAM: review renders, sequences, before and after frames. On 2026-12-22 one dash's review
    /// pictures held the card for ten minutes at 2 % load while the renders that fill it waited.
    Light,
    /// The rented cloud pods: up to ten jobs at once, two on each of up to five pods.
    Cloud,
    /// The local Penpot MCP copies on the PC (`docs/design/PENPOT.md`, "Parallel writers"): one
    /// thread per copy, so ten threads write to Penpot at once (TJX, 2026-12-01: "Add 2 more"). Slot `penpot-<n>.lock` is the
    /// MCP server `penpot-<n>`.
    Penpot,
    /// The cargo builds on the PC: two at a time, and a third while enough RAM is free. Twelve
    /// dash threads that compile at once run the PC out of memory (2026-11-29: 20 `rustc`
    /// processes, 1.4 GB free), and so do three workspace gates beside fifty chats (2026-12-22),
    /// so every cargo build, test and clippy of a thread queues here. It guards memory and the
    /// CPU, not a GPU.
    Build,
}

impl Lane {
    /// Every lane, for `status`.
    pub const ALL: [Self; 5] = [Self::Local, Self::Light, Self::Cloud, Self::Penpot, Self::Build];

    /// The GPU lanes: what `wait`, `release` and `cancel` look at without `--lane`, so letting go
    /// of the GPU never drops a Penpot slot the thread still works in, or the build it runs.
    pub const GPU: [Self; 3] = [Self::Local, Self::Light, Self::Cloud];

    /// `local`, `light`, `cloud`, `penpot` or `build`, in any case.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "local" => Some(Self::Local),
            "light" => Some(Self::Light),
            "cloud" => Some(Self::Cloud),
            "penpot" => Some(Self::Penpot),
            "build" => Some(Self::Build),
            _ => None,
        }
    }

    /// The name used in commands, folders and the log.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Light => "light",
            Self::Cloud => "cloud",
            Self::Penpot => "penpot",
            Self::Build => "build",
        }
    }

    /// The lane's lock files, in the order they are handed out (asset-forge reads the same names).
    #[must_use]
    pub fn slots(self) -> &'static [&'static str] {
        match self {
            Self::Local => &["gpu.lock"],
            Self::Light => &["light-1.lock", "light-2.lock", "light-3.lock"],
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
            Self::Penpot => &[
                "penpot-1.lock",
                "penpot-2.lock",
                "penpot-3.lock",
                "penpot-4.lock",
                "penpot-5.lock",
                "penpot-6.lock",
                "penpot-7.lock",
                "penpot-8.lock",
                "penpot-9.lock",
                "penpot-10.lock",
            ],
            Self::Build => &["build-1.lock", "build-2.lock", "build-3.lock"],
        }
    }
}

/// How a run holds its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// For exactly as long as one command runs.
    Run,
    /// From `take` until `release` or the time limit.
    Take,
}

impl Kind {
    /// The word in tickets, lock files and the log.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Take => "take",
        }
    }

    fn parse(text: &str) -> Self {
        if text.trim() == "take" {
            Self::Take
        } else {
            Self::Run
        }
    }
}

/// The class a place waits in. Every `merge` waiter is in line ahead of every `normal` one;
/// within a class, first come, first served. The class orders the waiters only: it never takes a
/// slot from its holder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// A dash chat whose next step is its closing review, review panel or merge gate, or an
    /// orchestrator gating one (`SKILLS.md` section 5).
    Merge,
    /// Every other job, and every ticket or lock file written before the class existed.
    #[default]
    Normal,
}

impl Priority {
    /// The classes in the order they are served.
    pub const SERVED: [Self; 2] = [Self::Merge, Self::Normal];

    /// `merge` or `normal`, in any case.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "merge" => Some(Self::Merge),
            "normal" => Some(Self::Normal),
            _ => None,
        }
    }

    /// The name used in commands, the files, `status` and the log.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Normal => "normal",
        }
    }

    /// A file's `priority:` value: missing (an older `gpu-lock` wrote it) or unknown is `normal`.
    fn read(value: Option<&str>) -> Self {
        value.and_then(Self::parse).unwrap_or_default()
    }
}

/// Who asks for the GPU, and for what. Both are kept to one line of at most 120 characters,
/// with no double quotes, so they cannot break the files or the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Who {
    /// The thread's name, as the thread gives it.
    pub thread: String,
    /// What the job is.
    pub job: String,
}

impl Who {
    /// Cleans both texts.
    #[must_use]
    pub fn new(thread: &str, job: &str) -> Self {
        Self {
            thread: one_line(thread),
            job: one_line(job),
        }
    }
}

fn one_line(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| match c {
            '"' => '\'',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    cleaned.trim().chars().take(120).collect()
}

/// Where the lock files and the queue live: `GPU_LOCK_DIR` when it is set (the tests use it),
/// else `%USERPROFILE%\Documents\Dash_Tools` (or `$HOME/Documents/Dash_Tools`).
#[derive(Clone, Debug)]
pub struct Home {
    tools: PathBuf,
}

impl Home {
    /// The folder from the environment, or `None` when no home folder is set.
    #[must_use]
    pub fn from_env() -> Option<Self> {
        if let Some(dir) = std::env::var_os("GPU_LOCK_DIR").filter(|dir| !dir.is_empty()) {
            return Some(Self::new(PathBuf::from(dir)));
        }
        let profile = std::env::var_os("USERPROFILE")
            .filter(|dir| !dir.is_empty())
            .or_else(|| std::env::var_os("HOME").filter(|dir| !dir.is_empty()))?;
        Some(Self::new(PathBuf::from(profile).join("Documents").join("Dash_Tools")))
    }

    /// A queue in `tools`.
    #[must_use]
    pub fn new(tools: PathBuf) -> Self {
        Self { tools }
    }

    /// A lock file.
    #[must_use]
    pub fn slot(&self, name: &str) -> PathBuf {
        self.tools.join(name)
    }

    /// A lane's queue folder.
    #[must_use]
    pub fn queue(&self, lane: Lane) -> PathBuf {
        self.tools.join("gpu-queue").join(lane.name())
    }

    /// The log of every take, release, time limit and stale lock.
    #[must_use]
    pub fn log_file(&self) -> PathBuf {
        self.tools.join("gpu-queue").join("log.txt")
    }

    /// Appends one line to the log. The log is for people, so a failed write is ignored.
    pub fn log(&self, lane: Lane, slot: &str, event: &str, who: &Who, detail: &str) {
        let separator = if detail.is_empty() { "" } else { ": " };
        let line = format!(
            "{} {} {slot} {event} \"{}\" ({}){separator}{detail}\n",
            clock::utc_ms(clock::now_ms()),
            lane.name(),
            who.thread,
            who.job
        );
        let path = self.log_file();
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

/// A new place's id: the time in nanoseconds and the process id, so ids sort in joining order.
#[must_use]
pub fn new_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    format!("{nanos:024}-{:010}", std::process::id())
}

/// Ids are digits and dashes only, so a hand-edited file cannot point outside the queue.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
}

/// The files of a place beside its `.live` one, as the top of this module lists them.
const PLACE_FILES: [&str; 5] = ["ticket", "release", "waits", "early", "turn"];

fn place_file(dir: &Path, id: &str, extension: &str) -> PathBuf {
    dir.join(format!("{id}.{extension}"))
}

/// The value of a `key: value` line.
fn field<'t>(text: &'t str, key: &str) -> Option<&'t str> {
    text.lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix(':').map(str::trim))
}

/// Whether the process that locked a file still lives.
enum Life {
    Alive,
    /// Nobody holds it; when the file exists, the handle that now holds its lock comes along.
    Dead(Option<File>),
}

fn life(path: &Path) -> Life {
    match File::open(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Life::Dead(None),
        // A file that cannot be opened counts as held: the queue never frees a slot on a guess.
        Err(_) => Life::Alive,
        Ok(file) => match file.try_lock() {
            Ok(()) => Life::Dead(Some(file)),
            Err(TryLockError::WouldBlock | TryLockError::Error(_)) => Life::Alive,
        },
    }
}

/// Removes a dead place. `held` is the lock of its `.live` file, which this process now holds,
/// so nobody else removes it at the same time.
fn clean_up(dir: &Path, id: &str, held: Option<File>) {
    for extension in PLACE_FILES {
        let _ = fs::remove_file(place_file(dir, id, extension));
    }
    let _ = fs::remove_file(place_file(dir, id, "live"));
    drop(held);
}

/// Whether a process with this id runs (`tasklist` on Windows, `/proc` elsewhere). A check that
/// cannot run counts the process as running: the queue never frees a slot on a guess.
#[must_use]
pub fn process_alive(pid: u32) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let tasklist = std::env::var_os("SystemRoot").map_or_else(
            || PathBuf::from("tasklist.exe"),
            |root| PathBuf::from(root).join("System32").join("tasklist.exe"),
        );
        match std::process::Command::new(tasklist)
            .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            Ok(out) => String::from_utf8_lossy(&out.stdout).contains(&format!("\"{pid}\"")),
            Err(_) => true,
        }
    }
    #[cfg(not(windows))]
    {
        Path::new(&format!("/proc/{pid}")).exists()
    }
}

/// Asks a place to let go.
pub fn ask_release(home: &Home, lane: Lane, id: &str) {
    if valid_id(id) {
        let _ = File::create(place_file(&home.queue(lane), id, "release"));
    }
}

/// A place in the queue, as others see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    /// The place's id.
    pub id: String,
    /// Who waits or holds.
    pub who: Who,
    /// `run` or `take`.
    pub kind: Kind,
    /// Its class; `normal` for a ticket an older `gpu-lock` wrote.
    pub priority: Priority,
    /// Its ticket has no `priority:` line: an older `gpu-lock`, which orders the line by joining
    /// alone, wrote it (or it is being written this moment).
    pub legacy: bool,
    /// When it joined, in seconds since the epoch (0 if its ticket could not be read).
    pub joined: u64,
    /// It was asked to let go and is leaving.
    pub leaving: bool,
    /// It waits for something else before it can use a slot (a run that is `--alone`, for the light
    /// slots): it keeps its place, and the next in line goes ahead of it.
    pub waits: bool,
    /// Its command has started before its turn ([`crate::early`]).
    pub early: bool,
}

fn read_ticket(dir: &Path, id: &str) -> Ticket {
    let text = fs::read_to_string(place_file(dir, id, "ticket")).unwrap_or_default();
    Ticket {
        id: id.to_owned(),
        who: Who::new(
            field(&text, "thread").unwrap_or("(unreadable)"),
            field(&text, "job").unwrap_or("(unreadable)"),
        ),
        kind: field(&text, "kind").map_or(Kind::Run, Kind::parse),
        priority: Priority::read(field(&text, "priority")),
        legacy: field(&text, "priority").is_none(),
        joined: field(&text, "joined").and_then(|v| v.parse().ok()).unwrap_or(0),
        leaving: place_file(dir, id, "release").exists(),
        waits: place_file(dir, id, "waits").exists(),
        early: place_file(dir, id, "early").exists(),
    }
}

/// A lock file, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotLock {
    /// Who holds it.
    pub who: Who,
    /// When, as written.
    pub started: String,
    /// The holder's place; `None` for a lock file made by hand.
    pub ticket: Option<String>,
    /// The holder's time limit, in seconds since the epoch.
    pub until: Option<u64>,
    /// How the holder holds it; `None` for a lock file made by hand.
    pub kind: Option<Kind>,
    /// The class its holder waited in; `normal` for a lock file an older `gpu-lock` wrote, or
    /// one made by hand.
    pub priority: Priority,
    /// The process id of the job a `run` started.
    pub job_pid: Option<u32>,
    /// Seconds since the file was written.
    pub age: u64,
    /// How long it has been held: since `took_unix`, or the file's age for a hand-made file.
    pub held: u64,
    /// The whole text, to check that the file is unchanged before it is taken over.
    pub text: String,
}

impl SlotLock {
    /// Reads the fields; missing ones stay empty.
    #[must_use]
    pub fn parse(text: &str, age: u64) -> Self {
        Self {
            who: Who::new(field(text, "thread").unwrap_or(""), field(text, "job").unwrap_or("")),
            started: field(text, "started").unwrap_or("").to_owned(),
            ticket: field(text, "ticket").filter(|id| valid_id(id)).map(str::to_owned),
            until: field(text, "until_unix").and_then(|v| v.parse().ok()),
            kind: field(text, "kind").map(Kind::parse),
            priority: Priority::read(field(text, "priority")),
            job_pid: field(text, "job_pid").and_then(|v| v.parse().ok()),
            age,
            held: field(text, "took_unix")
                .and_then(|v| v.parse::<u64>().ok())
                .map_or(age, |took| clock::now_secs().saturating_sub(took)),
            text: text.to_owned(),
        }
    }
}

/// The text of a lock file the queue writes. The `priority:` line comes after every line an
/// older `gpu-lock` writes, and asset-forge reads only the first three.
#[must_use]
pub fn lock_text(who: &Who, took: u64, id: &str, until: u64, kind: Kind, priority: Priority) -> String {
    format!(
        "thread: {}\nstarted: {}\njob: {}\nticket: {id}\ntook_unix: {took}\nuntil: {}\nuntil_unix: {until}\nkind: {}\npid: {}\npriority: {}\n",
        who.thread,
        clock::utc(took),
        who.job,
        clock::utc(until),
        kind.name(),
        std::process::id(),
        priority.name()
    )
}

/// Why a lock file no longer counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stale {
    /// The process that held it is gone.
    HolderGone,
    /// Its holder is hung: past its time limit by more than [`PAST_LIMIT_GRACE_SECS`].
    PastLimit,
    /// Its holder has not touched it for [`NO_BEAT_STALE_SECS`]: hung, or its process froze.
    NoHeartbeat,
    /// A lock file made by hand that is older than [`HAND_MADE_STALE_SECS`].
    HandMadeOld,
}

impl Stale {
    /// Words for the log and `status`.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::HolderGone => "its holder's process is gone",
            Self::PastLimit => "its holder is hung past its time limit",
            Self::NoHeartbeat => "its holder has had no heartbeat for 2 minutes",
            Self::HandMadeOld => "it was made by hand and is over 15 minutes old",
        }
    }
}

/// The free RAM in MB that a job of `class` needs to start in `lane` beside `running` others, or
/// `None` when it starts whatever is free. An empty lane always takes the next job, so it never
/// stands still.
fn ram_for(lane: Lane, running: usize, class: Priority) -> Option<u64> {
    match (lane, class) {
        (Lane::Light, _) if running >= AT_ONCE_WHEN_SHORT => Some(THIRD_LIGHT_MB),
        (Lane::Build, _) if running >= AT_ONCE_WHEN_SHORT => Some(THIRD_BUILD_MB),
        (Lane::Build, Priority::Normal) if running > 0 => Some(NORMAL_BUILD_MB),
        _ => None,
    }
}

/// Whether an id is one of a place at the front ([`Kept::front`]): a run that is `--alone` has it
/// in the light line. Its time in microseconds has three digits fewer than that of [`new_id`].
fn is_front(id: &str) -> bool {
    id.starts_with("000000")
}

/// Whether a build's `--job` says that it writes or checks image goldens (on lavapipe in WSL).
fn is_golden_run(job: &str) -> bool {
    let job = job.to_ascii_lowercase();
    job.contains("golden") || job.contains("lavapipe")
}

/// Why a run that is next on the build or light lane does not start although a slot is free.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pause {
    /// [`GOLDENS_AT_ONCE`] golden runs are going, and this is one more.
    Goldens,
    /// An older `gpu-lock` measures: it holds the light slots it knows, and this is another one.
    Measuring,
    /// It needs free RAM, and the job that started last has not had the time to take its own.
    Settling,
    /// Less RAM is free than it needs. `free_mb` is `None` until it is known.
    Ram {
        /// What it needs.
        needs_mb: u64,
        /// What is free.
        free_mb: Option<u64>,
    },
}

impl fmt::Display for Pause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Goldens => write!(f, "{GOLDENS_AT_ONCE} golden runs are going, and no more go at once"),
            Self::Measuring => f.write_str("a measurement needs the card to itself"),
            Self::Settling => f.write_str("the last one has just started and is still taking its memory"),
            Self::Ram { needs_mb, free_mb } => {
                write!(f, "it starts at {} GB of free RAM", needs_mb / 1024)?;
                match free_mb {
                    Some(mb) => write!(f, " ({} now)", ram::gb(*mb)),
                    None => Ok(()),
                }
            }
        }
    }
}

/// The lane's own rules in one line, for `status`, when it has any.
#[must_use]
pub fn rules(lane: Lane) -> Option<String> {
    match lane {
        Lane::Light => Some(format!(
            "a free slot can wait: a third light job needs {} GB of free RAM",
            THIRD_LIGHT_MB / 1024
        )),
        Lane::Build => Some(format!(
            "a free slot can wait: a third build needs {} GB of free RAM, a normal build beside another one {} GB, and at most {GOLDENS_AT_ONCE} golden runs go at once",
            THIRD_BUILD_MB / 1024,
            NORMAL_BUILD_MB / 1024
        )),
        Lane::Local | Lane::Cloud | Lane::Penpot => None,
    }
}

/// A slot's state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    /// No lock file.
    Free,
    /// A lock file that counts.
    Held(SlotLock),
    /// A lock file that no longer counts: the first in line takes it over.
    Stale(SlotLock, Stale),
}

/// A lane's queue and slots at one moment.
#[derive(Clone, Debug)]
pub struct View {
    /// The lane.
    pub lane: Lane,
    /// The live places, in the order they joined.
    pub tickets: Vec<Ticket>,
    /// The lane's slots, in the order they are handed out.
    pub slots: Vec<(&'static str, Slot)>,
}

impl View {
    fn lock_of(slot: &Slot) -> Option<&SlotLock> {
        match slot {
            Slot::Held(lock) | Slot::Stale(lock, _) => Some(lock),
            Slot::Free => None,
        }
    }

    fn named(&self, id: &str) -> bool {
        self.slots
            .iter()
            .filter_map(|(_, slot)| Self::lock_of(slot))
            .any(|lock| lock.ticket.as_deref() == Some(id))
    }

    /// The places that wait for a slot, in line: every `merge` waiter first, then every `normal`
    /// one, each class in the order they joined.
    pub fn waiting(&self) -> impl Iterator<Item = &Ticket> {
        Priority::SERVED.into_iter().flat_map(move |class| {
            self.tickets
                .iter()
                .filter(move |ticket| ticket.priority == class && !ticket.leaving && !self.named(&ticket.id))
        })
    }

    /// The waiter that joined first, whatever its class: the one an older `gpu-lock` takes to be
    /// first in line.
    #[must_use]
    pub fn first_to_join(&self) -> Option<&Ticket> {
        self.tickets
            .iter()
            .find(|ticket| !ticket.leaving && !self.named(&ticket.id))
    }

    /// A waiting place's position in line, from 1.
    #[must_use]
    pub fn place_of(&self, id: &str) -> Option<usize> {
        self.waiting().position(|ticket| ticket.id == id).map(|at| at + 1)
    }

    fn holders(&self) -> impl Iterator<Item = &SlotLock> {
        self.slots.iter().filter_map(|(_, slot)| match slot {
            Slot::Held(lock) => Some(lock),
            Slot::Stale(..) | Slot::Free => None,
        })
    }

    /// The slots nobody holds, stale ones included.
    #[must_use]
    pub fn open(&self) -> usize {
        self.slots.len() - self.holders().count()
    }

    /// Whether a run that is `--alone` has one of the lane's slots.
    fn closed(&self) -> bool {
        self.holders().any(|lock| lock.ticket.as_deref().is_some_and(is_front))
    }

    /// Whether the build lane has all the golden runs it lets go at once.
    fn goldens_full(&self) -> bool {
        let running = self.holders().filter(|lock| is_golden_run(&lock.who.job)).count();
        self.lane == Lane::Build && running >= GOLDENS_AT_ONCE
    }

    /// The waiting run whose turn it is: the first in line that can use a slot now. A run that waits
    /// for something else first ([`Ticket::waits`]) is passed, and so on the build lane is one golden
    /// run too many.
    #[must_use]
    pub fn turn(&self) -> Option<&Ticket> {
        let full = self.goldens_full();
        self.waiting()
            .find(|ticket| !ticket.waits && !(full && is_golden_run(&ticket.who.job)))
    }

    /// Why a waiting place stays in line although a build or light slot is free: `None` when it may
    /// start, and also when all slots are held or it is somebody else's turn. `settle_secs` is how
    /// long a build that just started has to take its memory (a light job at most
    /// [`LIGHT_SETTLE_SECS`]), and `free_mb` the free RAM, which is only asked for when it decides.
    pub fn pause(&self, id: &str, settle_secs: u64, free_mb: &mut dyn FnMut() -> Option<u64>) -> Option<Pause> {
        if !matches!(self.lane, Lane::Build | Lane::Light) || self.open() == 0 {
            return None;
        }
        let me = self.waiting().find(|ticket| ticket.id == id)?;
        if self.goldens_full() && is_golden_run(&me.who.job) {
            return Some(Pause::Goldens);
        }
        if self.turn()?.id != id {
            return None;
        }
        if self.closed() {
            return Some(Pause::Measuring);
        }
        let needs_mb = ram_for(self.lane, self.holders().count(), me.priority)?;
        let settle_secs = match self.lane {
            Lane::Light => settle_secs.min(LIGHT_SETTLE_SECS),
            _ => settle_secs,
        };
        if self.holders().any(|lock| lock.held < settle_secs) {
            return Some(Pause::Settling);
        }
        let free_mb = free_mb();
        if free_mb.is_some_and(|free| free >= needs_mb) {
            None
        } else {
            Some(Pause::Ram { needs_mb, free_mb })
        }
    }

    /// How many runs a waiting place is behind: 0 when its turn may be next, because an open slot
    /// is left for it, or every slot is held and it is the first in line.
    #[must_use]
    pub fn behind(&self, id: &str) -> usize {
        self.place_of(id)
            .map_or(0, |place| place.saturating_sub(self.open().max(1)))
    }

    /// The slot a place holds, and the lock file it wrote.
    #[must_use]
    pub fn slot_of(&self, id: &str) -> Option<(&'static str, &SlotLock)> {
        self.slots.iter().find_map(|(name, slot)| match slot {
            Slot::Held(lock) if lock.ticket.as_deref() == Some(id) => Some((*name, lock)),
            Slot::Held(_) | Slot::Stale(..) | Slot::Free => None,
        })
    }

    /// A slot `thread` holds with `take` or by hand; a `run` of the same thread uses that hold.
    #[must_use]
    pub fn held_by_hand_or_take(&self, thread: &str) -> Option<&'static str> {
        self.slots.iter().find_map(|(name, slot)| match slot {
            Slot::Held(lock) if lock.who.thread == thread && lock.kind != Some(Kind::Run) => Some(*name),
            Slot::Held(_) | Slot::Stale(..) | Slot::Free => None,
        })
    }
}

/// Looks at a lane: removes the places whose process is gone, and judges every slot. `me` is the
/// caller's own place, which is alive by definition.
#[must_use]
pub fn scan(home: &Home, lane: Lane, me: Option<&str>) -> View {
    let dir = home.queue(lane);
    let mut ids: Vec<String> = fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let name = entry.file_name();
                    name.to_str()
                        .and_then(|name| name.strip_suffix(".ticket"))
                        .filter(|id| valid_id(id))
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();
    ids.sort();
    let mut tickets = Vec::with_capacity(ids.len());
    for id in ids {
        if me != Some(id.as_str()) {
            if let Life::Dead(held) = life(&place_file(&dir, &id, "live")) {
                clean_up(&dir, &id, held);
                continue;
            }
        }
        tickets.push(read_ticket(&dir, &id));
    }
    let now = clock::now_secs();
    let slots = lane
        .slots()
        .iter()
        .map(|&name| (name, judge(home, name, now, &tickets, me)))
        .collect();
    View { lane, tickets, slots }
}

/// Whether a holder in `view` may be measuring (`run --alone`): its thread then has places on the
/// light lane too. So has a job that started a light one, which this does not tell apart.
#[must_use]
pub fn measuring(home: &Home, view: &View) -> bool {
    let light = scan(home, Lane::Light, None);
    view.holders().any(|holder| {
        light
            .tickets
            .iter()
            .any(|ticket| ticket.who.thread == holder.who.thread)
    })
}

fn judge(home: &Home, name: &str, now: u64, tickets: &[Ticket], me: Option<&str>) -> Slot {
    let path = home.slot(name);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Slot::Free,
        // Unreadable for a moment (being written): judged below as a young hand-made file.
        Err(_) => String::new(),
    };
    let age = fs::metadata(&path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|written| SystemTime::now().duration_since(written).ok())
        .map_or(0, |since| since.as_secs());
    let lock = SlotLock::parse(&text, age);
    match lock.ticket.as_deref() {
        Some(id) => {
            let alive = me == Some(id) || tickets.iter().any(|ticket| ticket.id == id);
            // A job whose supervisor was killed still uses the GPU: it keeps the slot.
            let orphan = !alive && lock.job_pid.is_some_and(process_alive);
            if orphan {
                Slot::Held(lock)
            } else if !alive {
                Slot::Stale(lock, Stale::HolderGone)
            } else if lock
                .until
                .is_some_and(|until| now > until.saturating_add(PAST_LIMIT_GRACE_SECS))
            {
                Slot::Stale(lock, Stale::PastLimit)
            } else if me != Some(id) && age > NO_BEAT_STALE_SECS {
                Slot::Stale(lock, Stale::NoHeartbeat)
            } else {
                Slot::Held(lock)
            }
        }
        None if age > HAND_MADE_STALE_SECS => Slot::Stale(lock, Stale::HandMadeOld),
        None => Slot::Held(lock),
    }
}

/// This run's place in a lane's queue. Dropping it leaves the queue.
#[derive(Debug)]
pub struct Place {
    dir: PathBuf,
    id: String,
    /// Who waits.
    pub who: Who,
    /// How it will hold its slot.
    pub kind: Kind,
    /// The class it waits in.
    pub priority: Priority,
    /// The lane it waits for.
    pub lane: Lane,
    joined: u64,
    live: Option<File>,
    keep: bool,
}

/// A place that a run joins in, not at the end of its class: the one its thread's last run gave
/// up ([`kept_place`]), or one at the front ([`Kept::front`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    id: String,
    joined: u64,
}

impl Kept {
    /// A place ahead of everybody else in its class, for a run that takes the light slots before
    /// the card. `nth` tells the places of one run apart. Its time is in microseconds, so its id
    /// sorts before every id [`new_id`] makes.
    #[must_use]
    pub fn front(nth: u8) -> Self {
        let micros = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_micros());
        Self {
            id: format!("{:024}-{:010}", micros + u128::from(nth), std::process::id()),
            joined: clock::now_secs(),
        }
    }
}

/// The oldest place kept in `lane` for `thread` in this class. It is handed out once; a place
/// kept for longer than [`KEPT_SECS`] is thrown away, whoever it was kept for.
#[must_use]
pub fn kept_place(home: &Home, lane: Lane, thread: &str, priority: Priority) -> Option<Kept> {
    let dir = home.queue(lane);
    let mut ids: Vec<String> = fs::read_dir(&dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| Some(entry.file_name().to_str()?.strip_suffix(".kept")?.to_owned()))
        .filter(|id| valid_id(id))
        .collect();
    ids.sort();
    ids.into_iter().find_map(|id| {
        let path = place_file(&dir, &id, "kept");
        let age = fs::metadata(&path).ok()?.modified().ok()?.elapsed().unwrap_or_default();
        if age.as_secs() > KEPT_SECS {
            let _ = fs::remove_file(&path);
            return None;
        }
        let text = fs::read_to_string(&path).ok()?;
        if field(&text, "thread") != Some(thread) || Priority::read(field(&text, "priority")) != priority {
            return None;
        }
        let joined = field(&text, "joined")?.parse().ok()?;
        // Whoever removes the file has the place, so two runs never come back to the same one.
        fs::remove_file(&path).ok()?;
        Some(Kept { id, joined })
    })
}

impl Place {
    /// Joins the end of its class in `lane`'s queue, or comes back to the place `back` that was
    /// kept for its thread ([`kept_place`]).
    ///
    /// # Errors
    ///
    /// When the queue folder or the place's files cannot be written.
    pub fn join(
        home: &Home,
        lane: Lane,
        who: Who,
        kind: Kind,
        priority: Priority,
        back: Option<Kept>,
    ) -> io::Result<Self> {
        let dir = home.queue(lane);
        fs::create_dir_all(&dir)?;
        let Kept { id, joined } = back.unwrap_or_else(|| Kept {
            id: new_id(),
            joined: clock::now_secs(),
        });
        // `.live` first, locked, so the place is alive before anyone can see its ticket.
        let live = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(place_file(&dir, &id, "live"))?;
        live.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => io::Error::other("another process holds this place"),
            TryLockError::Error(error) => error,
        })?;
        let place = Self {
            dir,
            id,
            who,
            kind,
            priority,
            lane,
            joined,
            live: Some(live),
            keep: false,
        };
        // On an error here, dropping `place` removes the `.live` file again.
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(place_file(&place.dir, &place.id, "ticket"))?
            .write_all(place.ticket_text().as_bytes())?;
        Ok(place)
    }

    /// The place's id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// When it joined, in seconds since the epoch.
    #[must_use]
    pub fn joined(&self) -> u64 {
        self.joined
    }

    /// Whether `release`, `cancel` or a takeover asked it to let go.
    #[must_use]
    pub fn asked_to_let_go(&self) -> bool {
        place_file(&self.dir, &self.id, "release").exists()
    }

    /// The file that says that the turn of this place has come, for a command that started early.
    #[must_use]
    pub fn turn_file(&self) -> PathBuf {
        place_file(&self.dir, &self.id, "turn")
    }

    /// The file that says that the command of this place has started early.
    #[must_use]
    pub fn early_file(&self) -> PathBuf {
        place_file(&self.dir, &self.id, "early")
    }

    /// Keeps the place for the thread for [`KEPT_SECS`] from when it is dropped. It leaves the
    /// line all the same, so it holds nobody up meanwhile.
    pub fn keep(&mut self) {
        self.keep = true;
    }

    /// Says whether this run waits for something else before it can use a slot ([`Ticket::waits`]).
    ///
    /// # Errors
    ///
    /// When the marker file cannot be made or removed.
    pub fn set_waits(&self, waits: bool) -> io::Result<()> {
        let marker = place_file(&self.dir, &self.id, "waits");
        if waits == marker.exists() {
            return Ok(());
        }
        if waits {
            File::create(marker).map(drop)
        } else {
            fs::remove_file(marker)
        }
    }

    /// Writes the place's files again if someone deleted them (or the whole queue folder), so a
    /// waiting run keeps its place and a holder stays visible to the others.
    ///
    /// # Errors
    ///
    /// When the files cannot be written again.
    pub fn repair(&mut self) -> io::Result<()> {
        let live = place_file(&self.dir, &self.id, "live");
        if !live.exists() {
            fs::create_dir_all(&self.dir)?;
            let file = OpenOptions::new().write(true).create_new(true).open(&live)?;
            file.try_lock().map_err(|error| match error {
                TryLockError::WouldBlock => io::Error::other("another process holds this place"),
                TryLockError::Error(error) => error,
            })?;
            self.live = Some(file);
        }
        let ticket = place_file(&self.dir, &self.id, "ticket");
        if !ticket.exists() {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&ticket)?
                .write_all(self.ticket_text().as_bytes())?;
        }
        Ok(())
    }

    /// The ticket: the lines an older `gpu-lock` writes and reads, then `priority:`, which an
    /// older one ignores.
    fn ticket_text(&self) -> String {
        format!(
            "thread: {}\njob: {}\nkind: {}\njoined: {}\npid: {}\npriority: {}\n",
            self.who.thread,
            self.who.job,
            self.kind.name(),
            self.joined,
            std::process::id(),
            self.priority.name()
        )
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        for extension in PLACE_FILES {
            let _ = fs::remove_file(place_file(&self.dir, &self.id, extension));
        }
        if let Some(live) = self.live.take() {
            let _ = live.unlock();
            drop(live);
        }
        let _ = fs::remove_file(place_file(&self.dir, &self.id, "live"));
        // Last, so that a run that comes back to the place finds it empty.
        if self.keep {
            let _ = fs::write(place_file(&self.dir, &self.id, "kept"), self.ticket_text());
        }
    }
}

/// A slot that a run holds.
#[derive(Debug)]
pub struct Hold {
    /// The lock file's name.
    pub slot: &'static str,
    /// When it was taken, in seconds since the epoch.
    pub took: u64,
    until: Cell<u64>,
    job_pid: Cell<Option<u32>>,
    last_tick: Cell<u64>,
    warned: Cell<bool>,
    beat: Cell<u64>,
}

/// What a holder does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// Keep holding.
    Keep,
    /// `release`, `cancel` or a takeover asked it to let go.
    Asked,
    /// Its time limit is reached.
    Limit,
    /// Another run's lock file is in its slot: it must stop, so that one job uses the slot.
    Lost,
}

impl Hold {
    fn new(slot: &'static str, took: u64, until: u64) -> Self {
        Self {
            slot,
            took,
            until: Cell::new(until),
            job_pid: Cell::new(None),
            last_tick: Cell::new(took),
            warned: Cell::new(false),
            beat: Cell::new(took),
        }
    }

    /// The time limit, in seconds since the epoch.
    #[must_use]
    pub fn until(&self) -> u64 {
        self.until.get()
    }

    fn text(&self, place: &Place) -> String {
        let mut text = lock_text(
            &place.who,
            self.took,
            place.id(),
            self.until.get(),
            place.kind,
            place.priority,
        );
        if let Some(pid) = self.job_pid.get() {
            text.push_str(&format!("job_pid: {pid}\n"));
        }
        text
    }

    fn write(&self, home: &Home, place: &Place) {
        let _ = fs::write(home.slot(self.slot), self.text(place));
    }

    /// Starts the time limit again: `limit_secs` from now.
    pub fn restart(&self, home: &Home, place: &Place, limit_secs: u64) {
        self.until.set(clock::now_secs().saturating_add(limit_secs));
        self.write(home, place);
    }

    /// Records the process id of the job `run` started, so that a job whose supervisor was
    /// killed keeps the slot until the job itself has ended.
    pub fn set_job(&self, home: &Home, place: &Place, pid: u32) {
        self.job_pid.set(Some(pid));
        self.write(home, place);
    }

    /// Checks the hold once, and beats. A lock file deleted by hand (the old `rm -f`) is written
    /// again, and so are the place's own files. After the PC slept, the time limit moves on by
    /// the time asleep, so a job is never stopped for time it did not run.
    pub fn tick(&self, home: &Home, place: &mut Place) -> Tick {
        if place.asked_to_let_go() {
            return Tick::Asked;
        }
        let now = clock::now_secs();
        let gap = now.saturating_sub(self.last_tick.get());
        self.last_tick.set(now);
        if gap > 10 {
            self.until.set(self.until.get().saturating_add(gap));
            self.write(home, place);
            home.log(
                place.lane,
                self.slot,
                "woke",
                &place.who,
                &format!("the limit moves on by {}", clock::span(gap)),
            );
        }
        if now >= self.until.get() {
            return Tick::Limit;
        }
        if place.repair().is_err() && !self.warned.replace(true) {
            home.log(
                place.lane,
                self.slot,
                "warning",
                &place.who,
                "its place in the queue was deleted and could not be written again",
            );
        }
        let path = home.slot(self.slot);
        match fs::read_to_string(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if let Ok(mut file) = OpenOptions::new().write(true).create_new(true).open(&path) {
                    let _ = file.write_all(self.text(place).as_bytes());
                    home.log(
                        place.lane,
                        self.slot,
                        "rewrote",
                        &place.who,
                        "the lock file was deleted while it was held",
                    );
                }
            }
            Ok(text) if !text.is_empty() && SlotLock::parse(&text, 0).ticket.as_deref() != Some(place.id()) => {
                let other = SlotLock::parse(&text, 0);
                home.log(
                    place.lane,
                    self.slot,
                    "lost",
                    &place.who,
                    &format!(
                        "\"{}\" ({}) holds the slot now; this run stops",
                        other.who.thread, other.who.job
                    ),
                );
                return Tick::Lost;
            }
            Ok(_) => {
                if now >= self.beat.get().saturating_add(BEAT_SECS) {
                    self.beat.set(now);
                    if let Ok(file) = OpenOptions::new().write(true).open(&path) {
                        let _ = file.set_modified(SystemTime::now());
                    }
                }
            }
            Err(_) => {}
        }
        Tick::Keep
    }

    /// Lets go: removes the lock file if it is still this run's, and logs why.
    pub fn release(&self, home: &Home, place: &Place, why: &str) {
        let path = home.slot(self.slot);
        let ours =
            fs::read_to_string(&path).is_ok_and(|text| SlotLock::parse(&text, 0).ticket.as_deref() == Some(place.id()));
        if ours {
            let _ = fs::remove_file(&path);
        }
        let held = clock::now_secs().saturating_sub(self.took);
        home.log(
            place.lane,
            self.slot,
            "released",
            &place.who,
            &format!("{why}, after {}; priority {}", clock::span(held), place.priority.name()),
        );
    }
}

/// Whether `place` may take a lock file away that no longer counts. Taking one over (read, remove,
/// create) is not one atomic step, so two runs that both did it at once could remove each other's
/// new lock file. So only the first in line does it, whether or not it can use the slot itself: a run
/// that goes ahead of it (of a golden run too many, or of one that waits for the light slots) takes
/// free slots alone. When the waiter that joined first wrote its ticket with an older `gpu-lock`,
/// that run takes itself to be first and does it, and this one, first only by its class, does not.
fn may_clear(view: &View, place: &Place, why: Stale, trust_beats: bool) -> bool {
    let first_in_line = view.place_of(place.id()) == Some(1);
    let older_first = view
        .first_to_join()
        .is_some_and(|first| first.legacy && first.id != place.id());
    // Just after this PC wakes from sleep every heartbeat looks old: give the holders time to beat.
    first_in_line && !older_first && (why != Stale::NoHeartbeat || trust_beats)
}

/// Takes the lock file `lock` away, which was judged to no longer count, if it is still the same one.
/// Whether its slot is free now.
fn clear(home: &Home, lane: Lane, name: &str, lock: &SlotLock, why: Stale, place: &Place) -> bool {
    let path = home.slot(name);
    if fs::read_to_string(&path).ok().as_deref() != Some(lock.text.as_str()) {
        return false;
    }
    if matches!(why, Stale::PastLimit | Stale::NoHeartbeat) {
        if let Some(id) = lock.ticket.as_deref() {
            ask_release(home, lane, id);
        }
    }
    match fs::remove_file(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return false,
    }
    home.log(
        lane,
        name,
        "stale",
        &lock.who,
        &format!(
            "{} ({} old); taken over by \"{}\"",
            why.reason(),
            clock::span(lock.held),
            place.who.thread
        ),
    );
    true
}

/// Takes the first free or stale slot for `place`, if it is its turn ([`View::turn`]: `merge`
/// before `normal`, then joining order). Whether the build lane has the RAM for it is asked
/// before this ([`View::pause`]). A slot that counts as held is never taken,
/// whatever the class. The lock file is made with `create_new`, so when two runs both think they
/// are first (an older `gpu-lock` that orders by joining alone, next to a `merge` waiter), one of
/// them gets it and the other waits on. Who may take a stale slot over: [`may_clear`].
///
/// # Errors
///
/// When a free slot's lock file cannot be written.
pub fn try_take(
    home: &Home,
    view: &View,
    place: &Place,
    limit_secs: u64,
    trust_beats: bool,
) -> io::Result<Option<Hold>> {
    if view.turn().map(|ticket| ticket.id.as_str()) != Some(place.id()) {
        return Ok(None);
    }
    for (name, slot) in &view.slots {
        let path = home.slot(name);
        match slot {
            Slot::Held(_) => continue,
            Slot::Free => {}
            Slot::Stale(lock, why) => {
                if !may_clear(view, place, *why, trust_beats) || !clear(home, view.lane, name, lock, *why, place) {
                    continue;
                }
            }
        }
        let took = clock::now_secs();
        let until = took.saturating_add(limit_secs);
        let text = lock_text(&place.who, took, place.id(), until, place.kind, place.priority);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(error) = file.write_all(text.as_bytes()) {
                    drop(file);
                    let _ = fs::remove_file(&path);
                    return Err(error);
                }
                let waited = took.saturating_sub(place.joined());
                home.log(
                    view.lane,
                    name,
                    "took",
                    &place.who,
                    &format!(
                        "after {} in line; limit {}; priority {}",
                        clock::span(waited),
                        clock::span(limit_secs),
                        place.priority.name()
                    ),
                );
                return Ok(Some(Hold::new(name, took, until)));
            }
            // A lock file made by hand or another run got there first, or Windows still has the old file
            // "delete pending" (access denied): try again on the next look.
            Err(_) => continue,
        }
    }
    Ok(None)
}

/// How a wait in line ended.
#[derive(Debug)]
pub enum Wait {
    /// The run's turn came, and it holds this slot.
    Took(Hold),
    /// `release` or `cancel` asked it to leave the queue.
    Asked,
    /// It waited as long as it was allowed to.
    GaveUp,
    /// `look` broke the wait off.
    Ended,
}

/// What a glance at a lane sees: when somebody last joined or left its line, and which of its
/// slots have a lock file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glance {
    moved: Option<SystemTime>,
    taken: Vec<bool>,
}

/// Glances at a lane: a look at the folder's time and at each slot, without opening a file.
#[must_use]
pub fn glance(home: &Home, lane: Lane) -> Glance {
    Glance {
        moved: fs::metadata(home.queue(lane)).and_then(|dir| dir.modified()).ok(),
        taken: lane.slots().iter().map(|slot| home.slot(slot).exists()).collect(),
    }
}

/// How often a run glances at the queue, and how often it looks at the whole of it when the
/// glances see nothing, when it is `behind` that many runs ([`View::behind`]). The slower glances
/// are up to a fifth sooner or later, by `spread` (the process id), so that a long line does not
/// look all at once.
#[must_use]
pub fn pace(behind: usize, spread: u32) -> (Duration, Duration) {
    if behind == 0 {
        return (POLL, NEAR_LOOK);
    }
    let step = GLANCE
        .saturating_mul(u32::try_from(behind).unwrap_or(u32::MAX))
        .min(SLOWEST_GLANCE);
    (step * (80 + spread % 41) / 100, FULL_LOOK)
}

/// Rests until `stirred` says that there is something to look at, asking it every `step`, and
/// for `most` at most.
pub fn rest(step: Duration, most: Duration, mut stirred: impl FnMut() -> bool) {
    let start = Instant::now();
    while start.elapsed() < most {
        std::thread::sleep(step);
        if stirred() {
            return;
        }
    }
}

/// Notices that the PC slept: more than 10 s went by between two looks at the clock.
#[derive(Debug)]
struct Awake {
    looked: Cell<u64>,
    woke: Cell<u64>,
}

impl Awake {
    fn new() -> Self {
        Self {
            looked: Cell::new(clock::now_secs()),
            woke: Cell::new(0),
        }
    }

    /// Looks at the clock. Whether the holders have had the time to beat since the PC woke.
    fn trust_beats(&self) -> bool {
        let now = clock::now_secs();
        if now > self.looked.replace(now).saturating_add(10) {
            self.woke.set(now);
        }
        now >= self.woke.get().saturating_add(BEAT_SECS * 2)
    }
}

/// Waits in line until `place` holds a slot. `give_up_at` is a time in seconds since the epoch;
/// `report` sees every look at the queue, for progress messages, with the reason when the lane
/// keeps a free slot from this run. It can break the wait off.
///
/// # Errors
///
/// When the place's files or a free slot's lock file cannot be written.
pub fn wait_turn(
    home: &Home,
    place: &mut Place,
    limit_secs: u64,
    give_up_at: Option<u64>,
    report: &mut dyn FnMut(&View, Option<Pause>) -> ControlFlow<()>,
) -> io::Result<Wait> {
    let late = || give_up_at.is_some_and(|at| clock::now_secs() >= at);
    let awake = Awake::new();
    let mut ram = Ram::from_env();
    loop {
        if place.asked_to_let_go() {
            return Ok(Wait::Asked);
        }
        let trust_beats = awake.trust_beats();
        place.repair()?;
        // Before the look, so that whatever moves during it counts as new.
        let seen = glance(home, place.lane);
        let view = scan(home, place.lane, Some(place.id()));
        let pause = view.pause(place.id(), ram.settle_secs(), &mut || ram.free_mb());
        if pause.is_none() {
            if let Some(hold) = try_take(home, &view, place, limit_secs, trust_beats)? {
                return Ok(Wait::Took(hold));
            }
        }
        if late() {
            return Ok(Wait::GaveUp);
        }
        if report(&view, pause).is_break() {
            return Ok(Wait::Ended);
        }
        let my_turn = view.open() > 0 && view.turn().is_some_and(|ticket| ticket.id == place.id());
        let (step, most) = match pause {
            // No file changes when RAM comes free, so the one run that waits for it looks itself.
            Some(Pause::Ram { .. } | Pause::Settling) => (GLANCE, GLANCE),
            // The open slot could not be taken yet: Windows may still be deleting its old file.
            None if my_turn => (POLL, POLL),
            Some(Pause::Goldens | Pause::Measuring) | None => pace(view.behind(place.id()), std::process::id()),
        };
        rest(step, most, || {
            awake.trust_beats();
            late() || place.asked_to_let_go() || glance(home, place.lane) != seen
        });
    }
}

/// A slot that a run holds, with its place in line.
#[derive(Debug)]
pub struct Held {
    /// Its place in the lane's queue.
    pub place: Place,
    /// Its hold of the slot.
    pub hold: Hold,
}

/// The light slots of a run that is `--alone`: every one, or it has the card not to itself.
#[derive(Debug)]
pub struct Lights {
    slots: Vec<(Place, Option<Hold>)>,
    /// The run's own time limit, and how long it may wait for the card on top of it.
    limit_secs: u64,
    patience: Duration,
}

impl Lights {
    fn new(limit_secs: u64, patience: Duration) -> Self {
        Self {
            slots: Vec::new(),
            limit_secs,
            patience,
        }
    }

    /// The time limit of a slot while the run still waits.
    fn waiting_limit(&self) -> u64 {
        self.limit_secs.saturating_add(self.patience.as_secs())
    }

    /// Goes to the front of the light line, once for each slot, and takes the slots that are free.
    fn gather(&mut self, home: &Home, who: &Who, trust_beats: bool) -> io::Result<()> {
        let limit_secs = self.waiting_limit();
        for nth in self.slots.len()..Lane::Light.slots().len() {
            let front = Kept::front(u8::try_from(nth).unwrap_or(u8::MAX));
            let place = Place::join(home, Lane::Light, who.clone(), Kind::Run, Priority::Merge, Some(front))?;
            home.log(
                Lane::Light,
                "-",
                "queued",
                who,
                "run --alone, at the front; priority merge",
            );
            self.slots.push((place, None));
        }
        for (place, hold) in &mut self.slots {
            if hold.is_none() {
                place.repair()?;
                let view = scan(home, Lane::Light, Some(place.id()));
                *hold = try_take(home, &view, place, limit_secs, trust_beats)?;
            }
        }
        Ok(())
    }

    /// How many it holds.
    #[must_use]
    pub fn count(&self) -> usize {
        self.slots.iter().filter(|(_, hold)| hold.is_some()).count()
    }

    fn complete(&self) -> bool {
        self.count() == Lane::Light.slots().len()
    }

    /// The place that waits for a slot, for progress messages.
    #[must_use]
    pub fn waiting(&self) -> Option<&Place> {
        self.slots
            .iter()
            .find(|(_, hold)| hold.is_none())
            .map(|(place, _)| place)
    }

    fn asked(&self) -> bool {
        self.slots.iter().any(|(place, _)| place.asked_to_let_go())
    }

    /// Whether the thread that has the card waits for a light slot since: its script has started a light
    /// job, or a run that is `--alone` goes under its own `take`. Who kept the light slots from it and
    /// waited for the card would wait for ever, and so would the other.
    fn needed_by(&self, home: &Home, holder: &SlotLock) -> bool {
        let now = clock::now_secs();
        scan(home, Lane::Light, None).waiting().any(|ticket| {
            ticket.who.thread == holder.who.thread
                && now.saturating_sub(ticket.joined) <= holder.held + 1
                && !self.slots.iter().any(|(place, _)| place.id() == ticket.id)
        })
    }

    /// Beats for the slots it holds. The run still waits, so their time limit moves on before it could
    /// stop anything. `false` when it was asked to let go.
    fn keep_up(&mut self, home: &Home) -> bool {
        let (limit_secs, waiting) = (self.limit_secs, self.waiting_limit());
        let mut lost = false;
        for (place, hold) in &mut self.slots {
            let tick = match hold {
                Some(hold) => {
                    if hold.until() < clock::now_secs().saturating_add(limit_secs) {
                        hold.restart(home, place, waiting);
                    }
                    hold.tick(home, place)
                }
                None if place.asked_to_let_go() => Tick::Asked,
                None => Tick::Keep,
            };
            match tick {
                Tick::Keep => {}
                Tick::Asked => return false,
                // Somebody wrote a lock file by hand into a slot it had.
                Tick::Lost | Tick::Limit => lost = true,
            }
        }
        if lost {
            self.let_go(home, "another lock file is in one of its slots");
        }
        true
    }

    /// Lets go of its slots and leaves the light line.
    fn let_go(&mut self, home: &Home, why: &str) {
        for (place, hold) in self.slots.drain(..) {
            match hold {
                Some(hold) => hold.release(home, &place, why),
                None => home.log(Lane::Light, "-", "left", &place.who, why),
            }
        }
    }

    /// Its slots for the job, whose time limit starts now.
    fn for_the_job(self, home: &Home) -> Vec<Held> {
        let limit_secs = self.limit_secs;
        self.slots
            .into_iter()
            .filter_map(|(place, hold)| {
                let hold = hold?;
                hold.restart(home, &place, limit_secs);
                Some(Held { place, hold })
            })
            .collect()
    }
}

/// How a wait for the whole card ended.
#[derive(Debug)]
pub enum Alone {
    /// It has every light slot, and the card when it waited for that too: the card's slot first.
    Ready(Vec<Held>),
    /// `release` or `cancel` asked it to leave.
    Asked,
    /// It waited as long as it was allowed to.
    GaveUp,
}

/// The light jobs that go before a run that is `--alone`: those in line when it became the first for
/// the card, or when the measurement before it ended. They do so for [`LIGHT_LINE_FIRST`] at most,
/// and not while the card would stand idle for them.
#[derive(Debug)]
struct LightLine {
    patience: Duration,
    ahead: Option<(Vec<String>, Instant)>,
}

impl LightLine {
    fn new() -> Self {
        Self {
            patience: patience("GPU_LOCK_TEST_LIGHT_LINE_SECS", LIGHT_LINE_FIRST),
            ahead: None,
        }
    }

    /// Whether the run `who` does not ask for the light slots yet.
    fn goes_first(&mut self, home: &Home, who: &Who) -> bool {
        let view = scan(home, Lane::Light, None);
        if view.closed() {
            self.ahead = None;
            return true;
        }
        let (ids, since) = self.ahead.get_or_insert_with(|| {
            let ids: Vec<String> = view.waiting().map(|ticket| ticket.id.clone()).collect();
            if !ids.is_empty() {
                let detail = format!("run --alone, to the light jobs in line: {}", ids.len());
                home.log(Lane::Light, "-", "yields", who, &detail);
            }
            (ids, Instant::now())
        });
        since.elapsed() < self.patience && view.waiting().any(|ticket| ids.contains(&ticket.id))
    }
}

/// `usual`, or the seconds that the tests set in `variable`.
fn patience(variable: &str, usual: Duration) -> Duration {
    std::env::var(variable)
        .ok()
        .and_then(|secs| secs.parse().ok())
        .map_or(usual, Duration::from_secs)
}

/// [`LIGHT_HELD`], or the tests' stand-in.
fn light_held() -> Duration {
    patience("GPU_LOCK_TEST_LIGHT_HELD_SECS", LIGHT_HELD)
}

/// Waits until a run that is `--alone` has every light slot and the card. `card` is its place in
/// the card's line, or `None` when its thread holds the card with a `take` already. While it is the
/// first in line for the card it is at the front of the light line, behind the jobs that were in it
/// before ([`LightLine`]). Until it has every light slot its place says that it waits, so the next
/// card job goes first. `report` sees every look: the lane it waits for, the place it waits in, and
/// how many light slots it holds.
///
/// # Errors
///
/// When a place's files or a free slot's lock file cannot be written.
pub fn wait_alone(
    home: &Home,
    who: &Who,
    card: Option<Place>,
    limit_secs: u64,
    give_up_at: Option<u64>,
    report: &mut dyn FnMut(&View, &str, usize),
) -> io::Result<Alone> {
    let Some(mut place) = card else {
        return wait_for_lights(home, who, limit_secs, give_up_at, report);
    };
    let late = || give_up_at.is_some_and(|at| clock::now_secs() >= at);
    let awake = Awake::new();
    let mut lights = Lights::new(limit_secs, light_held());
    let mut light_line = LightLine::new();
    let mut complete_since: Option<Instant> = None;
    // The card job it gave the light slots back for.
    let mut given_back_for: Option<(Who, String)> = None;
    place.set_waits(true)?;
    loop {
        let trust_beats = awake.trust_beats();
        if place.asked_to_let_go() || !lights.keep_up(home) {
            lights.let_go(home, "cancelled or released before its turn");
            return Ok(Alone::Asked);
        }
        place.repair()?;
        // Before the look, so that whatever moves during it counts as new.
        let seen = (glance(home, place.lane), glance(home, Lane::Light));
        let view = scan(home, place.lane, Some(place.id()));
        let first = view.place_of(place.id()) == Some(1);
        let on_the_card = view
            .holders()
            .next()
            .map(|lock| (lock.who.clone(), lock.started.clone()));
        if !first {
            lights.let_go(home, "given back: another run goes first");
            light_line.ahead = None;
        } else if view
            .holders()
            .next()
            .is_some_and(|holder| lights.needed_by(home, holder))
        {
            lights.let_go(home, "given back: the job on the card needs one");
            given_back_for.clone_from(&on_the_card);
            light_line.ahead = None;
        } else if given_back_for.is_none() || given_back_for != on_the_card {
            given_back_for = None;
            // This run waits, so `turn` is the next job that can use the card.
            let idle = view.open() > 0 && view.turn().is_none();
            if !lights.slots.is_empty() || idle || !light_line.goes_first(home, who) {
                lights.gather(home, who, trust_beats)?;
            }
        }
        let complete = lights.complete();
        complete_since = complete.then(|| complete_since.unwrap_or_else(Instant::now));
        place.set_waits(!complete)?;
        let view = scan(home, place.lane, Some(place.id()));
        if complete {
            if let Some(hold) = try_take(home, &view, &place, limit_secs, trust_beats)? {
                let mut held = vec![Held { place, hold }];
                held.extend(lights.for_the_job(home));
                return Ok(Alone::Ready(held));
            }
            let patience_is_over = complete_since.is_some_and(|since| since.elapsed() >= lights.patience);
            if on_the_card.is_some() && patience_is_over {
                lights.let_go(home, "given back: one job keeps the card");
                place.set_waits(true)?;
                given_back_for = on_the_card;
                light_line.ahead = None;
                complete_since = None;
            }
        } else if first {
            // The run that goes ahead takes free slots alone, so a dead holder's is freed for it here.
            for (name, slot) in &view.slots {
                if let Slot::Stale(lock, why) = slot {
                    if may_clear(&view, &place, *why, trust_beats) {
                        clear(home, view.lane, name, lock, *why, &place);
                    }
                }
            }
        }
        if late() {
            lights.let_go(home, "gave up waiting (--wait-minutes)");
            place.keep();
            return Ok(Alone::GaveUp);
        }
        report(&view, place.id(), lights.count());
        let (step, most) = if first {
            (POLL, NEAR_LOOK)
        } else {
            pace(view.behind(place.id()), std::process::id())
        };
        rest(step, most, || {
            awake.trust_beats();
            let moved = (glance(home, place.lane), glance(home, Lane::Light)) != seen;
            late() || place.asked_to_let_go() || lights.asked() || moved
        });
    }
}

/// [`wait_alone`] for a thread that has the card already: it only waits for the light slots.
fn wait_for_lights(
    home: &Home,
    who: &Who,
    limit_secs: u64,
    give_up_at: Option<u64>,
    report: &mut dyn FnMut(&View, &str, usize),
) -> io::Result<Alone> {
    let late = || give_up_at.is_some_and(|at| clock::now_secs() >= at);
    let awake = Awake::new();
    let mut lights = Lights::new(limit_secs, light_held());
    loop {
        let trust_beats = awake.trust_beats();
        if !lights.keep_up(home) {
            lights.let_go(home, "cancelled or released before its turn");
            return Ok(Alone::Asked);
        }
        let seen = glance(home, Lane::Light);
        lights.gather(home, who, trust_beats)?;
        if lights.complete() {
            return Ok(Alone::Ready(lights.for_the_job(home)));
        }
        if late() {
            lights.let_go(home, "gave up waiting (--wait-minutes)");
            return Ok(Alone::GaveUp);
        }
        if let Some(waiting) = lights.waiting() {
            let view = scan(home, Lane::Light, Some(waiting.id()));
            report(&view, waiting.id(), lights.count());
        }
        rest(POLL, NEAR_LOOK, || {
            awake.trust_beats();
            late() || lights.asked() || glance(home, Lane::Light) != seen
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str) -> Home {
        let dir = std::env::temp_dir().join(format!("gpu-lock-unit-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Home::new(dir)
    }

    fn done(home: &Home) {
        let _ = fs::remove_dir_all(&home.tools);
    }

    fn who(thread: &str) -> Who {
        Who::new(thread, "a job")
    }

    #[test]
    fn the_lanes_have_the_lock_files_asset_forge_reads() {
        assert_eq!(Lane::Local.slots(), ["gpu.lock"]);
        assert_eq!(Lane::Light.slots(), ["light-1.lock", "light-2.lock", "light-3.lock"]);
        assert_eq!(Lane::parse("Light"), Some(Lane::Light));
        assert_eq!(Lane::Light.name(), "light");
        assert!(Lane::GPU.contains(&Lane::Light), "a light job runs on the card too");
        assert!(Lane::ALL.contains(&Lane::Light), "status shows the light lane");
        assert_eq!(Lane::Cloud.slots().len(), 10);
        assert_eq!(Lane::Cloud.slots()[9], "gpu-cloud-10.lock");
        assert_eq!(Lane::Cloud.slots()[..2], ["gpu-cloud.lock", "gpu-cloud-2.lock"]);
        assert_eq!(Lane::Penpot.slots()[0], "penpot-1.lock");
        assert_eq!(Lane::Penpot.slots()[7], "penpot-8.lock");
        assert_eq!(Lane::Penpot.slots().len(), 10);
        assert_eq!(Lane::Penpot.slots()[9], "penpot-10.lock");
        assert_eq!(Lane::Build.slots(), ["build-1.lock", "build-2.lock", "build-3.lock"]);
        assert_eq!(Lane::parse("Build"), Some(Lane::Build));
        assert_eq!(Lane::Build.name(), "build");
        assert!(!Lane::GPU.contains(&Lane::Build), "a GPU release keeps the build slot");
        assert!(Lane::ALL.contains(&Lane::Build), "status shows the build lane");
        assert_eq!(Lane::parse("PENPOT"), Some(Lane::Penpot));
        assert_eq!(Lane::parse(" Cloud "), Some(Lane::Cloud));
        assert_eq!(Lane::parse("moon"), None);
    }

    #[test]
    fn names_and_jobs_stay_on_one_line_without_quotes() {
        let who = Who::new("  a \"thread\"\nname ", &"x".repeat(300));
        assert_eq!(who.thread, "a 'thread' name");
        assert_eq!(who.job.len(), 120);
    }

    #[test]
    fn ids_sort_in_the_order_places_joined() {
        let first = new_id();
        std::thread::sleep(Duration::from_millis(2));
        let second = new_id();
        assert!(first < second, "{first} {second}");
        assert!(valid_id(&first));
        assert!(!valid_id("../gpu.lock"));
        assert!(!valid_id(""));
    }

    #[test]
    fn a_lock_file_keeps_the_three_lines_asset_forge_reads_first() {
        let text = lock_text(
            &who("T"),
            1_795_846_800,
            "1-2",
            1_795_850_400,
            Kind::Take,
            Priority::Merge,
        );
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "thread: T");
        assert_eq!(lines[1], "started: 2026-11-28T06:20:00Z");
        assert_eq!(lines[2], "job: a job");
        let lock = SlotLock::parse(&text, 5);
        assert_eq!(lock.ticket.as_deref(), Some("1-2"));
        assert_eq!(lock.until, Some(1_795_850_400));
        assert_eq!(lock.kind, Some(Kind::Take));
        assert_eq!(lock.priority, Priority::Merge);
        assert_eq!(lock.who, who("T"));
        // The class is the last line, after every line an older gpu-lock writes.
        assert_eq!(lines.last(), Some(&"priority: merge"));
        assert_eq!(lines[lines.len() - 2], format!("pid: {}", std::process::id()));
    }

    #[test]
    fn a_hand_made_lock_has_no_ticket_and_counts_until_it_is_old() {
        let home = home("hand");
        fs::write(home.slot("gpu.lock"), "thread: old\nstarted: x\njob: y\n").unwrap();
        let view = scan(&home, Lane::Local, None);
        assert!(matches!(&view.slots[0].1, Slot::Held(lock) if lock.ticket.is_none()));
        let file = File::options().write(true).open(home.slot("gpu.lock")).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(HAND_MADE_STALE_SECS + 5))
            .unwrap();
        drop(file);
        let view = scan(&home, Lane::Local, None);
        assert!(matches!(view.slots[0].1, Slot::Stale(_, Stale::HandMadeOld)));
        done(&home);
    }

    #[test]
    fn a_lock_whose_place_is_gone_is_stale_at_once() {
        let home = home("gone");
        let text = lock_text(
            &who("T"),
            clock::now_secs(),
            "123-456",
            clock::now_secs() + 600,
            Kind::Run,
            Priority::Normal,
        );
        fs::write(home.slot("gpu.lock"), text).unwrap();
        let view = scan(&home, Lane::Local, None);
        assert!(matches!(view.slots[0].1, Slot::Stale(_, Stale::HolderGone)));
        done(&home);
    }

    #[test]
    fn a_lock_with_no_heartbeat_for_two_minutes_is_stale_but_not_just_after_a_wake() {
        let home = home("beat");
        let holder = Place::join(&home, Lane::Local, who("H"), Kind::Run, Priority::Normal, None).unwrap();
        let view = scan(&home, Lane::Local, Some(holder.id()));
        let _hold = try_take(&home, &view, &holder, 600, true).unwrap().unwrap();
        let waiter = Place::join(&home, Lane::Local, who("W"), Kind::Run, Priority::Normal, None).unwrap();
        assert!(matches!(scan(&home, Lane::Local, None).slots[0].1, Slot::Held(_)));
        let file = File::options().write(true).open(home.slot("gpu.lock")).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(NO_BEAT_STALE_SECS + 5))
            .unwrap();
        drop(file);
        let view = scan(&home, Lane::Local, Some(waiter.id()));
        assert!(matches!(view.slots[0].1, Slot::Stale(_, Stale::NoHeartbeat)));
        assert!(
            try_take(&home, &view, &waiter, 60, false).unwrap().is_none(),
            "just woken: wait"
        );
        let hold = try_take(&home, &view, &waiter, 60, true).unwrap().unwrap();
        assert_eq!(hold.slot, "gpu.lock");
        assert!(holder.asked_to_let_go(), "the hung holder is told to let go");
        drop(holder);
        drop(waiter);
        done(&home);
    }

    #[test]
    fn places_leave_when_dropped_and_the_first_in_line_takes_the_slot() {
        let home = home("order");
        let first = Place::join(&home, Lane::Local, who("A"), Kind::Run, Priority::Normal, None).unwrap();
        std::thread::sleep(Duration::from_millis(2));
        let second = Place::join(&home, Lane::Local, who("B"), Kind::Run, Priority::Normal, None).unwrap();
        let view = scan(&home, Lane::Local, Some(second.id()));
        assert_eq!(view.place_of(first.id()), Some(1));
        assert_eq!(view.place_of(second.id()), Some(2));
        // Only the first in line may take the free slot.
        assert!(try_take(&home, &view, &second, 60, true).unwrap().is_none());
        let hold = try_take(&home, &view, &first, 60, true).unwrap().unwrap();
        assert_eq!(hold.slot, "gpu.lock");
        let view = scan(&home, Lane::Local, None);
        assert_eq!(view.slot_of(first.id()).map(|(name, _)| name), Some("gpu.lock"));
        assert_eq!(view.place_of(second.id()), Some(1));
        hold.release(&home, &first, "done");
        drop(first);
        let view = scan(&home, Lane::Local, None);
        assert_eq!(view.slots[0].1, Slot::Free);
        assert_eq!(view.tickets.len(), 1);
        drop(second);
        assert!(scan(&home, Lane::Local, None).tickets.is_empty());
        done(&home);
    }

    #[test]
    fn a_place_whose_process_is_gone_is_cleaned_up() {
        let home = home("dead");
        let dir = home.queue(Lane::Local);
        fs::create_dir_all(&dir).unwrap();
        // A ticket and an unlocked `.live`: what a killed process leaves behind.
        fs::write(
            place_file(&dir, "1-1", "ticket"),
            "thread: X\njob: y\nkind: run\njoined: 1\n",
        )
        .unwrap();
        fs::write(place_file(&dir, "1-1", "live"), "").unwrap();
        let view = scan(&home, Lane::Local, None);
        assert!(view.tickets.is_empty());
        assert!(!place_file(&dir, "1-1", "ticket").exists());
        assert!(!place_file(&dir, "1-1", "live").exists());
        done(&home);
    }

    #[test]
    fn a_run_of_the_same_thread_uses_its_take_or_hand_made_lock() {
        let home = home("own");
        fs::write(home.slot("gpu.lock"), "thread: T\nstarted: x\njob: y\n").unwrap();
        let view = scan(&home, Lane::Local, None);
        assert_eq!(view.held_by_hand_or_take("T"), Some("gpu.lock"));
        assert_eq!(view.held_by_hand_or_take("U"), None);
        done(&home);
    }

    #[test]
    fn the_time_limit_and_a_request_end_a_hold() {
        let home = home("tick");
        let mut place = Place::join(&home, Lane::Local, who("A"), Kind::Take, Priority::Normal, None).unwrap();
        let view = scan(&home, Lane::Local, Some(place.id()));
        let hold = try_take(&home, &view, &place, 600, true).unwrap().unwrap();
        assert_eq!(hold.tick(&home, &mut place), Tick::Keep);
        // A lock file deleted by hand is written again.
        fs::remove_file(home.slot("gpu.lock")).unwrap();
        assert_eq!(hold.tick(&home, &mut place), Tick::Keep);
        assert!(home.slot("gpu.lock").exists());
        // So are the place's own files, if someone deletes the queue folder.
        fs::remove_dir_all(home.queue(Lane::Local)).unwrap();
        assert_eq!(hold.tick(&home, &mut place), Tick::Keep);
        assert_eq!(
            scan(&home, Lane::Local, None).slot_of(place.id()).map(|(name, _)| name),
            Some("gpu.lock")
        );
        ask_release(&home, Lane::Local, place.id());
        assert_eq!(hold.tick(&home, &mut place), Tick::Asked);
        let past = Hold::new("gpu.lock", clock::now_secs() - 5, clock::now_secs() - 1);
        fs::remove_file(place_file(&home.queue(Lane::Local), place.id(), "release")).unwrap();
        assert_eq!(past.tick(&home, &mut place), Tick::Limit);
        hold.release(&home, &place, "done");
        assert!(!home.slot("gpu.lock").exists());
        drop(place);
        done(&home);
    }

    fn join(home: &Home, lane: Lane, thread: &str, priority: Priority) -> Place {
        // Ids are nanoseconds: a short sleep keeps the joining order unambiguous.
        std::thread::sleep(Duration::from_millis(2));
        Place::join(home, lane, who(thread), Kind::Run, priority, None).unwrap()
    }

    fn line(view: &View) -> Vec<String> {
        view.waiting().map(|ticket| ticket.who.thread.clone()).collect()
    }

    /// A waiter as the `gpu-lock` shipped before the class existed leaves it: the ticket's text
    /// exactly as that version writes it, and its `.live` locked for as long as the returned
    /// handle lives. The id sorts before every id `new_id` makes today.
    fn older_waiter(home: &Home, lane: Lane, thread: &str) -> (String, File) {
        let dir = home.queue(lane);
        fs::create_dir_all(&dir).unwrap();
        let id = "000000000000000000000001-0000000001".to_owned();
        let live = File::create(place_file(&dir, &id, "live")).unwrap();
        live.try_lock().unwrap();
        fs::write(
            place_file(&dir, &id, "ticket"),
            format!("thread: {thread}\njob: an older job\nkind: run\njoined: 1796837312\npid: 34400\n"),
        )
        .unwrap();
        (id, live)
    }

    #[test]
    fn the_classes_parse_and_merge_is_served_first() {
        assert_eq!(Priority::parse("merge"), Some(Priority::Merge));
        assert_eq!(Priority::parse(" Normal "), Some(Priority::Normal));
        assert_eq!(Priority::parse("urgent"), None);
        assert_eq!(Priority::default(), Priority::Normal);
        assert_eq!(Priority::SERVED, [Priority::Merge, Priority::Normal]);
        assert_eq!(Priority::read(None), Priority::Normal, "no line: an older gpu-lock");
        assert_eq!(Priority::read(Some("sometime")), Priority::Normal);
        assert_eq!(Priority::Merge.name(), "merge");
    }

    #[test]
    fn a_merge_waiter_is_ahead_of_every_normal_waiter_and_each_class_keeps_its_order() {
        let home = home("classes");
        let n1 = join(&home, Lane::Local, "N1", Priority::Normal);
        let n2 = join(&home, Lane::Local, "N2", Priority::Normal);
        let m1 = join(&home, Lane::Local, "M1", Priority::Merge);
        let n3 = join(&home, Lane::Local, "N3", Priority::Normal);
        let m2 = join(&home, Lane::Local, "M2", Priority::Merge);
        let view = scan(&home, Lane::Local, None);
        assert_eq!(line(&view), ["M1", "M2", "N1", "N2", "N3"]);
        assert_eq!(view.place_of(m2.id()), Some(2));
        assert_eq!(view.place_of(n1.id()), Some(3));
        assert_eq!(view.first_to_join().map(|t| t.who.thread.as_str()), Some("N1"));
        // Only the first merge waiter may take the free slot.
        for other in [&n1, &n2, &n3, &m2] {
            assert!(try_take(&home, &view, other, 60, true).unwrap().is_none());
        }
        let hold = try_take(&home, &view, &m1, 60, true).unwrap().unwrap();
        let view = scan(&home, Lane::Local, None);
        assert_eq!(line(&view), ["M2", "N1", "N2", "N3"]);
        assert!(matches!(&view.slots[0].1, Slot::Held(lock) if lock.priority == Priority::Merge));
        hold.release(&home, &m1, "done");
        drop((n1, n2, n3, m1, m2));
        done(&home);
    }

    #[test]
    fn the_places_at_the_front_are_ahead_of_every_merge_waiter() {
        let home = home("front");
        let merge = join(&home, Lane::Light, "M", Priority::Merge);
        let front = |nth| {
            let place = Some(Kept::front(nth));
            Place::join(&home, Lane::Light, who("B"), Kind::Run, Priority::Merge, place).unwrap()
        };
        let (first, second) = (front(0), front(1));
        assert!(valid_id(first.id()));
        let view = scan(&home, Lane::Light, None);
        let places = [&first, &second, &merge].map(|place| view.place_of(place.id()));
        assert_eq!(places, [Some(1), Some(2), Some(3)]);
        assert!(clock::now_secs() - first.joined() < 60, "its wait counts from now");
        drop((first, second, merge));
        done(&home);
    }

    #[test]
    fn a_run_that_waits_for_something_else_keeps_its_place_and_is_passed() {
        let home = home("waits");
        let bench = join(&home, Lane::Local, "Bench", Priority::Merge);
        let comfy = join(&home, Lane::Local, "Comfy", Priority::Normal);
        let turn = |view: &View| view.turn().map(|ticket| ticket.who.thread.clone());
        bench.set_waits(true).unwrap();
        bench.set_waits(true).unwrap();
        let view = scan(&home, Lane::Local, None);
        assert_eq!(line(&view), ["Bench", "Comfy"]);
        assert_eq!(turn(&view).as_deref(), Some("Comfy"));
        assert!(try_take(&home, &view, &bench, 60, true).unwrap().is_none());
        let hold = try_take(&home, &view, &comfy, 60, true).unwrap().unwrap();
        hold.release(&home, &comfy, "done");
        bench.set_waits(false).unwrap();
        let view = scan(&home, Lane::Local, None);
        assert_eq!(turn(&view).as_deref(), Some("Bench"));
        // Its marker goes with it.
        bench.set_waits(true).unwrap();
        let marker = place_file(&home.queue(Lane::Local), bench.id(), "waits");
        assert!(marker.exists());
        drop((bench, comfy));
        assert!(!marker.exists());
        done(&home);
    }

    #[test]
    fn a_merge_waiter_never_pre_empts_the_holder() {
        let home = home("holder");
        let mut holder = join(&home, Lane::Local, "H", Priority::Normal);
        let view = scan(&home, Lane::Local, Some(holder.id()));
        let hold = try_take(&home, &view, &holder, 600, true).unwrap().unwrap();
        let merge = join(&home, Lane::Local, "M", Priority::Merge);
        let view = scan(&home, Lane::Local, Some(merge.id()));
        assert_eq!(view.place_of(merge.id()), Some(1));
        assert!(try_take(&home, &view, &merge, 60, true).unwrap().is_none());
        assert!(!holder.asked_to_let_go(), "nobody asks the holder to go");
        assert_eq!(hold.tick(&home, &mut holder), Tick::Keep);
        assert_eq!(view.slot_of(holder.id()).map(|(name, _)| name), Some("gpu.lock"));
        hold.release(&home, &holder, "done");
        let view = scan(&home, Lane::Local, Some(merge.id()));
        let next = try_take(&home, &view, &merge, 60, true).unwrap().unwrap();
        assert_eq!(next.slot, "gpu.lock");
        next.release(&home, &merge, "done");
        drop((holder, merge));
        done(&home);
    }

    #[test]
    fn a_new_ticket_keeps_the_older_lines_and_adds_its_class_last() {
        let home = home("ticketlines");
        let place = join(&home, Lane::Build, "M", Priority::Merge);
        let text = fs::read_to_string(place_file(&home.queue(Lane::Build), place.id(), "ticket")).unwrap();
        let keys: Vec<&str> = text.lines().filter_map(|l| l.split(':').next()).collect();
        assert_eq!(keys, ["thread", "job", "kind", "joined", "pid", "priority"]);
        assert_eq!(text.lines().last(), Some("priority: merge"));
        let view = scan(&home, Lane::Build, None);
        assert_eq!(view.tickets[0].priority, Priority::Merge);
        assert!(!view.tickets[0].legacy);
        drop(place);
        done(&home);
    }

    #[test]
    fn a_ticket_and_a_lock_file_an_older_gpu_lock_wrote_read_as_normal() {
        let home = home("older");
        let (old_id, old_live) = older_waiter(&home, Lane::Local, "Old");
        let normal = join(&home, Lane::Local, "N", Priority::Normal);
        let merge = join(&home, Lane::Local, "M", Priority::Merge);
        let view = scan(&home, Lane::Local, None);
        let old = view.tickets.iter().find(|t| t.id == old_id).unwrap();
        assert_eq!(old.priority, Priority::Normal);
        assert!(old.legacy);
        assert_eq!(old.who.thread, "Old");
        assert_eq!(
            line(&view),
            ["M", "Old", "N"],
            "the older waiter keeps its joining place among the normal ones"
        );
        // A lock file as the older gpu-lock writes it: no class line.
        let older_lock = format!(
            "thread: Old\nstarted: x\njob: y\nticket: {old_id}\ntook_unix: {}\nuntil: x\nuntil_unix: {}\nkind: run\npid: 1\n",
            clock::now_secs(),
            clock::now_secs() + 600
        );
        fs::write(home.slot("gpu.lock"), older_lock).unwrap();
        let view = scan(&home, Lane::Local, None);
        assert!(
            matches!(&view.slots[0].1, Slot::Held(lock) if lock.priority == Priority::Normal && lock.kind == Some(Kind::Run)),
            "{:?}",
            view.slots[0].1
        );
        assert_eq!(line(&view), ["M", "N"], "the older holder is out of the line");
        drop((normal, merge, old_live));
        done(&home);
    }

    #[test]
    fn a_run_first_only_by_its_class_leaves_a_stale_slot_to_an_older_gpu_lock_first_by_joining() {
        let home = home("olderstale");
        let (_old_id, old_live) = older_waiter(&home, Lane::Local, "Old");
        let merge = join(&home, Lane::Local, "M", Priority::Merge);
        // A lock file whose holder is gone: stale.
        let gone = lock_text(
            &who("Gone"),
            clock::now_secs(),
            "123-456",
            clock::now_secs() + 600,
            Kind::Run,
            Priority::Normal,
        );
        fs::write(home.slot("gpu.lock"), &gone).unwrap();
        let view = scan(&home, Lane::Local, Some(merge.id()));
        assert!(matches!(view.slots[0].1, Slot::Stale(_, Stale::HolderGone)));
        assert_eq!(view.place_of(merge.id()), Some(1));
        assert!(try_take(&home, &view, &merge, 60, true).unwrap().is_none());
        assert_eq!(
            fs::read_to_string(home.slot("gpu.lock")).unwrap(),
            gone,
            "left for the older run"
        );
        // The older run takes it over (simulated: its takeover removes the file); a free slot the
        // merge run may race for, because `create_new` lets only one of them make it.
        fs::remove_file(home.slot("gpu.lock")).unwrap();
        let view = scan(&home, Lane::Local, Some(merge.id()));
        let hold = try_take(&home, &view, &merge, 60, true).unwrap().unwrap();
        hold.release(&home, &merge, "done");
        // With no older waiter first by joining, the merge run takes a stale slot over itself.
        drop(old_live);
        fs::write(home.slot("gpu.lock"), &gone).unwrap();
        let view = scan(&home, Lane::Local, Some(merge.id()));
        assert!(view.first_to_join().is_some_and(|first| first.id == merge.id()));
        let hold = try_take(&home, &view, &merge, 60, true).unwrap().unwrap();
        hold.release(&home, &merge, "done");
        drop(merge);
        done(&home);
    }

    /// Takes the next open slot of the build lane for a new run of `thread`.
    fn build(home: &Home, thread: &str, job: &str, priority: Priority) -> (Place, Hold) {
        std::thread::sleep(Duration::from_millis(2));
        let place = Place::join(home, Lane::Build, Who::new(thread, job), Kind::Run, priority, None).unwrap();
        let view = scan(home, Lane::Build, Some(place.id()));
        let hold = try_take(home, &view, &place, 600, true).unwrap().unwrap();
        (place, hold)
    }

    #[test]
    fn the_ram_a_job_needs_follows_its_lane_how_many_run_and_its_class() {
        for class in Priority::SERVED {
            assert_eq!(ram_for(Lane::Build, 0, class), None, "an empty lane never stands still");
            assert_eq!(ram_for(Lane::Build, 2, class), Some(THIRD_BUILD_MB));
            assert_eq!(ram_for(Lane::Light, 0, class), None);
            assert_eq!(ram_for(Lane::Light, 1, class), None);
            assert_eq!(ram_for(Lane::Light, 2, class), Some(THIRD_LIGHT_MB));
        }
        assert_eq!(ram_for(Lane::Build, 1, Priority::Merge), None);
        assert_eq!(ram_for(Lane::Build, 1, Priority::Normal), Some(NORMAL_BUILD_MB));
    }

    #[test]
    fn a_job_that_names_goldens_or_lavapipe_is_a_golden_run() {
        assert!(is_golden_run("PR 177: Goldens twice"));
        assert!(is_golden_run("check on LAVAPIPE in WSL"));
        assert!(!is_golden_run("workspace gate"));
    }

    #[test]
    fn a_normal_build_beside_another_waits_until_that_has_settled_and_ram_is_free() {
        let home = home("pause");
        let (first, hold) = build(&home, "A", "clippy", Priority::Normal);
        let next = join(&home, Lane::Build, "B", Priority::Normal);
        let later = join(&home, Lane::Build, "C", Priority::Normal);
        let view = scan(&home, Lane::Build, None);
        let pause = |id: &str, settle: u64, free: Option<u64>| view.pause(id, settle, &mut || free);
        let short = |free_mb| {
            Some(Pause::Ram {
                needs_mb: NORMAL_BUILD_MB,
                free_mb,
            })
        };
        assert_eq!(pause(next.id(), 90, Some(32_000)), Some(Pause::Settling));
        assert_eq!(pause(next.id(), 0, None), short(None), "not known yet: wait");
        assert_eq!(
            pause(next.id(), 0, Some(NORMAL_BUILD_MB - 1)),
            short(Some(NORMAL_BUILD_MB - 1))
        );
        assert_eq!(pause(next.id(), 0, Some(NORMAL_BUILD_MB)), None);
        assert_eq!(pause(later.id(), 0, Some(0)), None, "it is not its turn anyway");
        hold.release(&home, &first, "done");
        drop(first);
        let view = scan(&home, Lane::Build, None);
        assert_eq!(view.pause(next.id(), 90, &mut || Some(0)), None, "the lane is empty");
        drop((next, later));
        done(&home);
    }

    #[test]
    fn a_lane_without_ram_rules_never_asks_for_ram() {
        let home = home("noram");
        let a = join(&home, Lane::Penpot, "A", Priority::Normal);
        let view = scan(&home, Lane::Penpot, Some(a.id()));
        let _hold = try_take(&home, &view, &a, 60, true).unwrap().unwrap();
        let b = join(&home, Lane::Penpot, "B", Priority::Normal);
        let view = scan(&home, Lane::Penpot, Some(b.id()));
        assert_eq!(view.pause(b.id(), 90, &mut || panic!("nobody asks")), None);
        drop((a, b));
        done(&home);
    }

    #[test]
    fn a_third_light_job_waits_until_the_last_one_has_settled_and_ram_is_free() {
        let home = home("thirdlight");
        let two = ["A", "B"].map(|thread| {
            let place = join(&home, Lane::Light, thread, Priority::Normal);
            let view = scan(&home, Lane::Light, Some(place.id()));
            assert_eq!(view.pause(place.id(), 90, &mut || panic!("nobody asks")), None);
            let hold = try_take(&home, &view, &place, 600, true).unwrap().unwrap();
            (place, hold)
        });
        let third = join(&home, Lane::Light, "C", Priority::Merge);
        let mut view = scan(&home, Lane::Light, None);
        assert_eq!(view.pause(third.id(), 90, &mut || Some(32_000)), Some(Pause::Settling));
        // A picture has its memory much sooner than a build.
        for (_, slot) in &mut view.slots {
            if let Slot::Held(lock) = slot {
                lock.held = LIGHT_SETTLE_SECS;
            }
        }
        let short = |free_mb| {
            Some(Pause::Ram {
                needs_mb: THIRD_LIGHT_MB,
                free_mb,
            })
        };
        assert_eq!(view.pause(third.id(), 90, &mut || None), short(None));
        let less = THIRD_LIGHT_MB - 1;
        assert_eq!(view.pause(third.id(), 90, &mut || Some(less)), short(Some(less)));
        assert_eq!(view.pause(third.id(), 90, &mut || Some(THIRD_LIGHT_MB)), None);
        drop((two, third));
        done(&home);
    }

    #[test]
    fn a_light_job_never_starts_beside_the_measurement_of_an_older_gpu_lock() {
        let home = home("oldalone");
        // It knows two light slots, holds both and measures; the third one is free.
        let bench = [0, 1].map(|nth| {
            let front = Some(Kept::front(nth));
            let place = Place::join(&home, Lane::Light, who("Bench"), Kind::Run, Priority::Merge, front).unwrap();
            let view = scan(&home, Lane::Light, Some(place.id()));
            let hold = try_take(&home, &view, &place, 600, true).unwrap().unwrap();
            (place, hold)
        });
        let light = join(&home, Lane::Light, "Stills", Priority::Merge);
        let view = scan(&home, Lane::Light, None);
        assert_eq!(view.open(), 1);
        assert_eq!(view.pause(light.id(), 0, &mut || Some(32_000)), Some(Pause::Measuring));
        for (place, hold) in &bench {
            hold.release(&home, place, "done");
        }
        drop(bench);
        let view = scan(&home, Lane::Light, None);
        assert_eq!(view.pause(light.id(), 0, &mut || Some(0)), None);
        drop(light);
        done(&home);
    }

    #[test]
    fn a_build_ahead_of_a_golden_run_too_many_leaves_a_stale_slot_to_the_first_in_line() {
        let home = home("goldenstale");
        let (g1, h1) = build(&home, "G1", "goldens", Priority::Normal);
        let (g2, _h2) = build(&home, "G2", "goldens", Priority::Normal);
        let gone = lock_text(
            &who("Gone"),
            clock::now_secs(),
            "123-456",
            clock::now_secs() + 600,
            Kind::Run,
            Priority::Normal,
        );
        fs::write(home.slot("build-3.lock"), &gone).unwrap();
        std::thread::sleep(Duration::from_millis(2));
        let golden = Who::new("G3", "goldens");
        let g3 = Place::join(&home, Lane::Build, golden, Kind::Run, Priority::Normal, None).unwrap();
        let b4 = join(&home, Lane::Build, "B4", Priority::Normal);
        let view = scan(&home, Lane::Build, None);
        assert_eq!(view.turn().map(|ticket| ticket.id.as_str()), Some(b4.id()));
        assert_eq!(view.pause(g3.id(), 0, &mut || Some(32_000)), Some(Pause::Goldens));
        assert!(try_take(&home, &view, &b4, 60, true).unwrap().is_none(), "it is stale");
        assert_eq!(fs::read_to_string(home.slot("build-3.lock")).unwrap(), gone);
        fs::remove_file(home.slot("build-3.lock")).unwrap();
        let view = scan(&home, Lane::Build, None);
        assert!(try_take(&home, &view, &b4, 60, true).unwrap().is_some(), "it is free");
        // One golden run ends: the third one is next again.
        h1.release(&home, &g1, "done");
        drop(g1);
        let view = scan(&home, Lane::Build, None);
        assert_eq!(view.turn().map(|ticket| ticket.id.as_str()), Some(g3.id()));
        drop((g2, g3, b4));
        done(&home);
    }

    #[test]
    fn a_kept_place_goes_back_to_its_thread_once_and_only_for_a_while() {
        let home = home("kept");
        let mut gone = join(&home, Lane::Build, "A", Priority::Normal);
        let (id, joined) = (gone.id().to_owned(), gone.joined());
        let other = join(&home, Lane::Build, "B", Priority::Normal);
        gone.keep();
        drop(gone);
        assert_eq!(line(&scan(&home, Lane::Build, None)), ["B"], "it is out of the line");
        assert_eq!(kept_place(&home, Lane::Build, "B", Priority::Normal), None);
        assert_eq!(kept_place(&home, Lane::Build, "A", Priority::Merge), None);
        assert_eq!(kept_place(&home, Lane::Local, "A", Priority::Normal), None);
        let kept = kept_place(&home, Lane::Build, "A", Priority::Normal);
        assert_eq!(kept, Some(Kept { id: id.clone(), joined }));
        assert_eq!(
            kept_place(&home, Lane::Build, "A", Priority::Normal),
            None,
            "handed out once"
        );
        let mut back = Place::join(&home, Lane::Build, who("A"), Kind::Run, Priority::Normal, kept).unwrap();
        assert_eq!((back.id(), back.joined()), (id.as_str(), joined));
        assert_eq!(line(&scan(&home, Lane::Build, None)), ["A", "B"]);
        back.keep();
        drop(back);
        let path = place_file(&home.queue(Lane::Build), &id, "kept");
        let file = File::options().write(true).open(&path).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(KEPT_SECS + 5))
            .unwrap();
        drop(file);
        assert_eq!(kept_place(&home, Lane::Build, "A", Priority::Normal), None, "too late");
        assert!(!path.exists());
        drop(other);
        done(&home);
    }

    #[test]
    fn a_glance_sees_who_joins_or_leaves_and_which_slots_are_taken() {
        let home = home("glance");
        let a = join(&home, Lane::Local, "A", Priority::Normal);
        let start = glance(&home, Lane::Local);
        assert_eq!(glance(&home, Lane::Local), start, "nothing moved");
        std::thread::sleep(Duration::from_millis(20));
        let b = join(&home, Lane::Local, "B", Priority::Normal);
        let joined = glance(&home, Lane::Local);
        assert_ne!(joined, start);
        let view = scan(&home, Lane::Local, None);
        let hold = try_take(&home, &view, &a, 60, true).unwrap().unwrap();
        let taken = glance(&home, Lane::Local);
        assert_ne!(taken, joined);
        hold.release(&home, &a, "done");
        assert_ne!(glance(&home, Lane::Local), taken);
        std::thread::sleep(Duration::from_millis(20));
        let before = glance(&home, Lane::Local);
        drop(b);
        assert_ne!(glance(&home, Lane::Local), before);
        drop(a);
        done(&home);
    }

    #[test]
    fn a_run_is_behind_the_runs_that_no_open_slot_is_left_for() {
        let home = home("behind");
        let places: Vec<Place> = ["A", "B", "C", "D", "E"]
            .into_iter()
            .map(|thread| join(&home, Lane::Build, thread, Priority::Normal))
            .collect();
        let behind = |view: &View| places.iter().map(|place| view.behind(place.id())).collect::<Vec<_>>();
        let view = scan(&home, Lane::Build, None);
        assert_eq!(behind(&view), [0, 0, 0, 1, 2], "three slots are open");
        let _hold = try_take(&home, &view, &places[0], 60, true).unwrap().unwrap();
        for slot in ["build-2.lock", "build-3.lock"] {
            fs::write(home.slot(slot), "thread: by hand\nstarted: x\njob: y\n").unwrap();
        }
        let view = scan(&home, Lane::Build, None);
        assert_eq!(view.open(), 0);
        assert_eq!(
            behind(&view),
            [0, 0, 1, 2, 3],
            "A holds one, and B is the first in line"
        );
        drop(places);
        done(&home);
    }

    #[test]
    fn the_further_back_a_run_is_the_less_often_it_looks() {
        // 20 is the middle of the spread.
        let step = |behind| pace(behind, 20).0;
        assert_eq!(step(0), POLL, "the next in line takes the slot at once");
        assert_eq!(step(1), Duration::from_secs(1));
        assert_eq!(step(3), Duration::from_secs(3));
        assert_eq!(step(5), Duration::from_secs(5));
        assert_eq!(step(usize::MAX), Duration::from_secs(5));
        let spread: Vec<Duration> = [0, 40, 41].map(|pid| pace(60, pid).0).to_vec();
        assert_eq!(spread, [4, 6, 4].map(Duration::from_secs), "a fifth sooner or later");
        assert_eq!(pace(0, 0).0, POLL);
        assert_eq!(pace(0, 20).1, Duration::from_secs(2), "a holder that died is seen soon");
        assert_eq!(pace(1, 20).1, Duration::from_secs(30));
    }

    #[test]
    fn a_run_asks_at_its_pace_until_something_stirs_or_its_time_is_up() {
        let step = Duration::from_millis(40);
        let asked = Cell::new(0);
        let start = Instant::now();
        rest(step, Duration::from_secs(60), || {
            asked.set(asked.get() + 1);
            asked.get() == 2
        });
        assert_eq!(asked.get(), 2);
        assert!(start.elapsed() >= step * 2, "{:?}", start.elapsed());
        asked.set(0);
        rest(step, step * 3, || {
            asked.set(asked.get() + 1);
            false
        });
        assert!((1..=3).contains(&asked.get()), "{}", asked.get());
    }

    #[test]
    fn a_gap_between_two_looks_at_the_clock_means_that_the_pc_slept() {
        let awake = Awake::new();
        assert!(awake.trust_beats());
        awake.looked.set(clock::now_secs() - 60);
        assert!(!awake.trust_beats(), "the holders get 20 s to beat");
        awake.woke.set(clock::now_secs() - BEAT_SECS * 2);
        assert!(awake.trust_beats());
    }
}
