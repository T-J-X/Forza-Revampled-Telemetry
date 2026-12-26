//! Real `gpu-lock` processes sharing one folder: the order of the queue and the hand-over gap,
//! holders and waiters whose process dies, a lock file made by hand, the time limit, the memory limit,
//! `take`, `release`, `cancel`, `status`, the light lane beside the card's own, a run that has the
//! whole card (`--alone`), a command that starts before its turn (`--early`), the cloud lane's ten
//! slots, the penpot lane's ten, the build lane's three with
//! its RAM and golden-run limits, a place kept for a run that gave up waiting, and merge priority
//! (`--priority merge`, with a waiter in the older format).
//!
//! These tests also run on a PC at full load, where starting a process can take seconds. So a
//! lock that has to be held while something is checked is held by a `take` until it is released
//! ([`Folder::hold`]), never by a job of a fixed length.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test harness: a setup step that fails should stop the test with its message"
)]

use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime};

const GPU_LOCK: &str = env!("CARGO_BIN_EXE_gpu-lock");

const LIGHT: [&str; 3] = ["light-1.lock", "light-2.lock", "light-3.lock"];

/// Not a test: the job the other tests queue. It leaves the file `GPU_LOCK_TEST_MARK` when it
/// starts, and sleeps for `GPU_LOCK_TEST_SLEEP_MS`.
#[test]
#[ignore = "the job the other tests run; it only sleeps"]
fn sleeper() {
    if let Some(mark) = std::env::var_os("GPU_LOCK_TEST_MARK") {
        fs::write(mark, "started").unwrap();
    }
    let ms = std::env::var("GPU_LOCK_TEST_SLEEP_MS")
        .ok()
        .and_then(|ms| ms.parse().ok())
        .unwrap_or(0);
    std::thread::sleep(Duration::from_millis(ms));
}

/// Not a test: a job that waits for its turn before it uses the card, as asset-forge does. It
/// leaves the mark when it starts and `<mark>.turn` at its turn, then works on the card for
/// `GPU_LOCK_TEST_SLEEP_MS`. It keeps writing to `<mark>.beat` all the while.
#[test]
#[ignore = "the job the tests of --early run"]
fn patient() {
    let mark = std::env::var("GPU_LOCK_TEST_MARK").unwrap();
    fs::write(&mark, "started").unwrap();
    let mut beats = 0_u32;
    let mut beat = || {
        beats += 1;
        fs::write(format!("{mark}.beat"), beats.to_string()).unwrap();
    };
    if let Some(turn) = std::env::var_os("GPU_LOCK_TURN") {
        wait_until("its turn", LONG, || {
            beat();
            PathBuf::from(&turn).exists()
        });
    }
    fs::write(format!("{mark}.turn"), "").unwrap();
    let work: u64 = std::env::var("GPU_LOCK_TEST_SLEEP_MS").unwrap().parse().unwrap();
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(work) {
        beat();
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// Not a test: a job that starts `patient`, as a script starts asset-forge.
#[test]
#[ignore = "the script the tests of --early run"]
fn script() {
    let job = Folder::job_named("patient");
    let status = Command::new(&job[0]).args(&job[1..]).status().unwrap();
    assert!(status.success());
}

/// Not a test: the job of the memory tests. It takes 64 MB more every time round and keeps it, up
/// to 1 GB.
#[test]
#[ignore = "the job of the memory tests; it only fills memory"]
fn hog() {
    let kept: Vec<Vec<u8>> = (0..16).map(|_| vec![1; 64 << 20]).collect();
    assert_eq!(kept.len(), 16);
}

/// One line of the log.
#[derive(Debug)]
struct Event {
    /// Milliseconds since midnight UTC.
    ms: i64,
    event: String,
    thread: String,
}

/// A lock folder of its own for one test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("gpu-lock-it-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let folder = Self(dir);
        folder.free_ram(32_000);
        folder
    }

    /// Sets the free RAM, in MB, that every `gpu-lock` of this folder sees.
    fn free_ram(&self, mb: u64) {
        fs::write(self.0.join("free-mb"), mb.to_string()).unwrap();
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(GPU_LOCK);
        command
            .args(args)
            .env("GPU_LOCK_DIR", &self.0)
            .env("GPU_LOCK_TEST_RAM", self.0.join("free-mb"))
            .stdin(Stdio::null());
        command
    }

    /// The job's command line: this test binary, running only `sleeper`.
    fn job() -> Vec<String> {
        Self::job_named("sleeper")
    }

    /// The same, running only `name`.
    fn job_named(name: &str) -> Vec<String> {
        let me = std::env::current_exe().unwrap().display().to_string();
        vec![me, name.into(), "--exact".into(), "--ignored".into(), "--quiet".into()]
    }

    /// A queued run of `thread` on `lane` whose job sleeps `ms`.
    fn run(&self, thread: &str, lane: &str, ms: u64, extra: &[&str]) -> Child {
        let mut command = self.command(&["run", "--lane", lane, "--thread", thread, "--job", "sleep"]);
        command
            .args(extra)
            .arg("--")
            .args(Self::job())
            .env("GPU_LOCK_TEST_SLEEP_MS", ms.to_string())
            .env("GPU_LOCK_TEST_MARK", self.mark(thread))
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command.spawn().unwrap()
    }

    /// A run on the local lane whose job `job` starts early if `program` can wait for its turn. It
    /// then works on the card for `ms`.
    fn early(&self, thread: &str, program: &str, job: &str, ms: u64, extra: &[&str]) -> Child {
        let mut command = self.command(&["run", "--thread", thread, "--job", "a plate", "--early", program]);
        command
            .args(extra)
            .arg("--")
            .args(Self::job_named(job))
            .env("GPU_LOCK_TEST_SLEEP_MS", ms.to_string())
            .env("GPU_LOCK_TEST_MARK", self.mark(thread))
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command.spawn().unwrap()
    }

    /// What the job of `thread` left behind under this name, if anything.
    fn left(&self, thread: &str, name: &str) -> Option<String> {
        fs::read_to_string(self.0.join(format!("{thread}.started.{name}"))).ok()
    }

    /// Whether `thread` holds all of these slots.
    fn has(&self, thread: &str, slots: &[&str]) -> bool {
        slots.iter().all(|slot| self.holder(slot).as_deref() == Some(thread))
    }

    fn mark(&self, thread: &str) -> PathBuf {
        self.0.join(format!("{thread}.started"))
    }

    /// Whether the job of `thread`'s run has started.
    fn started(&self, thread: &str) -> bool {
        self.mark(thread).exists()
    }

    fn output(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// A `take` of `thread`, started in the background as a thread starts it.
    fn take(&self, thread: &str, extra: &[&str]) -> Child {
        let mut command = self.command(&["take", "--thread", thread, "--job", "renders"]);
        command.args(extra).stdout(Stdio::null()).stderr(Stdio::null());
        command.spawn().unwrap()
    }

    /// `wait` for `thread`'s take, for at most a minute.
    fn wait_locked(&self, thread: &str) -> Output {
        self.output(&["wait", "--thread", thread, "--wait-minutes", "1"])
    }

    /// Starts a `take` of `thread` and returns once it holds `slot`, which it keeps until
    /// [`Folder::let_go`].
    fn hold(&self, thread: &str, lane: &str, slot: &str, extra: &[&str]) -> Child {
        let mut args = vec!["--lane", lane, "--minutes", "5"];
        args.extend(extra);
        let take = self.take(thread, &args);
        wait_until("the take to hold its lock", LONG, || {
            self.holder(slot).as_deref() == Some(thread)
        });
        take
    }

    /// The threads L1, L2 and L3 hold the light slots.
    fn hold_the_light_lane(&self) -> Vec<Child> {
        ["L1", "L2", "L3"]
            .iter()
            .zip(LIGHT)
            .map(|(thread, slot)| self.hold(thread, "light", slot, &[]))
            .collect()
    }

    /// Releases what `thread` holds on `lane`, and sees its `take` end.
    fn let_go(&self, thread: &str, lane: &str, take: &mut Child) {
        let out = self.output(&["release", "--thread", thread, "--lane", lane]);
        assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(finish(take, LONG), 0, "the take ends when it is released");
    }

    fn holder(&self, slot: &str) -> Option<String> {
        let text = fs::read_to_string(self.0.join(slot)).ok()?;
        text.lines()
            .find_map(|line| line.strip_prefix("thread: ").map(str::to_owned))
    }

    /// The process id of the job that holds a slot, once its supervisor has written it down.
    fn job_pid(&self, slot: &str) -> Option<String> {
        let text = fs::read_to_string(self.0.join(slot)).ok()?;
        text.lines()
            .find_map(|line| line.strip_prefix("job_pid: ").map(str::to_owned))
    }

    fn waiting(&self, lane: &str, thread: &str) -> bool {
        let Ok(entries) = fs::read_dir(self.0.join("gpu-queue").join(lane)) else {
            return false;
        };
        entries.filter_map(Result::ok).any(|entry| {
            entry.path().extension().is_some_and(|ext| ext == "ticket")
                && fs::read_to_string(entry.path())
                    .is_ok_and(|text| text.lines().any(|line| line == format!("thread: {thread}")))
        })
    }

    fn log(&self) -> Vec<Event> {
        let text = fs::read_to_string(self.0.join("gpu-queue").join("log.txt")).unwrap_or_default();
        text.lines()
            .filter_map(|line| {
                let mut words = line.split(' ');
                let time = words.next()?;
                let _lane = words.next()?;
                let _slot = words.next()?;
                let event = words.next()?.to_owned();
                let thread = line.split('"').nth(1)?.to_owned();
                let clock = time.get(11..23)?;
                let hours: i64 = clock.get(0..2)?.parse().ok()?;
                let minutes: i64 = clock.get(3..5)?.parse().ok()?;
                let seconds: i64 = clock.get(6..8)?.parse().ok()?;
                let millis: i64 = clock.get(9..12)?.parse().ok()?;
                let ms = ((hours * 60 + minutes) * 60 + seconds) * 1000 + millis;
                Some(Event { ms, event, thread })
            })
            .collect()
    }

    /// The whole log line of the first `event` of `thread`.
    fn log_line(&self, event: &str, thread: &str) -> Option<String> {
        let text = fs::read_to_string(self.0.join("gpu-queue").join("log.txt")).unwrap_or_default();
        text.lines()
            .find(|line| line.split(' ').nth(3) == Some(event) && line.split('"').nth(1) == Some(thread))
            .map(str::to_owned)
    }

    /// The threads in the order they took a lock, from the log.
    fn took(&self) -> Vec<String> {
        self.log()
            .into_iter()
            .filter(|e| e.event == "took")
            .map(|e| e.thread)
            .collect()
    }

    fn status(&self, lane: &str) -> String {
        String::from_utf8_lossy(&self.output(&["status", "--lane", lane]).stdout).to_string()
    }

    fn event(&self, event: &str, thread: &str) -> Option<i64> {
        self.log()
            .into_iter()
            .find(|e| e.event == event && e.thread == thread)
            .map(|e| e.ms)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn wait_until(what: &str, timeout: Duration, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(
            start.elapsed() < timeout,
            "timed out after {timeout:?} waiting for {what}"
        );
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn finish(child: &mut Child, timeout: Duration) -> i32 {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code().unwrap_or(-1);
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            panic!("a gpu-lock run did not end within {timeout:?}");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// The gap from one event to a later one, in milliseconds (a midnight in between is allowed for).
fn gap(from: i64, to: i64) -> i64 {
    let gap = to - from;
    if gap < -43_200_000 {
        gap + 86_400_000
    } else {
        gap
    }
}

/// Long enough for a few processes to start on a PC at full load.
const LONG: Duration = Duration::from_secs(60);

/// The most a hand-over may take, in milliseconds. About 25 to 50 ms on an idle PC.
const AT_ONCE_MS: i64 = 3000;

#[test]
fn the_lock_goes_to_whoever_asked_first_the_moment_it_is_released() {
    let folder = Folder::new("fifo");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.run("B", "local", 400, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    let mut c = folder.run("C", "local", 400, &[]);
    wait_until("C to wait", LONG, || folder.waiting("local", "C"));
    folder.let_go("A", "local", &mut a);
    for child in [&mut b, &mut c] {
        assert_eq!(finish(child, LONG), 0);
    }
    let took: Vec<String> = folder
        .log()
        .into_iter()
        .filter(|e| e.event == "took")
        .map(|e| e.thread)
        .collect();
    assert_eq!(took, ["A", "B", "C"]);
    for (before, after) in [("A", "B"), ("B", "C")] {
        let released = folder.event("released", before).unwrap();
        let took = folder.event("took", after).unwrap();
        let gap = gap(released, took);
        assert!(
            (0..AT_ONCE_MS).contains(&gap),
            "{after} took the lock {gap} ms after {before} released it"
        );
    }
    assert_eq!(folder.holder("gpu.lock"), None);
}

/// `where` is one of Windows' own programs too. Here the first one in PATH is a copy of `gpu-lock`,
/// whose `where --help` ends well, and Windows' own does not know `--help`.
#[cfg(windows)]
#[test]
fn a_program_without_a_folder_is_the_first_one_in_the_callers_path() {
    let folder = Folder::new("path");
    let bin = folder.0.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::copy(GPU_LOCK, bin.join("where.exe")).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path))).unwrap();
    let mut command = folder.command(&["run", "--thread", "A", "--job", "renders", "--", "where", "--help"]);
    let out = command.env("PATH", path).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
}

/// With PowerShell's or cmd's PATH there is only WSL's `bash`. On 2026-12-22 such a job waited
/// 3 h 20 min for the card and died the second it had it.
#[cfg(windows)]
#[test]
fn a_job_for_wsls_bash_with_a_windows_path_is_refused_before_the_wait() {
    let folder = Folder::new("wsl");
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
    let mut command = folder.command(&["run", "--thread", "A", "--job", "renders", "--"]);
    let out = command
        .args(["bash", "C:/renders/job.sh"])
        .env("PATH", system)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(said.contains("C:/Program Files/Git/bin/bash.exe"), "{said}");
    assert!(folder.log().is_empty(), "it never joined the line");
}

#[test]
fn a_holder_whose_process_tree_dies_frees_the_lock_at_once() {
    let folder = Folder::new("crash");
    // The job lasts longer than every limit below, so only its death can free the lock in time.
    let mut a = folder.run("A", "local", 300_000, &[]);
    wait_until("A's job to run", LONG, || folder.job_pid("gpu.lock").is_some());
    let mut b = folder.run("B", "local", 200, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    // The supervisor first. `taskkill /T` ends the job first, and at full load its supervisor then
    // often sees that and lets go by itself, so nothing is left to take over (6 of 56 on 2026-12-22).
    let job = folder.job_pid("gpu.lock").unwrap();
    let _ = a.kill();
    let _ = a.wait();
    let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &job]).output();
    let start = Instant::now();
    wait_until("B to take over", LONG, || folder.event("took", "B").is_some());
    // 3 s was too short at full load: it took 4.67 s on 2026-12-22.
    assert!(start.elapsed() < Duration::from_secs(20), "{:?}", start.elapsed());
    assert_eq!(finish(&mut b, LONG), 0);
    assert!(folder.event("stale", "A").is_some(), "the takeover is in the log");
}

#[test]
fn a_job_whose_supervisor_was_killed_keeps_the_lock_until_it_ends() {
    let folder = Folder::new("orphan");
    let mut a = folder.run("A", "local", 3000, &[]);
    wait_until("A's job to run", LONG, || folder.job_pid("gpu.lock").is_some());
    let mut b = folder.run("B", "local", 200, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    // Only the supervisor dies; its job goes on using the GPU.
    a.kill().unwrap();
    let _ = a.wait();
    std::thread::sleep(Duration::from_millis(1000));
    assert!(folder.event("took", "B").is_none(), "B waits while A's job still runs");
    wait_until("B to take over after the job ends", LONG, || {
        folder.event("took", "B").is_some()
    });
    assert_eq!(finish(&mut b, LONG), 0);
}

#[test]
fn a_waiter_whose_process_dies_leaves_the_queue() {
    let folder = Folder::new("waiter");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.run("B", "local", 200, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    let mut c = folder.run("C", "local", 200, &[]);
    wait_until("C to wait", LONG, || folder.waiting("local", "C"));
    b.kill().unwrap();
    let _ = b.wait();
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut c, LONG), 0);
    let took: Vec<String> = folder
        .log()
        .into_iter()
        .filter(|e| e.event == "took")
        .map(|e| e.thread)
        .collect();
    assert_eq!(took, ["A", "C"]);
}

#[test]
fn a_lock_file_made_by_hand_counts_until_it_is_15_minutes_old() {
    let folder = Folder::new("hand");
    let lock = folder.0.join("gpu.lock");
    fs::write(
        &lock,
        "thread: the old way\nstarted: 2026-11-28T00:00:00Z\njob: by hand\n",
    )
    .unwrap();
    let mut args = vec!["run", "--thread", "N", "--job", "j", "--wait-minutes", "0.02", "--"];
    let job = Folder::job();
    args.extend(job.iter().map(String::as_str));
    let out = folder.output(&args);
    assert_eq!(out.status.code(), Some(3), "it gave up waiting");
    assert_eq!(folder.holder("gpu.lock").as_deref(), Some("the old way"));
    let file = fs::File::options().write(true).open(&lock).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(16 * 60))
        .unwrap();
    drop(file);
    let mut args = vec!["run", "--thread", "N", "--job", "j", "--"];
    args.extend(job.iter().map(String::as_str));
    let out = folder.output(&args);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(folder.holder("gpu.lock"), None, "released after the job");
    assert!(folder.event("stale", "the old way").is_some());
}

#[test]
fn the_time_limit_stops_the_job_and_frees_the_lock() {
    let folder = Folder::new("limit");
    let start = Instant::now();
    let mut a = folder.run("A", "local", 30_000, &["--minutes", "0.05"]);
    assert_eq!(finish(&mut a, LONG), 5);
    assert!(start.elapsed() < Duration::from_secs(15), "{:?}", start.elapsed());
    assert_eq!(folder.holder("gpu.lock"), None);
}

#[test]
fn take_holds_until_release_and_a_run_of_the_same_thread_goes_at_once() {
    let folder = Folder::new("take");
    let mut take = folder.take("T", &["--minutes", "1"]);
    let out = folder.wait_locked("T");
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("LOCKED gpu.lock"));
    assert_eq!(folder.holder("gpu.lock").as_deref(), Some("T"));
    let mut b = folder.run("B", "local", 100, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    let start = Instant::now();
    let mut own = folder.run("T", "local", 100, &[]);
    assert_eq!(finish(&mut own, LONG), 0);
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(b.try_wait().unwrap().is_none(), "B still waits");
    let out = folder.output(&["release", "--thread", "T"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("RELEASED gpu.lock"));
    assert_eq!(finish(&mut take, LONG), 0, "the take ends when it is released");
    assert_eq!(finish(&mut b, LONG), 0);
}

#[test]
fn a_take_stopped_before_its_turn_gives_up_its_place() {
    let folder = Folder::new("caller");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut take = folder.take("T", &["--minutes", "1"]);
    wait_until("T to wait", LONG, || folder.waiting("local", "T"));
    take.kill().unwrap();
    let _ = take.wait();
    // The next look at the queue (any waiter, or `status`) finds the place dead and removes it.
    let out = folder.output(&["status", "--lane", "local"]);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(text.contains("nobody waits for the local lane"), "{text}");
    assert!(!folder.waiting("local", "T"), "the dead place is removed");
    folder.let_go("A", "local", &mut a);
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(
        folder.holder("gpu.lock"),
        None,
        "nobody holds the lock for a take that is gone"
    );
}

#[test]
fn a_take_ends_at_its_time_limit() {
    let folder = Folder::new("takelimit");
    let start = Instant::now();
    let mut take = folder.take("T", &["--minutes", "0.05"]);
    assert_eq!(finish(&mut take, LONG), 5);
    assert!(start.elapsed() < Duration::from_secs(15), "{:?}", start.elapsed());
    assert_eq!(folder.holder("gpu.lock"), None);
}

#[test]
fn wait_fails_when_the_thread_has_no_take() {
    let folder = Folder::new("nowait");
    let out = folder.output(&["wait", "--thread", "Nobody"]);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn release_lets_go_only_of_the_named_thread() {
    let folder = Folder::new("release");
    let mut take = folder.take("T1", &["--minutes", "1"]);
    assert_eq!(folder.wait_locked("T1").status.code(), Some(0));
    let out = folder.output(&["release", "--thread", "T2"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("nothing to let go of"));
    assert_eq!(folder.holder("gpu.lock").as_deref(), Some("T1"));
    let out = folder.output(&["release", "--thread", "T1"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(finish(&mut take, LONG), 0);
    assert_eq!(folder.holder("gpu.lock"), None);
}

#[test]
fn cancel_stops_a_running_job_and_frees_the_lock() {
    let folder = Folder::new("cancel");
    let mut a = folder.run("A", "local", 20_000, &[]);
    wait_until("A to hold the lock", LONG, || {
        folder.holder("gpu.lock").as_deref() == Some("A")
    });
    let out = folder.output(&["cancel", "--thread", "A"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("RELEASED gpu.lock"));
    assert_eq!(finish(&mut a, LONG), 4);
    assert_eq!(folder.holder("gpu.lock"), None);
}

/// On 2026-12-22 both light slots were in use 81 % of the time, and a light job waited 5 minutes for
/// one on average.
#[test]
fn the_light_lane_runs_two_jobs_beside_the_card_s_own_and_a_third_with_enough_ram() {
    let folder = Folder::new("light");
    folder.free_ram(3 * 1024 - 1);
    let mut render = folder.hold("Render", "local", "gpu.lock", &[]);
    let mut one = folder.hold("L1", "light", "light-1.lock", &[]);
    let mut two = folder.hold("L2", "light", "light-2.lock", &[]);
    let mut third = folder.run("L3", "light", 100, &[]);
    wait_until("L3 to wait", LONG, || folder.waiting("light", "L3"));
    std::thread::sleep(Duration::from_millis(400));
    assert!(!folder.started("L3"), "too little RAM for a third one");
    let status = folder.output(&["status", "--lane", "light"]);
    let status = String::from_utf8_lossy(&status.stdout).into_owned();
    assert!(status.contains("a third light job needs 3 GB of free RAM"), "{status}");
    folder.free_ram(3 * 1024);
    assert_eq!(finish(&mut third, LONG), 0);
    assert!(folder.has("L1", &LIGHT[..1]) && folder.has("L2", &LIGHT[1..2]));
    // With little RAM the next one waits for one of the two.
    folder.free_ram(500);
    let mut fourth = folder.run("L4", "light", 100, &[]);
    wait_until("L4 to wait", LONG, || folder.waiting("light", "L4"));
    std::thread::sleep(Duration::from_millis(400));
    assert!(!folder.started("L4"));
    // The light jobs run on the card, so a release without --lane lets go of them too.
    let out = folder.output(&["release", "--thread", "L1"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(finish(&mut one, LONG), 0);
    assert_eq!(finish(&mut fourth, LONG), 0);
    assert_eq!(folder.holder("gpu.lock").as_deref(), Some("Render"));
    folder.let_go("L2", "light", &mut two);
    folder.let_go("Render", "local", &mut render);
}

#[test]
fn a_run_alone_takes_every_light_slot_before_the_card() {
    let folder = Folder::new("alone");
    let mut frames = folder.hold("Frames", "light", "light-1.lock", &[]);
    let mut badges = folder.hold("Badges", "light", "light-2.lock", &[]);
    let mut titles = folder.hold("Titles", "light", "light-3.lock", &[]);
    let mut early = folder.run("Early", "light", 100, &[]);
    wait_until("Early to wait", LONG, || folder.waiting("light", "Early"));
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to ask for the light slots", LONG, || {
        folder.waiting("light", "Bench")
    });
    folder.let_go("Badges", "light", &mut badges);
    folder.let_go("Titles", "light", &mut titles);
    wait_until("the bench to have two light slots", LONG, || {
        folder.has("Bench", &LIGHT[1..])
    });
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!(
        folder.holder("gpu.lock"),
        None,
        "the card stays free for the others until it has them all"
    );
    assert!(!folder.started("Bench"), "a light job still runs beside it");
    folder.let_go("Frames", "light", &mut frames);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert!(folder.started("Bench"));
    assert_eq!(finish(&mut early, LONG), 0);
    assert_eq!(
        folder.took(),
        ["Frames", "Badges", "Titles", "Bench", "Bench", "Bench", "Bench", "Early"],
        "the light slots, then the card, and nobody in between"
    );
}

/// On 2026-12-22 a measurement held the card idle for 13 minutes: merge renders that had asked
/// before it took the light slots one after another, while four merge jobs waited for the card.
#[test]
fn a_run_alone_goes_before_the_merge_renders_in_line() {
    let folder = Folder::new("alone-merge");
    // Too little for a third light job, but the bench only holds its slot.
    folder.free_ram(500);
    let mut frames = folder.hold("Frames", "light", "light-1.lock", &[]);
    let mut badges = folder.hold("Badges", "light", "light-2.lock", &[]);
    let mut stills = folder.run("Stills", "light", 100, &["--priority", "merge"]);
    wait_until("Stills to wait", LONG, || folder.waiting("light", "Stills"));
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to ask for the light slots", LONG, || {
        folder.waiting("light", "Bench")
    });
    folder.let_go("Badges", "light", &mut badges);
    folder.let_go("Frames", "light", &mut frames);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(finish(&mut stills, LONG), 0);
    assert_eq!(
        folder.took(),
        ["Frames", "Badges", "Bench", "Bench", "Bench", "Bench", "Stills"]
    );
}

#[test]
fn the_next_card_job_goes_first_while_a_run_alone_waits_for_a_light_job() {
    let folder = Folder::new("alone-passed");
    let mut frames = folder.hold("Frames", "light", "light-1.lock", &[]);
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to have the free light slots", LONG, || {
        folder.has("Bench", &LIGHT[1..])
    });
    let mut comfy = folder.run("Comfy", "local", 100, &[]);
    assert_eq!(
        finish(&mut comfy, LONG),
        0,
        "the card is free, and the bench is not ready for it"
    );
    assert!(!folder.started("Bench"));
    folder.let_go("Frames", "light", &mut frames);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(folder.took(), ["Frames", "Bench", "Bench", "Comfy", "Bench", "Bench"]);
}

#[test]
fn a_run_alone_that_is_next_closes_the_light_lane_while_the_card_is_busy() {
    let folder = Folder::new("alone-next");
    let mut render = folder.hold("Render", "local", "gpu.lock", &[]);
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to have the light slots", LONG, || {
        folder.has("Bench", &LIGHT)
    });
    let mut stills = folder.run("Stills", "light", 100, &["--priority", "merge"]);
    wait_until("Stills to wait", LONG, || folder.waiting("light", "Stills"));
    std::thread::sleep(Duration::from_millis(400));
    assert!(
        !folder.started("Stills"),
        "the light lane is closed until the bench has run"
    );
    folder.let_go("Render", "local", &mut render);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(finish(&mut stills, LONG), 0);
    assert_eq!(folder.took(), ["Render", "Bench", "Bench", "Bench", "Bench", "Stills"]);
}

/// On 2026-12-22 two measurements in a row kept the light lane closed for 40 minutes, and nine light
/// jobs waited all the while.
#[test]
fn the_light_jobs_in_line_go_before_a_run_alone_while_the_card_is_busy() {
    let folder = Folder::new("alone-yields");
    let mut render = folder.hold("Render", "local", "gpu.lock", &[]);
    let mut lights = folder.hold_the_light_lane();
    let mut stills = folder.take("Stills", &["--lane", "light", "--priority", "merge", "--minutes", "5"]);
    wait_until("Stills to wait", LONG, || folder.waiting("light", "Stills"));
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to let Stills go first", LONG, || {
        folder.event("yields", "Bench").is_some()
    });
    let mut later = folder.run("Later", "light", 100, &["--priority", "merge"]);
    wait_until("Later to wait", LONG, || folder.waiting("light", "Later"));
    std::thread::sleep(Duration::from_millis(400));
    assert!(
        !folder.waiting("light", "Bench"),
        "it does not ask for a light slot yet"
    );
    folder.let_go("L1", "light", &mut lights[0]);
    wait_until("the bench to ask once Stills has started", LONG, || {
        folder.holder("light-1.lock").as_deref() == Some("Stills") && folder.waiting("light", "Bench")
    });
    folder.let_go("Stills", "light", &mut stills);
    folder.let_go("L2", "light", &mut lights[1]);
    folder.let_go("L3", "light", &mut lights[2]);
    wait_until("the bench to have the light slots", LONG, || {
        folder.has("Bench", &LIGHT)
    });
    assert!(!folder.started("Later"), "it joined after the bench was next");
    folder.let_go("Render", "local", &mut render);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(finish(&mut later, LONG), 0);
    assert_eq!(
        folder.took(),
        ["Render", "L1", "L2", "L3", "Stills", "Bench", "Bench", "Bench", "Bench", "Later"]
    );
}

#[test]
fn the_light_jobs_in_line_go_between_two_runs_alone() {
    let folder = Folder::new("alone-twice");
    let mut first = folder.run("First", "local", 300_000, &["--alone"]);
    wait_until("the first bench to run", LONG, || folder.started("First"));
    let mut second = folder.run("Second", "local", 100, &["--alone"]);
    wait_until("the second bench to wait", LONG, || folder.waiting("local", "Second"));
    let mut comfy = folder.run("Comfy", "local", 100, &[]);
    let mut stills = folder.run("Stills", "light", 100, &[]);
    wait_until("Comfy and Stills to wait", LONG, || {
        folder.waiting("local", "Comfy") && folder.waiting("light", "Stills")
    });
    let out = folder.output(&["cancel", "--thread", "First"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    finish(&mut first, LONG);
    for run in [&mut comfy, &mut stills, &mut second] {
        assert_eq!(finish(run, LONG), 0);
    }
    let took = folder.took();
    let at = |thread: &str| took.iter().position(|name| name == thread);
    assert!(
        at("Stills") < at("Second"),
        "it waited before the second bench: {took:?}"
    );
}

#[test]
fn a_run_alone_lets_the_light_line_go_first_only_for_a_while() {
    let folder = Folder::new("alone-patience");
    let mut render = folder.hold("Render", "local", "gpu.lock", &[]);
    let mut lights = folder.hold_the_light_lane();
    let mut stills = folder.run("Stills", "light", 100, &["--priority", "merge"]);
    wait_until("Stills to wait", LONG, || folder.waiting("light", "Stills"));
    let mut command = folder.command(&["run", "--alone", "--thread", "Bench", "--job", "live bench", "--"]);
    command
        .args(Folder::job())
        .env("GPU_LOCK_TEST_LIGHT_LINE_SECS", "1")
        .env("GPU_LOCK_TEST_MARK", folder.mark("Bench"))
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut bench = command.spawn().unwrap();
    wait_until("the bench to ask for the light slots after all", LONG, || {
        folder.event("yields", "Bench").is_some() && folder.waiting("light", "Bench")
    });
    for (thread, take) in ["L1", "L2", "L3"].iter().zip(&mut lights) {
        folder.let_go(thread, "light", take);
    }
    wait_until("the bench to have the light slots", LONG, || {
        folder.has("Bench", &LIGHT)
    });
    assert!(!folder.started("Stills"));
    folder.let_go("Render", "local", &mut render);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(finish(&mut stills, LONG), 0);
}

#[test]
fn a_dead_holder_s_card_goes_to_the_next_job_while_a_run_alone_is_not_ready() {
    let folder = Folder::new("alone-dead");
    let mut frames = folder.hold("Frames", "light", "light-1.lock", &[]);
    let mut render = folder.run("Render", "local", 300_000, &[]);
    wait_until("Render's job to run", LONG, || folder.job_pid("gpu.lock").is_some());
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to have the free light slots", LONG, || {
        folder.has("Bench", &LIGHT[1..])
    });
    let mut comfy = folder.run("Comfy", "local", 100, &[]);
    wait_until("Comfy to wait", LONG, || folder.waiting("local", "Comfy"));
    let job = folder.job_pid("gpu.lock").unwrap();
    let _ = render.kill();
    let _ = render.wait();
    let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &job]).output();
    assert_eq!(
        finish(&mut comfy, LONG),
        0,
        "the bench cleared the dead holder's lock file"
    );
    assert!(!folder.started("Bench"));
    folder.let_go("Frames", "light", &mut frames);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(
        folder.took(),
        ["Frames", "Render", "Bench", "Bench", "Comfy", "Bench", "Bench"]
    );
}

#[test]
fn a_run_alone_gives_the_light_slots_back_when_a_merge_job_goes_ahead() {
    let folder = Folder::new("alone-back");
    let mut render = folder.hold("Render", "local", "gpu.lock", &[]);
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to have the light slots", LONG, || {
        folder.has("Bench", &LIGHT)
    });
    let mut closing = folder.take("Closing", &["--lane", "local", "--priority", "merge", "--minutes", "5"]);
    wait_until("the bench to give the light slots back", LONG, || {
        LIGHT.iter().all(|slot| folder.holder(slot).is_none())
    });
    let mut stills = folder.run("Stills", "light", 100, &[]);
    assert_eq!(finish(&mut stills, LONG), 0, "the light lane is open again");
    folder.let_go("Render", "local", &mut render);
    wait_until("Closing to have the card", LONG, || {
        folder.holder("gpu.lock").as_deref() == Some("Closing")
    });
    folder.let_go("Closing", "local", &mut closing);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(
        folder.took(),
        ["Render", "Bench", "Bench", "Bench", "Stills", "Closing", "Bench", "Bench", "Bench", "Bench"]
    );
}

#[test]
fn a_run_alone_gives_the_light_slots_back_while_a_long_job_keeps_the_card() {
    let folder = Folder::new("alone-long");
    let mut render = folder.hold("Render", "local", "gpu.lock", &[]);
    let mut command = folder.command(&["run", "--alone", "--thread", "Bench", "--job", "live bench", "--"]);
    command
        .args(Folder::job())
        .env("GPU_LOCK_TEST_LIGHT_HELD_SECS", "1")
        .env("GPU_LOCK_TEST_MARK", folder.mark("Bench"))
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut bench = command.spawn().unwrap();
    wait_until("the bench to give the light slots back", LONG, || {
        folder.log_line("released", "Bench").is_some() && LIGHT.iter().all(|slot| folder.holder(slot).is_none())
    });
    let mut stills = folder.run("Stills", "light", 1_000, &[]);
    assert_eq!(
        finish(&mut stills, LONG),
        0,
        "it does not take them again for the same card job"
    );
    assert!(!folder.started("Bench"));
    folder.let_go("Render", "local", &mut render);
    assert_eq!(finish(&mut bench, LONG), 0);
    assert_eq!(
        folder.took(),
        ["Render", "Bench", "Bench", "Bench", "Stills", "Bench", "Bench", "Bench", "Bench"]
    );
}

#[test]
fn a_run_alone_gives_way_to_the_light_jobs_of_the_run_that_has_the_card() {
    // Each would wait for the other otherwise: a script that holds the card starts a light job, and a
    // thread that took the card starts a run of its own that is `--alone`.
    for (name, lane, extra) in [
        ("alone-nested", "light", &[] as &[&str]),
        ("alone-both", "local", &["--alone"]),
    ] {
        let folder = Folder::new(name);
        let mut take = folder.hold("Script", "local", "gpu.lock", &[]);
        let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
        wait_until("the bench to have the light slots", LONG, || {
            folder.has("Bench", &LIGHT)
        });
        let mut inside = folder.run("Script", lane, 100, extra);
        assert_eq!(finish(&mut inside, LONG), 0, "the bench gives the slots back");
        assert!(!folder.started("Bench"), "the card is still the script's");
        folder.let_go("Script", "local", &mut take);
        assert_eq!(finish(&mut bench, LONG), 0);
    }
}

#[test]
fn a_run_alone_under_its_threads_own_take_gets_every_light_slot() {
    let folder = Folder::new("alone-take");
    let mut take = folder.hold("Bench", "local", "gpu.lock", &[]);
    let mut run = folder.run("Bench", "local", 1_500, &["--alone"]);
    wait_until("the bench to start", LONG, || folder.started("Bench"));
    assert!(folder.has("Bench", &LIGHT));
    assert_eq!(finish(&mut run, LONG), 0);
    assert_eq!(folder.holder("light-1.lock"), None);
    assert_eq!(folder.holder("gpu.lock").as_deref(), Some("Bench"), "the take goes on");
    folder.let_go("Bench", "local", &mut take);
}

#[test]
fn a_run_alone_that_is_cancelled_frees_the_whole_card() {
    let folder = Folder::new("alone-cancel");
    let card = [
        ("local", "gpu.lock"),
        ("light", "light-1.lock"),
        ("light", "light-2.lock"),
        ("light", "light-3.lock"),
    ];
    let mut bench = folder.run("Bench", "local", 60_000, &["--alone"]);
    wait_until("the bench to start", LONG, || folder.started("Bench"));
    for (_, slot) in card {
        assert_eq!(folder.holder(slot).as_deref(), Some("Bench"), "{slot}");
    }
    let out = folder.output(&["cancel", "--thread", "Bench"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(finish(&mut bench, LONG), 4);
    // The next four jobs hold the four slots at the same time.
    let next = ["N1", "N2", "N3", "N4"];
    let mut takes: Vec<Child> = Vec::new();
    for (thread, (lane, slot)) in next.into_iter().zip(card) {
        takes.push(folder.hold(thread, lane, slot, &[]));
    }
    for ((thread, (lane, _)), take) in next.into_iter().zip(card).zip(&mut takes) {
        folder.let_go(thread, lane, take);
    }
}

/// This test binary reads `GPU_LOCK_TURN`, so it is a program that can wait.
fn me() -> String {
    std::env::current_exe().unwrap().display().to_string()
}

#[test]
fn an_early_command_works_while_another_run_holds_the_card_and_waits_for_its_turn() {
    let folder = Folder::new("early");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &me(), "patient", 0, &[]);
    wait_until("B's command to start", LONG, || folder.left("B", "beat").is_some());
    assert_eq!(folder.holder("gpu.lock").as_deref(), Some("A"));
    assert_eq!(folder.left("B", "turn"), None, "the card is still A's");
    let text = folder.status("local");
    assert!(text.contains(" (run, normal, at work already): a plate"), "{text}");
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut b, LONG), 0);
    assert!(folder.left("B", "turn").is_some());
    assert_eq!(folder.took(), ["A", "B"]);
    assert!(
        folder.event("early", "B").is_some(),
        "the log says that it started early"
    );
    let left = fs::read_dir(folder.0.join("gpu-queue").join("local")).unwrap().count();
    assert_eq!(left, 0, "its files are gone from the queue");
}

#[test]
fn a_program_that_cannot_wait_starts_at_its_turn() {
    let folder = Folder::new("early-old");
    let old = folder.0.join("asset-forge.exe");
    fs::write(&old, "a program from before the turn file").unwrap();
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &old.display().to_string(), "patient", 0, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    std::thread::sleep(Duration::from_secs(1));
    assert!(!folder.started("B"));
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut b, LONG), 0);
    assert_eq!(folder.left("B", "beat"), None, "it was told of no turn to wait for");
}

#[test]
fn one_command_at_a_time_starts_early_and_only_with_4_gb_free() {
    let folder = Folder::new("early-ram");
    folder.free_ram(4 * 1024 - 1);
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &me(), "patient", 0, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    std::thread::sleep(Duration::from_secs(1));
    assert!(!folder.started("B"), "too little RAM");
    folder.free_ram(4 * 1024);
    wait_until("B's command to start", LONG, || folder.started("B"));
    // A merge run that comes later is ahead of B, whose command goes on waiting.
    let mut c = folder.early("C", &me(), "patient", 0, &["--priority", "merge"]);
    wait_until("C to wait", LONG, || folder.waiting("local", "C"));
    std::thread::sleep(Duration::from_secs(1));
    assert!(!folder.started("C"), "B's command is at work already");
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut c, LONG), 0);
    assert_eq!(folder.left("C", "beat"), None);
    assert_eq!(finish(&mut b, LONG), 0);
    assert_eq!(folder.took(), ["A", "C", "B"]);
}

#[test]
fn no_command_starts_early_beside_a_measurement() {
    let folder = Folder::new("early-alone");
    let mut bench = folder.run("Bench", "local", 60_000, &["--alone"]);
    wait_until("the bench to start", LONG, || folder.started("Bench"));
    let mut b = folder.early("B", &me(), "patient", 0, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    std::thread::sleep(Duration::from_secs(1));
    assert!(!folder.started("B"));
    let out = folder.output(&["cancel", "--thread", "Bench"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(finish(&mut bench, LONG), 4);
    assert_eq!(finish(&mut b, LONG), 0);
}

#[test]
fn no_command_starts_early_beside_a_measurement_under_a_take() {
    let folder = Folder::new("early-take-alone");
    let mut take = folder.hold("Bench", "local", "gpu.lock", &[]);
    let mut bench = folder.run("Bench", "local", 60_000, &["--alone"]);
    wait_until("the bench to start", LONG, || folder.started("Bench"));
    let mut b = folder.early("B", &me(), "patient", 0, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    std::thread::sleep(Duration::from_secs(1));
    assert!(!folder.started("B"));
    let out = folder.output(&["cancel", "--thread", "Bench"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(finish(&mut bench, LONG), 4);
    assert_eq!(finish(&mut take, LONG), 0);
    assert_eq!(finish(&mut b, LONG), 0);
}

#[test]
fn a_command_that_goes_ahead_of_a_run_alone_starts_at_its_turn() {
    let folder = Folder::new("early-passes-alone");
    let mut frames = folder.hold("Frames", "light", "light-1.lock", &[]);
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut bench = folder.run("Bench", "local", 100, &["--alone"]);
    wait_until("the bench to have the free light slots", LONG, || {
        folder.has("Bench", &LIGHT[1..])
    });
    let mut b = folder.early("B", &me(), "patient", 0, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    std::thread::sleep(Duration::from_secs(1));
    assert!(!folder.started("B"), "the bench may be the next one to use the card");
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut b, LONG), 0, "the bench still waits for a light job");
    assert_eq!(folder.left("B", "beat"), None, "it was told of no turn to wait for");
    assert!(!folder.started("Bench"));
    folder.let_go("Frames", "light", &mut frames);
    assert_eq!(finish(&mut bench, LONG), 0);
}

#[test]
fn an_early_command_has_the_memory_limit_too() {
    let folder = Folder::new("early-memory");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &me(), "hog", 0, &["--memory-gb", "0.5"]);
    assert!(!matches!(finish(&mut b, LONG), 0 | 2));
    let line = folder.log_line("left", "B").unwrap();
    assert!(line.contains("GB of memory at once"), "{line}");
    folder.let_go("A", "local", &mut a);
}

#[test]
fn an_early_command_that_ends_before_its_turn_leaves_the_line_with_its_code() {
    let folder = Folder::new("early-done");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &me(), "sleeper", 0, &[]);
    assert_eq!(finish(&mut b, LONG), 0, "everything it needed was there already");
    let mut c = folder.early("C", &me(), "--no-such-option", 0, &[]);
    assert_eq!(finish(&mut c, LONG), 101, "its own exit code");
    assert_eq!(folder.took(), ["A"], "the card never waited for them");
    assert!(!folder.waiting("local", "B") && !folder.waiting("local", "C"));
    folder.let_go("A", "local", &mut a);
}

#[test]
fn a_cancel_stops_a_command_that_started_early() {
    let folder = Folder::new("early-cancel");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &me(), "script", 0, &[]);
    wait_until("B's command to start", LONG, || folder.left("B", "beat").is_some());
    let out = folder.output(&["cancel", "--thread", "B"]);
    assert_stopped(&folder, "B");
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(finish(&mut b, LONG), 4);
    folder.let_go("A", "local", &mut a);
}

/// The job of `thread` is gone, with what it had started.
fn assert_stopped(folder: &Folder, thread: &str) {
    let beats = folder.left(thread, "beat");
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(folder.left(thread, "beat"), beats, "it no longer runs");
}

#[test]
fn a_run_that_gives_up_waiting_stops_its_early_command() {
    let folder = Folder::new("early-give-up");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &me(), "script", 0, &["--wait-minutes", "0.1"]);
    wait_until("B's command to start", LONG, || folder.left("B", "beat").is_some());
    assert_eq!(finish(&mut b, LONG), 3);
    assert_eq!(folder.left("B", "turn"), None);
    assert_stopped(&folder, "B");
    folder.let_go("A", "local", &mut a);
}

#[test]
fn the_time_limit_of_an_early_command_counts_from_its_turn() {
    let folder = Folder::new("early-limit");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.early("B", &me(), "script", 60_000, &["--minutes", "0.05"]);
    wait_until("B's command to start", LONG, || folder.left("B", "beat").is_some());
    std::thread::sleep(Duration::from_millis(3500));
    assert!(b.try_wait().unwrap().is_none(), "its 3 s have not begun");
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut b, LONG), 5);
    assert!(folder.left("B", "turn").is_some(), "it had its turn");
    assert_stopped(&folder, "B");
    assert_eq!(folder.holder("gpu.lock"), None);
}

#[test]
fn the_cloud_lane_runs_ten_jobs_at_once() {
    let folder = Folder::new("cloud");
    let slots = [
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
    ];
    let mut running = Vec::new();
    for (at, slot) in slots.iter().enumerate() {
        let thread = format!("T{}", at + 1);
        running.push(folder.hold(&thread, "cloud", slot, &[]));
    }
    let mut eleventh = folder.run("T11", "cloud", 100, &[]);
    wait_until("the eleventh to wait", LONG, || folder.waiting("cloud", "T11"));
    std::thread::sleep(Duration::from_millis(400));
    assert!(folder.event("took", "T11").is_none(), "all ten cloud locks are held");
    for (at, take) in running.iter_mut().enumerate() {
        folder.let_go(&format!("T{}", at + 1), "cloud", take);
    }
    assert_eq!(finish(&mut eleventh, LONG), 0);
    assert!(folder.event("took", "T11").is_some());
}

#[test]
fn the_penpot_lane_gives_ten_threads_a_copy_each_and_a_gpu_release_keeps_them() {
    let folder = Folder::new("penpot");
    let mut takes = Vec::new();
    for (at, thread) in ["P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10"]
        .into_iter()
        .enumerate()
    {
        takes.push(folder.take(thread, &["--lane", "penpot", "--minutes", "5"]));
        let out = folder.output(&["wait", "--thread", thread, "--lane", "penpot", "--wait-minutes", "2"]);
        assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
        let slot = format!("penpot-{}.lock", at + 1);
        assert!(String::from_utf8_lossy(&out.stdout).contains(&format!("LOCKED {slot}")));
        assert_eq!(folder.holder(&slot).as_deref(), Some(thread));
    }
    let mut eleventh = folder.take("P11", &["--lane", "penpot", "--minutes", "5"]);
    wait_until("P11 to wait", LONG, || folder.waiting("penpot", "P11"));
    // A release without --lane looks at the GPU lanes only, so the Penpot slot stays held.
    let out = folder.output(&["release", "--thread", "P2"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(folder.holder("penpot-2.lock").as_deref(), Some("P2"));
    let out = folder.output(&["status"]);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(text.contains("penpot-3.lock: held by \"P3\""), "{text}");
    assert!(text.contains("penpot-10.lock: held by \"P10\""), "{text}");
    assert!(text.contains("1. \"P11\""), "{text}");
    let out = folder.output(&["release", "--thread", "P2", "--lane", "penpot"]);
    assert_eq!(out.status.code(), Some(0));
    let out = folder.output(&["wait", "--thread", "P11", "--lane", "penpot", "--wait-minutes", "2"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("LOCKED penpot-2.lock"));
    for thread in ["P1", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11"] {
        let out = folder.output(&["release", "--thread", thread, "--lane", "penpot"]);
        assert_eq!(out.status.code(), Some(0));
    }
    for child in takes.iter_mut().chain(std::iter::once(&mut eleventh)) {
        assert_eq!(finish(child, LONG), 0);
    }
}

#[test]
fn the_build_lane_runs_three_builds_at_once_in_the_order_they_asked() {
    let folder = Folder::new("build");
    let mut running = Vec::new();
    for (at, thread) in ["B1", "B2", "B3"].into_iter().enumerate() {
        running.push(folder.hold(thread, "build", &format!("build-{}.lock", at + 1), &[]));
    }
    let mut fourth = folder.run("B4", "build", 100, &[]);
    wait_until("the fourth to wait", LONG, || folder.waiting("build", "B4"));
    let mut fifth = folder.run("B5", "build", 100, &[]);
    wait_until("the fifth to wait", LONG, || folder.waiting("build", "B5"));
    std::thread::sleep(Duration::from_millis(400));
    assert!(folder.event("took", "B4").is_none(), "all three build locks are held");
    let out = folder.output(&["status", "--lane", "build"]);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(text.contains("build-2.lock: held by \"B2\""), "{text}");
    let first = text.find("1. \"B4\"").unwrap_or(usize::MAX);
    let second = text.find("2. \"B5\"").unwrap_or(usize::MAX);
    assert!(first < second && second < usize::MAX, "{text}");
    // The GPU's lock is another lane: a build never waits for it, or holds it.
    assert_eq!(folder.holder("gpu.lock"), None);
    // A release without --lane looks at the GPU lanes only, so the builds go on.
    let out = folder.output(&["release", "--thread", "B1"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(folder.holder("build-1.lock").as_deref(), Some("B1"));
    for (take, thread) in running.iter_mut().zip(["B1", "B2", "B3"]) {
        folder.let_go(thread, "build", take);
    }
    assert_eq!(finish(&mut fourth, LONG), 0);
    assert_eq!(finish(&mut fifth, LONG), 0);
    let (fourth_took, fifth_took) = (folder.event("took", "B4"), folder.event("took", "B5"));
    assert!(fourth_took.is_some() && fifth_took.is_some());
    assert!(fourth_took <= fifth_took, "first come, first served");
}

#[test]
fn status_shows_the_holder_and_the_line_in_order() {
    let folder = Folder::new("status");
    let mut take = folder.take("T", &["--minutes", "1"]);
    assert_eq!(folder.wait_locked("T").status.code(), Some(0));
    let mut b = folder.run("B", "local", 100, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    let mut c = folder.run("C", "local", 100, &[]);
    wait_until("C to wait", LONG, || folder.waiting("local", "C"));
    let out = folder.output(&["status", "--lane", "local"]);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(text.contains("gpu.lock: held by \"T\""), "{text}");
    let first = text.find("1. \"B\"").unwrap_or(usize::MAX);
    let second = text.find("2. \"C\"").unwrap_or(usize::MAX);
    assert!(first < second && second < usize::MAX, "{text}");
    let out = folder.output(&["release", "--thread", "T"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(finish(&mut take, LONG), 0);
    assert_eq!(finish(&mut b, LONG), 0);
    assert_eq!(finish(&mut c, LONG), 0);
}

/// On 2026-12-22 a test that looped without end took 47 GB, and the PC had 0 GB free.
#[cfg(windows)]
#[test]
fn a_job_past_its_memory_limit_ends_and_the_log_says_how_much_it_used() {
    let folder = Folder::new("memory");
    let me = std::env::current_exe().unwrap().display().to_string();
    let hog = [
        "run",
        "--lane",
        "build",
        "--memory-gb",
        "0.5",
        "--thread",
        "Hog",
        "--job",
        "a test without end",
        "--",
        &me,
        "hog",
        "--exact",
        "--ignored",
        "--quiet",
    ];
    let out = folder.output(&hog);
    assert!(!matches!(out.status.code(), Some(0 | 2)), "{:?}", out.status);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("0.5 GB"), "it names the limit: {stderr}");
    let line = folder.log_line("released", "Hog").unwrap();
    assert!(line.contains("GB of memory at once"), "{line}");
    // A job within its limit ends with its own code, and the log has its memory too.
    let small = [
        "run", "--lane", "build", "--thread", "Small", "--job", "small", "--", &me, "--list",
    ];
    let out = folder.output(&small);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let line = folder.log_line("released", "Small").unwrap();
    assert!(line.contains("MB of memory at once"), "{line}");
}

/// Most jobs are shell scripts, and Git's bash takes every program it starts out of a job object
/// that lets it: on 2026-12-22 a build had "14 MB of memory at once" in the log, and no limit.
#[cfg(windows)]
#[test]
fn the_memory_limit_holds_for_what_a_script_starts() {
    let folder = Folder::new("memory-script");
    let me = std::env::current_exe()
        .unwrap()
        .display()
        .to_string()
        .replace('\\', "/");
    let out = folder.output(&[
        "run",
        "--lane",
        "build",
        "--memory-gb",
        "0.5",
        "--thread",
        "Hog",
        "--job",
        "a script",
        "--",
        "C:/Program Files/Git/bin/bash.exe",
        "-c",
        "\"$0\" hog --exact --ignored --quiet && echo it had 1 GB",
        &me,
    ]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(!matches!(out.status.code(), Some(0 | 2)), "{:?} {said}", out.status);
    let line = folder.log_line("released", "Hog").unwrap();
    assert!(line.contains("GB of memory at once"), "{line}");
}

#[test]
fn a_command_that_cannot_start_frees_the_lock() {
    let folder = Folder::new("nostart");
    let out = folder.output(&[
        "run",
        "--thread",
        "A",
        "--job",
        "j",
        "--",
        "gpu-lock-test-no-such-program",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(folder.holder("gpu.lock"), None);
    assert!(folder.event("released", "A").is_some());
}

const MERGE: &[&str] = &["--priority", "merge"];

#[test]
fn a_merge_run_goes_ahead_of_every_normal_waiter_and_each_class_keeps_its_order() {
    let folder = Folder::new("merge-order");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut waiters = Vec::new();
    for (thread, extra) in [("N1", &[][..]), ("N2", &[][..]), ("M1", MERGE), ("M2", MERGE)] {
        waiters.push(folder.run(thread, "local", 300, extra));
        wait_until("each to wait", LONG, || folder.waiting("local", thread));
    }
    let text = folder.status("local");
    let order: Vec<usize> = ["1. \"M1\"", "2. \"M2\"", "3. \"N1\"", "4. \"N2\""]
        .iter()
        .map(|place| text.find(place).unwrap_or(usize::MAX))
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]) && order[3] < usize::MAX, "{text}");
    folder.let_go("A", "local", &mut a);
    for child in &mut waiters {
        assert_eq!(finish(child, LONG), 0);
    }
    assert_eq!(folder.took(), ["A", "M1", "M2", "N1", "N2"]);
    let released = folder.event("released", "A").unwrap();
    let took = folder.event("took", "M1").unwrap();
    assert!(
        (0..AT_ONCE_MS).contains(&gap(released, took)),
        "M1 took the lock the moment A let go"
    );
}

#[test]
fn a_merge_waiter_never_pre_empts_the_holder() {
    let folder = Folder::new("merge-holder");
    let mut take = folder.take("T", &["--minutes", "1"]);
    assert_eq!(folder.wait_locked("T").status.code(), Some(0));
    let mut merge = folder.run("M", "local", 100, MERGE);
    wait_until("M to wait", LONG, || folder.waiting("local", "M"));
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(folder.holder("gpu.lock").as_deref(), Some("T"), "the take still holds");
    assert!(take.try_wait().unwrap().is_none(), "the take still runs");
    assert!(folder.event("took", "M").is_none());
    assert!(folder.event("stale", "T").is_none() && folder.event("lost", "T").is_none());
    let out = folder.output(&["release", "--thread", "T"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(finish(&mut take, LONG), 0, "the take ended because it was released");
    assert_eq!(finish(&mut merge, LONG), 0);
    assert_eq!(folder.took(), ["T", "M"]);
}

#[test]
fn on_the_build_lane_a_merge_build_takes_the_first_slot_that_frees() {
    let folder = Folder::new("merge-build");
    let mut running = Vec::new();
    for (at, thread) in ["B1", "B2", "B3"].into_iter().enumerate() {
        running.push(folder.hold(thread, "build", &format!("build-{}.lock", at + 1), &[]));
    }
    let mut n4 = folder.run("N4", "build", 100, &[]);
    wait_until("N4 to wait", LONG, || folder.waiting("build", "N4"));
    let mut n5 = folder.run("N5", "build", 100, &[]);
    wait_until("N5 to wait", LONG, || folder.waiting("build", "N5"));
    let mut m6 = folder.run("M6", "build", 100, MERGE);
    wait_until("M6 to wait", LONG, || folder.waiting("build", "M6"));
    let text = folder.status("build");
    let first = text.find("1. \"M6\"").unwrap_or(usize::MAX);
    let second = text.find("2. \"N4\"").unwrap_or(usize::MAX);
    let third = text.find("3. \"N5\"").unwrap_or(usize::MAX);
    assert!(first < second && second < third && third < usize::MAX, "{text}");
    // The slot B1 lets go of goes to M6, then to N4 and N5, while B2 and B3 still hold theirs.
    folder.let_go("B1", "build", &mut running[0]);
    for child in [&mut m6, &mut n4, &mut n5] {
        assert_eq!(finish(child, LONG), 0);
    }
    assert_eq!(folder.took(), ["B1", "B2", "B3", "M6", "N4", "N5"]);
    let m6_line = folder.log_line("took", "M6").unwrap();
    assert!(m6_line.contains(" build-1.lock took "), "{m6_line}");
    folder.let_go("B2", "build", &mut running[1]);
    folder.let_go("B3", "build", &mut running[2]);
}

#[test]
fn status_and_the_log_show_the_class() {
    let folder = Folder::new("merge-status");
    let mut take = folder.take("T", &["--minutes", "1", "--priority", "merge"]);
    assert_eq!(folder.wait_locked("T").status.code(), Some(0));
    let mut b = folder.run("B", "local", 100, &[]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    let mut c = folder.run("C", "local", 100, MERGE);
    wait_until("C to wait", LONG, || folder.waiting("local", "C"));
    let text = folder.status("local");
    assert!(text.contains("gpu.lock: held by \"T\" for "), "{text}");
    assert!(text.contains(" (take, merge): renders, until "), "{text}");
    assert!(text.contains("1. \"C\" waiting "), "{text}");
    assert!(text.contains(" (run, merge): sleep"), "{text}");
    assert!(text.contains("2. \"B\" waiting "), "{text}");
    assert!(text.contains(" (run, normal): sleep"), "{text}");
    let out = folder.output(&["release", "--thread", "T"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(finish(&mut take, LONG), 0);
    assert_eq!(finish(&mut b, LONG), 0);
    assert_eq!(finish(&mut c, LONG), 0);
    for (event, thread, class) in [
        ("queued", "T", "merge"),
        ("took", "T", "merge"),
        ("released", "T", "merge"),
        ("queued", "C", "merge"),
        ("took", "C", "merge"),
        ("released", "C", "merge"),
        ("queued", "B", "normal"),
        ("took", "B", "normal"),
        ("released", "B", "normal"),
    ] {
        let line = folder.log_line(event, thread).unwrap_or_default();
        assert!(line.contains(&format!("priority {class}")), "{event} {thread}: {line}");
    }
    let line = folder.log_line("took", "C").unwrap();
    assert!(line.contains("\"C\" (sleep)"), "the thread and the job: {line}");
    assert_eq!(folder.took(), ["T", "C", "B"]);
}

#[test]
fn a_waiter_an_older_gpu_lock_queued_counts_as_normal() {
    let folder = Folder::new("merge-older");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    // A place as the gpu-lock shipped before 2026-12-09 writes it: no `priority:` line, its
    // `.live` locked for as long as its process lives (here, this handle).
    let dir = folder.0.join("gpu-queue").join("local");
    let id = "000000000000000000000001-0000000001";
    let live = fs::File::create(dir.join(format!("{id}.live"))).unwrap();
    live.try_lock().unwrap();
    fs::write(
        dir.join(format!("{id}.ticket")),
        "thread: Old\njob: an older job\nkind: run\njoined: 1796837312\npid: 34400\n",
    )
    .unwrap();
    let mut n = folder.run("N", "local", 100, &[]);
    wait_until("N to wait", LONG, || folder.waiting("local", "N"));
    let mut m = folder.run("M", "local", 100, MERGE);
    wait_until("M to wait", LONG, || folder.waiting("local", "M"));
    let text = folder.status("local");
    let order: Vec<usize> = ["1. \"M\"", "2. \"Old\"", "3. \"N\""]
        .iter()
        .map(|place| text.find(place).unwrap_or(usize::MAX))
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]) && order[2] < usize::MAX, "{text}");
    assert!(
        text.contains("\"Old\" waiting ") && text.contains(" (run, normal): an older job"),
        "{text}"
    );
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut m, LONG), 0);
    // The older place's process goes away without taking its turn: it leaves the line.
    drop(live);
    assert_eq!(finish(&mut n, LONG), 0);
    assert_eq!(folder.took(), ["A", "M", "N"]);
    assert!(!dir.join(format!("{id}.ticket")).exists(), "the dead place was removed");
}

const GOLDENS: &[&str] = &["--job", "goldens twice on lavapipe"];

/// Long enough for a waiter to take a slot it should have left alone.
const A_FEW_LOOKS: Duration = Duration::from_secs(3);

#[test]
fn two_merge_builds_run_while_ram_is_short_and_a_third_starts_once_it_is_not() {
    let folder = Folder::new("ram-third");
    folder.free_ram(500);
    let mut m1 = folder.hold("M1", "build", "build-1.lock", MERGE);
    let mut m2 = folder.hold("M2", "build", "build-2.lock", MERGE);
    let mut m3 = folder.run("M3", "build", 100, MERGE);
    wait_until("M3 to wait", LONG, || folder.waiting("build", "M3"));
    std::thread::sleep(A_FEW_LOOKS);
    assert!(
        folder.event("took", "M3").is_none(),
        "a third build waits while RAM is short"
    );
    let text = folder.status("build");
    assert!(text.contains("build-3.lock: free"), "{text}");
    assert!(text.contains("a third build needs 5 GB"), "it says why: {text}");
    folder.free_ram(5_200);
    assert_eq!(finish(&mut m3, LONG), 0);
    let took = folder.log_line("took", "M3").unwrap();
    assert!(
        took.contains(" build-3.lock took "),
        "it ran beside the other two: {took}"
    );
    folder.let_go("M1", "build", &mut m1);
    folder.let_go("M2", "build", &mut m2);
}

#[test]
fn a_normal_build_needs_3_gb_beside_another_one_but_always_starts_in_an_empty_lane() {
    let folder = Folder::new("ram-normal");
    folder.free_ram(500);
    let mut n1 = folder.hold("N1", "build", "build-1.lock", &[]);
    let mut n2 = folder.run("N2", "build", 100, &[]);
    wait_until("N2 to wait", LONG, || folder.waiting("build", "N2"));
    std::thread::sleep(A_FEW_LOOKS);
    assert!(
        folder.event("took", "N2").is_none(),
        "a second normal build waits while RAM is short"
    );
    // A merge build goes ahead of it and starts, however short RAM is.
    let mut m3 = folder.hold("M3", "build", "build-2.lock", MERGE);
    folder.let_go("M3", "build", &mut m3);
    assert!(folder.event("took", "N2").is_none());
    folder.free_ram(4_000);
    assert_eq!(finish(&mut n2, LONG), 0);
    let took = folder.log_line("took", "N2").unwrap();
    assert!(took.contains(" build-2.lock took "), "it ran beside N1: {took}");
    folder.let_go("N1", "build", &mut n1);
}

#[test]
fn a_third_golden_run_waits_and_the_next_build_in_line_goes_first() {
    let folder = Folder::new("goldens");
    let mut g1 = folder.hold("G1", "build", "build-1.lock", GOLDENS);
    let mut g2 = folder.hold("G2", "build", "build-2.lock", GOLDENS);
    let mut g3 = folder.run("G3", "build", 100, GOLDENS);
    wait_until("G3 to wait", LONG, || folder.waiting("build", "G3"));
    std::thread::sleep(A_FEW_LOOKS);
    assert!(folder.event("took", "G3").is_none(), "two golden runs at once, no more");
    let mut b4 = folder.run("B4", "build", 100, &[]);
    assert_eq!(finish(&mut b4, LONG), 0);
    assert!(folder.event("took", "G3").is_none(), "two still run");
    folder.let_go("G1", "build", &mut g1);
    assert_eq!(finish(&mut g3, LONG), 0);
    folder.let_go("G2", "build", &mut g2);
    assert_eq!(folder.took(), ["G1", "G2", "B4", "G3"]);
}

#[test]
fn a_run_that_gave_up_waiting_and_comes_back_has_its_old_place() {
    let folder = Folder::new("kept");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let mut b = folder.run("B", "local", 100, &["--wait-minutes", "0.05"]);
    wait_until("B to wait", LONG, || folder.waiting("local", "B"));
    let mut c = folder.run("C", "local", 100, &[]);
    wait_until("C to wait", LONG, || folder.waiting("local", "C"));
    assert_eq!(finish(&mut b, LONG), 3, "it gave up waiting");
    assert!(!folder.waiting("local", "B"), "it holds nobody up while it is away");
    let mut b = folder.run("B", "local", 100, &[]);
    wait_until("B to wait again", LONG, || folder.waiting("local", "B"));
    let text = folder.status("local");
    let first = text.find("1. \"B\"").unwrap_or(usize::MAX);
    let second = text.find("2. \"C\"").unwrap_or(usize::MAX);
    assert!(first < second && second < usize::MAX, "{text}");
    folder.let_go("A", "local", &mut a);
    assert_eq!(finish(&mut b, LONG), 0);
    assert_eq!(finish(&mut c, LONG), 0);
    assert_eq!(folder.took(), ["A", "B", "C"]);
}

#[test]
fn a_run_far_back_in_line_leaves_when_told_and_moves_up_with_the_line() {
    let folder = Folder::new("far-back");
    let mut a = folder.hold("A", "local", "gpu.lock", &[]);
    let names = ["W1", "W2", "W3", "W4", "W5"];
    let mut waiters: Vec<Child> = Vec::new();
    for thread in names {
        waiters.push(folder.run(thread, "local", 100, &[]));
        wait_until("each to wait", LONG, || folder.waiting("local", thread));
    }
    let out = folder.output(&["cancel", "--thread", "W4"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(finish(&mut waiters[3], LONG), 4);
    folder.let_go("A", "local", &mut a);
    for at in [0, 1, 2, 4] {
        assert_eq!(finish(&mut waiters[at], LONG), 0);
    }
    assert_eq!(folder.took(), ["A", "W1", "W2", "W3", "W5"]);
    for (before, after) in [("A", "W1"), ("W1", "W2"), ("W2", "W3"), ("W3", "W5")] {
        let gap = gap(
            folder.event("released", before).unwrap(),
            folder.event("took", after).unwrap(),
        );
        assert!(
            (0..AT_ONCE_MS).contains(&gap),
            "{after} took the lock {gap} ms after {before} released it"
        );
    }
}
