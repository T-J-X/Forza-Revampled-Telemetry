# RevueltoCorsa: task

## Now

- Stage: plates
- On `main`: the scaffold only. On the branch: no dash code either; the plate recipe and the documents (`07bea656`, 2026-12-16 14:26 UTC, still the head on 2026-12-22). No plate has been rendered.
- Lead · Design passed board v3.2 (R0) on 2026-12-16 14:10 UTC, with the plates free to render. Before that, orch-supercar passed v3.1.
- The recipe's tests, clippy and fmt were reported green at `b8d2f507`; a run on the head is not recorded.
- Found on 2026-12-22, computed from the recipe: it is not ready to render. The centre fade also blackens Strada's ring and guides, the floor has no window outline, and the tile rows fall apart toward the rim (SKILLS.md, "Before the render").
- Seen on the board: the Corsa pointer stands at SPORT while CORSA is lit, there is no car logo, no TJX name and no compact layout, and labels touch. All of it goes into one round, v3.3.
- Needs: a build slot, then Penpot, then the 3070, then a review, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `07bea656` and sharpened on 2026-12-22. The old ones are in `D:\FH6\dashes\revuelto_corsa\archive\pages_2026-12-21\`.

## Next action

On the branch, repair three things in `tools/asset-forge/src/recipes/revuelto_corsa.rs`: `fade_centre` dims the tiles only, the floor is cut to the window's outline, and `tile_corners` sends centre and corners through one projection. `cargo test -p asset-forge revuelto_corsa` in the build lane, with a new test for each, proves it.

## Left, in order

### 1. Repair and finish the plate recipe
Lane: a build slot
All six points under "Before the render" in SKILLS.md. In place of the knurl both rotors get six lugs, the grip tab at the top and the hexagonal cap, as on photo 05, `ref_05` (Lead · Design, 2026-12-22, no. 169). Keep the window's outline, the slots and the rotor as constants, so that v3.3 changes numbers and not code.
Done when: `cargo test -p asset-forge revuelto_corsa` is green with tests for the ring's light at 3 o'clock, black corners outside the window, the web at centre and rim, and the 0.35 check on every key; clippy and fmt are clean on the head.
- Done: no

### 2. Board v3.3: everything that is open, in one round
Lane: Penpot, a review
This page proposes it before the render, because it moves parts that are baked into the plates. v3.2 has its pass and its plates are free, so tell orch-supercar why the render waits. In both looks:
- a logo zone that shows the Porsche logo or TJX, readable at 1:1;
- the rotors as ruled on 2026-12-22: the form of item 1, with lugs, tab and hexagonal cap; the left one names the chosen look, which stands at the top under the pointer; the right one shows the live axle split, in white; letters curved with the ring;
- the window of `ref_01`: leaning sides with THR and BRK along them, cut bottom corners, the floor running on under the tyre bars;
- scale and speed figures upright; the gear and its two neighbours lean, the gear by 19 degrees (Lead · Design, 2026-12-22, no. 170);
- the real tick division;
- free lettering: 50, THR and BRK off the window's edge; RPM x1000 clear of Strada's arc and of Corsa's cyan one;
- the crown and keystone held against general rule D of 2026-12-22: one piece of 42 px or less with its glow, dark until the limiter, never red, nothing else flashing;
- the compact layout, 1200 x 540, over the GT-R and the Subaru: gear cap at least 168, speed at least 84, the rest at least 42 (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`).
Done when: v3.3 is on Penpot, no two labels touch at 3x, one sheet shows photo, v3.2 and v3.3 (P2), and orch-supercar and then Lead · Design say yes.
- Done: no

### 3. Render the six plates
Lane: the 3070, a review
From the numbers of v3.3. The panorama from ComfyUI comes first, since the slots' glass and the metal mirror it. Then one draft of each look, one light key at 48 samples, to see the three repairs at 1:1; no board uses it, since Tools · Asset check has not passed it. Then once in full: `plate_corsa_0..2` and `plate_strada_0..2`, three light keys each. Put each part beside the film's stills at the same size. Tiles: flakes that catch the light one after another, a coat glint, a chamfer. Frame: a rod in a groove with a lit lip. Rotors: real depth. Dial: a face below its ring.
Done when: every key measures p95 at most 0.20 and highlights at most 0.35, a sheet of film, plate and photo shows no part that reads flatter, P4 is posted with a 1:1 crop, and Tools · Asset check and then Lead · Design (stage 4) pass the plates.
- Done: no

### 4. First build, with the matrix row and the reuse gate
Lane: a build slot
Both looks, the four rev states, the look option and the compact layout.
Done when: the code draws v3.3 over the plates; tests cover the scale end (10 for a cut at 9,500), the shift at 9,215, 607 kW at 9,250 rpm giving 626.6 N·m, the arc's proportions, figure, tick and marker from one table, and the temperature at which a tyre bar turns amber; `kit-and-prebuild-reuse-gate` is answered in `HISTORY.md`; and the dash's row in the telemetry matrix, four fields today, lists every field it draws.
- Done: no

### 5. Direction check
Lane: the 3070, a review
Done when: the 4K renders of both looks stand beside board v3.3, `ref_01` and `ref_02` at 1:1, posted as P6, and orch-supercar says yes.
- Done: no

### 6. Verify
Lane: the 3070, a build slot, WSL goldens
Done when: the flash audit passes on at least 60 frames with at most three flashes in any second, the shift cue stays off in top gear, the blind read passes in both looks, the live bench is inside the budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-supercar has run the six-lead panel, each confirmed finding is fixed, and `MERGED RevueltoCorsa` is posted.
- Done: no

## While you wait

- **The rev logic.** Write `revs.rs` without a `Painter`: the scale table and its curve for other scale ends, the stages at 0.75, 0.85 and 0.93 of `shift_rpm` with their release 120 rpm lower, the crown, the keystone's 10 Hz and the marker's rest on the peak. Write its tests for cars that cut at 4,500, 7,500, 9,500 and 12,000 rpm; they run in the next build slot.
- **The lettering table.** Measure the angle, radius, height and curve of every label on `ref_01` and `ref_02` at 4x. Board and code both read it.
- **RESEARCH.md.** Correct section 1a row 6 (red starts at 9,500) and section 5 (the scale is not rpm / end). Write the missing section "Housing in the wheel delete" from `ref_05` (twill hood, four screws, tell-tale strips) and `ref_10`, and send orch-scrim a row.
- **The board script.** Put the rotors, window, ticks and compact layout into a copy of `gen_v3.mjs`. It renders in headless Chrome, without a Penpot seat.
- **An owner video.** Find one with a start, a mode change and the limiter, and time them frame by frame: rows 15 and 17 of RESEARCH.md section 1a are still unconfirmed.
- **The evidence sheet.** Film still and photo crop of tiles, guide, rotor and dial at one scale, with an empty column for the plate.

## Open questions

None. Lead · Design answered all four on 2026-12-22: the rotors' form and the lean of the figures stand in items 1 and 2, the ComfyUI asset and what the rotors show in "Settled decisions" in [AGENTS.md](AGENTS.md).

## Recovered branch checkpoint (historical, not a new approval)

The following records the original draft branch wording at `07bea656`. The current plan and gates above remain authoritative; verify any queued job, resource hold or claimed status before acting.

### Recovered passage 1

Design sign-off issue: not opened yet (2026-12-01)

## State on 2026-12-16

- Build chat "Build RevueltoCorsa dash" (worktree branch `claude/dash-revuelto-corsa-db63c0`), orchestrator orch-supercar.
- Current step: 4, the board. Board v3 drawn and self-checked (`D:\FH6\dashes\revuelto_corsa\boards\v3\check\CHECK_v3.md`); P1 posted; R0 requested from orch-supercar. Penpot page `07 · RevueltoCorsa`: upload of the v3 frames queued on the penpot lane.
- Next: R0 answer (fix on the board if any no), then Lead · Design; then plates (ComfyUI hex tiles and forged composite, Blender rotors and light-guide profile) on the 3070 through gpu-lock, then Tools · Asset check.
- Blockers: none; the Penpot seat queue is long.
- Step 5's "--lane cloud" is closed (AGENTS rule 15): plates run on the local lane.

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Find one owner video showing a cold start and the limiter on the screen; read the Corsa corner-gauge labels at full size; try Lamborghini's HMI page again; check the torque field's unit. Fetch photos 1 to 10 to `D:\FH6\dashes\revuelto_corsa\research\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each inventory line confirmed or corrected, and the photos are on the FH6 drive.

### Recovered passage 2

### 4. Penpot board
Take a Penpot copy and draw page `07 · RevueltoCorsa`: 3840×2160 board, cockpit envelope 1440×560 from (1200, 1515), four states, in the Corsa look and the Strada look. Show the honeycomb ground, the Corsa arc (chord 0.73 of the width, sagitta 0.091 of the chord, numerals 0 to 10, red end, lit marker), the Y shift strip from (±390, −300) to the pod's crown, the 300 px hexagon pod with the outlined gear and its neighbouring gears, speed under the pod, the two wing panels (power right, pedals and G left), and the replacements (Ricarica cell MODEL, THRUST rotor, tyre strips). Check a 4-digit power value and a square emblem (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\revuelto_corsa\boards\`, write the zone table in `mod.rs`.
- Done when: both looks' four states are on the page, IDs are in `README.md`, exports are on the FH6 drive.
- Done: no (v3 drawn and exported 2026-12-16; Penpot upload and IDs pending, R0 open)

### Recovered passage 3

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".

### 2026-12-16, after R0
- Board v3.1 passed R0 (orch-supercar, 11:50) and is with Lead · Design (`reviewers\requests\20261216-1150_RevueltoCorsa_v3.1.md`). It is uploaded to Penpot (ids in README).
- Plate recipe prepared: `tools/asset-forge/src/recipes/revuelto_corsa.rs`, plan in `D:\FH6\dashes\revuelto_corsa\plates\PLATES.md`. The ComfyUI bead-blast macro feeds two Blender plates (Corsa and Strada) at 3 key azimuths each. Its tests, clippy and fmt pass. **Not rendered until Lead · Design passes the board.**
- Carried to code: the WCAG >3-flashes-in-1-s count on a sequence of at least 60 frames.
