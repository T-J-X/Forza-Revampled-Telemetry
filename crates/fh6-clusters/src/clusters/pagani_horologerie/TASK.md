# PaganiHorologerie: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-15 (thread `Build PaganiHorologerie dash`)

- Status on `main`: ☐ not started; `mod.rs` is the scaffold. Brief: `D:\FH6\orchestrators\orch-hypercar\briefs\PaganiHorologerie.md` (start at `DASH-PIPELINE.md` step 4).
- Branch `claude/laughing-goldwasser-e3ac26`, cut from `main` at `b4aa4599`, with `origin/claude/orch-hypercar-aefcbe` (`c0b0cf91`, PR #88: plate v3, sprites, recipe, `ASSETS.md`) merged in.
- Research: step 1 done ahead by orch-hypercar (`RESEARCH.md`, "Step 1 completed ahead", and "Board v2 and its departures").
- Board v3: `D:\FH6\dashes\pagani_horologerie\boards\v3\` (six states, `gen4.mjs`, `*.layers.json`). R0 by Lead · Design: **PASS** (2026-12-15, `boards\v3_review_orch-reviewers\FINDINGS.md`), with two items carried to code: a lume hub lamp that warms at the shift (or a recorded departure), and the right dial's knurl specular capped below the lit sector's peak (05 limiter, k1).
- Board v3.1 (orch-hypercar, 2026-12-15, `boards\v3.1\gen41.mjs`): OIL became TORQUE (Nm with kW, lb-ft with hp; 0 at or below 300 rpm) and the COMFORT / SPORT label was removed, its slot left black.
- Plate v3: **BACK** from Tools · Asset check (2026-12-15: A11/A4, the same 6 px diagonal grooves on the crescent and both faces; A10, port bridge p95 0.50). Plate v4 is orch-hypercar's (recipe on PR #88; this branch does not touch `tools/asset-forge/src/recipes/pagani_horologerie.rs`). Pipeline stage 4 binds: no visual code until plate v4 passes Asset check and Lead · Design's 1:1 look.
- Code: first build on plate v4.2 (2026-12-15, `ae62889a`, R1-ready): the scaffold is replaced. Models with unit tests: `geom.rs` (zone table from board v3), `scale.rs` (270° per-car rev scale, speed scale, live red zone), `stages.rs` (the four rev stages, ring level, drum lip, hub lamp), `drum.rs` (gear drum roll), `porthole.rs` (28:30 and 48:30 gearing), `readout.rs` (the six screen figures in both unit systems), `needles.rs` (needle springs and the first-race-start sweep). Goldens: 4 on WSL lavapipe, checked twice, byte-identical. Open: RL13 height (lip and ring strobe taller than 42 px, asked Lead · Design), plate v4.3 drop-in.

## 2026-12-16 (gate round 2 NO at 1023ebf6, and Lead · Design's R3 ruling; GO from orch-hypercar 08:20)

- Gate report: `D:\FH6\dashes\pagani_horologerie\review\r1_regate_1023ebf6\GATE-R1-R12-round2.md`; ruling: `D:\FH6\dashes\pagani_horologerie\review\r1_gate_182a5b4d\LEAD-DESIGN-R3-RULING.md`.
- (1) blend(): the rest key covers once with full alpha and the swing keys add colour only, so the hub and bridge stay opaque in every key. Done: yes (code; v6.1 review renders at 241bf232 show no see-through hub).
- (2) Needle freeze after the upshift: the spring is re-seated when it leaves the span between the shown value and the data. Done: yes (unit test `after_the_upshift_drop_the_needle_follows_the_climb_on_the_next_frame`).
- (3) Needles fade before the figures; print brighter than the needle: a lit cream-white core on each needle (board v3.5). Measured on the v6.1 renders: the needle is brighter than the print (0.45 against 0.32 at the blur gate), but at the squint the needles only tied the screen figures over the silver centre (02: 3.4 against 3.2; 04: 2.9-3.0 against 3.05). So board v3.6 adds a soft needle shadow on the dial (lume outline +3 px, sigma 4, black 0.8, no offset), and the code draws it with `Painter::shadow` under the blade. Done: board yes, code yes; the squint re-measure is pending the v6.2 renders.
- (4) Build-up arc in the board's cream (`Hue::Ink` = #E8DEC8). Done: yes.
- (5) Plaque glyph boxes at 1080p: the plaque is not drawn under 6 px cap. Done: yes (code); goldens pending.
- (6) Drum glyphs under the lip: an opaque bed under the lip band, clipped to the window. Done: yes (code).
- (7) Parked GPU: no tool times a dimmed frame; the handover labels the proxy and marks the dimmed p50/p99 NOT ASSESSED with the gap. Done: no (pending the handover).
- (8) Fresh blind read (seed 2216: 8 drawn frames + seq 23-26 + h1 + h2, shuffled, one `cold-reviewer` run on the v6.1 renders): gear right on all 14; both limiter frames read as limiter (RL12 fixed); zone wrong on seq 23 and 53 (83% and 80.3%, at the 80% line); speed from the needle to 0-7 mph. Done: yes (`D:\FH6\dashes\pagani_horologerie\review\blind_2216\RESULT.md`).
- (9) Docs: family spec RL13 (c), geom zone table, faces, RESEARCH departures. Done: yes; HANDOVER lines pending.
- (10) Recipe on this branch (`cdf3c1f0`'s `pagani_horologerie.rs` and the IOR line in `bpy.rs`); the thread owns it now. Done: yes.
- R3 ruling: board v3.5 (Penpot page 07, rows y 26200 and 28600; P1 posted), then plate v6 in the recipe (satin-black spun ring, polished silver dome centre, hub radius 36, plaque at 62 px, fluted crescent with the new hero `flute` pattern, LIFTER lobe) and the lit rim and LIFTER engraving in code. Done: board yes; plate v6 render, Asset check, Lead · Design stage 4: no.
- Closing line 32 (orch-hypercar 14:22: a bespoke ComfyUI asset cannot be a reported no): plate v6.2 adds an SDXL milling macro (`MILLING`, seed 34216, seamless 4096 px master, made neutral) under the crescent's procedural flutes: it varies the flutes' depth (±20 % per deviation) and the roughness like tool chatter. The 3.54 px flutes stay procedural (SDXL cannot hold an exact pitch). Done: recipe yes; render, Asset check and stage 4: no.
- Then: goldens, workspace gate, HANDOVER, R1-READY for gate round 3.

## 2026-12-16 (R1 gate fixes, after NOT READY at 182a5b4d)

- Gate report: `D:\FH6\dashes\pagani_horologerie\review\r1_gate_182a5b4d\GATE-R1-R12.md` (yes: R1, R12, RL13 (c)).
- Sprites v5.2 (`cdf3c1f0`, Asset check PASS Check 5) dropped in at `68e9eb50`: hub sprite unturned over a blade-only needle, ring-lit crown wheel. Done: yes.
- Motion: needles critically damped, never past the data; drum readable on its first frame; crown-wheel blur round the axis. Done: yes (unit tests).
- Boards v3.3 and v3.4 (Penpot page 07, rows y 11200 to 18600), then code: cream print, RL18, plaque units, small row units with fit, LAT G / LONG G fallbacks, build-up, blur-gate type, drum neighbours. Done: yes.
- Direction check (cold reviewer, blind read, glance, static, stretch): recorded in HANDOVER. Decision: go with changes; V13 and V17 noes are the plate finishes with Lead · Design. Done: yes.
- Docs: RESEARCH departures and reuse reasons, AGENTS Done-means. Done: yes.
- Goldens (two writes byte-identical, two checks), live bench (active, parked, scaffold), workspace gate (dash_gates G2 needed `g_long` in the matrix row), `## Closing review` lines 1 to 67 with the noes reported (27, 30, 32, 34, 35, 44 cadence, RL12), R1-READY. Done: yes.
- Next: orch-hypercar runs R1 and the six-lead panel; Lead · Design rules on the plate's recreation gaps.
- Not on this branch: the plate's recreation gaps (clous faces, plain crescent, lit rim) wait for Lead · Design.

## 2026-12-16 (plate v5.1 PASS)

- Plate v5.1 (`b17d3a80`, Asset check PASS Check 4) dropped in at `d63b679b`; the per-dash `ASSETS.md` says "a flat dark floor", not "frosted" (orch-hypercar: no bead-blast texture is visible).
- Fixed: the start-up sweep ran on the first racing frame, so every still caught it (needles part-way back, crown wheels as soft discs); it now waits for an observed race-on rising edge.
- RL13 (c) at `fdf982dd`: Lead · Design yes (22:31). Flash audit on v5.1: sequence 30–41 and held limiter 45–72 both yes (tallest 21 px; red 1–2 px from the needle bounce).
- Next: goldens on WSL lavapipe (write, check twice), the workspace gate, R1-READY to orch-hypercar, which runs R1 and the panel.

## Resumed 2026-12-15 21:45 UTC (Project Lead unparked)

- RL13 option (c): board v3.2 drawn (Penpot page 07, row y=8400) and coded; flash audit passes (tallest 21 px, tip 0 red px). Waiting for Lead · Design's re-check of the diff.
- Plate: v4.3 was BACK (porthole chord); asked orch-hypercar where v4.4 stands. Goldens, the workspace gate and the new R1 report wait for it.

## Parked 2026-12-15 16:30 UTC (Project Lead's pace order)

- Plate v4.3 merged at `7ee3aceb` (no shared ledgers). The committed goldens (`a89e094e`, `ae62889a`) were drawn on v4.2, so they are stale against v4.3: orch-hypercar said to hold the final goldens until plate v4.4 (glints p95 ≤ 0.20, roll-off 0.1→0.2), which is rendering.
- RL13: Lead · Design chose option (c) (mail row 16:23). The ring sector and drum lip hold **steady** red on the limiter. Only one arc segment at the sector's limiter end strobes: ≤ 42 px on its longest side, 10 Hz, lit on its first frame, white-hot when on (`#FFE8EC` core), red-dark when off, with no halo pulse. **Board first:** draw board 05 / 05b, post the on/off diff and the flash map, then change `stages.rs` (`Look`, `level`, `lip`) and `draw.rs`. After that, `visual-review flash` on the limiter sequence before R1.
- Then: merge plate v4.4, re-render, write the goldens on WSL lavapipe (twice, byte-identical), run the workspace gate, and report R1 to orch-hypercar again.
- Mailbox rows still open: v4.4 and RL13 hold (15:41), RL13 option (c) (16:23).

### Open before or during the build (raised to orch-hypercar, 2026-12-15)
1. ~~OIL °C~~: settled by board v3.1 (TORQUE).
2. ~~COMFORT / SPORT~~: settled by board v3.1 (removed, slot black).
3. **RL17** (no shift cue in top gear or on an EV): `Signals` has no "no shift cue" flag yet, so it is NOT ASSESSED until shared code adds one (orch-hypercar accepted, 2026-12-15).
4. Board v3 sweeps **270° from −135°** with the scale end per car from `limiter_rpm` (RL15, RL16): accepted by orch-hypercar 2026-12-15 and logged in `RESEARCH.md`; the AGENTS.md test angles are updated. Departure goes in the handover.
6. The gear drum is 150 px wide with a cap about 118 (brief: window 220, cap 150): logged as a departure in `RESEARCH.md`; the gear's contrast and blur gate are checked at R1.
5. `fuel`, `tyre_temp` and `distance_traveled` (FUEL, TYRES, TRIP) are decoded but unverified offsets (root rule 1): say so in the handover; `fuel` hides at `>= 0.995` (`OOP10`).

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH PaganiHorologerie` as its first line, the rule files of this folder, and what done looks like; open a draft pull request with the first push, its title starting with `PaganiHorologerie`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: yes (2026-12-15: thread opened, draft pull request opened with the first push)

### 2. Step 1: check and extend the research
Confirm every Cited point of [RESEARCH.md](RESEARCH.md) and settle its open items: the dial sides on the coupe (photo 2 at full size), what turns in the portholes and whether it moves with the needle (the C10 film, owner videos), the speedometer end (217 mph is 349.2 km/h, so 360 or 400 km/h), the red-sector start, the rev scale geometry R8, needle tail and counterweight, the face finish (spun, sunray or bead-blasted), any start-up sweep. Fetch photos 1 to 10 into the Drive references and `D:\FH6\dashes\pagani_horologerie\research\`. Add the five-golden benchmark notes and the sibling-uniqueness check against `BugattiTourbillon`, `KoenigseggGyro`, `RattrapanteSector`, `AmgMbuxClassic` and `PorscheAnalog` (`DGM11`).
- Done when: each "unconfirmed" item in `RESEARCH.md` is answered with a source or marked still open with the reason, and the photos are in both folders.
- Done: yes (orch-hypercar, ahead, 2026-12-01: RESEARCH.md "Step 1 completed ahead"; still open there: what turns in the porthole, the start-up sweep, the exact typeface)

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` over the kit, the hero library and `common/`, and write it into `RESEARCH.md`. Send the three `LIBRARY GAP` lines (fluted aluminium swatch, porthole movement vignette, conical dial-centre normal) to the pre-build thread through the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: yes (orch-hypercar, ahead: RESEARCH.md "Reuse gate")

### 4. Step 2: Penpot board
On page `07 · PaganiHorologerie`, decide each open question of RESEARCH §9 (dial sides, crescent instead of a tonneau plate, real faces instead of guilloché, slim needles, the date window in the screen's proportions, pedal fans and bezel ratchet kept small or dropped, the logo zone where the PAGANI plaque sits, typeface, cool white backlight). Draw the 4 cockpit states as separate pieces with the grande-date jump and the brow-rail limiter in the motion notes; check the 1440 × 560 envelope, a 4-digit power figure if shown, and a square emblem (`AHP11`). Write the zone table at the top of `mod.rs` and the page and board IDs in `README.md`. Export the boards to `D:\FH6\dashes\pagani_horologerie\boards\`.
- Done when: the page has 4 states and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: no (board v3 drawn, six states, R0 PASS 2026-12-15; its board IDs are not yet in README.md)

### 5. Step 3: ComfyUI
Make at least one bespoke ComfyUI surface that the board shows, raw-material prompts only, vetted at 1:1 (`KPR8`, `KPR9`), on the cloud lane while the budget lasts.
- Done when: the texture has an `ASSETS.md` row and its master is in `D:\FH6\dashes\pagani_horologerie\masters\`.
- Done: no

### 6. Step 4: Blender
Through the recipe and the hero library: the fluted bright aluminium crescent and bezels, the porthole movement with a separate wheel layer that turns, the recessed silver dial centres, the needles and polished domed hubs (with `polished_steel_matcap`), at three light azimuths, all 4K.
- Done when: the runtime files are in `assets/clusters/pagani_horologerie/` with `ASSETS.md` rows and the masters are on D:.
- Done: no (plate v3 at c0b0cf91 is in assets/clusters/pagani_horologerie/ with ASSETS.md rows, but Asset check sent it BACK on 2026-12-15; plate v4 is orch-hypercar's)

### 7. Step 5: first build and direction check
Replace the scaffold with a first build that draws the Blender plate at full strength with live data roughed in; render `02_mid_cruise` in the cockpit composite; run the direction check against photos 1 and 2 and post `DIRECTION CHECK PaganiHorologerie`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no (first build rendered and posted 2026-12-15; the direction check runs with the panel)

### 8. Step 6: build
Finish the `Cluster`: both dials on `needle_dial`, the grande-date window (units disc 36° a digit, tens disc blank or 1, R in warning, N at 72% ink), the porthole wheel geared to its needle, the brow rail strip, the logo zone on `CarLogo` and the custom name, `config.extra` keys for bezel finish, dial-centre finish and the porthole. Unit tests: the rev scale, the scale end, torque = P × 60 ÷ (2π n) with 635 kW at 6,000 rpm giving 1,010.6 Nm, gear 10 as "1" and "0", the porthole still when the needle is still.
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters pagani_horologerie` passes.
- Done: yes (2026-12-15, `ae62889a`: no `Scaffold::new`; `cargo test -p fh6-clusters` passes)

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU (sequence p99 and every state); goldens written and checked twice on lavapipe in WSL; `dash_gates` green with the matrix row updated to the inputs the dash reads; clippy and `rustfmt --check`; the live bench against a scaffold dash (at most 0.3 ms added to the CPU p50) and the parked scenario; extreme cars (12,000+ rpm, a 4,500 rpm diesel, an EV).
- Done when: every output is in the handover.
- Done: no (GPU p99 0.258 ms, goldens twice, dash_gates and the workspace gate green; the live bench and the full visual review are open)

### 10. Step 8: product page and OSD
`mockups/PaganiHorologerie/index.html` from `preview-export`; the dash in the OSD carousel with its thumbnail and option rows; the logo zone follows the driven car's brand and shows the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, departures (RESEARCH §9) and "my calls".
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line, run the six-lead panel and its checker, post `REVIEW PANEL PaganiHorologerie`, then merge by root `AGENTS.md` rule 16 and post `MERGED PaganiHorologerie · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
