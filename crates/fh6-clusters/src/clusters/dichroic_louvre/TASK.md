# DichroicLouvre: task

## Now

- Stage: board
- Board v1r3 was reviewed by Lead · Design on 2026-12-09. Passed: gear at 19.2:1, speed at 8.2:1 or better, static parts under the cap. Not passed: the slats are flat painted bars, one hue per state, a bar meter, and two side towers in place of the spec's arch.
- Lead · Design ruled on 2026-12-22: the arch stands at 160°, and the ComfyUI asset is a studio panorama of this dash's own.
- On `claude/orch-liquid-glass-d0376d` (`8e469a0c`, 2026-12-15), not on `main`: research section 0. `mod.rs` is the shared scaffold there and on `main`; the goldens show the scaffold. No asset exists.
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC, and the queue is paused: nothing starts until 8 GB of RAM is free on two checks (`D:\FH6\orchestrators\BRIEFING.md`, read 2026-12-22 08:57 UTC). Until it starts, orch-liquid-glass can have the next action done: it needs no lane.
- Needs: Penpot, then the 3070, then WSL goldens, then a panel seat.
- No build slot is needed any more: GitHub runs the tests and builds the tools for a branch that holds `origin/main` (2026-12-22, shared rules).
- These pages were rewritten on 2026-12-21 from `8e469a0c` and deepened on 2026-12-22: photos 03, 05, 12 and 16 measured, the colours computed at every angle. The old ones are in `D:\FH6\dashes\dichroic_louvre\archive\pages_2026-12-21\`.

## Next action

Draw the mid-cruise frame of board v1r4 at 1:1 as an SVG and render it with `visual-review.exe render-svg` (CPU, no lane). At 4,000 rpm on an 800 to 7,000 car it shows 28 upright fins on the 160° arch round the gear, leaned back 20°: fins 1 to 11 face-on, fins 12 to 15 turned 12, 35, 57 and 80°, the rest edge-on, each a line of 2 px. Take the cyan row of "The colour walk" in [SKILLS.md](SKILLS.md), and give each lit fin its line of the complement. Put the frame beside photos 03, 05 and 12 on one sheet. The sheet shows turning blades where `v1r3_02_mid_cruise.png` has two stacks of bars; then the frame goes to Penpot page `07 · DichroicLouvre`.

## Left, in order

### 1. Board v1r4, everything R0 needs in one set
Lane: Penpot, the 3070
First merge `origin/main` into the dash's new branch, push it and open its draft PR: GitHub then builds `asset-forge.exe` with the fin recipe. Seven frames, each with the logo filled: rest, mid-cruise, shift, limiter, drift braking, the two-digit gear, and the compact box with its housing. One round settles:
- the arch: fins edge-on, half turned and face-on in one frame, and the wave rolling back after an upshift. An edge-on fin is 2 px wide as in photo 12, and 2.5 px in the compact box. A waiting fin is judged at 1:1 only; at the glance the lit fins carry the reading (Lead · Design, 2026-12-22, no. 210);
- the limiter in the last three fins: rest, build-up, shift and limiter as the table in `AGENTS.md` proposes, no lamps. The shift frame goes over the brief's 45%, to 74% for cyan, 72% for amber and 59% for green, because it must be the brightest (RL11). The board shows the cyan stack: it stands on every car, and the others serve only a colour that the driver picks (Lead · Design, 2026-12-22, nos. 209 and 282);
- the glass, flat on v1r3: a ground edge, a line of the complement, a lamp and one glint, on the tyre fins too. The five-angle fin strip from Blender lies beside the board as evidence. It is not a plate and nothing of it goes into code: the full sheet passes Asset check in step 3;
- the logo, which stood beside the gear at the same height, at 0.074: its own quiet place, off the gear's line, readable at 1:1;
- the compact box: the arch and all inside it span 1120 x 488 px, so one layout also fits the 1200 x 540 box. Only labels that must be read grow, to 42 px, and the edge-on fins, to 2.5 px (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`).
Done when: a blind viewer calls it turning blades, not bars; the four limiter frames read as four pictures at 960x540, in luminance only and in the colour-vision views; the shift frame is the brightest (RL11), at the glance no darker than the last build-up frame; a fin beside photos 05 and 12 and the film stills does not read flatter.
- Done: no

### 2. R0, asked once
Lane: a review
Create `POSTS.md` in the dash's folder and post P1 first.
Done when: Lead · Design answers R0 with a pass, and orch-scrim agrees to the housing.
- Done: no

### 3. The fin sheet through Asset check
Lane: the 3070, a review
The ComfyUI panorama that the fins mirror comes first. Then the recipe that made the strip renders all 46 angles in one Blender job, three light positions and three grey sheets.
Done when: `VERDICTS.md` says PASS for the panorama and the sheet, and Lead · Design passes the look at 1:1.
- Done: no

### 4. First build
Lane: the 3070
The modules and tests written while waiting go in first, then the fins, the shift change, gear, speed and the compact box. GitHub runs the tests and `dash_gates` at each push; the card is only for the look.
Done when: `mod.rs` has no scaffold, the dash tests and `dash_gates` pass, and the direction check is answered.
- Done: no

### 5. Verify
Lane: the 3070, WSL goldens
Done when: the blind read gives the revs from the wave, the flash audit passes on a held limiter and on revs that hover at the shift point, the live bench is in budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line is answered, orch-liquid-glass has run the panel, each confirmed finding is fixed, GitHub is green and the goldens match twice on the exact head, and `MERGED DichroicLouvre` is posted.
- Done: no

## While you wait

- Write the colour table module, with no `Painter`: 256 angles, both sides, the level at the shift. A blue or a magenta palette takes the third order, passed side, which passes 0.36 and 0.50 (Lead · Design, 2026-12-22, no. 211). Its tests: passed plus reflected light is 1, band centres at 0, 30 and 45°, the seven rows of the colour walk. GitHub runs them after a push.
- Write the comb module, with no `Painter`: thresholds, angles, the four leaned corners, the glint's weight. Its tests: all fins edge-on at idle, fin 25 face-on at the shift point, all 28 at the limiter, limiters from 4,500 to over 20,000 rpm, a gap of 0 between shift and limiter.
- Write the recipe for the fin sheet: the blade mesh at an angle, the five lights, the split into three grey sheets.
- Time a real turn. Research step 1 asks for motion timed from video and this dash has none: read the seconds of a quarter turn off a film of iart's kinetic window (link in `AGENTS.md`).
- Correct `RESEARCH.md` on the dash's branch: photo 12 shows dark ground edges, not bright ones (0.3), and an upright fin cannot mirror a key at −135° (0.2). Add its section "Housing in the wheel delete".
- Lay out the FG1 sheet: a film still, photos 05 and 12 at one scale, and a free place for the fin.

## Open questions

None. The three of 2026-12-22 are answered (no. 209 to 211): the level of the shift frame and the width of an edge-on fin stand in item 1, the third order under "While you wait".

## Recovered branch checkpoint (historical)

Preserved for continuity. The instructions above include the later board and review work; old commands, dates, and reported completion below are historical, not new authorization or proof of a current pass. Verify against the current tree and live review evidence.

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28; step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0; on PR 93 until it merges). The kit gained the multilayer stack it asked for on 2026-11-28 (`f20d1e56`, optics.md §9).
- Assets: no pre-build kit (procedural only by its brief), no bespoke asset, no masters.
- Board: Penpot page `07 · DichroicLouvre`, round 2, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); review parked under the pace rule. Goldens: four of the scaffold frame.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Search the web first. Confirm B1 to B5 on the Sundberg photographs; look for Carpenter's dichroic louvre window and night photos of the Light Field as a second benchmark; re-read the Dielectric mirror angle formula on its page; re-run the stack numbers with the kit's `optics::multilayer` and replace RESEARCH.md §4.3's third-order band (510.5 to 596.0 nm) with optics.md's main band (519.2 to 584.7 nm); add the sibling check against `ShibuyaChromaticPrisma` and `KineticLiquidMetal`; save the fetched photos to `D:\FH6\dashes\dichroic_louvre\research\`.
- Done when: RESEARCH.md holds the confirmed benchmark features, the corrected band and the sibling check, each with its source.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\dichroic_louvre\references\`; the thin-film maths re-run by transfer matrix; the third-order band corrected to 519.2–584.7 nm; the sibling check in section 0.6

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1, with `LiquidGlass` as the family's finish; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over `fh6_kit::optics`, `OpticalGlass`, the `liquid_glass` studio map and `common/`; write the inventory into RESEARCH.md.
- Done when: RESEARCH.md has the five-golden notes and the KPR1 to KPR5 inventory.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0 (KPR1, 2, 3, 5 yes; 4, 8, 9 not assessed: no recipe or texture yet)

### 3. Penpot board (step 2)
Page `07 · DichroicLouvre` (drawn ahead on 2026-12-01; skeleton changed by RESEARCH.md section 0.6, because the catalog's arch of fins round the gear was the skeleton four Liquid Glass dashes shared): two louvre towers at x −700..−480 and +480..+700, 14 horizontal slats each (220 × 18 face-on, 26 px pitch), closing bottom-up with rpm, mirrored; the gear (cap 200) at (0, −10); speed left (−300, −10) with ghost 8s in code; the 15-pod strip at (0, −290); the tyre-fin car footprint under the gear; logo or name at (+300, −10). Show idle (edge-on rims), cruise (the T(θ) walk and the R(θ) glint), the redline complement flip, and drift with the glint moved. Decide the stack (first order on the transmitted side recommended, section 0.1), the complement flip, the throttle mapping and the staggered option. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with the states and the signature moment, IDs are in README.md, and exports are in `D:\FH6\dashes\dichroic_louvre\boards\`.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 2; exports in `D:\FH6\dashes\dichroic_louvre\boards\`. Left for the thread: the zone table in `mod.rs` (code step); the signature moment (the complement flip at the limiter) is on board 03
