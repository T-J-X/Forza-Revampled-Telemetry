# HANDOVER: Dash · AmgOneF1 (catalog row 52)

Thread `Build AmgOneF1 dash`, branch `claude/dash-amg_one_f1`, draft PR #56. Findings and yes/no answers only: no scores.

## Exit criteria
Copied from `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`:
- The introduction was posted, and the thread is not archived.
- `RESEARCH.md` is written, with sources, five-golden benchmark notes, and the `kit-and-prebuild-reuse-gate` inventory (`KPR1`–`KPR5`).
- The design board is the Penpot page `07 · <Name>` with 4 states per view; its page and board IDs are in your `README.md` and in the handover. The HTML page alone is not enough.
- At least one bespoke ComfyUI asset and one bespoke Blender asset are in `assets/clusters/<snake_name>/`, used in the cluster, each with an `ASSETS.md` row (recipe, seed, licence and the master's file name), and the before and after pair is in the handover. The 4K masters are in the Drive folder.
- The module is complete, with no TODOs, and goldens pass.
- 4K renders plus the 60-frame sequence and the product page are in `mockups/<Name>/`.
- The live bench report is in the handover, and the GPU time under 0.5 ms from `preview-export` is recorded.
- The direction check was posted and self-reviewed to a go (with any changes done), and its findings are in the handover, with TJX's words quoted where TJX answered.
- Every line of the closing review (including lines 41–44 and `docs/DESIGN_BAR.md` rules) is yes (or `NOT ASSESSED` where a part does not apply), or a line that could not be fixed afterwards is reported in the handover, in the thread and to the coordinator.
- The visual review (`fh6-visual-review`, V1 to V26) and the three quality-bar audit skills (`automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, zero scores) are in the handover, each line with its evidence.
- The six-lead review panel ran on the final build before the merge, and its findings and what was done are under `## Review panel` in the handover.
- The handover is written, the dash is merged into `main` by this thread (AGENTS.md rule 16) with `MERGED` posted in the thread and the chain thread, and the product page and the completed checklist are posted in the thread.
- A draft pull request has been open since your branch's first push (AGENTS.md rule 17).

## What was built
The Mercedes-AMG ONE's driver display in the Race look of the newest customer cars (research of 2026-12-01: no redesign since 2022; RM Sotheby's May 2026 lot, Shmee150 2024, Adrian Portelli 2026), under the twelve shift LEDs of the yoke's carbon top bar. Zones (zone table in `mod.rs`):
- **Rev scale:** a thin ice-blue rail with white dots every 500 rpm, a glowing amber fill from the left, a thick red block over the last thousands (from the thousand at or below the shift point), italic numerals numbered from the car's own maximum (every 2000 above 16,000; the drawing is capped at 25,000 rpm), and READY in green while the engine turns, else OFF.
- **Gear:** Saira Condensed 800 at cap 120 between two blue bracket arcs that carry its neighbours, under a three-box selector row; the shared `HeroGear` entry on a change.
- **Floor:** a faint navy cast over the screen, a teal pool brightest under the gear, a teal fan and rungs that run with speed, thick smoothly curved glowing red road edges whose far ends bend with lateral G, and a blue-teal crest with the speed under it.
- **Left stack:** torque (derived, P/ω), boost (rpm on a car without boost), and the 0–100 km/h (0–60 mph) time of the last run (READY while standing, G until a first run).
- **Right:** a segmented blue power ring (power as a share of this car's peak in the session) with a yellow arrow, the power figure and unit.
- **Foot:** brake and throttle bars with 100/50/0 scales; the AMG badge plate holding the logo zone (`LogoZone`: brand, name or both).
- **Wheel bar:** the Blender plate (carbon bar, 12 domed lenses in black cups, alcantara shoulders) at three key azimuths cross-faded with the virtual light; procedural fallback. LEDs fill left to right from the palette's first stage to the shift point, 4 `go`, 4 `warning`, 4 `shift`; at the shift point all 12 take `shift` and only the row strobes (10 Hz from a lit first frame; a 2 Hz breath in reduced-flash mode); a 120 rpm off-hysteresis that a gear change drops.
- **Palette:** AMG red, ice blue, pointer yellow, the F1 shift blue (factory palette under `AutoBrand`; the driver's palette otherwise). Housing: an OSD option, off by default.

## Verification output
(Real output, final head; GPU numbers from the RTX 3070 Ti Laptop at 3840×2160.)
- `preview-export --cluster AmgOneF1` (cockpit, the only view the catalog lists): `01_idle 0.283 ms`, `02_mid_cruise 0.305 ms`, `03_redline_strobe 0.395 ms`, `04_drift_braking 0.389 ms`; `sequence: 60 frames, GPU p50 0.385 ms, p99 0.395 ms`.
- `cargo test -p fh6-clusters --lib amg_one_f1`: `test result: ok. 16 passed; 0 failed`.
- `cargo test -p asset-forge amg_one_f1`: `test result: ok. 4 passed; 0 failed`.
- `cargo test -p fh6-clusters --test dash_gates`: `test result: ok. 10 passed; 0 failed` (after the 25,000 rpm cap: G5 had found a hostile limiter making the scale loop draw thousands of dots; and the matrix row now lists every input the dash reads).
- `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`: `Finished`, no warnings.
- `rustfmt --edition 2021 --check` on the module and the recipe: clean.
- Goldens on lavapipe in WSL (`image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`), then `Check on llvmpipe` twice: `test result: ok. 1 passed`; written a second time: SHA-256 byte-identical; no `*.actual.png` left.
- Live bench (60 s, `--demo --stats`, mock-udp `bmw_m4_cs` streaming), `mockups/AmgOneF1/live_bench_AmgOneF1.md` and the scaffold baseline `live_bench_CarplayIsland.md`: CPU per frame p50 / p99 / max 0.666 / 1.220 / 1.659 ms (4760 frames, 79.3 fps) against the scaffold's 0.764 / 1.253 / 1.486 ms (4637 frames): the dash's own share of the p50 is under 0 (no measurable cost). The app total's p99 is over 1 ms for the scaffold too: a host-level figure, reported to the coordinator, no shared code edited. The receive rows show 0 samples in `--demo` mode (the demo drives the dash, so no packet timing is recorded): NOT ASSESSED there.

## Before and after pair
`docs/handover-shots/cluster-amg_one_f1-before_after.png`: the scaffold's `02_mid_cruise` crop (kept before the work, `E:\fh6-scratch\amg_one_f1\before\`) beside the final one. The real-vs-board-vs-render sheet: `docs/handover-shots/cluster-amg_one_f1-real_board_render.png`; the four final crops: `docs/handover-shots/cluster-amg_one_f1-0{1..4}_*.png`.

## Assets and masters
Runtime files (in git, `assets/clusters/amg_one_f1/ASSETS.md`): `wheel_bar_0.png`, `wheel_bar_1.png`, `wheel_bar_2.png` (1320×114, 85–87 KB each; Blender hero scene `amg_one_f1::bar_scene`, Cycles 384 samples, 2 px per 4K px box-filtered to 1:1, key at −135°, −160°, −110°; MIT). Bespoke ComfyUI asset: `amg_one_alcantara_grip.png` (SDXL seed 52016, seamless 4096², rendered into the shoulders; CreativeML Open RAIL++-M output). Masters copied by `--masters amg_one_f1` to the Drive folder `FH6 WheelDash v2 - 4K Masters/amg_one_f1/`: `hero_amg_one_f1_wheel_bar/beauty_0.png`, `beauty_1.png`, `beauty_2.png` (2640×228) and `comfyui/amg_one_alcantara_grip.png`, plus the step-1 references under `references/`. The Drive drive letter was not mounted at the closing review, so the folder listing could not be re-read then. Cloud: both asset runs joined pods other threads had already started (pool members 1 and 2), so the spend log attributes no session of its own to this thread; no pod was up at the close (`cloud status`: none up; budget $11.82 of $50 spent in all).

## Changes from the real display and from the brief
- The left stack shows torque, boost (or rpm) and the 0–100 time instead of HV battery charge, oil and HV battery temperatures (not in the packet; "MBUX but better", DESIGN_BAR §2).
- The right meter shows power as a share of the session's peak instead of the drive-mode / hybrid dial (not in the packet).
- The bottom bars show brake and throttle (the real screen's bars carry other data).
- The red road edges are drawn in every mode, thick and smoothly curved (TJX: "Smooth thick red edges"); on the real car they show in Race Plus and Strat 2.
- A faint navy cast over the screen (TJX: "Navy screen glow"); the real background is near-black with a faint blue cast, which this matches at a level kept under the static cap.
- The LED colours (4 green, 4 red, 4 blue, all blue at the shift point) are the game's order and the F1 convention; the real lit colours were not found in any source.
- The brief's starting layout (a slab in a housing under a rim arc, a lap delta line) was replaced by the frame grabs, as the brief asks; no lap delta (no lap data outside a race).

## Shared places touched
- `crates/fh6-clusters/src/housing.rs`: `AmgOneF1` added to the default-off arm of `housing::default_for` (DESIGN_BAR §2), the documented way a dash gets the OSD Housing toggle.
- `docs/TELEMETRY_USAGE_MATRIX.md`: the dash's own row.
- `tests/golden/images/AmgOneF1_*.png`: the dash's goldens.

## Requests for shared code
- `visual-review flash` sees only the 12-frame limiter hold (6 Hz and faster); a longer hold would let it count WCAG's one-second window (the skill's section 8 lists this already).
- The kit's font pack has no italic Saira; the scale's italics are the kit's synthetic slant (`TextStyle::slant`).

## What sibling dashes must know
- A hostile `max_rpm` (`f32::MAX`) turns a "one dot per 500 rpm" loop into thousands of draw items: clamp the drawn scale (here 25,000 rpm) before looping.
- Glance-gate boxes need background on every side: a 24 px box round a glowing bar measures the glow against itself.
- A lit LED row needs a tight glow (sigma 5, intensity 0.3 here), or the glow between the lenses fails the 3:1 gate.

## My calls
- The rev scale draws to 25,000 rpm at most; the power ring learns its peak per car per session, from a value seen on two frames in a row above 10 kW.
- The power ring's fill rides the panel spring, so a limiter bounce does not jitter the arrow.
- READY/OFF follows rpm > 1.

## Direction check
TJX reviewed the builds directly in this thread, so TJX's own words decide (AGENTS.md rule 12):
- First build (flat grey zones on black): **rejected**, TJX: "okay this looks nothing like the real life version". Finding: the zone table matched the photos but the look did not (colours, glow, line shapes, type case). Done: board v3 redrawn from a 6× crop of press photo 22C0211_047 and posted beside it; TJX: "Yes, recode it".
- Render v3.1: TJX: "Needs changes", then "do research so it looks like the most moder version, Navy screen glow, Smooth thick red edges". Done: a research workflow on the newest customer cars (four angles, each finding re-checked; `RESEARCH.md`, "The most modern screen"), board v4 in Penpot, recode, render.
- Render v4: TJX: "Yes, finish it".

## Work log
- 2026-11-29: step 1 research, five-golden inspection, KPR1–KPR5 (`09c0f3a`); asset recipe and cloud renders; first build rejected; board v3; recode (`a010c06`); paused for usage staggering at 20:21 UTC.
- 2026-11-30: merged main (logo-zone fix 4354009); the plate follows `LogoZone`; v3.1 render (`f6501b6`).
- 2026-12-01: research of the newest screen; board v4; recode (`d4007818`); dash_gates fix (`4ad90618`); goldens on lavapipe (`20707721`); LED glow tightened for the glance gate; the power ring's spring for the limiter arrow; closing review.
