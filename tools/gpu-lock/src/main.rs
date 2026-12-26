#![forbid(unsafe_code)]
//! `gpu-lock`: the first-come-first-served queue for the GPU lock files that the threads share
//! (`SKILLS.md` section 5; how it works: `tools/gpu-lock/README.md`).
//!
//! TJX, 2026-11-28: "as soon as gpu lock is off the next task that needs the gpu uses it". Every
//! GPU job waits in its lane's queue, and the lock goes to the first in line within one poll
//! (0.2 s) of its release. A `--priority merge` waiter (a dash at its closing review, panel or
//! merge gate) is in line ahead of every normal one, but never stops the holder (TJX,
//! 2026-12-09, after a tool job took the card ahead of a merge render that had waited an hour:
//! "never let this happen again"). Jobs that hardly use the card have a lane of their own beside
//! it, `light`, and a measurement gets the card to itself with `--alone`. A holder whose process dies
//! frees the lock at once, and every hold has a time limit, so a crashed or forgotten holder cannot
//! block the others. A `run` has a memory limit too, so a job that loops without end cannot take
//! the PC's memory from everybody else. The same queue also
//! hands out the Penpot copies and the threads' cargo builds: two at a time, and a third while
//! enough RAM is free.

mod clock;
mod early;
mod memory;
mod queue;
mod ram;

use std::cell::OnceCell;
use std::ffi::OsStr;
use std::fmt;
use std::io::Write;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Duration;

use early::Early;
use memory::Memory;
use queue::{Alone, Held, Hold, Home, Kind, Lane, Pause, Place, Priority, Slot, Tick, View, Wait, Who};

const USAGE: &str = "\
gpu-lock: the queue for the GPU, Penpot and build lock files (SKILLS.md section 5): first come,
first served, with merge waiters ahead of normal ones

  gpu-lock run --thread <name> --job <what> [--lane local|light|cloud|penpot|build] [--alone | --early <program>] [--priority normal|merge] [--minutes N] [--wait-minutes N] [--memory-gb N] -- <command> [args...]
      Waits its turn, holds the lane's lock file for exactly as long as the command runs, and
      exits with the command's exit code. Start it in the background: the wait can be long.
      A command without a folder is looked up in your PATH first. From PowerShell or cmd, write
      \"C:/Program Files/Git/bin/bash.exe\" for a shell script: `bash` is WSL's there.
      --minutes is the time limit (default 15, or 30 on the build lane; at most 240): at the limit the command and
      everything it started are stopped, and the lock is released. A run of a thread that holds
      the lane with `take` runs at once.
      --memory-gb is the memory limit (default 24, or 40 on the local lane; at most 64): the
      command and everything it started may have that much in use at once, RAM and pagefile
      together, and Windows refuses them more. The log has the most that each job had in use.

  gpu-lock take --thread <name> --job <what> [--lane local|light|cloud|penpot|build] [--priority normal|merge] [--minutes N] [--wait-minutes N]
      Waits its turn, prints LOCKED, and holds the lock until `release` or the time limit
      (default 15 minutes, or 30 on the build lane; at most 240). For several commands, or the Blender MCP. It keeps
      running while it holds, so start it in the background, then use `wait`.

  gpu-lock wait --thread <name> [--lane local|light|cloud|penpot|build] [--wait-minutes N]
      Returns with LOCKED as soon as the thread's `take` holds the lock.

  gpu-lock release --thread <name> [--lane local|light|cloud|penpot|build]
      Lets go of the thread's `take` (also one still waiting) and of a lock file it made by hand.

  gpu-lock cancel --thread <name> [--lane local|light|cloud|penpot|build]
      Leaves the queue for every run and take of the thread, and stops its running jobs.

  gpu-lock status [--lane local|light|cloud|penpot|build]
      Who holds each lock file, and who waits, in order, each with its class (normal or merge).

--priority merge (default normal) puts a run or take in line ahead of every normal waiter, after
the merge waiters already there; it never stops the holder. Only a dash chat whose next step is
its closing review, review panel or merge gate, or an orchestrator gating one, may use it. The
log records the class of every queue, take and release, with the thread and the job.

The local lane is the PC's card (gpu.lock), one job at a time: ComfyUI, Blender, and every
measurement. The light lane (light-1.lock to light-3.lock) is for jobs that hardly use the card, two
at a time beside the local one, and a third with 3 GB of RAM free: preview-export, sequences,
before and after frames.
--alone is for a run on the local lane that measures (the live bench, bench-render): it needs the
card and every light slot. While it is the first in line for the card it takes the light slots,
and then the card. The light jobs that were in line before it go first, for 10 minutes at most and
not while the card would stand idle for them. Until it has all the slots, the next job in line for
the card goes first, so the card never stands idle for it. It gives the light slots back when a
merge job goes ahead of it, when the job on the card needs one itself (a light job started by the
same thread), and when one job keeps the card for 20 minutes after it had them all.
--early is for a run on the local lane that has work for the processor before its first picture: a
plate job. It starts the command as soon as the run is next in line, while the job before it still
uses the card. <program> is the asset-forge.exe (or the script) in the command that waits for the
card by itself; gpu-lock looks into it, and one that cannot wait starts at its turn. So does a
command while less than 4 GB of RAM is free, beside or behind a run that is --alone, and while
another early command waits. --minutes counts from the turn. A command that ends before its turn leaves the
line with its own exit code, and the card never waits for it.
The cloud lane is the pool of up to five pods with
two jobs each (gpu-cloud.lock, gpu-cloud-2.lock to gpu-cloud-10.lock); the penpot lane is the ten
local Penpot MCP copies (penpot-1.lock to penpot-10.lock: slot n is the MCP server penpot-n;
docs/design/PENPOT.md); the build lane is the cargo builds (build-1.lock to build-3.lock), so
that the threads' compiles do not run the PC out of memory:
  gpu-lock run --lane build --thread <name> --job <what> -- cargo test -p <crate>
Two builds run at a time, and a third starts only with 5 GB of RAM free. A normal build starts
beside another one only with 3 GB free. At most two golden runs go at once (a job that names
goldens or lavapipe); the next other build in line goes first. So a build slot can be free while
builds wait; the waiting run says why.
--wait-minutes gives up after N minutes. The place is kept for 15 minutes: the thread's next run
or take on the lane, in the same class, comes back to it.
Without --lane, wait, release and cancel look at the GPU lanes only, and status shows every lane. The files are in %USERPROFILE%\\Documents\\Dash_Tools\\, and the log of every take
and release is gpu-queue\\log.txt there.

Exit codes: the command's own for `run`; 2 for a wrong command line; 3 when --wait-minutes ran
out; 4 when cancelled or released before or during the job; 5 when the time limit stopped it;
6 when another run's lock file took its slot (it stopped so that one job uses the card).
";

const EXIT_FAILED: i32 = 1;
const EXIT_USAGE: i32 = 2;
const EXIT_GAVE_UP: i32 = 3;
const EXIT_CANCELLED: i32 = 4;
const EXIT_LIMIT: i32 = 5;
const EXIT_LOST: i32 = 6;

const RUN_MINUTES: f64 = 15.0;
const TAKE_MINUTES: f64 = 15.0;
/// The build lane's default for both: a cold workspace build takes longer than a render.
const BUILD_MINUTES: f64 = 30.0;
const MAX_MINUTES: f64 = 240.0;

/// The memory limit of a job in GB. A test on 2026-12-22 took 47 GB; a workspace gate needs about 6.
const MEMORY_GB: f64 = 24.0;
/// The same for the PC's card: ComfyUI alone had 22 GB in use at the most (2026-12-22), and a
/// server that a job starts counts to that job.
const CARD_MEMORY_GB: f64 = 40.0;
const MAX_MEMORY_GB: f64 = 64.0;

/// The time limit of a hold in seconds: `--minutes`, or the lane's default (`other` for every
/// lane but the build lane).
fn limit_secs(opts: &Opts, lane: Lane, other: f64) -> u64 {
    let default = if lane == Lane::Build { BUILD_MINUTES } else { other };
    secs(opts.minutes.unwrap_or(default))
}

/// How long `release` and `cancel` wait for the runs they asked to go. A run far back in line looks
/// every 6 s at the slowest ([`queue::pace`]), and `taskkill` needed up to 20 s to stop a job's
/// processes on the PC at full load (2026-12-22).
const LET_GO: Duration = Duration::from_secs(60);

/// How long `wait` looks for a `take` that was started a moment before it.
const WAIT_FOR_TAKE_TO_JOIN: Duration = Duration::from_secs(5);

/// A failure, with the exit code it ends the program with.
#[derive(Debug)]
struct Fail {
    code: i32,
    message: String,
}

impl Fail {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            code: EXIT_USAGE,
            message: message.into(),
        }
    }

    fn io(doing: &str, error: &std::io::Error) -> Self {
        Self {
            code: EXIT_FAILED,
            message: format!("{doing}: {error}"),
        }
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// The command line after the command's name.
#[derive(Debug, Default)]
struct Opts {
    lane: Option<Lane>,
    thread: Option<String>,
    job: Option<String>,
    minutes: Option<f64>,
    wait_minutes: Option<f64>,
    priority: Option<Priority>,
    alone: bool,
    early: Option<String>,
    memory_gb: Option<f64>,
    command: Vec<String>,
}

impl Opts {
    fn lane(&self) -> Lane {
        self.lane.unwrap_or(Lane::Local)
    }

    /// The class a `run` or `take` waits in: `--priority`, or `normal`.
    fn priority(&self) -> Priority {
        self.priority.unwrap_or_default()
    }

    /// The lanes `wait`, `release` and `cancel` look at: `--lane`, or else the GPU lanes.
    fn lanes(&self) -> Vec<Lane> {
        self.lane.map_or_else(|| Lane::GPU.to_vec(), |lane| vec![lane])
    }

    /// The lanes `status` shows: `--lane`, or else every lane.
    fn status_lanes(&self) -> Vec<Lane> {
        self.lane.map_or_else(|| Lane::ALL.to_vec(), |lane| vec![lane])
    }

    fn thread(&self) -> Result<String, Fail> {
        self.thread
            .as_deref()
            .map(|thread| Who::new(thread, "").thread)
            .filter(|thread| !thread.is_empty())
            .ok_or_else(|| Fail::usage("--thread <name> is required: the name of your thread"))
    }

    fn who(&self) -> Result<Who, Fail> {
        let thread = self.thread()?;
        let job = self
            .job
            .as_deref()
            .map(str::trim)
            .filter(|job| !job.is_empty())
            .ok_or_else(|| Fail::usage("--job <what> is required: what the job is"))?;
        Ok(Who::new(&thread, job))
    }

    /// The memory limit of a run's job, in bytes: `--memory-gb`, or the lane's default.
    fn memory(&self) -> u64 {
        let default = if self.lane() == Lane::Local {
            CARD_MEMORY_GB
        } else {
            MEMORY_GB
        };
        memory::bytes(self.memory_gb.unwrap_or(default))
    }

    /// The time `--wait-minutes` runs out, in seconds since the epoch.
    fn give_up_at(&self) -> Option<u64> {
        self.wait_minutes
            .map(|minutes| clock::now_secs().saturating_add(secs(minutes)))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match dispatch(&args) {
        Ok(code) => code,
        Err(fail) => {
            eprintln!("gpu-lock: {fail}");
            fail.code
        }
    };
    std::process::exit(code);
}

fn dispatch(args: &[String]) -> Result<i32, Fail> {
    let Some((command, rest)) = args.split_first() else {
        print!("{USAGE}");
        return Ok(EXIT_USAGE);
    };
    if matches!(command.as_str(), "-h" | "--help" | "help") {
        print!("{USAGE}");
        return Ok(0);
    }
    let opts = parse(rest, command == "run")?;
    if opts.priority.is_some() && !matches!(command.as_str(), "run" | "take") {
        return Err(Fail::usage(
            "--priority is for `run` and `take` (it sets their place in line); `wait` follows the take's own",
        ));
    }
    if opts.memory_gb.is_some() && command != "run" {
        return Err(Fail::usage("--memory-gb is for a `run`: only it starts a job"));
    }
    if opts.alone && (command != "run" || opts.lane() != Lane::Local) {
        return Err(Fail::usage(
            "--alone is for a `run` on the local lane: it takes the card and every light slot",
        ));
    }
    if opts.early.is_some() && (command != "run" || opts.lane() != Lane::Local || opts.alone) {
        return Err(Fail::usage(
            "--early is for a `run` on the local lane that is not --alone: it starts before the card is free",
        ));
    }
    let home = Home::from_env()
        .ok_or_else(|| Fail::usage("neither USERPROFILE nor HOME is set, so the lock folder is unknown"))?;
    match command.as_str() {
        "run" => run(&home, &opts),
        "take" => take(&home, &opts),
        "wait" => wait_for_take(&home, &opts),
        "release" => let_go(&home, &opts, Scope::Takes),
        "cancel" => let_go(&home, &opts, Scope::Everything),
        "status" => status(&home, &opts),
        other => Err(Fail::usage(format!("unknown command `{other}`; see `gpu-lock --help`"))),
    }
}

fn parse(args: &[String], takes_command: bool) -> Result<Opts, Fail> {
    let mut opts = Opts::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--" {
            if !takes_command {
                return Err(Fail::usage("only `run` takes a command after `--`"));
            }
            opts.command = rest.cloned().collect();
            break;
        }
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or_else(|| Fail::usage(format!("{arg} needs a value")))
        };
        match arg.as_str() {
            "--lane" => {
                let text = value()?;
                opts.lane = Some(Lane::parse(&text).ok_or_else(|| {
                    Fail::usage(format!("--lane is local, light, cloud, penpot or build, not `{text}`"))
                })?);
            }
            "--alone" => opts.alone = true,
            "--early" => opts.early = Some(value()?),
            "--thread" => opts.thread = Some(value()?),
            "--job" => opts.job = Some(value()?),
            "--minutes" => opts.minutes = Some(up_to(MAX_MINUTES, "minutes", &value()?, arg)?),
            "--wait-minutes" => opts.wait_minutes = Some(up_to(MAX_MINUTES, "minutes", &value()?, arg)?),
            "--memory-gb" => opts.memory_gb = Some(up_to(MAX_MEMORY_GB, "GB", &value()?, arg)?),
            "--priority" => {
                let text = value()?;
                opts.priority = Some(
                    Priority::parse(&text)
                        .ok_or_else(|| Fail::usage(format!("--priority is normal or merge, not `{text}`")))?,
                );
            }
            other => return Err(Fail::usage(format!("unknown option `{other}`; see `gpu-lock --help`"))),
        }
    }
    Ok(opts)
}

/// The value of a `flag` that takes a number of `unit`, more than 0 and at most `most`.
fn up_to(most: f64, unit: &str, text: &str, flag: &str) -> Result<f64, Fail> {
    let number: f64 = text
        .trim()
        .parse()
        .map_err(|_| Fail::usage(format!("{flag} takes a number of {unit}, not `{text}`")))?;
    if number.is_nan() || number <= 0.0 || number > most {
        return Err(Fail::usage(format!("{flag} is more than 0 and at most {most}")));
    }
    Ok(number)
}

/// Whole seconds, at least one.
fn secs(minutes: f64) -> u64 {
    Duration::try_from_secs_f64(minutes * 60.0).map_or(1, |span| span.as_secs().max(1))
}

/// Prints where a waiting run stands: when its place or the holders change, and once a minute.
#[derive(Default)]
struct Progress {
    last: String,
    at: u64,
}

impl Progress {
    /// `more` is what else there is to say, or nothing.
    fn show(&mut self, view: &View, id: &str, pause: Option<Pause>, more: &str) {
        let Some(place) = view.place_of(id) else {
            return;
        };
        let holders: Vec<(&str, &queue::SlotLock)> = view
            .slots
            .iter()
            .filter_map(|(name, slot)| match slot {
                Slot::Held(lock) => Some((*name, lock)),
                Slot::Stale(..) | Slot::Free => None,
            })
            .collect();
        // The kind of pause, without its number, so that not every reading is a new line.
        let paused = pause.map(|why| std::mem::discriminant(&why));
        let key = format!(
            "{place} {paused:?} {more} {}",
            holders
                .iter()
                .map(|(name, lock)| format!("{name}={}", lock.who.thread))
                .collect::<Vec<_>>()
                .join(",")
        );
        let now = clock::now_secs();
        if key == self.last && now < self.at.saturating_add(60) {
            return;
        }
        let held = holders
            .iter()
            .map(|(name, lock)| {
                format!(
                    "{name} held by \"{}\" for {} ({})",
                    lock.who.thread,
                    clock::span(lock.held),
                    lock.who.job
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        let mut line = if place == 1 {
            "next in line".to_owned()
        } else {
            format!("{} ahead in line", place - 1)
        };
        if let Some(why) = pause {
            line.push_str(&format!("; a slot is free, but {why}"));
        }
        line.push_str(more);
        let separator = if held.is_empty() { "" } else { "; " };
        let class = if view.tickets.iter().any(|t| t.id == id && t.priority == Priority::Merge) {
            " with merge priority"
        } else {
            ""
        };
        // Never block or fail on a full or closed output pipe: the queue behind this run waits on it.
        let _ = writeln!(
            std::io::stdout(),
            "gpu-lock: waiting for the {} lane{class}, {line}{separator}{held}",
            view.lane.name()
        );
        self.last = key;
        self.at = now;
    }
}

/// Joins `lane`'s line, or comes back to the place kept for the thread when its last run gave up
/// waiting, and logs it.
fn join(home: &Home, opts: &Opts, who: Who, kind: Kind, limit: u64) -> Result<Place, Fail> {
    let (lane, priority) = (opts.lane(), opts.priority());
    let back = queue::kept_place(home, lane, &who.thread, priority);
    let again = if back.is_some() { "; back in its old place" } else { "" };
    let place =
        Place::join(home, lane, who, kind, priority, back).map_err(|error| Fail::io("joining the queue", &error))?;
    home.log(
        lane,
        "-",
        "queued",
        &place.who,
        &format!(
            "{}{}, limit {}; priority {}{again}",
            kind.name(),
            if opts.alone { " --alone" } else { "" },
            clock::span(limit),
            priority.name()
        ),
    );
    Ok(place)
}

/// Waits in line for `place`, showing progress. A wait that ends without the lock is an error
/// with its own exit code.
fn wait_in_line(home: &Home, mut place: Place, limit: u64, give_up_at: Option<u64>) -> Result<Held, Fail> {
    let hold = wait_in_line_with(home, &mut place, limit, give_up_at, &mut |_| ControlFlow::Continue(()))?;
    Ok(Held { place, hold })
}

/// The same for a caller that keeps the place: `look` sees every look at the line, and can break
/// the wait off.
fn wait_in_line_with(
    home: &Home,
    place: &mut Place,
    limit: u64,
    give_up_at: Option<u64>,
    look: &mut dyn FnMut(&View) -> ControlFlow<()>,
) -> Result<Hold, Fail> {
    let id = place.id().to_owned();
    let mut progress = Progress::default();
    let waited = queue::wait_turn(home, place, limit, give_up_at, &mut |view, pause| {
        progress.show(view, &id, pause, "");
        look(view)
    })
    .map_err(|error| Fail::io("taking the lock", &error))?;
    match waited {
        Wait::Took(hold) => Ok(hold),
        Wait::Asked => Err(asked_to_leave(home, place.lane, &place.who)),
        Wait::GaveUp => {
            place.keep();
            Err(gave_up(home, place.lane, &place.who))
        }
        Wait::Ended => Err(Fail {
            code: EXIT_FAILED,
            message: "the job ended before its turn".to_owned(),
        }),
    }
}

/// Waits until a run that is `--alone` has the whole card: every light slot, then the card's own slot, which comes
/// first in the answer. `card` is its place in the card's line, or `None` when its thread has the card already.
fn wait_for_the_whole_card(
    home: &Home,
    who: &Who,
    card: Option<Place>,
    limit: u64,
    give_up_at: Option<u64>,
) -> Result<Vec<Held>, Fail> {
    let mut progress = Progress::default();
    let all = Lane::Light.slots().len();
    let waited = queue::wait_alone(home, who, card, limit, give_up_at, &mut |view, id, has| {
        progress.show(view, id, None, &format!("; it has {has} of the {all} light slots"));
    })
    .map_err(|error| Fail::io("taking the card and every light slot", &error))?;
    match waited {
        Alone::Ready(held) => Ok(held),
        Alone::Asked => Err(asked_to_leave(home, Lane::Local, who)),
        Alone::GaveUp => Err(gave_up(home, Lane::Local, who)),
    }
}

fn asked_to_leave(home: &Home, lane: Lane, who: &Who) -> Fail {
    home.log(lane, "-", "left", who, "cancelled or released before its turn");
    Fail {
        code: EXIT_CANCELLED,
        message: "cancelled before its turn; nothing ran".to_owned(),
    }
}

fn gave_up(home: &Home, lane: Lane, who: &Who) -> Fail {
    home.log(lane, "-", "left", who, "gave up waiting (--wait-minutes)");
    Fail {
        code: EXIT_GAVE_UP,
        message: format!(
            "gave up waiting (--wait-minutes); nothing ran. Start it again within {} and it has its old place in line",
            clock::span(queue::KEPT_SECS)
        ),
    }
}

fn run(home: &Home, opts: &Opts) -> Result<i32, Fail> {
    refuse_wsls_bash(&opts.command, std::env::var_os("PATH").as_deref())?;
    let who = opts.who()?;
    let lane = opts.lane();
    let limit = limit_secs(opts, lane, RUN_MINUTES);
    let give_up_at = opts.give_up_at();
    let Some((program, args)) = opts.command.split_first() else {
        return Err(Fail::usage("run needs the command after `--`"));
    };
    let view = queue::scan(home, lane, None);
    // The thread's own `take`, or its hand-made lock file: the run goes under it, and ends with it.
    let own = view.held_by_hand_or_take(&who.thread).map(|slot| {
        println!("gpu-lock: \"{}\" already holds {slot}; running at once", who.thread);
        let until = view
            .slots
            .iter()
            .find(|(name, _)| *name == slot)
            .and_then(|(_, state)| match state {
                Slot::Held(lock) => lock.until,
                Slot::Stale(..) | Slot::Free => None,
            });
        (slot, until)
    });
    // Everything this run starts is in its group, which is made at the first start: a run that only waits has none.
    let group = OnceCell::new();
    let memory = || group.get_or_init(|| Memory::limit(opts.memory()));
    let start = |slot: &str, turn: Option<&Path>| {
        memory();
        spawn(program, args, slot, turn)
    };
    let mut early = opts.early.as_deref().map(Early::new);
    let held = if opts.alone {
        let card = match own {
            Some(_) => None,
            None => Some(join(home, opts, who.clone(), Kind::Run, limit)?),
        };
        wait_for_the_whole_card(home, &who, card, limit, give_up_at)?
    } else if own.is_some() {
        Vec::new()
    } else {
        let place = join(home, opts, who.clone(), Kind::Run, limit)?;
        let waited = match &mut early {
            Some(early) => wait_early(home, place, limit, give_up_at, early, &|slot, turn| {
                start(slot, Some(turn)).ok()
            })?,
            None => ControlFlow::Continue(wait_in_line(home, place, limit, give_up_at)?),
        };
        match waited {
            ControlFlow::Continue(held) => vec![held],
            ControlFlow::Break(status) => return Ok(ended_early(home, lane, &who, status, memory())),
        }
    };
    if let Some(first) = held.first() {
        let slots: Vec<&str> = held.iter().map(|held| held.hold.slot).collect();
        println!(
            "LOCKED {} for \"{}\": {} (limit {}, until {}; released when the command ends)",
            slots.join(", "),
            first.place.who.thread,
            first.place.who.job,
            clock::span(limit),
            clock::hhmm(first.hold.until())
        );
    }
    let slot = own
        .map(|(slot, _)| slot)
        .or(held.first().map(|held| held.hold.slot))
        .unwrap_or_default();
    let until = own.and_then(|(_, until)| until);
    let begun = match early.and_then(Early::into_child) {
        // At work since the run was next in line: from now on it may use the card.
        Some(child) => tell_its_turn(child, &held),
        None => start(slot, None),
    };
    let child = match begun {
        Ok(child) => child,
        Err(fail) => {
            release_all(home, &held, "the command did not start");
            return Err(fail);
        }
    };
    for held in &held {
        held.hold.set_job(home, &held.place, child.id());
    }
    supervise(home, held, child, limit, until, memory())
}

/// Waits in line, and lets `early` start the command before its turn: `start` does it, in the slot it
/// will have and with the file that tells it its turn. A command that ends before that breaks the wait off.
fn wait_early(
    home: &Home,
    mut place: Place,
    limit: u64,
    give_up_at: Option<u64>,
    early: &mut Early,
    start: &dyn Fn(&str, &Path) -> Option<Child>,
) -> Result<ControlFlow<ExitStatus, Held>, Fail> {
    let (id, lane, who) = (place.id().to_owned(), place.lane, place.who.clone());
    let (turn, begun) = (place.turn_file(), place.early_file());
    let slot = lane.slots().first().copied().unwrap_or_default();
    let waited = wait_in_line_with(home, &mut place, limit, give_up_at, &mut |view| {
        let start = |free: u64| {
            // The others see it before the command is there, so that only one starts early.
            std::fs::write(&begun, "").ok()?;
            let Some(child) = start(slot, &turn) else {
                let _ = std::fs::remove_file(&begun);
                return None;
            };
            let free = ram::gb(free);
            home.log(
                lane,
                "-",
                "early",
                &who,
                &format!("next in line, {free} of RAM free: its processor work has started"),
            );
            let _ = writeln!(
                std::io::stdout(),
                "gpu-lock: next in line, {free} of RAM free: the command starts now and gets the card at its turn"
            );
            Some(child)
        };
        early.look(view, &id, || queue::measuring(home, view), start)
    });
    match waited {
        Ok(hold) => Ok(ControlFlow::Continue(Held { place, hold })),
        // The command goes before its place does: a `cancel` waits until the place is gone.
        Err(fail) => early.leave().map_or(Err(fail), |status| Ok(ControlFlow::Break(status))),
    }
}

/// Tells a command that was started early that it has the card now.
fn tell_its_turn(mut child: Child, held: &[Held]) -> Result<Child, Fail> {
    match held
        .iter()
        .try_for_each(|held| std::fs::write(held.place.turn_file(), ""))
    {
        Ok(()) => Ok(child),
        Err(error) => {
            stop_tree(&mut child);
            Err(Fail::io("telling the job that its turn has come", &error))
        }
    }
}

/// Logs a command that was started early and ended before its turn, and gives its exit code.
fn ended_early(home: &Home, lane: Lane, who: &Who, status: ExitStatus, memory: &Memory) -> i32 {
    let code = code_of(status);
    home.log(
        lane,
        "-",
        "left",
        who,
        &format!("the job ended before its turn ({}){}", describe(status), memory.note()),
    );
    if let Some(hint) = memory.hint().filter(|_| code != 0) {
        eprintln!("gpu-lock: {hint}");
    }
    code
}

/// Lets go of the slots of a run, the light ones of an `--alone` run first: the next of its kind needs those before
/// the card.
fn release_all(home: &Home, held: &[Held], why: &str) {
    for Held { place, hold } in held.iter().rev() {
        hold.release(home, place, why);
    }
}

/// Runs the job to its end, its time limit, or a `cancel`, and releases what it holds. A run under its own thread's
/// `take` (or hand-made lock file) also ends at that hold's time limit, `until`.
fn supervise(
    home: &Home,
    mut held: Vec<Held>,
    mut child: Child,
    limit: u64,
    until: Option<u64>,
    memory: &Memory,
) -> Result<i32, Fail> {
    let slots: Vec<&str> = held.iter().map(|held| held.hold.slot).collect();
    let slots = slots.join(", ");
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let code = code_of(status);
                release_all(
                    home,
                    &held,
                    &format!("the job ended ({}){}", describe(status), memory.note()),
                );
                if let Some(hint) = memory.hint().filter(|_| code != 0) {
                    eprintln!("gpu-lock: {hint}");
                }
                return Ok(code);
            }
            Ok(None) => {}
            Err(error) => {
                stop_tree(&mut child);
                release_all(home, &held, "lost track of the job");
                return Err(Fail::io("watching the job", &error));
            }
        }
        let tick = held
            .iter_mut()
            .map(|held| held.hold.tick(home, &mut held.place))
            .find(|tick| *tick != Tick::Keep)
            .unwrap_or(Tick::Keep);
        match tick {
            Tick::Keep => {}
            Tick::Asked => {
                stop_tree(&mut child);
                release_all(home, &held, "cancelled; the job was stopped");
                eprintln!("gpu-lock: cancelled; the job was stopped and {slots} released");
                return Ok(EXIT_CANCELLED);
            }
            Tick::Limit => {
                stop_tree(&mut child);
                release_all(home, &held, "time limit; the job was stopped");
                eprintln!(
                    "gpu-lock: the {} time limit was reached; the job was stopped and {slots} released (raise it with --minutes)",
                    clock::span(limit)
                );
                return Ok(EXIT_LIMIT);
            }
            Tick::Lost => {
                stop_tree(&mut child);
                release_all(
                    home,
                    &held,
                    "another lock file is in one of its slots; the job was stopped",
                );
                eprintln!(
                    "gpu-lock: another run's lock file is in one of {slots}; the job was stopped so only one job uses it"
                );
                return Ok(EXIT_LOST);
            }
        }
        if until.is_some_and(|until| clock::now_secs() >= until) {
            stop_tree(&mut child);
            release_all(home, &held, "its take reached its time limit; the job was stopped");
            eprintln!("gpu-lock: the take this run went under reached its time limit; the job was stopped");
            return Ok(EXIT_LIMIT);
        }
        std::thread::sleep(queue::POLL);
    }
}

/// Waits in line, then holds the lock until `release` or the time limit. This process is the
/// holder, so it is started in the background; `wait` says when it holds.
fn take(home: &Home, opts: &Opts) -> Result<i32, Fail> {
    let who = opts.who()?;
    let lane = opts.lane();
    let limit = limit_secs(opts, lane, TAKE_MINUTES);
    if let Some(slot) = queue::scan(home, lane, None).held_by_hand_or_take(&who.thread) {
        println!("LOCKED {slot} (\"{}\" already holds it)", who.thread);
        return Ok(0);
    }
    let place = join(home, opts, who, Kind::Take, limit)?;
    let Held { mut place, hold } = wait_in_line(home, place, limit, opts.give_up_at())?;
    println!(
        "LOCKED {} for \"{}\": {} (until {}); held until `gpu-lock release --thread \"{}\"`",
        hold.slot,
        place.who.thread,
        place.who.job,
        clock::hhmm(hold.until()),
        place.who.thread
    );
    loop {
        match hold.tick(home, &mut place) {
            Tick::Keep => std::thread::sleep(queue::POLL),
            Tick::Asked => {
                hold.release(home, &place, "released");
                println!("RELEASED {}", hold.slot);
                return Ok(0);
            }
            Tick::Limit => {
                hold.release(home, &place, "time limit");
                eprintln!(
                    "gpu-lock: the {} time limit was reached, so {} was released (raise it with --minutes)",
                    clock::span(limit),
                    hold.slot
                );
                return Ok(EXIT_LIMIT);
            }
            Tick::Lost => {
                eprintln!(
                    "gpu-lock: another run's lock file is in {}; this take no longer holds it",
                    hold.slot
                );
                return Ok(EXIT_LOST);
            }
        }
    }
}

/// Returns as soon as the thread's `take` holds a lock file.
fn wait_for_take(home: &Home, opts: &Opts) -> Result<i32, Fail> {
    let thread = opts.thread()?;
    let lanes = opts.lanes();
    let give_up_at = opts.give_up_at();
    let late = || give_up_at.is_some_and(|at| clock::now_secs() >= at);
    let started = std::time::Instant::now();
    let mut progress = Progress::default();
    loop {
        let mut in_line = false;
        let mut behind = usize::MAX;
        let glances = || lanes.iter().map(|&lane| queue::glance(home, lane)).collect::<Vec<_>>();
        // Before the look, so that whatever moves during it counts as new.
        let seen = glances();
        for &lane in &lanes {
            let view = queue::scan(home, lane, None);
            if let Some(slot) = view.held_by_hand_or_take(&thread) {
                println!("LOCKED {slot} (held by \"{thread}\")");
                return Ok(0);
            }
            let waiting = view
                .waiting()
                .find(|ticket| ticket.who.thread == thread && ticket.kind == Kind::Take)
                .map(|ticket| ticket.id.clone());
            if let Some(id) = waiting {
                in_line = true;
                behind = behind.min(view.behind(&id));
                // The take itself follows the free RAM; here it is only said what it waits for.
                progress.show(&view, &id, view.pause(&id, 0, &mut || None), "");
            }
        }
        if !in_line && started.elapsed() > WAIT_FOR_TAKE_TO_JOIN {
            return Err(Fail {
                code: EXIT_FAILED,
                message: format!(
                    "\"{thread}\" has no take in line or holding; start `gpu-lock take` first, in the background"
                ),
            });
        }
        if late() {
            eprintln!("gpu-lock: gave up waiting (--wait-minutes); the take is still in line");
            return Ok(EXIT_GAVE_UP);
        }
        if in_line {
            let (step, most) = queue::pace(behind, std::process::id());
            queue::rest(step, most, || late() || glances() != seen);
        } else {
            std::thread::sleep(queue::POLL);
        }
    }
}

/// What `release` and `cancel` let go of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    /// The thread's `take`s and hand-made lock files.
    Takes,
    /// Every run and take of the thread, and its hand-made lock files.
    Everything,
}

fn let_go(home: &Home, opts: &Opts, scope: Scope) -> Result<i32, Fail> {
    let thread = opts.thread()?;
    let mut asked: Vec<(Lane, String, String)> = Vec::new();
    let mut said = 0;
    for lane in opts.lanes() {
        let view = queue::scan(home, lane, None);
        for ticket in &view.tickets {
            if ticket.who.thread != thread || (scope == Scope::Takes && ticket.kind != Kind::Take) {
                continue;
            }
            queue::ask_release(home, lane, &ticket.id);
            let what = view.slot_of(&ticket.id).map_or_else(
                || format!("its place in the {} queue", lane.name()),
                |(slot, _)| slot.to_owned(),
            );
            asked.push((lane, ticket.id.clone(), what));
        }
        for (name, slot) in &view.slots {
            let lock = match slot {
                Slot::Held(lock) | Slot::Stale(lock, _) => lock,
                Slot::Free => continue,
            };
            if lock.ticket.is_none() && lock.who.thread == thread && std::fs::remove_file(home.slot(name)).is_ok() {
                home.log(
                    lane,
                    name,
                    "released",
                    &lock.who,
                    "a lock file made by hand, removed by its thread",
                );
                println!("RELEASED {name} (a lock file made by hand)");
                said += 1;
            }
        }
    }
    let mut left = asked.clone();
    let start = std::time::Instant::now();
    loop {
        left.retain(|(lane, id, _)| {
            queue::scan(home, *lane, None)
                .tickets
                .iter()
                .any(|ticket| &ticket.id == id)
        });
        if left.is_empty() || start.elapsed() > LET_GO {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    for (_, id, what) in &asked {
        if left.iter().all(|(_, still, _)| still != id) {
            println!("RELEASED {what}");
            said += 1;
        }
    }
    if !left.is_empty() {
        let names: Vec<&str> = left.iter().map(|(_, _, what)| what.as_str()).collect();
        return Err(Fail {
            code: EXIT_FAILED,
            message: format!(
                "asked to let go, but still held after {}: {}",
                clock::span(LET_GO.as_secs()),
                names.join(", ")
            ),
        });
    }
    if said == 0 {
        println!("nothing to let go of for \"{thread}\"");
    }
    Ok(0)
}

fn status(home: &Home, opts: &Opts) -> Result<i32, Fail> {
    let now = clock::now_secs();
    for lane in opts.status_lanes() {
        let view = queue::scan(home, lane, None);
        for (name, slot) in &view.slots {
            match slot {
                Slot::Free => println!("{name}: free"),
                Slot::Held(lock) => {
                    let until = lock.until.map_or_else(
                        || " (made by hand)".to_owned(),
                        |until| format!(", until {}", clock::hhmm(until)),
                    );
                    // How it holds and its class, for a lock file the queue wrote.
                    let class = lock.kind.map_or_else(String::new, |kind| {
                        format!(
                            " ({}, {})",
                            if kind == Kind::Take { "take" } else { "run" },
                            lock.priority.name()
                        )
                    });
                    println!(
                        "{name}: held by \"{}\" for {}{class}: {}{until}",
                        lock.who.thread,
                        clock::span(lock.held),
                        lock.who.job
                    );
                }
                Slot::Stale(lock, why) => println!(
                    "{name}: \"{}\" ({}) no longer counts: {}; the first in line takes it over",
                    lock.who.thread,
                    lock.who.job,
                    why.reason()
                ),
            }
        }
        let waiting: Vec<&queue::Ticket> = view.waiting().collect();
        if waiting.is_empty() {
            println!("  nobody waits for the {} lane", lane.name());
        } else if let Some(rules) = queue::rules(lane).filter(|_| view.open() > 0) {
            println!("  {rules}");
        }
        for (at, ticket) in waiting.iter().enumerate() {
            println!(
                "  {}. \"{}\" waiting {} ({}, {}{}): {}",
                at + 1,
                ticket.who.thread,
                clock::span(now.saturating_sub(ticket.joined)),
                if ticket.kind == Kind::Take { "take" } else { "run" },
                ticket.priority.name(),
                if ticket.early { ", at work already" } else { "" },
                ticket.who.job
            );
        }
    }
    Ok(0)
}

/// Starts the job. It learns which lock file it runs under from `GPU_LOCK_SLOT`, so asset-forge
/// books a cloud pod to this run's own thread. A job that starts before its `turn` also learns
/// the file that will tell it when it may use the card.
fn spawn(program: &str, args: &[String], slot: &str, turn: Option<&Path>) -> Result<Child, Fail> {
    let mut command = Command::new(program);
    command.args(args).env("GPU_LOCK_SLOT", slot);
    match turn {
        Some(file) => command.env(early::VARIABLE, file),
        None => command.env_remove(early::VARIABLE),
    };
    // A program without a folder is looked up in PATH first, as the calling shell does it, only when
    // the command has a PATH of its own. Otherwise Windows' own programs come first, and its `bash`
    // is WSL's.
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command.spawn().map_err(|error| Fail {
        code: EXIT_FAILED,
        message: format!("could not start `{program}`: {error}"),
    })
}

/// Refuses, before the wait, a job that could only die the second its turn comes: with the PATH of
/// PowerShell or cmd, `bash` is WSL's, which cannot open a `C:/` path. In Git Bash it is Git's.
fn refuse_wsls_bash(command: &[String], path: Option<&OsStr>) -> Result<(), Fail> {
    let Some((program, args)) = command.split_first() else {
        return Ok(());
    };
    let bash = ["bash", "bash.exe"]
        .iter()
        .any(|name| program.eq_ignore_ascii_case(name));
    if !cfg!(windows) || !bash || !args.iter().any(|arg| names_a_drive(arg)) {
        return Ok(());
    }
    let first = path
        .into_iter()
        .flat_map(std::env::split_paths)
        .find(|folder| folder.join("bash.exe").is_file())
        .map(|folder| folder.display().to_string().to_ascii_lowercase());
    match first {
        Some(folder) if !folder.contains("system32") && !folder.contains("windowsapps") => Ok(()),
        _ => Err(Fail::usage(
            "`bash` is WSL's here, and that cannot open a `C:/` path: write \"C:/Program Files/Git/bin/bash.exe\"",
        )),
    }
}

/// Whether an argument has a path like `C:/` in it (a web address has a word before its colon).
fn names_a_drive(arg: &str) -> bool {
    let bytes = arg.as_bytes();
    bytes.windows(3).enumerate().any(|(at, three)| {
        matches!(three, [letter, b':', b'/' | b'\\'] if letter.is_ascii_alphabetic())
            && !bytes[..at].last().is_some_and(u8::is_ascii_alphanumeric)
    })
}

fn code_of(status: ExitStatus) -> i32 {
    status.code().unwrap_or(EXIT_FAILED)
}

fn describe(status: ExitStatus) -> String {
    status
        .code()
        .map_or_else(|| "no exit code".to_owned(), |code| format!("exit code {code}"))
}

/// Stops a job and everything it started (`cargo` starts the program it runs, for example).
fn stop_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let taskkill = std::env::var_os("SystemRoot").map_or_else(
            || PathBuf::from("taskkill.exe"),
            |root| PathBuf::from(root).join("System32").join("taskkill.exe"),
        );
        let _ = Command::new(taskkill)
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn a_run_takes_its_command_after_the_double_dash() {
        let opts = parse(
            &args(&[
                "--thread",
                "T",
                "--job",
                "j",
                "--lane",
                "cloud",
                "--",
                "cargo",
                "--minutes",
                "3",
            ]),
            true,
        )
        .unwrap();
        assert_eq!(opts.lane(), Lane::Cloud);
        assert_eq!(opts.command, args(&["cargo", "--minutes", "3"]));
        assert_eq!(opts.minutes, None);
        assert_eq!(opts.who().unwrap(), Who::new("T", "j"));
    }

    #[test]
    fn wrong_command_lines_are_refused() {
        assert!(parse(&args(&["--lane", "moon"]), true).is_err());
        assert!(parse(&args(&["--minutes", "0"]), true).is_err());
        assert!(parse(&args(&["--minutes", "241"]), true).is_err());
        assert!(parse(&args(&["--minutes", "NaN"]), true).is_err());
        assert!(parse(&args(&["--thread"]), true).is_err());
        assert!(parse(&args(&["--", "cargo"]), false).is_err());
        assert!(parse(&args(&["--colour", "red"]), false).is_err());
        let opts = parse(&args(&["--job", "j"]), false).unwrap();
        assert!(opts.who().is_err(), "--thread is required");
        let opts = parse(&args(&["--thread", " ", "--job", "j"]), false).unwrap();
        assert!(opts.who().is_err(), "a blank thread name is refused");
    }

    #[test]
    fn priority_is_normal_unless_told_and_only_run_and_take_take_it() {
        let plain = parse(&args(&["--thread", "T", "--job", "j"]), false).unwrap();
        assert_eq!(plain.priority(), Priority::Normal);
        let merge = parse(&args(&["--priority", "merge", "--lane", "build"]), true).unwrap();
        assert_eq!(merge.priority(), Priority::Merge);
        assert_eq!(merge.lane(), Lane::Build);
        assert!(parse(&args(&["--priority", "urgent"]), true).is_err());
        assert!(parse(&args(&["--priority"]), true).is_err());
        for command in ["wait", "release", "cancel", "status"] {
            let fail = dispatch(&args(&[command, "--thread", "T", "--priority", "merge"])).unwrap_err();
            assert_eq!(fail.code, EXIT_USAGE, "{command}");
        }
        assert!(USAGE.contains("--priority normal|merge"));
        assert!(USAGE.contains("closing review, review panel or merge gate"));
    }

    #[test]
    fn minutes_become_whole_seconds() {
        assert_eq!(secs(60.0), 3600);
        assert_eq!(secs(0.05), 3);
        assert_eq!(secs(0.001), 1);
        assert_eq!(parse(&args(&["--minutes", "0.5"]), false).unwrap().minutes, Some(0.5));
    }

    #[test]
    fn the_build_lane_parses_and_holds_for_thirty_minutes_unless_told() {
        let build = parse(&args(&["--thread", "T", "--lane", "build"]), false).unwrap();
        assert_eq!(build.lane(), Lane::Build);
        assert_eq!(build.lanes(), vec![Lane::Build]);
        assert_eq!(limit_secs(&build, Lane::Build, RUN_MINUTES), 30 * 60);
        assert_eq!(limit_secs(&build, Lane::Build, TAKE_MINUTES), 30 * 60);
        let told = parse(&args(&["--lane", "build", "--minutes", "45"]), false).unwrap();
        assert_eq!(limit_secs(&told, Lane::Build, RUN_MINUTES), 45 * 60);
        // The other lanes keep their own defaults.
        let gpu = parse(&args(&["--thread", "T"]), false).unwrap();
        assert_eq!(limit_secs(&gpu, Lane::Local, RUN_MINUTES), 15 * 60);
        assert_eq!(limit_secs(&gpu, Lane::Cloud, TAKE_MINUTES), 15 * 60);
        assert_eq!(limit_secs(&gpu, Lane::Penpot, TAKE_MINUTES), 15 * 60);
    }

    #[test]
    fn without_a_lane_release_looks_at_the_gpus_and_status_at_every_lane() {
        let opts = parse(&args(&["--thread", "T"]), false).unwrap();
        assert_eq!(opts.lanes(), vec![Lane::Local, Lane::Light, Lane::Cloud]);
        assert_eq!(
            opts.status_lanes(),
            vec![Lane::Local, Lane::Light, Lane::Cloud, Lane::Penpot, Lane::Build]
        );
        assert_eq!(opts.lane(), Lane::Local);
        let penpot = parse(&args(&["--thread", "T", "--lane", "penpot"]), false).unwrap();
        assert_eq!(penpot.lanes(), vec![Lane::Penpot]);
        assert_eq!(penpot.status_lanes(), vec![Lane::Penpot]);
    }

    #[test]
    fn only_a_run_on_the_local_lane_can_be_alone() {
        let opts = parse(&args(&["--thread", "T", "--alone", "--", "bench"]), true).unwrap();
        assert!(opts.alone);
        assert_eq!(opts.command, args(&["bench"]));
        assert!(!parse(&args(&["--thread", "T"]), true).unwrap().alone);
        for line in [
            &["take", "--thread", "T", "--job", "j", "--alone"][..],
            &[
                "run", "--thread", "T", "--job", "j", "--lane", "light", "--alone", "--", "x",
            ],
            &["status", "--alone"],
        ] {
            assert_eq!(dispatch(&args(line)).unwrap_err().code, EXIT_USAGE, "{line:?}");
        }
        assert!(USAGE.contains("--alone"));
    }

    #[test]
    fn only_a_run_on_the_local_lane_that_is_not_alone_starts_early() {
        let opts = parse(&args(&["--thread", "T", "--early", "forge.exe", "--", "job"]), true).unwrap();
        assert_eq!(opts.early.as_deref(), Some("forge.exe"));
        assert!(
            parse(&args(&["--early"]), true).is_err(),
            "it names the program that waits"
        );
        for line in [
            &["take", "--thread", "T", "--job", "j", "--early", "f"][..],
            &[
                "run", "--thread", "T", "--job", "j", "--lane", "light", "--early", "f", "--", "x",
            ],
            &[
                "run", "--thread", "T", "--job", "j", "--alone", "--early", "f", "--", "x",
            ],
        ] {
            assert_eq!(dispatch(&args(line)).unwrap_err().code, EXIT_USAGE, "{line:?}");
        }
        assert!(USAGE.contains("--early <program>"));
    }

    #[cfg(windows)]
    #[test]
    fn only_wsls_bash_with_a_windows_path_is_refused() {
        let folder = std::env::temp_dir().join(format!("gpu-lock-bash-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("bash.exe"), "").unwrap();
        let windows = std::path::Path::new(r"C:\Windows\System32");
        let gits_first = std::env::join_paths([folder.as_path(), windows]).unwrap();
        let refused = |line: &[&str], path: &OsStr| refuse_wsls_bash(&args(line), Some(path)).is_err();
        for line in [
            &["bash", "C:/renders/job.sh"] as &[&str],
            &["Bash.exe", r"d:\job.sh"],
            &["bash", "-c", "cd C:/renders && ./job.sh"],
        ] {
            assert!(refused(line, windows.as_os_str()), "{line:?}");
            assert!(!refused(line, &gits_first), "{line:?}: Git's bash is first in PATH");
        }
        for line in [
            &["bash", "-lc", "/mnt/c/goldens.sh"] as &[&str],
            &["bash", "-c", "curl https://example.com"],
            &["C:/Program Files/Git/bin/bash.exe", "C:/renders/job.sh"],
            &["cargo", "test", "--target-dir", "C:/t"],
        ] {
            assert!(!refused(line, windows.as_os_str()), "{line:?}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_job_may_have_24_gb_or_40_on_the_card_unless_told() {
        let gb = |line: &[&str]| parse(&args(line), true).unwrap().memory() as f64 / f64::from(1 << 30);
        assert_eq!(gb(&["--lane", "build", "--", "cargo"]), MEMORY_GB);
        assert_eq!(gb(&["--lane", "light", "--", "preview-export"]), MEMORY_GB);
        assert_eq!(gb(&["--alone", "--", "bench"]), CARD_MEMORY_GB, "the local lane");
        assert_eq!(gb(&["--lane", "build", "--memory-gb", "2.5", "--", "cargo"]), 2.5);
        for line in [
            &["--memory-gb", "0", "--", "x"] as &[&str],
            &["--memory-gb", "65", "--", "x"],
            &["--memory-gb", "all", "--", "x"],
        ] {
            assert_eq!(parse(&args(line), true).unwrap_err().code, EXIT_USAGE, "{line:?}");
        }
        let take = ["take", "--thread", "T", "--job", "j", "--memory-gb", "2"];
        assert_eq!(dispatch(&args(&take)).unwrap_err().code, EXIT_USAGE, "it has no job");
        assert!(USAGE.contains("--memory-gb"));
    }

    #[test]
    fn a_release_waits_for_the_slowest_look_and_the_slowest_stop() {
        assert!(LET_GO >= queue::pace(usize::MAX, 40).0 + Duration::from_secs(20) * 2);
    }
}
