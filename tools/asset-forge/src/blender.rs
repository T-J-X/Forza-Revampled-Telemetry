//! Runs a Blender recipe headless: the shared bpy prelude plus the recipe's body (both Rust
//! string constants) are written to a scratch `.py` outside git, parameters go in a JSON file,
//! and Blender runs the script as `blender.exe -b --factory-startup -P <script> -- <params.json>`
//! would. The script must print `FORGE-OK` as its last act.
//!
//! On this PC one Blender stays open for all the scripts of a run ([`Open`]). A new one takes 5 s
//! before its first scene (1 s to start, 4 s to list the graphics cards), all of it with the card
//! reserved and idle; measured over 36 launches on 2026-12-22, that was half of a small render.
//! Every script still starts from an empty scene and factory settings. In a run that `gpu-lock`
//! started before its turn, Blender builds the first scene and waits with its first picture
//! until the card is this run's ([`crate::turn`]).
//!
//! On the cloud lane the same script runs on the pod instead ([`crate::cloud::remote`]) and
//! its output folder is copied back, so the caller sees no difference.
use crate::error::{io_err, tool_err, Result};
use crate::lane::Lane;
use crate::paths::Paths;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What the open Blender runs: one JSON line per script on its standard input, and `FORGE-END`
/// with `ok` or `failed` on both outputs after each. It leaves when the input closes, so it never
/// outlives the run. The cards are listed once, up front: Cycles remembers them. A line [`GO`]
/// says that the card is this run's; the first picture waits for it.
const LOOP: &str = r"
import bpy, gc, json, os, sys, traceback
HEAD = sys.argv[:sys.argv.index('--') + 1]
try:
    cycles = bpy.context.preferences.addons['cycles'].preferences
    cycles.compute_device_type = 'OPTIX'
    cycles.get_devices()
except Exception as e:
    print('[forge] cards', e, flush=True)
CARD = []
@bpy.app.handlers.persistent
def turn(*_):
    while not CARD:
        line = sys.stdin.readline()
        if not line:
            os._exit(1)
        CARD.extend(line.split())
bpy.app.handlers.render_init.append(turn)
for line in iter(sys.stdin.readline, ''):
    if line.split() == ['go']:
        CARD.append('go')
        continue
    job = json.loads(line)
    sys.argv = HEAD + [job['args']]
    end = 'ok'
    try:
        with open(job['script'], encoding='utf-8') as f:
            code = compile(f.read(), job['script'], 'exec')
        exec(code, {'__name__': '__main__', '__file__': job['script']})
    except BaseException:
        traceback.print_exc()
        end = 'failed'
    code = None
    bpy.ops.wm.read_factory_settings(use_empty=True)
    gc.collect()
    for s in (sys.stdout, sys.stderr):
        print('\nFORGE-END', end, file=s, flush=True)
";
/// The line that says that the card is this run's.
const GO: &str = "go";
/// How a script's end is announced.
const END: &str = "FORGE-END ";
/// Parameters above this many bytes leave Python holding gigabytes, so Blender closes after them.
const HEAVY: u64 = 64 << 20;
/// Parameters up to this many bytes are laid out to be read by people; larger ones (meshes) are
/// written compactly, which Blender reads twice as fast.
const READABLE: usize = 1 << 20;

/// The Blender this run keeps open.
static OPEN: Mutex<Option<Open>> = Mutex::new(None);

/// Runs `body` with `params` on the run's GPU lane. Returns Blender's stdout for logging.
pub fn run(paths: &Paths, name: &str, body: &str, params: &serde_json::Value) -> Result<String> {
    run_source(paths, name, &source(body), params)
}

/// The whole script of a recipe's `body`: the shared prelude, then the body.
#[must_use]
pub fn source(body: &str) -> String {
    format!("{}\n{}\n", crate::recipes::PRELUDE, body)
}

/// Runs a whole script, prelude included, as [`run`] does.
pub fn run_source(paths: &Paths, name: &str, source: &str, params: &serde_json::Value) -> Result<String> {
    paths.may_start("Blender")?;
    let stdout = match paths.lane {
        Lane::Local => run_local(paths, name, source, params)?,
        Lane::Cloud => crate::cloud::remote::run_blender(paths, name, source, params)?,
    };
    if let (Some(masters), Some(out)) = (&paths.masters, params.get("out").and_then(|o| o.as_str())) {
        let copied = crate::lane::sink_dir(masters, name, Path::new(out))?;
        println!(
            "  masters: {copied} file(s) from {name} copied to {}",
            masters.display()
        );
    }
    Ok(stdout)
}

/// Runs the script with this PC's Blender.
fn run_local(paths: &Paths, name: &str, source: &str, params: &serde_json::Value) -> Result<String> {
    crate::lane::require_card()?;
    if !paths.blender.is_file() {
        return Err(tool_err("blender", format!("not found at {}", paths.blender.display())));
    }
    let dir = paths.scratch.join("blender");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let script = dir.join(format!("{name}.py"));
    let args = dir.join(format!("{name}.json"));
    let log = dir.join(format!("{name}.log"));
    // Started first, so that Blender comes up while the parameters are written.
    let mut open = slot();
    if open.is_none() {
        *open = Some(open_at_its_turn(paths, &dir)?);
    }
    std::fs::write(&script, source).map_err(|e| io_err(&script, e))?;
    let heavy = write_params(&args, params)? > HEAVY;
    let ran = match open.as_ref() {
        Some(blender) => blender.script(&script, &args),
        None => Ran::default(),
    };
    let _ = std::fs::write(&log, format!("{}\n--- stderr ---\n{}", ran.stdout, ran.stderr));
    if ran.good() {
        if heavy {
            shut(&mut open);
        }
        return Ok(ran.stdout);
    }
    // Whatever went wrong, the next script gets a new Blender.
    shut(&mut open);
    let tail: Vec<&str> = ran
        .stdout
        .lines()
        .chain(ran.stderr.lines())
        .filter(|l| !l.trim().is_empty())
        .collect();
    let why = match ran.end {
        Some(_) => "it raised an error or never printed FORGE-OK",
        None => "Blender ended before it was done",
    };
    Err(tool_err(
        "blender",
        format!(
            "recipe {name} failed ({why}); log {}\n{}",
            log.display(),
            tail[tail.len().saturating_sub(25)..].join("\n")
        ),
    ))
}

/// Starts a Blender that draws once the card is this run's and ComfyUI's models are off it. Before
/// the run's turn a thread waits for that, and Blender builds its scene meanwhile.
fn open_at_its_turn(paths: &Paths, dir: &Path) -> Result<Open> {
    if crate::turn::here() {
        crate::comfy::free_local_vram(paths);
        let open = Open::start(&paths.blender, dir)?;
        open.jobs.send(GO);
        return Ok(open);
    }
    let open = Open::start(&paths.blender, dir)?;
    let (jobs, paths) = (open.jobs.clone(), paths.clone());
    std::thread::spawn(move || match crate::turn::wait() {
        Ok(()) => {
            crate::comfy::free_local_vram(&paths);
            jobs.send(GO);
        }
        Err(e) => {
            eprintln!("  {e}");
            jobs.close();
        }
    });
    Ok(open)
}

/// Writes a script's parameters and returns their size in bytes.
fn write_params(path: &Path, params: &serde_json::Value) -> Result<u64> {
    let mut text = serde_json::to_string(params).unwrap_or_default();
    if text.len() <= READABLE {
        text = serde_json::to_string_pretty(params).unwrap_or(text);
    }
    std::fs::write(path, &text).map_err(|e| io_err(path, e))?;
    Ok(text.len() as u64)
}

/// Closes the open Blender, if there is one, and waits until it is gone: ComfyUI calls it before it
/// loads a model, because the two do not fit the 8 GB card (or the PC's memory) together.
pub fn close() {
    shut(&mut slot());
}

fn slot() -> MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn shut(slot: &mut Option<Open>) {
    if let Some(open) = slot.take() {
        open.shut();
    }
}

/// Which of Blender's outputs a line came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum From {
    Out,
    Err,
}

/// What one script printed, and how it ended.
#[derive(Debug, Default, PartialEq, Eq)]
struct Ran {
    stdout: String,
    stderr: String,
    /// Whether the script ran to its end, or `None` when Blender itself ended first.
    end: Option<bool>,
}

impl Ran {
    /// Collects lines until both outputs have announced the script's end, or Blender is gone.
    fn listen(lines: &Receiver<(From, String)>) -> Self {
        let mut ran = Self::default();
        let mut waiting = [true, true];
        while waiting.contains(&true) {
            let Ok((from, line)) = lines.recv() else {
                ran.end = None;
                break;
            };
            if let Some(how) = line.strip_prefix(END) {
                waiting[from as usize] = false;
                ran.end = Some(how.trim() == "ok");
                continue;
            }
            let text = match from {
                From::Out => &mut ran.stdout,
                From::Err => &mut ran.stderr,
            };
            text.push_str(&line);
        }
        ran
    }

    /// The script ran to its end and said so itself.
    fn good(&self) -> bool {
        self.end == Some(true) && self.stdout.contains("FORGE-OK")
    }
}

/// The open Blender's standard input, which a thread that waits for the run's turn shares. Closing
/// it makes Blender leave.
#[derive(Clone)]
struct Jobs(Arc<Mutex<Option<ChildStdin>>>);

impl Jobs {
    fn pipe(&self) -> MutexGuard<'_, Option<ChildStdin>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sends a line. When that fails, Blender is gone; listening to it says so, with what it
    /// printed last.
    fn send(&self, line: &str) {
        if let Some(pipe) = self.pipe().as_mut() {
            let _ = writeln!(pipe, "{line}").and_then(|()| pipe.flush());
        }
    }

    fn close(&self) {
        *self.pipe() = None;
    }
}

/// A Blender that waits for scripts.
struct Open {
    child: Child,
    jobs: Jobs,
    lines: Receiver<(From, String)>,
}

impl Open {
    /// Starts it. It takes scripts at once and gets to the first when it is up.
    fn start(blender: &Path, dir: &Path) -> Result<Self> {
        let wait = dir.join("open.py");
        std::fs::write(&wait, LOOP).map_err(|e| io_err(&wait, e))?;
        let mut child = Command::new(blender)
            .arg("-b")
            .arg("--factory-startup")
            .arg("-P")
            .arg(&wait)
            .arg("--")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| tool_err("blender", e.to_string()))?;
        let (Some(jobs), Some(out), Some(err)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
            let _ = child.kill();
            return Err(tool_err("blender", "started without its pipes"));
        };
        let (tx, lines) = channel();
        read_lines(From::Out, out, tx.clone());
        read_lines(From::Err, err, tx);
        let jobs = Jobs(Arc::new(Mutex::new(Some(jobs))));
        Ok(Self { child, jobs, lines })
    }

    /// Runs one script to its end.
    fn script(&self, script: &Path, args: &Path) -> Ran {
        let job = serde_json::json!({ "script": script.to_string_lossy(), "args": args.to_string_lossy() });
        self.jobs.send(&job.to_string());
        Ran::listen(&self.lines)
    }

    /// Lets it leave by itself (it may still be in a script that failed to end), then insists.
    fn shut(self) {
        let Self { mut child, jobs, .. } = self;
        jobs.close();
        for _ in 0..50 {
            if !matches!(child.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Passes on every line of one of Blender's outputs until it closes.
fn read_lines(from: From, pipe: impl Read + Send + 'static, to: Sender<(From, String)>) {
    std::thread::spawn(move || {
        let mut pipe = BufReader::new(pipe);
        let mut line = Vec::new();
        while pipe.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            if to.send((from, String::from_utf8_lossy(&line).into_owned())).is_err() {
                return;
            }
            line.clear();
        }
    });
}

/// `blender --version` first line, for `doctor`.
pub fn version(blender: &Path) -> Result<String> {
    let out = Command::new(blender)
        .arg("-b")
        .arg("--factory-startup")
        .arg("--version")
        .output()
        .map_err(|e| tool_err("blender", e.to_string()))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    text.lines()
        .find(|l| l.starts_with("Blender "))
        .map(str::to_owned)
        .ok_or_else(|| tool_err("blender", "no version line"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(lines: &[(From, &str)]) -> Ran {
        let (tx, rx) = channel();
        for (from, line) in lines {
            assert!(tx.send((*from, format!("{line}\n"))).is_ok());
        }
        drop(tx);
        Ran::listen(&rx)
    }

    #[test]
    fn a_script_is_done_when_both_outputs_say_so() {
        let ran = heard(&[
            (From::Err, "a warning"),
            (From::Err, "FORGE-END ok"),
            (From::Out, "[forge] wrote beauty_0.png"),
            (From::Out, "FORGE-OK"),
            (From::Out, "FORGE-END ok"),
            (From::Out, "the next script's first line"),
        ]);
        assert!(ran.good());
        assert_eq!(ran.stdout, "[forge] wrote beauty_0.png\nFORGE-OK\n");
        assert_eq!(ran.stderr, "a warning\n");
    }

    #[test]
    fn a_script_that_raises_or_never_says_ok_has_failed() {
        let raised = heard(&[(From::Out, "FORGE-END failed"), (From::Err, "FORGE-END failed")]);
        assert_eq!((raised.end, raised.good()), (Some(false), false));
        let silent = heard(&[(From::Out, "FORGE-END ok"), (From::Err, "FORGE-END ok")]);
        assert_eq!((silent.end, silent.good()), (Some(true), false));
    }

    #[test]
    fn a_blender_that_dies_is_noticed_and_its_last_words_are_kept() {
        let ran = heard(&[(From::Out, "FORGE-OK"), (From::Err, "out of memory")]);
        assert_eq!((ran.end, ran.good()), (None, false));
        assert_eq!(ran.stderr, "out of memory\n");
        let half = heard(&[(From::Out, "FORGE-OK"), (From::Out, "FORGE-END ok")]);
        assert_eq!((half.end, half.good()), (None, false));
    }

    #[test]
    fn small_parameters_stay_readable_and_meshes_are_written_compactly() {
        let dir = std::env::temp_dir().join("fh6-forge-params-test");
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let path = dir.join("params.json");
        let small = serde_json::json!({ "out": "x", "samples": 64 });
        let large = serde_json::json!({ "verts": vec![0.25_f32; 300_000] });
        for (params, lines) in [(small, 4), (large, 1)] {
            let size = write_params(&path, &params).unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!((text.len() as u64, text.lines().count()), (size, lines));
            assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), params);
        }
    }
}
