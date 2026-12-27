# AeroSmokeTunnel: task

## Now

- Stage: board
- Board r2 was answered on 2026-12-22: HOLD, narrow (Lead · Design, `D:\FH6\dashes\aero_smoke_tunnel\boards\r2_review_orch-reviewers\FINDINGS.md`). The tube that runs to the gear is the rev form. Smoke, strobe, car, print and place went back. The plates for the car, the nozzles and the frame may start now.
- The build chat is at work on r3. On 2026-12-22 it posted five P2 drafts between 08:33 and 10:20 UTC: the new smoke beside r2's, the compact layout in the GT-R's opening, the slide drawn from `flow.rs`, the cruise frame with the logo at its true shape and heavier numerals, and the limiter frame, whose strobe box is 38 px. Its scripts are in `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\r3\`, and the frames in `D:\FH6\dashes\aero_smoke_tunnel\renders\2026-12-22_look\`.
- The first Blender plate, look test 1, was posted at 10:57 UTC in state 02 (`draft3\cockpit_s02_cruise_crop.png` there). The chat's own verdict: the car is lit flat, the glass is grainy, the background is grey where it must be black; look test 2 is to mend that. Seen on it too: the taps on the glass, 36 bright bars on the turntable, and the closed line of smoke round the car.
- The branch stands at `6bc5e0ae` (2026-12-22 10:39 UTC), pushed, with draft pull request #188. It holds `flow.rs`, the smoke's maths, with 13 tests; the recipe of both layouts with 10 tests, the same parts as `scene.mjs`; the reuse gate; and four new reference photos (R12 to R15). On `main`: the shared scaffold, its four goldens and an empty recipe.
- Read on the r3 draft (2026-12-22): threads 2.5 to 2.8 px wide at half height and 0.31 to 0.33 bright at the tips, 3.5 to 8 px near the bottom; the tube at 0.46 in cruise; the frame ends at y 2074, inside the envelope.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from the local copy of `claude/dash-aero-smoke-tunnel-d67de8` at `9159a865`, and on 2026-12-22 against r2's answer, the r3 drafts and `6bc5e0ae`. The old ones are in `D:\FH6\dashes\aero_smoke_tunnel\archive\pages_2026-12-21\`.

## Next action

Put the car-shaped map into `flow.rs` (five numbers and the formula in SKILLS.md), print the parcels with its `dump_threads` test, delete the push (`show()`) from `smoke.mjs`, and draw `s02` and `s04` again. It needs no lane, so it fits beside look test 2. Proof: beside the car no thread bends more than 3° within 10 px; today it is 13°.

## Left, in order

### 1. The smoke of r3
Lane: none
Five faults stand in the draft: the kink beside the car's corners (the next action); a closed line of smoke round the whole car; two threads that begin in mid-air in a slide; a fade to 40% over the last 38 px; 30% more smoke at the bottom than left the tubes. Commit the result on the branch. Ruled for this smoke:
- Every lip has a row of tubes, and the side that faces the wind blows: above 62° of slip, and in reverse, a rake in the top lip cannot feed the car (Lead · Design, 2026-12-22, no. 250).
- The smoke joins the tube's amber. At the shift the lamp of the window turns amber, and smoke has the colour of its light. The smoke is then at least as bright as in the build-up, steady, and goes with `limiter_held`. The tube alone shows how far the revs are (Lead · Design, 2026-12-22, no. 252).
- A thread's width is read at half height. The draft's 2.5 to 2.8 px at the tips and 3.5 to 8 px near the bottom lie on the photo, and the photo wins over the 3 to 4 and 10 to 14 px of r2's answer (Lead · Design, 2026-12-22, no. 254).
- The brief stands: the air turns and the car stays upright, so that the driver reads the slip against their own car. That a real tunnel turns the car does not change it (Lead · Design, 2026-12-22, no. 256).

Done when: all five are gone on `s02`, on `s04`, on a slide past 62° and in reverse, shown at 1:1 and 3x beside the photo and posted as P2.
- Done: no

### 2. Ceiling and plates, in one booking
Lane: the 3070, a review
Before look test 2: take the eleven taps off the glass, set a row of nozzles in every lip, cut the turntable's scale in, and mend the three faults of look test 1. The rev tube is the tunnel's manometer, not the smoke manifold: a column with a level, a hollow head and a cut scale. The eleven nozzles get their own feed inside the lip, so nothing hangs on the tube any more (Lead · Design, 2026-12-22, no. 251). The window is 814 to 862 px wide, in place of the 980 agreed on r2, to make room for the logo and larger print, and the recess is black in place of grey panels (Lead · Design, 2026-12-22, no. 255). Shape the saloon and the SUV that the spec asks for beside the supercar. In the booking make the ComfyUI ceiling first, because metal and glass mirror it. Then render frame, nozzles, turntable, the cars and their cut-outs in one go, with three light keys. The recipe on the branch holds the same scene: make each change there too, so that the masters come from `asset-forge`. Send Asset check one row with every path and the answers to FG1 to FG12.
Done when: every master passes Asset check, and the FG1 sheet shows the frame beside `03-black-titanium-G04621.png` and the nozzles beside the photo of a real tube fitting (R14 in the branch's `RESEARCH.md`, which found no close photo of a whole rake).
- Done: no

### 3. Board r3, one round with everything in it
Lane: Penpot, a review
One request asks for R0 and for the stage 4 look at the plates. The board holds:
- the draft's seven states with the plates in them at 1:1, a slide past 62°, reverse, the gear change in three frames, and the compact layout in its 1200 x 540 box (gear cap 168 or more, speed 84, any other figure 42, a thread 2.5);
- the tube's light. The lit column is the live reading, so it may stand at up to 0.50 at idle and in cruise; the draft's 0.46 is fine. It is full from the shift zone on and needs no climb to 0.65 before that. The empty tube stays at 0.20 or less (Lead · Design, 2026-12-22, no. 253);
- the box of all pixels that differ by more than 12 between `s03c` and `s03d`, 42 px at most; shift and limiter still apart at 960 x 540 and in grey;
- a figure for the tick at 8 beside the gear: the scale's figures stop at 7;
- three numbers in the request (orch-psychedelic, 2026-12-22 11:12 UTC): the strobe box, 42 px at most; the light of the shift frame against the limiter frame, the shift brighter; that the logo is the car's own file;
- print at 2.5:1 or more, by size and weight, not by light;
- the brand's real logo, readable at 1:1: at 180 px wide the Porsche wordmark is 13 px high;
- threads of three strands, which the dash can draw: the draft has nine to a thread, about 7,500 pieces.

Done when: `FINDINGS.md` for r3 says R0 PASS and says yes to the plates at 1:1.
- Done: no

### 4. First build
Lane: a build slot, the 3070
The smoke's maths costs 13 to 45 µs a frame (the chat's timing). Measure the drawing of the threads first, against 0.5 ms of GPU and 0.3 ms of CPU for the whole dash; if it costs too much, use fewer strands and longer pieces.
Done when: `mod.rs` has no `Scaffold::new`, the section 4.2 values are green tests, the threads fit both budgets, and the 4K render, posted as P6, matches the passed board in every state.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Threads that stand still count as static parts: 0.35 at most, with their p95 at most 0.20.
Done when: idle is still in `visual-review motion`; `visual-review static` holds the caps; the flash audit passes on the held limiter and on the gear change; `dash_gates`, the live bench and the goldens (twice on WSL lavapipe) pass; the yaw sign is confirmed in the game or named as open.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
Done when: every closing line is answered, orch-psychedelic has run the six-lead panel, each confirmed finding is fixed, and `MERGED AeroSmokeTunnel` is posted.
- Done: no

## While you wait

- Write the function that fills `Air` and the drift from `Signals`, with its tests: `omega` over the true speed, the drift held at 880 px/s, nothing moves at rest, the same picture at 60, 120 and 144 Hz.
- Write the tube's logic as a type of its own: level, light by revs, lens. Its tests: RL4 to RL10 and RL15 to RL17, at limiters of 4,500 and 18,000 rpm among others.
- Bring the changes of the table in SKILLS.md into the branch's `scene.rs`, each with its test: no taps on the glass, a row of nozzles in every lip with their feed inside it, the turntable's scale cut 1 px deep in place of its bright bars, a floor under 0.003.
- Read the plan outline of a saloon and an SUV from their makers' drawings, shape them as `car.mjs` does, and fit the map's five numbers to each: the spec gives three cars by class, r3 has one.
- Add `settle` to the `cost_of_a_frame` test of `flow.rs`: about 95 steps fall into one frame when the dash comes back.
- In the built-in browser, measure the [Schlörwagen model in smoke](https://www.dlr.de/en/images/2011/2/schloerwagen-flow-image_1835/): how many thread widths the nearest thread stands off the body.

## Open questions

None.

## Recovered draft checkpoint (historical evidence, not current instructions)

The exact original draft branch document snapshots below preserve the build thread's 2026-12-22 11:35 UTC checkpoint at `ed798608`. The current task, AGENTS and SKILLS above remain the operative design gates. Older lane holds, design proposals, paths and test claims are only historical context; do not follow them without rechecking the current code, files, and review evidence. Stand-in forge tests are not full CI or visual acceptance. The current 360/880 px/s and smoothing/rendering differences still require the board and runtime checks.

### Historical TASK.md (original full text)

~~~~markdown
# AeroSmokeTunnel: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22, 11:35 UTC: paused for the usage reset at 13:00 UTC

- Current step: 4, board r3, with the look tests of step 6 (Lead · Design: "the Blender plates for the clay car, the nozzles and the frame may start now").
- The verdict on r2 is HOLD, narrow: `D:\FH6\dashes\aero_smoke_tunnel\boards\r2_review_orch-reviewers\FINDINGS.md`, items 1 to 5. The rev limiter's form (the tube round to the gear) passed; the strobe becomes its one end piece.
- Built: `flow.rs`, the smoke itself, 13 tests (`cargo test -p fh6-clusters aero_smoke`). The board draws its smoke from the numbers this file prints (`dump_threads`).
- Built: the recipe `aero_smoke_tunnel`, 13 tests: both layouts, the car, the rake, the light, the strobe's own picture, the car's own brightness limits (0.30 to 0.75) and the ComfyUI ceiling that the car's glass mirrors (`mirror.rs`). **On this head the tests and clippy ran only against stand-ins for the forge's own modules.** The commit skips GitHub's check, so the next push must run it.
- Nothing is queued or running, and no Penpot seat is held.

### Next steps, in order

1. **The car's glass.** The windscreen mirrors the ceiling in waves like a contour map, because `car::height` bends twice there. Give the glass its own slope in `car.rs` (windscreen about 0.51 along the car and -0.006 x across; differences over 2 to 3 px for the rear screen and the lamps), use it in `mirror::glint`, fade the share out as the ray nears the horizon, turn the ceiling by a quarter of the light's swing, lay the rows across the car.
2. **The dark ray on the turntable** at about 132° from the car's centre: trace each light alone (`ONLY=key`, `top`, `side`, `sky`, `low`, `far` with `look.exe`) and mend the light that leaves it. Longer panels did not remove it.
3. **Look test 2.** The two `*_scene.json` in `renders\2026-12-22_look2\` are older than the clay and the panels: write them again (`look.exe job <folder>`), make both scene files with `hero3.py` on the CPU, put a `READY` file there, then queue `look2.cmd` (12 minutes at most; it leaves at once without `READY`). `gpu-lock` takes at most `--wait-minutes 240`.
4. **Board r3.** `compose.mjs` with GAIN 1 and KNEE 0.12, the car's own knee by a mask, the logo 222 px wide at x -577. All seven states in both layouts; measure glance, static, flash, colour vision, the strobe's box and the envelope with the plates; the compact one over the GT-R at 1:1 and the Subaru.
5. **R0 request for r3**, with the three numbers orch-psychedelic asked for on 2026-12-22 11:12 UTC: the strobe's box (42 px at most), the light of the shift frame against the limiter frame (the shift is the brightest), and that the logo is the car's own file.
6. Then the masters by the recipe, the dash's `ASSETS.md`, Asset check, and Lead · Design's look check at 1:1.

- For the code: only the strobe reads `sig.on_limiter`; the tube and the smoke read `sig.limiter_held` (branch `claude/limiter-hold`, PR 183, until it is on `main`). No timer of our own.
- Open for Lead · Design, to name in the request: the window is 814 to 862 px wide instead of the 980 agreed in r2 (room for the logo and larger print); the recess is black instead of grey panels; a dark spun disc under the car; the smoke turns amber from the shift point; the vortex street replaces the Föppl pair (MODEL); the compact layout has no logo; the full layout for the Subaru, the Skyline and the Alpine, the compact one for the GT-R and the 992.
- Tools and drafts: `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\r3\` (`preview\` holds the CPU preview of the recipe's scene and the stand-in test harness), `renders\2026-12-22_look\` and `renders\2026-12-22_look2\`.
- Blockers: none.

## State on 2026-12-16

- Current step: 4, Penpot board. Board r2 drawn (local 4K PNGs in `D:\FH6\dashes\aero_smoke_tunnel\boards\r2\`), P1 posted, R0 requested from Lead · Design (20261216-0903).
- Next: Penpot import when the penpot seat comes up (IDs into README.md); loop the board on R0 findings; then ComfyUI smoke grain and Blender frame, nozzle and clay-car plates.
- Blockers: none (Penpot seat queued).

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; not yet checked by a dash thread.
- Board, assets, code: none. Recipe registered, empty. No pre-build kit.
- Goldens: 4 scaffold goldens (cockpit).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no AeroSmokeTunnel section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH AeroSmokeTunnel`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold and keep `02_mid_cruise` full-frame.
- Done when: the introduction is posted, the draft PR is open, the before render is saved.
- Done: no

### 2. Check and extend the research (step 1)
Check every point of RESEARCH.md against its source; fetch R1–R11; read the unread items (Milne-Thomson signs, Lamb §72, Kelvin in Batchelor or Acheson, Corke and Nagib 1977, a Strouhal source, PREBUILD.md and kits.rs); search for a plan-view car smoke image; write the DGM15 pre-flight charts (line count and spacing per speed, aliasing of 1–3 px lines, CPU cost of the RK2 march). Send the three LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md carries each point confirmed or corrected, the charts and the five-golden notes.
- Done: no

### 3. Reuse gate (step 1b)
Run KPR1–KPR5 and write the inventory into RESEARCH.md (`common::shift` diamonds, `ribbon`, `hero_gear`, `speed`, `label`, `type_sets`, `assets/adas/` meshes, blue-noise tile).
- Done when: the answers are in RESEARCH.md.
- Done: no

### 4. Penpot board (step 2)
On `07 · AeroSmokeTunnel`: pick the flow window size (900×420 recommended), draw cruise (the Fig. 1 picture), drift crossflow with the windward stagnation point and turn-centre bending, the braking fan, the limiter with only the diamonds lit, the gear-change smoke-wire pulse, the FLOW · MODEL tag and the YAW β readout, inside 1440×560. Write the page and board IDs into README.md.
- Done when: four cockpit states and the signature moment are on the board, IDs recorded, exports in `D:\FH6\dashes\aero_smoke_tunnel\boards\`.
- Done: no

### 5. ComfyUI grain (step 3)
Make the smoke-filament grain (4096×4096 seamless, alpha only, ≤3% modulation) on the cloud lane; vet at 1:1 (KPR8, KPR9).
- Done when: the master is on the FH6 drive with an `ASSETS.md` row.
- Done: no

### 6. Blender silhouettes and nozzle (step 4)
Render the plan-view 1 px silhouettes from the `assets/adas/` meshes and the smoke-rake nozzle tile in `recipes/aero_smoke_tunnel.rs`.
- Done when: the runtime files are in `assets/clusters/aero_smoke_tunnel/` with `ASSETS.md` rows, masters on the FH6 drive.
- Done: no

### 7. First build and direction check (step 5)
First build with the silhouette, the rake and the computed lines roughed in; post it; run the DC review and post `DIRECTION CHECK AeroSmokeTunnel`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 8. Build (step 6)
Implement the flow: map and inverse, ψ with α = −β, the rotating-frame term ψ_rel = Im(F) + ½Ω|ζ|², the Föppl pair (r₀/a = 1 + 1.5 sin²β, MODEL), line weight from 1 ÷ |u| clamped 1–3 px, dash phase (d − D(s)) ÷ λ with D capped at 120 px, the stagnation fan |u| ÷ U < 0.3, β hidden below 5 m/s, β rate ≤ 180°/s, |r| ≤ 2.5 rad/s. Silhouette by `car_class` with a capsule fallback.
- Done when: unit tests assert the values of RESEARCH.md §4.2 (1.400000 U, 3.500000 U, 2.12897 U, ψ constancy ≤ 1.1 × 10⁻¹³, the listed ψ values, stagnation points, θ_s = −10.92°).
- Done: no

### 9. Verify (step 7)
`preview-export` (GPU under 0.5 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the updated matrix row (velocity, yaw, distance, brake, class), clippy, rustfmt, the live bench against a scaffold baseline. Confirm the yaw sign at check C or say it is unconfirmed.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/AeroSmokeTunnel/index.html`; write `HANDOVER.md` with departures (window size, rotating frame, Föppl MODEL, spacing mapping, reverse shown) and every MODEL label.
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel and the checker; fix confirmed findings; post `REVIEW PANEL AeroSmokeTunnel`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
~~~~

### Historical AGENTS.md (original full text)

~~~~markdown
# AeroSmokeTunnel: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `AeroSmokeTunnel`, `aero_smoke_tunnel` (`ClusterTheme::AeroSmokeTunnel`) |
| Build #, catalog row | 59, catalog row 35 |
| Category, shelf | Psychedelic, shelf 8 of 8 |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `concept`: no real car; `RESEARCH.md` names the benchmark, Van Dyke's *An Album of Fluid Motion* Fig. 1, Hele-Shaw flow past a circle (photograph by D. H. Peregrine) |
| Views | cockpit only |
| Pattern-setter | no (the Modern Digital pattern-setter is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3B** (the phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md) maps Modern Digital 2027 there). Root `AGENTS.md` Agent 3B owns `Gt7HoodPro`, the family pattern-setter: a frameless swept tach, a central gear and speed pod, GT7 discipline. This dash takes the family's frameless discipline and the crown ribbon over modern11 diamonds; its Psychedelic figure is the flow.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and Drive `aero_smoke_tunnel\references\` before Penpot; `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the diamond strip strobes; streamline ink is live data, but the silhouette and any static rake must stay at or below 0.20 relative luminance.
- DESIGN_BAR §5: asset vetting at 1:1 (the smoke grain must never draw the lines), envelope 1440×560, the fluid pre-flight charts (DGM15: per-car zoom, aliasing, slope law and GPU budget) and the sibling check (DGM11), lavapipe goldens.
- Family spec `modern-digital.md`: frameless, gear the largest glyph, red only for limits, one contrast hue, shy micro-labels, the arch mapped to the car's shift rpm; "Is not" a SimHub template or glossy gradient slabs.
- Target `concept`: one benchmark (Van Dyke Fig. 1); the thread searches the web first, including for a plan-view car smoke image (RESEARCH.md §1).
- Psychedelic category, "A render must show": a figure that is the solution of a named equation, driven by telemetry and still at idle; symmetry, interference or morphing; colour only where the model produces it. Category note: Psychedelic through a closed-form flow, family stays Modern Digital 2027.
- Psychedelic and Abstract colour law (CATALOG): hue may vary only on the rank-4 figure and only for a physical quantity of the model; the lines are ink at ≤22% luminance, the stagnation fan `warning` at ≤30%, red never used. Baked assets dress the surface and never draw the figure.
- "Real geometry and maths" row: Joukowski potential flow round an ellipse, ζ = z + c² ÷ z, F(z) = U(z e^(−iα) + a² e^(iα) ÷ z) + iΓ ÷ (2π) · ln(z ÷ a), smoke lines ψ = Im F = constant. For semi-axes 90 and 36: ψ constant on the ellipse, shoulder speed 1.4 U, uniform far field.
- Pre-research corrections that win over the brief: α = −β in the body frame and positive Γ is clockwise; "line spacing as 1/U" is a mapping and needs a clamp; the yaw-rate vortex is negligible (1.15°), the exact replacement is the rotating-frame term; the Föppl pair's strength is fixed by its position, not yaw rate; a 180 px car does not fit the 900×200 window; Forza's yaw sign needs check C.
- The glass rule does not apply (Modern Digital family, Psychedelic category).
- Brief's Risk line: flowing dashes in peripheral vision can pull attention from ranks 1–3 and be mistaken for real aero data. ≤22% luminance, no emissive, contours still at constant β, dashes stop at rest, hidden in the race and zen density tiers, an explicit FLOW · MODEL tag.

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its family, Modern Digital 2027 ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- `Gt7HoodPro`, 2026-11-28: "i like what you made"; "nrautiful"; "amazing"; "this design is clean the two befores are so bad". The old `Gt7HoodPro`: "shit".
- `AmgMbuxSuperscreen` board v4, 2026-11-28: "It's so close to perfect"; "Just don't lose the clouds they look sick and will animate nice". Rejected boards v2 and v3 and the 2026-11-23 MBUX cluster: "It looks nothing like how it should"; "still not 100% the same"; "looks nothing like MBUX"; "So many ideas you had when researching why am I doing this".

On its category, Psychedelic (CATALOG.md, "Psychedelic and Abstract", 2026-11-28): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane", with "very complex geomatry on some". On the Psychedelic pattern-setter's first board (CATALOG.md, `KineticLiquidMetal` brief, 2026-11-28 08:13): "looks not abstract enough it's boring".

On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories". On every dash (tjx-verdicts.md): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- A screensaver: lines that move at idle or whose contours wobble at constant β. Only the dashes move, and they stop at rest.
- Fake CFD or aero data: no Cd, lift or pressure numbers; every modelled part (spacing, fan brightness, Föppl pair, bound Γ) carries MODEL.
- A texture drawing the smoke lines. The ComfyUI grain is alpha modulation of ≤3% along computed lines.
- Glow on the flow: the lines are ink at ≤22%, no emissive.
- A SimHub template (thin arc, rounded-square gear box, candy pills) or glossy gradient slabs (family "Is not"); the old `Gt7HoodPro`'s swept cyan ribbons.
- Its siblings (RESEARCH.md §9 item 7): `AeroPlasmaBlade` (Sci-Fi, hood) draws nine hairlines over a delta-wing chord peeling off a tip; `IsochromaticLoadPath` draws loops inside a plan outline at the tyres; `SuminagashiMarble`'s yaw vortex winds ink rings. Here every line is outside the body, closed-form ψ, with a stagnation fan and no glow. CATALOG's dropped concept `VortexStreetWake` was "the same smoke tunnel as `AeroSmokeTunnel`".
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: one repeated skeleton, bare type on black, large empty black areas, unlit shift lights as formless grey beads.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- Signature moment "Crossflow" in `mockups/AeroSmokeTunnel/sequence/` and the drift state: the free stream swings to α = −β while the silhouette keeps its heading, the stagnation point walks to the windward flank, the lines bend round the turn centre (rotating-frame term); heavy braking shows the pale amber stagnation fan (steady, ≤30%); dashes stop at standstill; at the limiter only the diamonds strobe.
- Gear change: the smoke-wire pulse timeline (RESEARCH.md §7, G1) or the option the board picks.
- Cockpit view only, inside 1440×560; the flow window sized so the car has upstream and wake (RESEARCH.md recommends 900×420).
- Unit tests assert, without a GPU: a = 63, c² = 1701; ψ spread on the ellipse ≤ 1.1 × 10⁻¹³ for α ∈ {0°, 20°, 90°}, Γ ∈ {0, 150}; max surface speed 1.400000 U at (0, ±36); 3.500000 U at α = 90°; 2.12897 U at α = 30°; far field |u| = 0.99991 at (5000, 300); the ψ values of RESEARCH.md §4.2; stagnation points (±84.5723, ±12.3127) at α = 20°; θ_s = −10.92° at Γ = 150.
- Recognisable parts: a 1 px brand-tinted plan silhouette by class, smoke streamlines as ψ contours with 1 ÷ |u| weight, drifting dashes, the crown ribbon tach (7→14 px) over modern11 diamonds, Saira Condensed 800 gear at cap 200, speed at cap 112, a shy FLOW · MODEL tag.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\aero_smoke_tunnel\references\` with `SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved |
| Penpot page | `07 · AeroSmokeTunnel` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Masters | `D:\FH6\dashes\aero_smoke_tunnel\masters\` (Drive as fallback) | empty |
| Runtime assets | `assets/clusters/aero_smoke_tunnel/` with its `ASSETS.md` | none (folder does not exist) |
| Recipe | `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs` | builds the plate and the rev light of both layouts; no render accepted yet |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/AeroSmokeTunnel_*.png` | 4 scaffold goldens (cockpit) |
| Handover shots | `docs/handover-shots/cluster-aero_smoke_tunnel-*` | none |
| Renders | `mockups/AeroSmokeTunnel/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\aero_smoke_tunnel\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 4 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
~~~~

### Historical SKILLS.md (original full text)

~~~~markdown
# AeroSmokeTunnel: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for AeroSmokeTunnel |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold's `02_mid_cruise` as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch R1–R11 (no image bytes were saved). Read what the run could not: PREBUILD.md and kits.rs for `aero_smoke_tunnel`, the Milne-Thomson sign convention, Lamb §72 for the rotating ellipse, Batchelor or Acheson for Kelvin, Corke and Nagib 1977 for smoke-wire timelines, a Strouhal value near 0.2. Search for a plan-view car smoke image. Write the DGM15 pre-flight charts. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | No kit section in PREBUILD.md (it lists this dash among those that "draw their figure from the model"). |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · AeroSmokeTunnel`: the flow window resized (RESEARCH.md recommends 900×420), the main layout and the compact one, in all seven states. Out since the r2 review of 2026-12-22: the braking fan, PEAK, the FLOW · MODEL tag and the word TURNTABLE. AHP11 checks. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The tunnel's ceiling, 4096×4096: strip lights and panels that the glass tube, the polished lip, the nozzles and the car's glass mirror (ruling B of 2026-12-22 asks for one ComfyUI asset). Raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | One scene each for the main and the compact layout: the clay car from above, the steel rake nozzles, the one-piece milled frame, the glass tube. The tube's light is its own pass. Read `film-grade-hardware` first. |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Measure against B2–B4 of the benchmark (even upstream spacing, shoulder crowding, fat slow lines at the nose, no wake at β = 0); sibling sheet against the finished Psychedelic dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `flow.rs` moves the smoke (no `Painter`, own tests). Draw each thread as `Shape::Polyline` chunks of ≤ 8 segments, two or three strands to a thread; if the chunks show steps at 1:1, propose a kit stroke with a width and a density at each point. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); extreme specs (DGM11); spins and reverse. |
| 8. Product page | — | `mockups/AeroSmokeTunnel/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); list every MODEL part and the departures of RESEARCH.md §9; the colour-budget badge note (CATALOG Psychedelic rule 4). |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers moving dashes in the periphery. |

## Reuse from the kit and common/

- `common::ribbon` (`PathRibbon`) for the light in the tube; `common::ShiftLights::update_split` for the one strobing plug. No diamonds: the tube is the rev limiter's form (ruling 53).
- `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel`, `LogoZone`), `common::type_sets`.
- `common::adas_road` holds the yaw-sign assumption (positive right) that check C must confirm.
- `fh6_kit::anim` springs (the `light` spring on α and Ω), `fh6_kit::Hysteresis`, `fh6_kit::noise` is not needed (the flow is closed-form).
- `housing.rs` and `review.rs` (states, sequence, `Driver`).
- Shared assets: `assets/adas/` meshes (`sport_sedan`, `suv`, `supercar`, `hypercar`, `ego_coupe`) as the source of the plan views; `assets/glass/blue_noise_128.png` for dithering the 14–22% ink; the Saira Condensed and Titillium Web atlases.
- LIBRARY GAP lines (RESEARCH.md §8): plan-view silhouettes (Blender, shared with IsochromaticLoadPath), smoke-filament grain (ComfyUI), smoke-rake nozzle tile (Blender).

## Assets

- Pre-build kit: none (no kit section in PREBUILD.md).
- Recipe: `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs` with `layout.rs` (positions of both layouts), `car.rs` (the clay car as a height field), `solid.rs` (cut plates, lying pipes and turned parts) and `scene.rs` (parts, finishes, light) in the folder of the same name.
- Build: `asset-forge.exe --masters aero_smoke_tunnel build --set aero_smoke_tunnel` under `gpu-lock run` on the PC's lane. GitHub builds the exe (`gh-check.sh --forge`). The cloud lane is closed.
- ComfyUI: the tunnel's ceiling. Blender: car, nozzles, frame and tube. Each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\aero_smoke_tunnel\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\aero_smoke_tunnel\` is the fallback.

## Penpot

Page `07 · AeroSmokeTunnel` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: in [README.md](README.md). Export boards to `D:\FH6\dashes\aero_smoke_tunnel\boards\`.

## Motion plan (2026-12-22, for board r3)

At rest nothing moves: every mover below is driven by telemetry, and none runs on a timer except the strobe.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Smoke threads | `speed` for the drift, `velocity` for the slip angle, `yaw_rate` | `flow.rs`: parcels leave the nozzles every 7 px and ride the exact stream; α = −β and Ω each on the `light` spring (0.150 s, critically damped); drift 0 at standstill, about 360 px/s at speed (MODEL, not verified) | live | built and tested, not drawn |
| Roll-up in a slide | slip angle from 6° (full at 14°) | two edges let an eddy go in turn, every 0.55 car lengths, strength 0.36 (MODEL) | moves the smoke | built and tested, not drawn |
| Density of the smoke | the drift counter | noise read at each parcel's own birth, so it travels with the smoke and stops with it | live | board only |
| Light in the glass tube | `rpm` with `rpm_rate` | spring 0.070 s, ζ 0.9, feed-forward; rests on the peak within 200 rpm of the limiter; no feed-forward for 0.15 s after a gear change | live, cut out of the lit render | board only |
| Colour of that light | `shift_rpm` | smoke white up to the shift point, then amber at full, steady, on its frame; none under `no_shift_cue` | live | board only |
| The plug at the tube's end | `on_limiter` | dark until the limiter, then 10 Hz, lit on its first frame, off with a 25 ms decay; 2 Hz breath with reduced flash; simply lit in Steady | live | board only |
| Gear | `gear` | `HeroGear`: there on its first frame, 24 px out at 1.12, `fast` spring; no pulse on the limiter (ruling D) | live | board only |
| Speed and yaw figures | `speed`; slip angle | held with a 0.6 hysteresis; the new digit is whole on its frame | live | board only |
| Light over the metal | `g_lat` | three renders (−160°, −135°, −110°) cross-faded by `VirtualLight` | baked | not rendered |
| Car, nozzles, frame | nothing | they stand still; the air turns round the car | baked | in the render queue |

Every mover snaps on the first frame, when `race_on` changes and when `dt` is 0.09 s or more.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AeroSmokeTunnel` (cockpit) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters aero_smoke_tunnel` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/AeroSmokeTunnel/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR motion mockups/AeroSmokeTunnel/sequence` (idle must be still) and `$VR flash ... --frames 30-41` | none |
| `$VR static` over the four states plus `sequence` (silhouette and rake at or below 0.20) | none |
| `$VR cvd mockups/AeroSmokeTunnel/04_drift_braking.png` (ink versus amber fan), `$VR stretch`, `$VR blind ... --anchor cockpit --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AeroSmokeTunnel --stats --bench-seconds 60 --bench-out mockups/AeroSmokeTunnel/live_bench.md` | `gpu.lock` (tell TJX first) |

## Who to ask, and the asset gate (2026-12-09)

| Problem or step | Ask |
|---|---|
| ComfyUI (127.0.0.1:8188, models, nodes, VRAM) or a stuck ComfyUI job | Tools · ComfyUI |
| Blender 5.3, the hero library, the Blender MCP bridge (127.0.0.1:9876) or a stuck Blender job | Tools · Blender |
| Penpot writers, seats or the MCP version | Tools · Penpot |
| A new 4K master or plate, before the dash uses it | Tools · Asset check (A1 to A10: PASS or BACK with crops) |
| A design call, a board review or the rev-limiter rule | Lead · Design (reviewers) |
| The ship board or this dash's row | Lead · Tracking |
| Usage, models and effort, the 3070 lane, RAM or disk | Lead · Efficiency & models |
| Anything TJX must see | Lead · TJX desk |

Session ids are in the root [AGENTS.md](../../../../../AGENTS.md), "Organisation (2026-12-09)". Send tool problems straight to the owner, never to the lead or TJX.

- **Steps 3 and 4 (ComfyUI, Blender):** a master goes to Tools · Asset check before any code or board uses it.
- **Step 10 (panel):** the six seats are parallel Agent calls, then the checker.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own.
~~~~
