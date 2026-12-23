# gpu-lock

The first-come-first-served queue for the GPU lock files that the threads share, and with the same rules for the local Penpot copies and for the threads' cargo builds (rule: `SKILLS.md` section 5).

TJX, 2026-11-28: "as soon as gpu lock is off the next task that needs the gpu uses it". Before this tool, a thread that found a lock taken tried again later, so the card sat idle between jobs, and a lock left behind by a thread that crashed blocked everyone until somebody asked about it (the coordinator saw that happen around midnight before this tool).

## Where it is

Every checkout and worktree on the PC uses the same copy:

```
%USERPROFILE%\Documents\Dash_Tools\bin\gpu-lock.exe
```

In the Bash tool that is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`. To ship a new build, build it from a checkout of current `main` (under the build lane) and swap it in without stopping anyone: Windows lets a running exe be renamed but not overwritten, so the processes already running keep the old image and every new call gets the new one. Never stop another session's `gpu-lock` to replace it.

```
cargo build --release -p gpu-lock
cd "$USERPROFILE/Documents/Dash_Tools/bin"
cp gpu-lock.exe gpu-lock.exe.bak-<date>                 # a copy to go back to
mv gpu-lock.exe gpu-lock.old-<date-time>.exe             # the running processes keep this one
cp <that checkout's target>/release/gpu-lock.exe gpu-lock.exe
./gpu-lock.exe --help; ./gpu-lock.exe status             # check the new one on the live queue
```

The renamed `gpu-lock.old-*.exe` stays until no process uses it; delete it later. A new build must read the queue files the running one writes, and write nothing the running one misreads (see "Merge priority" for how the class line was added).

## Using it

One command, holding the lock for exactly as long as the command runs. Start it with the Bash tool's `run_in_background`, because the wait can be longer than the tool's time limit; you are told when it ends:

```
gpu-lock.exe run --thread "<thread name>" --job "<what>" -- cargo run --release -p preview-export -- --cluster <Name>
```

It prints its place in line while it waits, `LOCKED gpu.lock ...` when its turn comes, then the command's own output, and it exits with the command's exit code. `--lane cloud` queues for the cloud pool instead (the first free of `gpu-cloud.lock` to `gpu-cloud-10.lock`: up to five pods with two jobs each, and asset-forge picks the pod), for asset-forge's `--lane cloud` jobs. The command learns which lock file it runs under from `GPU_LOCK_SLOT`. A command without a folder is looked up in the caller's PATH first, as the shell does it, so `bash` from Git Bash is Git's. From PowerShell or cmd it is WSL's, which cannot open a `C:/` path: such a run is refused at once (exit code 2) instead of dying the second its turn comes (on 2026-12-22 one had waited 3 h 20 min). Write `"C:/Program Files/Git/bin/bash.exe"` there. `--lane penpot` queues for one of the eight local Penpot MCP copies (`penpot-1.lock` to `penpot-10.lock`; slot *n* is the MCP server `penpot-<n>`; `docs/design/PENPOT.md`, "Parallel writers"), with `take`, `wait` and `release`. Without `--lane`, `wait`, `release` and `cancel` look at the GPU lanes only, so letting go of the GPU never drops a Penpot slot; `status` shows every lane.

`--lane light` queues for one of three slots (`light-1.lock` to `light-3.lock`) that run beside the card's own job, two at once and a third while 3 GB of RAM is free ("The build lane's rules" below), for work that hardly uses the card: `preview-export`, motion sequences, before and after frames, a `cargo test` that renders. They load it to about 2 % and are processor work, and on 2026-12-22 they took about 40 % of the card's time in line while the ComfyUI and Blender jobs that fill it waited for hours. ComfyUI, Blender and every asset-forge job stay on the local lane.

`--alone` (only for `run`, only on the local lane) is for a measurement: the live bench, `bench-render`, and the GPU times `preview-export` prints. A GPU time measured beside another job is too high and counts for nothing. The run needs the whole card: `gpu.lock` and every light slot.

```
gpu-lock.exe run --alone --thread "<thread name>" --job "live bench" --minutes 5 -- target/release/FH6_WheelDash.exe --demo --cluster <Name> --bench-seconds 60 --bench-out mockups/<Name>/live_bench.md
```

Its `--minutes` count from when the command starts. While it is the first in line for the card, it is at the front of the light line too, once for each slot, so no other light job starts. The light jobs that were in line before it, or when the measurement before it ended, go first, for 10 minutes at most and not while the card would stand idle for them: in the afternoon of 2026-12-22 three card jobs in ten were measurements, and played back, all runs together wait almost twice as long when each closes the light lane at once. Only when it has every light slot does it take the card. Until then the next job in the card's line goes first, so the card never stands idle for it: before 2026-12-22 it took the card first, and measurements held it idle for up to 13 minutes while they waited for light jobs. It gives the light slots back when a merge job goes ahead of it, when the thread that has the card waits for one itself (a script that starts a light job; the two would wait for each other otherwise), and when one job keeps the card for 20 minutes after it had them all; when the card changes hands it takes them again. Under a `take` of its own thread it only waits for the light slots. `status` shows it in the card's line and in the light lane, and `cancel` ends it with all four slots.

`--early <program>` (only for `run`, only on the local lane, not with `--alone`) is for a plate job. It meshes its parts, computes its start pictures and builds its first scene on the processor before it needs the card: on 2026-12-22 that was 30 % of the time the plate jobs held it. With `--early` that work begins as soon as the run is next in line, while the job before it still uses the card:

```
gpu-lock.exe run --early target/release/asset-forge.exe --thread "<thread name>" --job "<what>" -- target/release/asset-forge.exe --masters <snake_name> build --set <set>
```

- `<program>` is the one in the command that waits for the card by itself. The command may also be a script that calls it, as long as nothing else in the script uses the card before it, not even through a light job. `asset-forge` waits before its first picture and before it asks ComfyUI for anything.
- `gpu-lock` looks into `<program>` first, for the name of the variable it waits on (below). A program without it would draw beside the holder, so it starts at its turn, as without `--early`. So does a command while less than 4 GB of RAM is free, while another early command waits (one at a time), beside a run `--alone`, and behind one in line, also when it goes ahead of that run.
- `--minutes` counts from the turn, `--memory-gb` from the start. A command that ends before its turn (everything was up to date, or it failed) leaves the line with its own exit code, and the card never waits for it.
- Queue it when its program is built. An older build that can wait is started early too, just as it would run at its turn.

`--lane build` queues for one of three build slots (`build-1.lock` to `build-3.lock`), so that two cargo builds run on the PC at once, and three while enough RAM is free ("The build lane's rules" below): with 12 dash chats compiling together it ran out of memory (2026-11-29). Every `cargo build`, `check`, `test`, `clippy` and `run` of a dash thread goes through it; `cargo fmt` and an exe that is already built do not. Its time limit is 30 minutes by default. A command that also renders is built first under the build lane (`--no-run`, or `cargo build`), then run under the light lane, so no thread waits for the card while it holds a build slot:

```
gpu-lock.exe run --lane build --thread "<thread name>" --job "<what>" -- cargo clippy --workspace --all-targets -- -D warnings
```

`--memory-gb N` (only for `run`, at most 64) is the memory limit of the job: the command and everything it started may have that much in use at once, in RAM and pagefile together. Past it Windows refuses them more, and a program that is refused memory nearly always ends there. The default is 24, and 40 on the local lane, because ComfyUI alone had 22 GB in use and a server that a job starts counts to it. On 2026-12-22 a test that looped without end took 47 GB in two minutes, and the PC had no memory left for any chat. The log's `released` line has the most that every job had in use at once, and a job that fails after it had at least half of its limit is told so. It holds for what a shell script starts too, because no program may leave the job (Windows refuses to start one that asks for `CREATE_BREAKAWAY_FROM_JOB`). What WSL does is not counted: its virtual machine has a limit of its own.

Several commands, or Blender through the `Blender` MCP:

```
gpu-lock.exe take --thread "<thread name>" --job "<what>" --minutes 30     (in the background)
gpu-lock.exe wait --thread "<thread name>"                                   (returns with LOCKED)
... the GPU work ...
gpu-lock.exe release --thread "<thread name>"
```

`take` keeps running while it holds, so it is started in the background; `wait` returns as soon as it holds. While a thread holds the lane with `take`, its own `run`s go at once.

`--wait-minutes N` (at most 240; more is refused at once) gives up after N minutes in line (exit code 3). The run leaves the line, so it holds nobody up, but its place is kept for 15 minutes: the thread's next `run` or `take` on that lane, in the same class, comes back to it.

## The build lane's rules

On 2026-12-22 three workspace gates beside about fifty chats left the PC with no free RAM at all. Since then a free build slot is not always enough to start:

| Builds running | A merge build starts | A normal build starts |
|---|---|---|
| none | at once | at once |
| one | at once | with 3 GB of RAM free |
| two | with 5 GB of RAM free | with 5 GB of RAM free |

- Free RAM is what Windows can hand out at once ("Available MBytes", read with `typeperf`, which ships with Windows). The lower of the last two readings counts, and a build that asks for RAM starts only 90 s after the one before it, because a build takes its memory in its first minutes. When Windows does not say how much is free, the run waits.
- At most two golden runs go at once, because they share one WSL machine: a job counts as one when its `--job` has the word `golden` or `lavapipe` in it, so name it. While two are going, a third keeps its place and the next other build in line goes first.
- Only the first run in line whose turn it is asks for RAM; nobody behind it starts instead when there is too little. A build that is running is never stopped for RAM.
- The light lane has one rule of this kind, for both classes: two light jobs run at once whatever is free, and a third starts with 3 GB of RAM free, 20 s after the one before it. Until the evening of 2026-12-22 it had two slots. They were in use 81 % of the time and a light job waited 5 minutes for one on average; played back with a third slot open only 28 % of the time (that often 3 GB were free), the wait of the same 166 jobs falls to a third. Of 70 light jobs none had more than 2.3 GB in use.

The run that waits says why (`next in line; a slot is free, but it starts at 5 GB of free RAM (3.4 GB now)`), and so does `status` whenever a build or light slot is free while somebody waits. A `gpu-lock` from before these rules that still waits in line does not know them and takes a free slot when it is first. One that measures (`--alone`) holds only the first two light slots, so no light job starts beside it.

## Merge priority

TJX, 2026-12-09, after a ComfyUI tool job took the card ahead of Gt7CockpitPro's merge render, which had waited an hour: "never let this happen again". `run` and `take` take `--priority merge` (default `normal`). A merge waiter is in line ahead of every normal waiter, behind the merge waiters already there; within each class the order is first come, first served. It never stops or shortens the holder: it only takes the next free slot. It works the same on every lane, the build lane's three slots included.

**Who may use it:** only a dash chat whose next step is its closing review, review panel or merge gate, or an orchestrator gating one. Everything else, tool jobs included, stays `normal`.

`status` shows each waiter's class and the holder's, as `(run, merge)` or `(take, normal)`; the log adds `priority merge` or `priority normal` to every `queued`, `took` and `released` line, with the thread and the job, so every use of merge priority can be read back.

The class is a `priority:` line at the end of the ticket and of the lock file. A ticket or lock file without it, written by the `gpu-lock` shipped before this, reads as `normal`. An older `gpu-lock` still waiting ignores the line and keeps its own first-come order, so while one is in line:

- it and the first merge waiter may both reach for the same free slot; the lock file is made with `create_new`, so exactly one gets it and the other waits on (never two holders);
- somebody always reaches for a free slot: the first in the new order is either a new run, or an older run that is first by joining (no merge waiter is ahead of it), which the older `gpu-lock` also takes to be first, so the queue never stalls;
- taking over a stale slot (a dead or hung holder) is not one atomic step, so only one run may do it: when the waiter that joined first is an older `gpu-lock`, that run takes stale slots over, and a merge run that is first only by its class takes free slots alone.

The merge order is exact once no older `gpu-lock` is waiting; until then an older waiter that joined first can still win one race for a free slot.

## Other commands and exit codes

`gpu-lock.exe status` (who holds each lock and who waits, in order, each with its class), `gpu-lock.exe cancel --thread "<name>"` (leaves the queue for every run and take of the thread and stops its running jobs), `gpu-lock.exe --help`.

Exit codes: the command's own for `run` (with `--early` also when it ends before its turn); 2 for a wrong command line; 3 when `--wait-minutes` ran out; 4 when it was cancelled or released before or during the job; 5 when the time limit stopped it; 6 when another run's lock file took its slot.

## Time limits and crashes

- A holder whose process dies, whatever killed it, frees the lock: the next in line takes it within 2 s. A `run` also writes its job's process id (`job_pid`) into the lock file: if only `gpu-lock` is killed and its job lives on, the job keeps the lock until it ends, so two jobs never share the card.
- A holder that finds another run's lock file in its slot stops (a `run` stops its job too) and exits 6.
- A `run` under its own thread's `take` ends at that take's time limit.
- After the PC sleeps, a holder's limit moves on by the time asleep.
- A waiter whose process dies leaves the queue. The next in line notices within 2 s, the others within 30 s.
- A `run` holds for at most `--minutes` (default 15, at most 240). At the limit, its command and everything the command started are stopped (`taskkill /T`) and the lock is released. Pass more minutes for a long job.
- A `take` holds for at most `--minutes` (default 15, at most 240), then lets go by itself.
- A holder touches its lock file every 10 s as its heartbeat. A lock with no heartbeat for 2 minutes (a hung or frozen holder), or 2 minutes past its limit, is taken over by the next in line, and the old holder is told to let go. Just after the PC wakes from sleep a waiter gives the holders 20 s to beat first.
- A lock file made by hand (the old one-line command, without a `ticket:` line) counts until it is 15 minutes old, then the next in line takes it over.
- If a lock file is deleted while it is held (the old `rm -f`), the holder writes it again within 0.2 s.

Every take, release, time limit and takeover is a line in `Dash_Tools\gpu-queue\log.txt`, with the time to the millisecond, so the gap between one job and the next can be read off.

## How it works

- The lock files are where they always were, in `Dash_Tools\`: `gpu.lock` for the PC's card, `light-1.lock` to `light-3.lock` for the light jobs beside it, `gpu-cloud.lock` to `gpu-cloud-10.lock` for the cloud pool, `penpot-1.lock` to `penpot-10.lock` for the Penpot copies, `build-1.lock` to `build-3.lock` for the cargo builds. Their first three lines (`thread`, `started`, `job`) are what asset-forge reads; the queue adds `ticket`, `took_unix`, `until`, `until_unix`, `kind` and `pid`.
- Each lane has a queue folder, `Dash_Tools\gpu-queue\local\`, `...\light\`, `...\cloud\`, `...\penpot\` and `...\build\`. A run that wants the lane writes a ticket there, `<id>.ticket` (who, what, since when), and keeps `<id>.live` locked for as long as its process lives. The id starts with the time it joined in nanoseconds, so the tickets sort in the order they came.
- A holder looks at its slot every 0.2 s. A waiting run only glances at the time of the queue folder and at which lock files exist, and looks at the whole queue when one of them changed. How often depends on its place: every 0.2 s when its turn may be next (no more runs ahead of it than there are free slots, or none), then a second longer for each run ahead of it, at most 5 s, each run a little sooner or later than the others. So by the time its turn comes a run looks often, and a long line costs next to nothing. Without any change it looks at everything every 2 s (next in line) or 30 s; one that waits for RAM looks every second. Before 2026-12-22 every run looked at everything every 0.2 s, and 56 of them used 1.2 processor cores. Tickets whose `.live` file nobody holds any more belong to dead processes, and are removed. Only the first waiting ticket (merge class first, then the order they joined; a run with `<id>.waits` and, on the build lane, a golden run too many are passed over) may take a free lock file, which it creates with `create_new`, so two runs can never both get it.
- The process that waits is the process that holds: `run` holds while its command runs, `take` until `release`. Nothing is left behind in the background. That matters on Windows, where a process started by another inherits its open handles: a leftover holder started from the Bash tool would keep the tool's output pipe open, and the tool call would never end.
- `release` and `cancel` ask a run to let go by writing `<id>.release`; a holder and the next in line see it within 0.2 s, a run far back within 6 s. They wait up to a minute for the run to be gone, because stopping a job's processes (`taskkill`) took up to 20 s on the PC at full load.
- A run `--alone` that is not ready for the card yet has `<id>.waits` beside its ticket, and the next in line goes ahead of it. Its places in the light line, one for each slot, have ids with the time in microseconds, so they sort before every other. A `gpu-lock` from before 2026-12-22 18:00 UTC that still waits does not know the file and waits behind that run, as it did before.
- A run gives its job a memory limit through a Windows job object (`fh6_win::job`): it puts itself into one just before it starts the job, so everything the job starts is in it too, a ComfyUI server that lives on as well. A run that only waits, or a `take`, has none.
- A run `--early` gives its command `GPU_LOCK_TURN`, the path of `<id>.turn`. That file is not there yet: the run writes it when it has the lock, and the command waits for it. While `<id>.early` exists, no other run starts early. A command also stops waiting when nobody holds `<id>.live` any more, because its `gpu-lock` is then dead. A `cancel`, or the end of `--wait-minutes`, stops a command that has started, with everything it started itself.
- A run that gave up waiting leaves `<id>.kept`, with its thread, class and joining time. The thread's next run removes that file and joins under the same id, so it sorts where it was.
- File locks are `std::fs::File::try_lock` (Rust 1.89 and later), so the tool needs no `unsafe` of its own and no crate from outside: only `fh6-win`, on Windows, for the memory limit.

Never delete the `gpu-queue` folder or a lock file by hand: the tool repairs both, but a lock file deleted at the wrong moment lets a hand-made lock in.

## Tests

`cargo test -p gpu-lock`: 52 unit tests (among them the heartbeat rule; how often a run looks by its place in line; the places at the front of the light line; a run that waits for something else and is passed; the memory limits; merge priority: the classes, the line order, the holder kept, the ticket's lines, a ticket and lock file in the older format, and a stale slot left to an older `gpu-lock`; the build lane's RAM table, its pauses and its golden runs; the light lane's third slot, also beside the measurement of an older `gpu-lock`; the kept place; and one real reading of the PC's free RAM), and 56 tests that start real `gpu-lock` processes on a folder of their own (`GPU_LOCK_DIR`): the order of the queue and the hand-over gap (about 25 to 50 ms on an idle PC; the tests allow 3 s, because they also run on a PC at full load), holders and waiters whose process dies, a job whose supervisor alone was killed, a hand-made lock young and old, both time limits, `take`, `wait`, `release` and `cancel`, `status`, a command that cannot start, a command looked up in PATH, WSL's `bash` refused, the light lane beside the card's own job and its third slot with enough RAM, a run `--alone` (every light slot before the card, whatever RAM is free; the light jobs in line before it, but only for a while; ahead of the merge renders in line; the next card job goes first while it is not ready, also after a holder that died; it gives the light slots back for a merge job, for the light jobs of the run that has the card and for a job that keeps the card; under its thread's own `take`; and a cancel frees all four slots), a run `--early` (its command works beside the holder and waits for its turn; a program that cannot wait, too little RAM, a second early command, a measurement on the card and one in line; one that ends before its turn; a cancel, the end of the wait, the memory limit, and the time limit, which counts from the turn), a job past its memory limit, the cloud lane's ten locks held at once, the penpot lane's ten, the build lane's three with two more in line, its RAM rules and its golden runs (`GPU_LOCK_TEST_RAM` names a file with the free RAM in MB, in place of the PC's), a place kept for a run that gave up, a run far back in line, and merge priority (merge waiters ahead of normal ones with each class in order, the holder never stopped, the build lane's first free slot, the class in `status` and the log, and a waiter in the older format counted as normal). They need no GPU and take about 30 seconds.
