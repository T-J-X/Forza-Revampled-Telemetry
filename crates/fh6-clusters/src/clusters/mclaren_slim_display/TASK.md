# MclarenSlimDisplay: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Code: `a9ff648f` has the first build of both views. Its structure stays, its look goes (direction check: no-go; [HISTORY.md](HISTORY.md)).
- Board: v4 has its yes on the direction from both reviewers, with changes ([HISTORY.md](HISTORY.md)). v4.1 carries them: drafts in `D:\FH6\dashes\mclaren_slim_display\boards\v4\draft\` (`v41_*.png`), scripts in `boards\v4\work\` (`v41.py`, `v41h.py`, `measure41.py`; `pen_layers.py` and `serve.py` hand the layers to Penpot).
- Penpot page `07 · MclarenSlimDisplay` is drawn (2026-12-22 10:00 UTC): 11 cockpit boards, 6 hood, 5 slim, 5 compact, 5 fold key frames, 7 in-view boards, the real display beside the board, and a notes board. All at 1:1 with named layers, every board named `v4.1 · ...`. The exports are in `boards\v4\penpot\export\`, the checks in `boards\v4\work\_final_check5.log` (`final_check.py`).
- Contrast on the exports: every zone yes in every state at 1.0, 0.84 and 0.74 (cockpit), 1.0 (hood, slim) and at the GT-R's and the Subaru's size (compact), except the empty pedal bar at idle.
- **Next step:** R0 is with Orchestrator · Supercar since 12-22 10:33 UTC (`D:\FH6\orchestrators\reviewers\requests\20261222-1030_MclarenSlimDisplay_board_v4.1_R0.md`); after that yes, the same file goes to Lead · Design. Plates start only after both.
- Cockpit opening (Orchestrator · Scrim, 12-22 08:59): agreed at x +/-710 from the envelope's centre with my own top and bottom. No generic window: at code time add one row to `crates/fh6-clusters/src/binnacle.rs` (pull request 130) with `marks` (the bounds of everything lit), `least_scale` and a `Stand` (`Case` with the 720S screen's outline, or `Pane`). Local units there run from the anchor (1920, 1835), 40 px below my centre.
- `least_scale` is 0.74: live figures have a 24 px cap, so they are 17.8 px there, and the Alpine gives 0.74 with a `Case` (Orchestrator · Scrim's correction, 12-22 09:52; the Subaru gives 0.84, the Skyline 0.85). Smaller openings (GT-R, 992) take the compact box.
- Plates after R0: ring and rim, wedges, needle, tab, fan blades, gauges, car with tyre and brake masks, hood shell (carbon cowl, Alcantara cheeks), fold flipbook of 12 to 24 frames, an Alcantara nap from ComfyUI. Code comes last.
- Also open in the code: the digits and the needle flicker at 30 Hz on the limiter (spring and hysteresis), and the hood envelope starts at y 1540, not 1560.
- Limiter hold (Lead · Design, 12-22 08:28): write no timer. The flashing lamp reads `sig.on_limiter`; the dimmed band, the red rim end and the white gear read `sig.limiter_held`, which stays on for 0.5 s after the last limiter frame and ends at an upshift. It is pull request 183; until that is on `main`, build against the branch `claude/limiter-hold`.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; no film frame viewed yet.
- Assets: the pre-build `antiglare_matte_grain` and `alcantara_black` on `main`; no bespoke asset; recipe registered, empty.
- Board, code: none. Goldens: 8 scaffold goldens (cockpit and hood).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no MclarenSlimDisplay section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH MclarenSlimDisplay`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold (cockpit and hood) and keep both `02_mid_cruise` full frames.
- Done when: the introduction is posted, the draft PR is open, the before renders are saved.
- Done: no

### 2. Check and extend the research from the film (step 1)
Step through McLaren's film (RESEARCH.md §2, photos 1–4): fold direction and hinge, duration in frames, ramps or overshoot, the strip's order, proportions, colours, typeface and shift-light count; the full display's per-mode screens. Measure the screen against the 8-inch central screen; check the 600LT. Save the frames as references. Send the LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md §1a R13 items are each answered or marked unfound, frames saved, five-golden notes written.
- Done: no (partly: 10 still photos saved on D: and 11.4 five-golden notes written, but no frames of McLaren's film were saved, and R13 items on the full display's own shift lights and the strip's shift-light count are not marked)

### 3. Reuse gate (step 1b)
Run KPR1–KPR5; vet both pre-build surfaces at 1:1; record the twill swatches and the kit pieces; pick the bespoke ComfyUI asset.
- Done when: the answers and the ComfyUI choice are in RESEARCH.md.
- Done: no (partly: KPR1 to KPR5 answered in RESEARCH.md 11.5, but the 1:1 vet of antiglare_matte_grain and alcantara_black and the ComfyUI asset choice are not recorded)

### 4. Penpot board (step 2)
On `07 · MclarenSlimDisplay`: the full slab with gear, speed, 12-cell strip, rev bar, G and pedals left, power and boost right, the replacement gauges (tyre temperatures, session time, trip, status marks); the slim strip with gear tab, slip slider in the mode slot, rev bar, speed and shift cells; the fold key frames; the rulings on the round tach, the three looks and the strip contents (RESEARCH.md §9); four states per view. Write the page and board IDs into README.md.
- Done when: four states per view and the fold are on the board, rulings written, IDs recorded, exports in `D:\FH6\dashes\mclaren_slim_display\boards\`.
- Done: no (partly: both views' four states, page id and shape ids in README.md, exports in D:\FH6\dashes\mclaren_slim_display\boards\v1\; the fold is not drawn and the rulings are not all written)

### 5. ComfyUI asset (step 3)
Make the chosen bespoke surface on the cloud lane, raw material words only; vet at 1:1.
- Done when: the master is on the FH6 drive with an `ASSETS.md` row.
- Done: no

### 6. Blender display body (step 4)
Render the display body (housing, glass face, hinge edge) at five fold angles with normal maps, the satin polymer swatch, the hinge-knuckle strip and the carbon-clad strip in `recipes/mclaren_slim_display.rs`; compute the cabin reflection environment.
- Done when: the runtime files are in `assets/clusters/mclaren_slim_display/` with `ASSETS.md` rows, masters on the FH6 drive.
- Done: no

### 7. First build and direction check (step 5)
First build with the rendered body at full strength and the data roughed in, both views; post it; run the DC review with real-versus-render sheets and post `DIRECTION CHECK MclarenSlimDisplay`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 8. Build (step 6)
Implement the fold (trapezoid profile with 15% ramps over the measured duration ≤ 1,000 ms, the perspective homography, Lambert shade, the strip face turning in, the Alcantara occluder, reversal from the current angle), the welcome unfold once per launch, `MclarenSlimDisplayMode` (and `MclarenSlimDisplayLook` if kept) in `config.extra`, the rev bar numbered from max rpm, the shift cells, the tab roll, the replacement gauges with their free-roam fallbacks, the hood dimming pad.
- Done when: unit tests assert the profile, projection, edge-on and Lambert values listed in AGENTS.md "Done means".
- Done: no

### 9. Verify (step 7)
`preview-export` for both views (GPU under 0.5 ms; brief estimate 0.12 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the updated matrix row (power, boost, pedals, G, fuel, tyre temps, velocity), clippy, rustfmt, the live bench against a scaffold baseline; the hood strip's glance gate over a bright road.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/MclarenSlimDisplay/index.html`; write `HANDOVER.md` with the parts kept and every departure (rev bar, looks, strip contents, fold model and timing, proportions, colours and type, replaced gauges).
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel (`hmi-design-director` on hat 3B) and the checker; fix confirmed findings; post `REVIEW PANEL MclarenSlimDisplay`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no
