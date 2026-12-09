# Gt7CockpitPro: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Dash added to the catalog
TJX asked for it: "we already have Gt7HoodPro nearly finished id like some other variants of this as its just clean" (recorded in the brief in CATALOG.md). Build #22, catalog row 55, Motorsport category, Modern Digital 2027 family, cockpit; the cockpit sibling of `Gt7HoodPro`.

### 2026-11-28 · Scaffold module
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") added `mod.rs` (the shared under-construction frame), `spec.md`, `README.md` and the empty recipe. The four scaffold goldens on `main` show that frame (their commit date is not in the sources).

### 2026-11-28 · Pre-research
Commit `6459ac73` ("Pre-research: ChronoEventHorizon, GlyphDotMatrix, Gt7CockpitPro, ChronoMultiverse, LiquidMorph, BugattiTourbillon") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": GT7's Cockpit View draws the same compact band as the Bonnet View; its sizes hold across views (the basis for the view handover); the rev strip is a shallow arc of radius about 3711 px; the brief's ribbons, diamonds, squircle and Saira Condensed came from the old hood design; round dials and the paged MFD belong to `Gt7ModularTripod`; GT7's Chase View shows the compact band, a correction for the hood note; three LIBRARY GAP lines. The nine GT7 manual pictures were fetched the same day (`FETCHED.md`, with SHA-256).

### 2026-11-28 · Pre-build library
No kit: PREBUILD.md says it shares `Gt7HoodPro`'s parts.

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") added the "Checked by pre-research" line: the brief is out of date, and the arch is built from GT7's real rev strip with the hood dash's type.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\gt7_cockpit_pro\` holds `research\` (README.md, RESEARCH.md, spec.md), `references\` (nine GT7 pictures, `SOURCES.md`, `FETCHED.md`), `masters\prebuild-worktree\computed\` (an aluminium Fresnel LUT and an anti-glare matte grain), `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash; its section on `Gt7HoodPro` covers the shared parts.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\gt7_cockpit_pro\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\gt7_cockpit_pro\research\references\`, and everything else to `D:\FH6\dashes\gt7_cockpit_pro\masters\google-drive\`. On Drive the folder held: `comfyui`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 · Dash thread opened; research and boards from orch-motorsport
The dash thread "Build Gt7CockpitPro dash" (branch `claude/dash-gt7-cockpit-pro-23c7d6`, draft PR #121) took over orch-motorsport's research and boards. It cherry-picked the plate recipe and prebuild kits (`cd8c689b`) and took README.md and RESEARCH.md (`f9ae333b`). Board round 10 on Penpot page `07 · Gt7CockpitPro` passed orch-reviewers' arch gate (`D:\FH6\dashes\gt7_cockpit_pro\boards\r7_review_orch-reviewers\FINDINGS.md`). Its key decision is that the arch is the rev scale and the shift lights at once: the whole arch is the car's shift rpm, with a marker at its right foot. There is no separate row of lamps, following TJX on 2026-12-09: "it should be built into the aesthetic instead of just dots".

### 2026-12-09 · Hand-off frames on the board; plate recipe after the asset check
- Penpot: three hand-off boards at y 700 (f0, the gear-change frame with the 40% flash; +50 ms; +67 ms), cloned from 03. The AT/MT tag is dropped because FH6 sends no transmission type.
- Tools · Asset check (`D:\FH6\orchestrators\tools\asset-checks\gt7_cockpit_pro.md`) returned the plate and the anti-glare texture:
  - Plate: the G puck's dish was a flat face, so it is now a lathed concave black-glass cap (7 px deep, normals up to about 12°) under an 8 px gunmetal ring.
  - Anti-glare texture: the ComfyUI micro-matrix is dark beads on white (p95 0.81) and does not tile. It is dropped, and the carrier stays black glass as the check passed it.
  - Rim: the plate now carries the r10 static rim as a brushed-steel lip (r 1087, 14 px). The cluster draws the rim as a vector only when the plate is missing.
- `mod.rs` replaces the scaffold. It adds `geom.rs` (the board's zone table and arch maths) and `hardware.rs` (plate and tile sprites, procedural fallback).

### 2026-12-09 · STOP and RESUME
The Project Lead relayed TJX's "everything stop" at about 09:40 UTC, and the work in progress was pushed (`670b9516`). The test job queued before the STOP never ran: the lock was held until its limit with no cargo output. RESUME came at about 10:55 UTC, relaying TJX: "resume the workflow we have set".

### 2026-12-09 · Rev limiter to `REV-LIMITER-SPEC.md`; shared code adopted
- Board round 11 (Penpot page `07 · Gt7CockpitPro`):
  - The full arch is the car's limiter, the hood dash's rule. The lit counts on the four review states are 10, 57, 95 and 78.
  - The shift-rpm marker is a small triangle outside the arch at the live shift point.
  - New held boards: 03a build-up (8,000 rpm, red from GT7's 93% warning stage) and 03b at shift, under limiter (8,500 rpm, steady, tile up). Board 03 is now the limiter strobe.
  - The AT/MT tag is gone from every board.
- Code:
  - Four states (RL4): the ink run, red from the warning stage, steady red with hot ink cores at the shift point, and the 10 Hz strobe only on `Signals::on_limiter`.
  - The halo comes from a steady source on the limiter (RL13).
  - Main's shared code (`b415fadc`) is merged and adopted: `Signals::{limiter_rpm, on_limiter}`, the effective `shift_rpm` (clamped under the limiter's entry, RL6) and the tokens' `revStages.hysteresisRpm`. The dash's own limiter constants are gone.
  - `ShiftLights::update_split` is not used because it drives the shared pod strip, and this dash has GT7's arch, not pods.
- Colour: the shift and limiter states keep GT7's red (`warning`) and do not use `palette.shift_lamp()`. On Modern Digital `shift_lamp` is the family's lavender `#978DFC`, which GT7's strip never shows (the golden rule: GT7's own device). S5 is met by its second clause: the shift state lifts its cores toward ink (0.9), so the shift frame is the brightest the arch shows (RL11).
- Research: GT7's strip radius is 3,674.7 px for chord 803 and sagitta 22. The first pass wrote 3,711, an arithmetic slip; RESEARCH.md, AGENTS.md and the test are corrected.

### 2026-12-09 · First full render, GPU fix, rim lip handed to Tools · Blender
- **First `preview-export`:** the shift and limiter states measured 0.524 and 0.630 ms, over the 0.5 ms budget. A `TickRing` is bounded by the square around its whole circle (r ≈ 1,100 px), so each lit ring shaded most of the frame. Each LED is now its own butt-capped line (`Arch::lens`), live and in the fallback. Result: 0.147 to 0.341 ms per state, sequence p50 0.242 ms and p99 0.337 ms (`42d2cfbc`).
- **Flash audit, held sequence:**
  - The limiter hold (45–71) flashes at exactly 10 Hz (3 on / 3 off), 32 px tall against the 42 px limit; the worst 10° field holds 7,366 of 21,526 px².
  - The shift hold (12–41) shows only digit changes.
  - The tile is steady through both holds; frame 72 is the hand-off flash.
- **Rim lip:**
  - The asset check sent plate v2 back (A10): the lip read 0.38–0.81 in keys -160 and -110, against the 0.20 cap.
  - The rig is Gt7HoodPro's band rig, with no over-powered light in it.
  - Three material trials, measured by a scratch probe (`D:\FH6\dashes\gt7_cockpit_pro\tools\probe_lip.py`), all stayed over the cap in key -160. The table is in the recipe's `RIM_ANISO` comment.
  - Handed to Tools · Blender by the Project Lead's rule. The runtime plates stay at `f2c70d31`.

### 2026-12-09 · Plate v3 passed, goldens, live bench
- **Plate v3 (`f1cfc40e`):**
  - Tools · Blender's lip at roughness 0.20 (cherry-picked as `22be441a`) and a 0.5 px chamfer.
  - Asset check 3 passed it: lip p95 0.058, 0.105 and 0.050 across the three keys.
  - The carrier's 1–2 px chamfer glint counts as a highlight, not a static area.
- **Goldens:** written on lavapipe in WSL, checked twice and rewritten byte-identical (`f6210d24`). The first run never started: Git Bash rewrote the `/mnt/c` script path, so the rerun used `MSYS_NO_PATHCONV=1`.
- **Live bench, 60 s on the RTX 3070 Ti, CPU per frame p50 / p99 / max (ms):**

  | Run | p50 | p99 | max | Notes |
  |---|---|---|---|---|
  | Gt7CockpitPro, active | 0.599 | 0.986 | 1.361 | receive-to-present p99 2.796 |
  | Scaffold (ChronoEventHorizon) | 0.734 | 1.255 | 3.729 | |
  | Gt7CockpitPro, parked | 0.601 | 0.967 | 1.166 | idle-dimmed frames 0.581 p50 |

  The dash's own share is −0.135 ms p50, within noise of 0.
- **Final render (plate v3):** GPU 0.147 to 0.340 ms per state, sequence p99 0.337 ms. Renders and reports are in `D:\FH6\dashes\gt7_cockpit_pro\renders\final_f6210d24\`.

### 2026-12-09 · Closing review
- **Cold reviewer** (seed 8823):
  - It noticed the speed and gear first.
  - It did not recognise the target ("Don't know").
  - The blind read was right on all 8 frames.
- **Fixed** (`16c3e32e`, `0da65d6c`):
  - The run timer drops a run that rises faster than 3 g. A rewind read "0–60 mph 0.17 s".
  - The g and hp units and the run timer use the static ink.
  - The alert halo comes from one steady floor source at bloom 0.3. Stray light outside the envelope + 40 px fell from 23,440 px (h1) and 4,312 px (03) to 0.
  - Goldens r12 rewritten on lavapipe (`958d3262`).
- **Reported:**
  - no bespoke ComfyUI asset in use (line 32);
  - the shared-code copies (KPR3);
  - the dish's flat reflection (AHP4 / OOP3);
  - the 93% stage changes by hue only (DGM8);
  - the faint pod keyline.
- HANDOVER.md written.
