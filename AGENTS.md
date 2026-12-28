# AGENTS.md: FH6 WheelDash

**Project:** a Forza Horizon 6 overlay in Rust. It draws ultrawide cockpit and hood instrument clusters (a catalogue of 74 dashboard folders in 9 categories, with development and visual acceptance tracked separately), a 0–100% blackout scrim over the car's own dash, and a gamepad-driven OSD, all from the game's UDP telemetry. Camera FOV, seat position and the latest OSD integration are a separate experimental qualification lane; catalogue source tests do not qualify those runtime features.
**Root:** the repository root, a Cargo workspace. Run every command from it.
**Toolchain:** rustc / cargo 1.100 on `x86_64-pc-windows-msvc`, edition 2021, declared MSRV 1.90 (`Cargo.toml` and `clippy.toml`).
**Display target:** 55" LG C1 4K OLED at `3840x2160`; 200% Windows scaling is a qualification target, not a verified result. Off pixels are true black, `#000000`.

Every chat loads this page, so it holds only what binds everybody. The rules keep their numbers, because other pages cite them. TJX's words and the dates behind them: [docs/rules-history.md](docs/rules-history.md).

## Where to read on

| For | Read |
|---|---|
| Any chat, first | [ONBOARDING.md](ONBOARDING.md), then [docs/PROGRESS.md](docs/PROGRESS.md) (where we are; update it last) |
| Dashboard work in Codex Cloud | Start with [task ownership and owner signing](program/orchestrators/README.md#cloud-dashboard-qualification). [Issue 290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290) tracks visual decisions. A green source check leaves that decision open. The cloud scope takes precedence over desktop steps in rules 10 and 13–17. |
| A dash | [the rules every dash shares](crates/fh6-clusters/src/clusters/AGENTS.md), then the dash's own folder, `crates/fh6-clusters/src/clusters/<snake_name>/`: `AGENTS.md`, `SKILLS.md`, `TASK.md` and the last entries of `HISTORY.md` |
| The OSD | [crates/fh6-osd/AGENTS.md](crates/fh6-osd/AGENTS.md), before any OSD work |
| Skills, MCPs, the GPU and build lanes | [SKILLS.md](SKILLS.md) |
| Which crate or tool owns what and may depend on what, all commands | [docs/workspace-map.md](docs/workspace-map.md) |
| Code in `fh6-core`, `fh6-input` or `fh6-win` | their rows in [docs/workspace-map.md](docs/workspace-map.md), and Agents 1 and 2 in [docs/roles.md](docs/roles.md) |
| Merging to `main`, branches, pull requests | [docs/merging.md](docs/merging.md), before your first push, before you push to `main`, and before you close |
| Where a file goes | [docs/storage.md](docs/storage.md) |
| How good it must look | [docs/DESIGN_BAR.md](docs/DESIGN_BAR.md), and the `fh6-hmi-design-rules` skill for any visual work |
| Roles: Agents 0 to 6, the design hats 3A to 3D | [docs/roles.md](docs/roles.md) |
| Who runs what, with chat ids | [program/orchestrators/README.md](program/orchestrators/README.md) |
| The build program and its phases | [program/README.md](program/README.md) |

## Commands

```
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p preview-export -- --cluster LiquidGlass
cargo run --release -p preview-export -- --cluster LiquidGlass --stills
cargo run --release -p visual-review -- --help
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster LiquidGlass --stats
cargo run -p mock-udp -- --scenario bmw_m4_cs --port 8000 --duration 10
```

GitHub's free machines run the checks: push your branch, and a green `check` run on your exact head counts (`SKILLS.md` section 5). The goldens run there too, on request. The PC keeps the renders and the live bench. `main` has no known red in check, test, clippy, fmt and parity.

## Rules

1. **The 97% rule.** If you are 97% sure or less about a coordinate, packet offset, controller bitmask, blend mode, asset size, data schema or crate API, stop. Look it up (context7 for crates, `tests/golden/packets` for telemetry) or ask TJX one short question. Never guess. Those 20 packets are synthetic: they cover only the fields `mock-udp` writes (the race flag, the timestamp, the three RPMs, acceleration, velocity, car ordinal, drivetrain, speed, power, boost, throttle, brake, gear and steer). Any other offset is unverified until it is checked against the real game.
2. **No placeholders, no truncation.** Never write `// ... existing code ...`, `todo!()` stubs presented as done, or hardcoded values that stand in for live telemetry. Make surgical edits; when a file must be rewritten, write all of it.
3. **Work until it's verified.** Take as many passes as the task needs. A task is done only when the real output of `cargo check`, `cargo test` and `cargo clippy` is shown, from the PC or from GitHub's run. Never say "should compile", and never edit a golden to make a test pass.
4. **Manual-transmission button lock.** TJX drives a manual gearbox on the controller: `B` = upshift, `X` = downshift, `A` = handbrake, `Y` = rewind.
   - No overlay, OSD or remapper code may read, bind, intercept or require A `0x1000`, B `0x2000`, X `0x4000` or Y `0x8000` (`MASK_MANUAL_LOCK = 0xF000`). Strip those bits on input and in any saved mask.
   - Allowed: D-pad `0x0001/0x0002/0x0004/0x0008`, Menu/Start `0x0010`, View/Back `0x0020`, L3/R3 `0x0040/0x0080`, LB `0x0100`, RB `0x0200` and Guide `0x0400`.
5. **UTF-8 without BOM** for every file in `data/` and for anything written to the game's camera files.
6. **Rust hygiene.**
   - No `unwrap()`, `expect()` or `panic!` in new non-test code: `thiserror` errors or safe fallbacks. The workspace lints deny them outside tests; a new crate opts in with `[lints] workspace = true`, and a safe one adds `#![forbid(unsafe_code)]`.
   - Every `unsafe` block gets a `// SAFETY:` comment naming the invariant. `unsafe` is allowed only in `fh6-win` and in `fh6-input`'s `xinput` module.
   - Render code (`fh6-kit`, `fh6-clusters`, `fh6-osd`, `fh6-gpu`) never calls Win32. Only `fh6-win` and `fh6-input` touch the `windows` crate.
   - No per-frame heap allocation in render paths; `dash_gates` checks every registry dash for it, for its row in `docs/TELEMETRY_USAGE_MATRIX.md`, and on hostile telemetry.
   - Packet floats are finite and within `fh6_core::telemetry::MAX_ABS` once `decode` returns, but zeros pass through: a division by a packet value needs its own guard.
   - A crate depends only on what `docs/workspace-map.md` allows it. A new dependency also needs a line in the decision log of `docs/PROGRESS.md` (name, version, why).
7. **Frame budget ("0 ms" feel).** Telemetry reaches the screen on the next vsync, with no packet queue. Under 1 ms CPU per frame, and under 0.5 ms GPU per cluster at 3840x2160. A dash's own share of the CPU is under 0.3 ms per frame: the "CPU per frame" p50 of the live bench with the dash, minus the same for a scaffold dash (`docs/perf/engine.md`). The packet-to-present time is measured.
8. **Deploy guard.** Never copy anything into the game folder or a mirror without TJX's explicit GO in chat. After a GO: the targets and the SHA256 check are in `docs/roles.md`, Agent 4.
9. **Visibility.** The dash is never visible in menus or when paused. Hide within 1 frame when `IsRaceOn == 0`, when the telemetry stream goes stale, or when Forza isn't the foreground window. The OSD live view is the only exception.
10. **Public repo identity.** Commit as `TJX <TJX@Ngage.com>` (repo-local git config) and **add no `Co-Authored-By` trailer**. Never put a real name, a `C:\Users\<name>` path or a personal email in a file. Use `%USERPROFILE%`.
11. **Rust only.** No C, C++, C#, Python, JS, TS, PowerShell or shell source files in the repo. Blender's bpy snippets live as Rust string constants inside `tools/asset-forge`. Web logic is Rust compiled to WASM; generated JS is never committed. Prefer pure-Rust crates.
12. **Reviews.** A review is a fixed checklist with yes/no answers. No scores, no critic loop that runs until a reviewer passes, and no rewriting of a prompt to chase a score.
    - TJX is hands-off. Each chat runs its own direction check and closing review with the installed review skills and agents (`design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `kit-and-prebuild-reuse-gate`) and the fixed checklist, reviews every render, board and motion sequence with the `fh6-visual-review` skill and its tool, posts the results and renders in its chat, and does not wait for TJX.
    - **Before a dash merges, its six-lead review panel runs once, on the final build:** `hmi-design-director`, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead` and `qa-release-lead` in parallel, then `review-panel-checker`, once, findings and yes/no only (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md` step 10 and line 40; `fh6-visual-review`'s `references/panel.md`). Each reads `panel-context.md` and `tjx-verdicts.md` first. Each confirmed finding is fixed or reported. `cargo test -p fh6-clusters --test review_panel_gate` fails a finished dash without its panel.
    - Where TJX does answer, TJX's own words win and are quoted in the handover; no session answers for TJX.
13. **Chats.** Every phase and every dash runs in its own chat. A chat opens with an introduction (the task, the rule files that apply, what done looks like), posts a short update with a render or screenshot at each milestone, at least every 20 to 30 minutes, and closes only after a line-by-line review against this file, the pages it sent you to, and `SKILLS.md`. A dash chat is never archived. A helper chat whose work is finished or replaced may be archived on TJX's word, after a check that nothing in it is unsaved.
14. **Order for every dash:** R&D on the web → 5-golden benchmark inspection (`docs/DESIGN_BAR.md`) and `kit-and-prebuild-reuse-gate` → Penpot → ComfyUI → final 3D in Blender. All assets are 4K. A dash's 4K masters, boards, review renders and research go to `D:\FH6\dashes\<snake_name>\`, with the one Google Drive folder as the fallback for masters when the disk is absent. Git keeps the compressed runtime assets.
15. **One GPU lane: the PC's card.** Every asset-forge ComfyUI and Blender job runs on the RTX 3070 Ti (8 GB), one job at a time, holding `gpu.lock` through `gpu-lock` only while it runs (`SKILLS.md` section 5). Kit renders (`preview-export`, a `cargo test` that renders) hardly load it and run beside it on `--lane light`; whatever measures, the live bench included, takes the whole card with `--alone` (2026-12-22).
    - The image goldens are written and checked on lavapipe only: on GitHub (the `goldens` workflow, on request) or in WSL on the PC. Both draw the same bytes ([docs/goldens.md](docs/goldens.md)).
    - The rented cloud lane is closed since 2026-12-08: never use `--lane cloud`, `asset-forge cloud up` or `cloud cpu up`, the cloud lanes of `gpu-lock`, or the Runpod plugin or MCP tools to start anything. Reopening it, or any other provider, needs TJX first.
16. **Merging.** A finished chat merges its own branch into `main`, never another chat's. Follow [docs/merging.md](docs/merging.md) step by step, all of it on the same head. In short:
    - The closing review is all yes, or each no that could not be fixed is in the handover; for a dash the panel has run too. `origin/main` is merged in. On exactly that head GitHub's `check` run is green, and its `goldens` run too (or the goldens are byte-identical twice in a row in WSL), without rewriting one. Nothing merges red.
    - Write `ready, <sha>` to the coordinator and leave the branch alone: the merge train joins it with `main`, lets GitHub test that commit and pushes it. When the train is not running, the coordinator says whose turn it is (`D:\FH6\orchestrators\MERGE-ORDER.md`); with the branch ahead of you on `main` and your own 0 behind, `git push origin HEAD:main` moves `main` forward.
    - A merge never force-pushes, never rewrites `main`'s history, never deletes a branch, and never commits the shared asset ledgers. A wrong merge is undone with a revert commit, never with a reset. Chats that share a checkout commit with explicit paths and never switch its branch.
17. **Branches and pull requests.** GitHub keeps only `main` and the branches of chats still at work. Every pushed branch has a pull request from its first push: a draft while the work is in progress, merged or closed when the job is finished. No chat deletes a branch on its own, its own included, retries a refused delete or looks for another route; GitHub deletes the branch of a merged pull request itself. The rest is in [docs/merging.md](docs/merging.md).
18. **Who runs what.** The Project Lead runs the program, with its staff, the Tools chats and one orchestrator for each category ([program/orchestrators/README.md](program/orchestrators/README.md) names them, with their chat ids; the coordinator's and the category orchestrators' ids are in section 11 of [the rules every dash shares](crates/fh6-clusters/src/clusters/AGENTS.md)).
    - Message the Project Lead only with `MERGED <Name> · <sha>`, a finished master or board (with its path), or a blocker you cannot clear, in one line each. A tool problem goes straight to its Tools chat, never to the Project Lead or TJX. TJX's changes reach every chat as numbered updates in `D:\FH6\orchestrators\BRIEFING.md`.
    - An orchestrator builds no dash, edits no other chat's branch, answers for nobody, and deletes nothing without TJX's yes in its own chat.
    - Design and rule calls that TJX handed down go to Lead · Design or the category orchestrator, not to TJX. Merges, deploys, deletes, spend and the "best of the best" bar for hardware stay TJX's.
    - **Priority (TJX):** Motorsport, Hypercar, Apple Vision, Supercar, in that order; the other five categories follow in catalog order, on spare 3070 lane time. A priority job goes first in the `gpu-lock` local queue.
    - **The asset gate:** every new 4K master and plate passes Tools · Asset check (A1 to A12; PASS or BACK with crops). One that has not passed is not used in a board, a recipe or code.
    - The OSD lists only shipped dashes (the Done rule of `program/phases/07-cluster-factory/CATALOG.md`, computed at build time), in the priority order above.
    - Every built dash is reworked and made lighter on the GPU with no loss of quality (`program/orchestrators/REWORK.md`).

## The rev-limiter law (TJX, 2026-12-09)

The rev limiter is built into the dash's own form: its dial, ribbon, road, frame or glass. Never a separate row of dots or pods beside the design. Every dash's Done line states it, and the closing review answers it yes or no. The checkable rule is `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`; section 4 of the shared dash rules has it in five lines.
