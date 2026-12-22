# CarplayIsland: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Board R8.1 passed R0 (Lead · Design, 07:48 UTC). The module (`mod.rs`, `geom.rs`, `light.rs`, `motion.rs`, `hardware.rs`, `draw.rs`) and the recipe follow it on `claude/dash-carplay_island`, PR #144; the code is a draft until the Blender plates pass Tools · Asset check and stage 4.
- The branch holds `claude/limiter-hold` (PR #183) and `claude/limiter-style` (PR #177), so it reaches `main` only after them.
- Next: run the recipe on the local graphics card, look at every plate at 1:1, ask for the asset check, then stage 4 and the second direction check (item 6b).

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28), `spec.md`, `README.md`, four scaffold goldens, an empty recipe, reference images on `D:\FH6\dashes\carplay_island\references\`.
- Does not exist: a Penpot board, bespoke assets, `assets/clusters/carplay_island/`, `HANDOVER.md`.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. Its "Seen across the concept dashes" section still applies as a pattern to avoid (AGENTS.md, "What it must never look like").

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 0. First render: two plate checks from stage 4 (Lead · Design, 2026-12-15)
On the first `preview-export --cluster CarplayIsland` render: (a) crop a lens rim 1:1; if curved cabin lines show at the grazing rim, drop the cyclorama radiance from 0.3 to 0.15 and re-bake; (b) the glance rim brightness is at least the R7 board's; the runtime `studio_env.png` peaks at 0.342, so if rims read short, raise the kit's studio intensity or use the EXR HDR range. Findings: `D:\FH6\dashes\carplay_island\boards\plates_stage4_review_orch-reviewers\FINDINGS.md`.
- Done when: both checks are answered yes with crops in HANDOVER.md.
- Done: yes (2026-12-16, render r2 on the RTX 3070 Ti: (a) yes, the speed lens rim at 2× shows two clean hairlines and no cabin lines, `D:\FH6\dashes\carplay_island\renders\2026-12-16_r2\CarplayIsland\review\rim_speed_tl_2x.png`, so the radiance stays at 0.3; (b) yes, the rim reads as bright as the R7 Blender sheet's; the crops go into HANDOVER.md with the direction check)

### 1. Check and extend the research (step 1)
Confirm R1 to R17 against their sources; read the Aston Martin press release and the 2026 maker list that the budget skipped; measure the dial diameter to gap ratio from Apple's ref 01 (already on `D:\FH6\dashes\carplay_island\references\`) and compare it with the brief's Ø400 at ±390; confirm the `fuel` and `tyre_temp` offsets (check C) before the fuel and TYRE arcs rely on them; record the five-golden notes and the sibling check against `AmgMbuxClassic`, `LiquidGlass` and `VisionSpatialGlass`.
- Done when: RESEARCH.md has every "Unconfirmed" point settled or carried forward with a reason, a measured dial ratio, the golden notes and the sibling check.
- Done: yes (2026-12-15: dial ratio measured from ref 01 in section 1.2; sibling check against LiquidGlass and AmgMbuxClassic in section 10.3, sheet D:\FH6\dashes\carplay_island\boards\R7\r0\sibling_sheet.png; check C offsets, "six layouts" and the idle and shut-down rows carried forward with reasons in section 10.3.1)

### 2. Run the reuse gate (step 1b)
Walk `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: `OpticalGlass`, the springs, `Hysteresis`, `PathRibbon`, `TabularSpeed`, `HeroGear`, `ShiftLights`, `GBall`, `VirtualLight`, `logo_zone`, the `liquid_glass` studio plate (seed 77203) and the blue-noise tile.
- Done when: the KPR1 to KPR5 answers are in RESEARCH.md.
- Done: yes (2026-12-09: KPR1 to KPR5 in RESEARCH.md section 10.4, KPR4 after the recipe, 38a8b44b)

### 3. Draw the Penpot board (step 2)
Page `07 · CarplayIsland`: the three depths (dials Ø400 at (±390, −10); pane 440 × 300 at (0, −40); widgets 200 × 110 at (±110, +175); island 40 px tall at y −290 over ten seats spanning 760 px), the island at rest (200 px pill), mid-stretch and full (800 px), the four states, the motion notes, the drop-and-replace ideas of RESEARCH.md §5 and the answer to §9 Q1. Check the envelope, 4-digit power and a square emblem in the logo zone.
- Done when: the page exists with four states and the signature moment, and its page and board IDs are in README.md.
- Done: yes (2026-12-09: Penpot page 07 · CarplayIsland, boards R1 to R6 and R6_1 with ids in README.md, PNGs and SVGs on D: boards\R1 to R6_1, four states incl. limiter fuse; passed orch-reviewers 2026-12-09, D:\FH6\dashes\carplay_island\boards\R6_1\review_orch-reviewers\FINDINGS.md)

### 4. Make the ComfyUI cyclorama plate (step 3)
The bespoke plate of RESEARCH.md §8: a 4096 × 2048 seamless panorama of a dark car cabin at night with a few warm practical lights, prompted as a raw scene only, vetted at 1:1 (KPR8, KPR9), on the cloud lane.
- Done when: the master is in `D:\FH6\dashes\carplay_island\masters\` and has a row in `assets/clusters/carplay_island/ASSETS.md`.
- Done: yes (2026-12-09, local lane, not cloud (AGENTS.md rule 15): `cabin_plate_master.png` on D:, seed 18203, row in the dash's ASSETS.md; 1:1 crop of the middle seam shows no hard edge, boardsassets_reviewplate_v2_crop_1x.png; the first render with a seam is kept in mastersun1_seam_20261209)

### 5. Render the Blender studio environment (step 4)
The bespoke studio of RESEARCH.md §8 with the plate on its cyclorama: one long thin horizontal key strip so the island's top rim mirrors one continuous line at every width from 200 to 800 px, and the horizon ring; octahedral 4096² plus six cube faces; through the hero library's studio rig.
- Done when: the runtime map is in `assets/clusters/carplay_island/` with its ASSETS.md row and the master on D:.
- Done: yes (2026-12-09, local RTX 3070 Ti: `assets/clusters/carplay_island/studio_env.png` with its ASSETS.md row; master and cube faces in `D:FH6dashescarplay_islandmasters`. asset-forge tests 247 passed and clippy -D warnings clean, 2026-12-09)

### 6. First build and direction check (step 5)
Replace the scaffold with the island, the pane and the dials roughed in over the studio; render `02_mid_cruise` in the cockpit composite; write the frozen expectations; run the DC lines and post `DIRECTION CHECK CarplayIsland` with the decision.
- Done when: the decision and every finding are in HANDOVER.md and the post is made.
- Done: yes (2026-12-22, render r3: **no-go on the look**, the layout stays; the answers, the measurements and the cold reviewer's findings are in HANDOVER.md, "Direction check")

### 6b. Board R8 and the second direction check (after the no-go of 2026-12-22)
The fix starts on the Penpot board (the review loop below): dials that carry the real cluster's wide scale band with its ticks, a rendered plan-view car, a rev zone that is a wide sector, one centred figure per dial, no neck, all light inside the envelope, one lens as the limiter's strobe; the compact 1200 x 540 layout; the hardware each plate needs. Lead · Design answers four questions first (`D:\FH6\orchestrators\reviewers\requests\`).
- Done when: R8 has its R0, its plates have passed Tools · Asset check and stage 4, its first render has run the DC lines again, and the decision is in HANDOVER.md.
- Done: no

### 7. Build the dash (step 6)
Board R8.1 in code: the two lit scales with their zone and rings, the island's one light and its glass (opens with the light, closes on the ω = 14 spring), the strobe of the middle piece in the driver's limiter style, the pane with the car, its tyre temperatures and tyre light, the 0 / 2 / 4 px per g parallax, the fuel arc with the trip distance as its fallback, the logo zone and custom name, the compact layout, Face light (once PR #180 is on `main`), and the OSD carousel entry.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no

### 8. Test the maths (step 7)
Unit tests without a GPU: the island's glass within 5 % after 0.33885 s and never past the light; both layouts inside their boxes; the strobe piece at most 42 px; the front of the light at most 0.75; the scale and its zone at limiters from 4,500 to above 20,000 rpm; the four stages on their own frames at shift points 0.80, 0.97 and 1.00; no shift look in the top gear; the tyre loads and the trip.
- Done when: `cargo test -p fh6-clusters carplay_island` passes with these tests.
- Done: no

### 9. Verify (step 7)
`preview-export --cluster CarplayIsland` under 0.5 ms GPU p99; goldens written on WSL lavapipe and passing twice; `dash_gates` green with the matrix row updated; the live bench with a scaffold baseline (under 0.3 ms CPU share) and the `parked` scenario; `visual-review` flash, motion, static, stretch and cvd; the sibling sheet.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 10. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/CarplayIsland/index.html`; HANDOVER.md with the departures of RESEARCH.md §1.2 and §9; the closing checklist; the six-lead review panel and its checker; then merge by root AGENTS.md rule 16 and post `MERGED CarplayIsland · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
