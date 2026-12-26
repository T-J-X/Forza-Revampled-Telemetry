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

### 2026-12-09 · Forged carbon, frosted Liquid Glass pod, dish and LEDs (plate v4 to v6b)
The Project Lead: "Do the fix, don't report it as a gap", since no dash merges with a reported hardware or asset gap (12-08). TJX joined the thread and steered the pod.
- **The pod (GT7's trapezoid), the ComfyUI asset of line 32:**
  - v4: a free SDXL txt2img forged carbon (seed 22407) on the pod. Asset check 4 said NO: cracked stone, repeated at a 480 px tile, with a seam at x 810.
  - A second txt2img (seed 22411) came back as swirled silk.
  - TJX: "I think frosted forged carbon would look insane for the plate with mph".
  - TJX: "Let's go more hq forged carbon I believe we have these similar assets". The best on D: is `valkyrie_lmp1`'s, so the pod now uses its method:
    - the pre-build kit's computed `ForgedMarble` chop layout (seed 22421);
    - SDXL img2img under ControlNet canny (seed 22431, denoise 0.35);
    - the tone stretched between the 1st and 99th percentiles;
    - an 1800 px tile, so the chips land at 66 to 130 px;
    - the tile starts at the pod's left end, through a new `origin_px` key in the shared `mat_forged`.
  - TJX: "Yes we're also making this Liquid Glass frosted". The result is a 6 px frosted Liquid Glass slab (5 px rounded edge, roughness 0.3, smoke tint 0.6) over the frosted forged carbon (`mat::forged`, coat 1.0 at roughness 0.42, base 0.004 to 0.10).
  - The clear glass with chips up to 0.22 measured 0.065, which put the gear at 6.8:1 in 03, so the glass was smoked.
  - The mph unit at the static cap read 3.4:1 on the glass. It now has the digits' black keyline.
  - The no-assets fallback draws the pod as a flat dark face.
- **G puck:** the dish's sag went from 7 to 14 px, so it reads as a concave mirror, not a flat one (AHP4, OOP3).
- **Arch:** a lit LED fills its lens 2 px in from the ends and 1 px in from the sides, so the smoked lens's rim shows round the light (AHP4).
- Board r12 note updated first. HANDOVER lines 30 and 32 are yes; TJX's words are quoted there.

### 2026-12-09 · Asset check 4: v6b and v6c BACK; v7 lays its own flakes
- **v6b came back:** the 6 px frosted slab washed the flakes into a flat grey.
  - v6c: a 4 px slab at frost 0.15, a carbon coat of 0.3 and chips from 0.002 to 0.30 under a 0.45 smoke.
  - The flakes then read through the frost (pod p5 0.017, median 0.028, p95 0.045). Gear 9.1–12.0:1, speed 6.1–8.3:1. Static and stretch clean.
- **v6c came back on A11 and A4:**
  - A11: a four-stripe "≡" patch in the restyled master. The tile origin now places the pod at 620 to 1400 px of the tile.
  - A4: held against a real forged-composite photo, the kit layout's flakes are too large, swept one way by the marble flow, and flat grey. Real flakes are small, of mixed size, at random angles, and bright or black by fibre angle.
- Sent to Lead · Design for a direct call (the Project Lead's rule on a third return).
- **v7:** the dash lays its own flakes:
  - 22,000 chopped tows at uniform random angles, 36 to 136 texels long (16 to 60 px on screen, a third of the kit's);
  - each tow toned by its fibre angle against one sheen axis (cos² cubed, black to silver), with filament striations and 1-texel cut edges;
  - a fresh canny restyle (seed 22451) mixed back at 35% over the sharp flakes.
- Goldens on v6c were written, checked twice and rewritten byte-identical on lavapipe. They are rerun on the final plate.

### 2026-12-09 · v7 BACK; v8: the shared scrim forged carbon, direction route
- **v7 came back:** its straight tows read as planks with even stripes (A11), and no flake flashed silver (A4).
- **The Project Lead's call:** stop growing a generator of my own and build on the shared scrim tile. Tools · Blender measured that the baked-sheen v3c goes flat as a colour map under one key, so the pod takes the direction route:
  - v3b's layout as the colour, and v3b's fibre-direction map giving every flake its own anisotropic tangent;
  - a new `direction` key in the shared `mat_forged`, copied from Tools · Blender's dc4f1cf4 (PR #127), with this dash's `origin_px`;
  - metallic and anisotropy ramp with the fibre coverage, and the resin is held at the dark level (no grey floor, no bright rim round each flake).
- **Measurements:**
  - v8: a grey floor (p5 0.03), from metallic driven by luminance.
  - v8c: fibre-driven metallic, F0 0.003 to 0.32.
- **Asset check 4 (Check 8)** compared v8c with the matte half of the real cover and set a gate on every key:
  - p95/median at least 3.0;
  - area at or above 0.3 of p99 at most 40%;
  - area at or above 0.5 of p99 at most 20%.
- **Closing on the gate:**
  - v8c missed all three.
  - v8d: no coat on the carbon and a 2.2 contrast curve on the flakes.
  - v8e: Tools · Blender's resin and edge fix, curve 3.0. One key passed and two missed by about 1%.
  - v8f: curve 4.0. The first v8f run came back byte-identical, because the plate's render cache keys on the scene, not on the texture's content. The curve is now in the texture's file name.
  - v8f passed on all three keys. Asset check 4 said yes (Check 9). Committed in `61639a93`, then `origin/main` was merged in as `fc75342c`.

### 2026-12-09 · The six-lead panel, and v9/v10 with its confirmed fixes
- **The panel.** All six seats and the checker ran once on the v8f build. Their findings and the checker's verdicts are in `HANDOVER.md` "Review panel".
- **Code fixes:**
  - **Alert LEDs.** They are red with a warm core at the warning stage and a hot core at the shift point and on the limiter. The flat pink read as "not red" (D7).
  - **The cruise run.** Lit at 0.28, about 3:1, so the warning stage at full red is plainly brighter than the run. Its head is at 0.5.
  - **Shapes.** The shift marker and the fallback pod are real filled polygons (they were hairline strokes). The pod's vector keyline is gone.
  - **Gear.** It is clipped to the pod.
  - **Tile digit.** It has the black keyline.
  - **Re-show.** A gap of 0.09 s or more snaps the state, so a re-show does not replay a gear hand-off.
  - **The run.** It follows the data on its frame both ways; the release smoothing is gone (line 7).
  - **The g readout.** It waits for a 4 centi-g change.
  - **The SLIDE legend.** It is dead-front at rest.
  - **The logo zone.** 240 × 56.
- **Plate changes:**
  - **The dish.** Satin (roughness 0.28) instead of the flat piano-black wedge.
  - **The plinth.** It runs under the lip, so the lip's ends no longer sit on black.
  - **The pod glass.** A 2.5 px rounded edge.
  - **The pod's top corners.** Moved in to x 420 / 1020, so they clear the arch rim by about 40 px. Before, they came within 3 to 9 px.
- **Provenance, set straight.** The pod's carbon is the scrim's v3b: CPU procedural, `fc3.py`, seed 93001, by Tools · ComfyUI, with no SDXL. It is reused on the Project Lead's direction, because four SDXL/ComfyUI rounds failed A4/A11. Closing lines 30 and 32 now say no, with that reason. Copies are in `masters\forged_carbon_scrim_v3b\`.
- **Board r13.** It shows all of this: the forged-carbon pod, the red cores, the 0.28 run, the dead-front SLIDE and the moved corners (`boards\r13_*.png`).

### 2026-12-15 · Car-aware revs adopted
Branch `claude/revs-adopt-11`. The rev arch's shift warning and alert follow `sig.shift_rpm` and are off under `sig.no_shift_cue` (top gear: no next-gear cue); the limiter still sets the over state. The shift tile hides under `no_shift_cue`. The hero gear pulses at 2 Hz after 0.5 s on the limiter itself (`HeroGear::update_on_limiter`, S4), not on time past the shift point. Form unchanged. Goldens: none rewritten (lavapipe check passes; the changes are under one grey level). Penpot before/after board, Lead · Design's R0 and the six-lead panel are owed. Details: `HANDOVER.md`, "Car-aware revs adoption (2026-12-15)".

### 2026-12-22 · Limiter style: Strobe, Breath or Steady
Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The rev arch takes the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished** and can only be reached by editing `config.json`. The limiter's new look, with its board, R0 and this dash's change panel, is part 2 (Project Lead, 2026-12-22 07:14 UTC).

### 2026-12-22 · The limiter look holds through a bounce
Branch `claude/limiter-held` (Lead · Design, 2026-12-22 11:03 and 11:19 UTC; rev-limiter spec, the note under RL13). An engine that drops off its limiter by 5 or 8% leaves the limiter state several times a second. The arch: the Strobe light still follows the limiter itself; in Breath and Steady the light runs on from its first limiter frame (`Signals::limiter_light_on`). Its length still follows the limiter state in every style. New test: `assert_holds_through_a_bounce` (3, 5 and 8% at 8 Hz, and 5% in the top gear). No golden is meant to change.

### 2026-12-22 · The limiter gets its own picture
Branch `claude/limiter-look-gt7` (PR 240), part 2 of the limiter light. Lead · Design passed the drawing on 2026-12-22 at 15:38 UTC, with two terms: the hood dash's red rev lamp holds through a bounce, and the top gear shows the limiter without the tile for the next gear. Until now the whole arch flashed on the limiter, in the red of the shift.
- Shift: as before, steady red with bright cores. The last two lenses, 94 and 95, stay dark up to the limiter.
- Limiter: the run turns GT7's own pale red-pink (`#C84F70`) at 60% of its light at the shift, and holds while the engine bounces. The last two lenses burn white-hot, and only they flash. They follow the driver's limiter light: strobe, breath or steady (`common::shift::LimiterLamps`).
- The gear no longer pulses on the limiter, in any style.
- In the top gear the limiter shows the same picture without the tile.
Board: `D:\FH6\orchestrators\reviewers\limiter-style\board\gt7\Gt7CockpitPro\`, Penpot page "08 · Limiter look".

### 2026-12-22 · After the change panel of the limiter look
Branch `claude/limiter-look-gt7` (PR 240). The panel (orch-motorsport, 20:48 UTC, `D:\FH6\orchestrators\reviewers\limiter-style\panel\gt7\ANSWER.md`) found that the look holds and named six points for the two GT7 dashes; Lead · Design answered its questions at 20:55 UTC.
- The pale lens is light inside a lens now (RL3): brightest at its middle, 0.235 on the mean of the lens instead of one flat 0.214, as Lead · Design asked for.
- New test: through bounces of 3, 5 and 8% and in the top gear nothing of the run changes while the limiter look holds (count, colours, cores), and the tile lights on the same frame as the run (`common::gt7::assert_the_run_rests_on_the_limiter`).
- RESEARCH.md no longer says that GT7's own run turns pale near the top, and no longer describes a strobe at the shift point.
- What was older than the look stands in TASK.md.

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). Speed, gear and the tile's digit are GT7's own wide digits, drawn as strokes on measures taken from its stills (`common/wide_digits.rs`), instead of Michroma and Orbitron. The speed's cap is 70 (was 79) and the gear's 120: 1.71 times, as in the game; both stand 36 px from the divider. The dark edge is one wider stroke under the digit instead of eight copies of it. A new gear stands whole on its first frame: no slide, no growth.
