# ONBOARDING: read this first in every chat

You are joining **FH6 WheelDash v2**, a Rust overlay for Forza Horizon 6. Work runs as threads: one thread per phase, and one per dash. The pinned Project Lead chat runs the program with its staff and the orchestrators (AGENTS.md rule 18), and `program/orchestrators/README.md` says who owns what and where a question goes (AGENTS.md rule 18). The coordinator starts each dash thread, and a thread merges its own work into `main` once its closing review and the merge gate pass (AGENTS.md rule 16). Each thread reviews and signs off its own work (AGENTS.md rule 12); TJX's own words win when TJX answers. This page is everything a new chat needs before touching the repo.

**Joining a dashboard task in Codex Cloud?** Start with the [dashboard queue and handoff](program/orchestrators/README.md#cloud-dashboard-qualification) and [available tools](SKILLS.md#cloud-dashboard-tools). Follow that scope and owner handoff in place of the desktop build, seat, commit, push and merge steps below.

## 1. What we are building
**The overlay:**
- The widest and most beautiful set of 4K instrument clusters for Forza Horizon 6, mainly for **cockpit view**: classic analog, modern digital (GT7 standard, but 2027), out-of-this-world sci-fi, fluid animation, and a Tesla-style ADAS view with live traffic.
- It is driven by Forza's UDP telemetry (324 bytes, little-endian, port 8000).

**Around it:**
- **The OEM dash blocker:** one plate for each car, of dark forged carbon or plain black, that hides the game's own gauges so ours sit cleanly in the binnacle.
- **The OSD:** a full-screen, controller-first Liquid Glass menu with a live view. It sets the cluster, colours (factory, custom or random), font, FOV, seat height and cluster height.
- **`index.html`:** a set-and-forget configurator served by the exe. It has a live WebGPU preview (hold Space for throttle, press 1–9 for gears) and the Steam launch option to copy.

**Quality bar:**
- Response time must feel like 0 ms.
- The dash is never visible in menus or when paused.
- The look must rival or beat production 2027 clusters. Anything that looks like flat rectangles is a failure.

## 2. Repo map
```
crates/fh6-core      telemetry decoder (golden-tested), UDP engine, config, car/brand data, cockpit fit model
crates/fh6-gpu       wgpu DX12 device and the premultiplied overlay surface
crates/fh6-kit       the GPU render kit every v2 dash draws with: shapes, glass, text, springs, tokens, scrim and wash
crates/fh6-clusters  the catalog (74 rows, 9 categories), the rules every dash shares (src/clusters/AGENTS.md)
                     and one module per dash, each with its own AGENTS.md, SKILLS.md, HISTORY.md and TASK.md
crates/fh6-osd       OSD model and rendering, with the OSD's own AGENTS.md, SKILLS.md, HISTORY.md and TASK.md
crates/fh6-input     XInput (ABXY lock)
crates/fh6-win       window and Win32, camera patcher
crates/fh6-app       binaries FH6_WheelDash and FH6_SteamLauncher
tools/               preview-export (4K renders -> mockups/), visual-review (review images of those renders, CPU only),
                     asset-forge (Blender and ComfyUI assets), mock-udp, parity-dump, bench-render, web-preview,
                     wgc-bench, screen-capture, stand-in-game
tests/golden/packets 20 golden telemetry packets with expected JSON. Never edit them to make a test pass.
assets/              textures, logos/, fonts/, car_brands/, clusters/<snake_name>/, reference/ photos
data/                config.json, car profiles, ordinals, design_tokens.json, game camera files
docs/                PROGRESS.md (status), specs/, design/, kit/ (the kit guide), adr/
program/             the build program: roadmap, per-phase MASTER_PROMPT / AGENTS / SKILLS, handovers
```

## 3. Rules that are never broken
1. **Manual gearbox lock.** A `0x1000`, B `0x2000`, X `0x4000` and Y `0x8000` are the gearbox, handbrake and rewind. No code may read, bind or require them. Use the D-pad, LB/RB, View, Menu, L3/R3 or Guide.
2. **Deploy guard.** Never copy anything into the game folder (`E:\SteamLibrary\steamapps\common\ForzaHorizon6\`) or the mirror (`%USERPROFILE%\Downloads\FH6 Ultimate Camera\`), and never edit live game files, without TJX's explicit GO in chat.
3. **Public repo.**
   - Commit as **TJX <TJX@Ngage.com>**; the repo config is already set, so check with `git config user.email`.
   - **Add no `Co-Authored-By` trailer.**
   - Never put a real name, a `C:\Users\<name>` path or a personal email in a file. Use `%USERPROFILE%`.
4. **Verify with real output.** Show the real output of `cargo check`, `cargo test` and `cargo clippy` before calling anything done.
5. **97% rule.** When unsure about an offset, bitmask, coordinate or crate API, look it up (context7 for crates, the golden packets for telemetry). The golden packets are synthetic and cover only the fields `mock-udp` writes; any other offset is unverified until it is checked against the real game. Ask only if it truly blocks.
6. **No placeholders.** Never present a stub, a hardcoded stand-in for live telemetry, or an opaque full-screen fill as finished work.
7. **No mention of the legacy C# build** in repo files.
8. **Rust only.** The repo contains no C, C++, C#, Python, JS, TS, PowerShell or shell source files.
   - The app and every tool are Rust: lightweight, and the reason we can hit "0 ms".
   - **Blender:** it only accepts Python, so `tools/asset-forge` (Rust) holds its bpy snippets as Rust string constants and passes them to Blender when it runs.
   - **ComfyUI:** driven over HTTP from Rust. Workflow JSON is data, not code.
   - **Web pages:** their logic is Rust compiled to WASM. The JS loader that `wasm-bindgen` generates is a build artefact and is never committed.
   - **Dependencies:** a crate that compiles C internally is allowed only with a decision-log entry. Prefer pure-Rust crates.
9. **Disks (TJX, 2026-12-01 and 2026-12-21).** Big files that git doesn't track (renders, 4K masters, references, board exports, ComfyUI and Blender outputs, backups) go on the external drive `D:\FH6\`, one folder per dash and a separate one for the OSD, laid out in [docs/storage.md](docs/storage.md). Render with `preview-export --out D:\FH6\dashes\<snake_name>\renders\<YYYY-MM-DD>_<label>\`. Cargo targets go on `C:\fh6-targets\<worktree folder>` since 2026-12-09 (TJX: "do it on c for speed"; `D:\fh6-targets` is a junction to it, and a 6-hourly task prunes old caches), and git worktrees stay on `C:`. Always write the `D:` path: while a dash is in work, its folder there may be a link to the fast disk, `C:\FH6\dashes\<snake_name>\`. No dash work goes on `E:`. Check `Test-Path D:\FH6\LAYOUT.md` before you write; if the drive is missing, stop and say so (masters may still go to the Google Drive folder; nothing falls back to `E:`). Nothing is deleted from a source or from `D:` without TJX's yes.

## 4. Machine and tools
- Windows 11, rustc and cargo 1.100 (MSVC), GPU RTX 3070 Ti Laptop (8 GB).
- Display: LG C1 55" 4K OLED at 3840x2160.
- **Blender 5.3:** `%USERPROFILE%\Documents\Dash_Tools\blender-5.3.0-windows-x64\blender.exe`. Run headless with `blender.exe -b -P script.py`.
- **ComfyUI portable:** `%USERPROFILE%\Documents\Dash_Tools\ComfyUI_windows_portable\`. asset-forge starts it when it is not running (`run_nvidia_gpu.bat` starts it by hand); the API is on `127.0.0.1:8188`, and every thread shares it, so never stop it. Installed models: SDXL base 1.0 and refiner, the depth and canny ControlNets and 4x-UltraSharp (`cargo run --release -p asset-forge -- doctor` lists them). A 4096×4096 texture fits the 8 GB card.
- **One GPU lane, the PC's card (TJX, 2026-12-08: "we are no longer using runpod"):** every asset-forge ComfyUI and Blender job runs on the local RTX 3070 Ti (`gpu.lock`, one job at a time), with no `--lane cloud`; `preview-export` and other renders that hardly use the card run beside it on `--lane light`, and the live bench takes the whole card with `--alone`; the Runpod cloud lane is closed (AGENTS.md rule 15). The image goldens are written and checked on lavapipe only: on GitHub (the `goldens` workflow, on request) or in WSL on the PC (`docs/goldens.md`). Every GPU job queues with `gpu-lock` for a lock file in `%USERPROFILE%\Documents\Dash_Tools\` and holds it while it runs; the next job in line gets it the moment it is released. `SKILLS.md` section 5 says which job goes on which lane and gives the `gpu-lock` commands.
- **The FH6 drive holds all assets and work** (TJX, 2026-12-01: "we are storing all assets and work on the external fh6 hardrie"). It is a USB disk with the volume label `FH6`, mounted as `D:` (check the label, because the letter can change). `D:\FH6\INDEX.md` is its map: `dashes\<snake_name>\` holds each dash's `research\`, `references\`, `boards\`, `masters\` (4K masters), `renders\`, `review\` and `archive\`, and a copy of its four rule files; `osd\` holds the OSD's work; `shared\` holds what no single dash owns; `audit\` belongs to the audit threads. Check that the disk is connected before every write, and stop with a clear message when it is not. Put no cargo target and no git worktree on it. Git keeps only the compressed runtime assets.
- **Google Drive is the fallback for masters:** when the FH6 drive is absent, write masters to the Drive folder `FH6 WheelDash v2 - 4K Masters` (the desktop app mounts it at `G:\My Drive\`; check the letter), one subfolder per dash plus `shared\`. The Drive connector can't upload files over about 7 MB.
- **Penpot** (the design tool since 2026-11-23): Penpot's hosted MCP is registered at user scope as the `penpot` server (`execute_code`, `high_level_overview`, `penpot_api_info`, `export_shape`). It only reaches the design file while that file is **open in a browser tab and connected** (main menu ⋮ → MCP server → Connect; a green ● MCP badge shows in the toolbar), so the tab must stay open. Call `high_level_overview` once before the first `execute_code`. Setup, limits and the master file are in `docs/design/PENPOT.md`. Never ask for the MCP key or write it into a file. HTML boards are the fallback.
- **context7 MCP** for crate docs (it needs no API key); the **built-in browser** for viewing `mockups/index.html` and HTML boards, served over loopback (a `file://` page loads without its images; see `SKILLS.md` section 2).

## 5. How a thread works (TJX, 2026-11-27)
1. Read in this order: the approved plan (the coordinator gives you the link) → this file → root `AGENTS.md` → root `SKILLS.md` → `docs/DESIGN_BAR.md` → your phase's files in `program/phases/<phase>/` (`MASTER_PROMPT.md`, `AGENTS.md`, `SKILLS.md`; a dash thread follows `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`) → `docs/PROGRESS.md` → the `HANDOVER.md` of every phase you depend on. **A dash thread has an order of its own** (its four files since TJX's word of 2026-12-01, the shared page since 2026-12-21): this file → root `AGENTS.md` → `crates/fh6-clusters/src/clusters/AGENTS.md`, the rules every dash shares → its dash's `AGENTS.md`, `SKILLS.md`, `TASK.md` and the last entries of `HISTORY.md` in `crates/fh6-clusters/src/clusters/<snake_name>/`. Section 1 of the shared page gives the rest of the order. The dash's four files hold its settled decisions and TJX's words on it, its Blender, motion and reuse plans, what is left, and what has happened to it; the thread keeps them current in the same commit as the work. **The OSD's thread** reads `AGENTS.md`, `TASK.md`, `SKILLS.md` and `HISTORY.md` in `crates/fh6-osd/` after root `AGENTS.md`.
2. **Open with an introduction** to TJX in your thread: the task, the rule files that apply, and what done looks like.
3. Load the skills your phase's `SKILLS.md` lists, at the step it names. Root `SKILLS.md` says how to call a skill or an MCP tool.
4. Work without check-in questions. Stop for TJX only where the rules ask for TJX: a sign-in, a paid service, a deploy, and anything that cannot be undone. TJX is hands-off on reviews (AGENTS.md rule 12): you run the direction check on design work and the closing review yourself with the review skills, post the results, and carry on. Record your other decisions as "my call" in your handover. The downloads TJX pre-approved are listed in `program/README.md`.
5. Queue with `gpu-lock` for the lock of its lane for every GPU job, and hold it only while the job runs (`SKILLS.md` section 5). Threads can share one checkout: commit as TJX with explicit paths, and never switch its branch. If you push a branch of your own, open a draft pull request with its first push (AGENTS.md rule 17).
6. **Review with a fixed checklist,** line by line against `AGENTS.md`, `SKILLS.md`, and `docs/DESIGN_BAR.md`, with yes/no answers (`NOT ASSESSED` with reason where a part does not apply). No scores and no critic loops. A dash uses the checklist in `CLUSTER_PROMPT.md` plus `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, and `driver-glance-and-motion-audit`. Every render, board and motion sequence is reviewed with the `fh6-visual-review` skill and its `visual-review` tool: Claude sees a 4K frame only at about 0.4x, so judge detail on 1:1 tiles, and measure what eyes get wrong.
   Post a short update with a screenshot at each milestone and at least every 20 to 30 minutes (TJX, 2026-11-27); `visual-review annotate` makes it.
7. **Finish:**
   1. Fill in your `HANDOVER.md` from `program/HANDOVER_TEMPLATE.md`.
   2. Update `docs/PROGRESS.md`. A dash thread only appends decision-log rows there (a new dependency or token); the coordinator keeps the status table.
   3. Commit, and merge your own finished work into `main` by AGENTS.md rule 16: every step of its gate, in order, on the same head. Then post `MERGED` as that rule says. The coordinator does not merge it for you.
   4. Post the result and the completed checklist in your thread. Your self-review stands in for TJX's sign-off (AGENTS.md rule 12); where TJX answers later, apply what TJX asks. A dash thread is never archived; AGENTS.md rule 13 says when a helper chat may be.
   5. Last, if your thread pushed a branch, once your work is in `main` and pushed: make sure your pull request shows as merged (if it still shows open, follow AGENTS.md rule 17 before closing it), then check with `git ls-remote origin` whether your thread's branch is still on GitHub. Do not delete it yourself. Say in your closing post and to the coordinator whether it is still there, with its name and head (AGENTS.md rule 17).
