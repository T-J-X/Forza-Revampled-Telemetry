# TeslaAdas: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ✅ done by the Done rule (rebuild PR #7 and telemetry rework PR #33, both merged 2026-11-28). Merged is not proof that TJX accepted it: no TJX verdict on its look is recorded, and the design sign-off board thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: `RESEARCH.md` (changes A to Q), Penpot page `07 · TeslaAdas` with eight boards (not showing the rework's states), the ComfyUI tunnel plate and the Blender ego, parked and traffic images, `mod.rs` and `scene.rs`, eight goldens (made on the card), `HANDOVER.md` with the closing review, V1 to V26 and the six-lead panel of the telemetry rework.
- No open branch or thread for this dash on 2026-12-01.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section TeslaAdas (4K crop, mid cruise): items 1 to 4 below; GPU p50 0.317 ms, p99 0.324 ms.

Design sign-off issue: [#103](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/103), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF TeslaAdas: no`, 48 confirmed findings on the build of `main` 5fbe5a14.

## What is left, in order

### 1. Rebuild the car models to the FSD view's standard
The audit sees an untextured white box with striped glass and toy-like traffic, "nothing like the FSD view's shaded models"; the cold reviewer saw a matte, clay-like ego and a toy kei box. Model the ego and traffic in Blender with real detail, paint and glass that read at full frame, against R3 and Tesla's 2026.14 car model (`RESEARCH.md` row 15).
- Done when: a full-frame cockpit render and a 3x macro crop show paint, glass, lamps and wheels as rendered objects (V17, V18 yes), and the cold reviewer no longer calls them toys.
- Done: no

### 2. Give the road a surface, a horizon and depth
The audit sees a black road with white dashes and no lane surface, horizon or depth cue. Keep it a dim pool of light (the direction check's fix for the grey slab) but add surface and a horizon cue, judged on `<state>_cockpit.png`.
- Done when: the cockpit composite shows a road surface and a horizon with no rectangle edge (`stretch`) and the speed still passes the blur gate over the ground.
- Done: no

### 3. Fix the shift-pill row's dark middle
The audit reads the dark middle of the grey pill row as a fault; the cold reviewer found lit and unlit pills hard to tell apart; the panel found the strobe can open dark and its off phase equals idle. Draw the change on the board first; shared request 7 (`common::Strobe::LIMITER` opening on its on phase, a dim limiter tint in the off half) fixes the strobe part for every dash.
- Done when: in the squint view idle, the rev pre-fill, each stage and both strobe phases differ, and frames 27 to 29 at the limiter are lit.
- Done: no

### 4. Decide the Japanese labels with TJX's words in view
The audit says Japanese labels beside English ones "have no reason on this dash". They exist because TJX asked: "make it japan inspired as we are in horizon 6" (2026-11-28). Keep them unless TJX says otherwise; put the audit finding and TJX's request side by side in the sign-off issue so TJX can decide.
- Done when: the sign-off issue records TJX's answer, or the labels stay with the reason written in the handover.
- Done: no

### 5. Close the panel's pre-existing findings
From `HANDOVER.md` "Review panel": the car outshines the speed at idle and the strip at redline (line 22, V10); light escapes the envelope in redline and drift (line 24); hood R · N · D at 4.3:1; traffic sprites upscaled 1.4x at run time and 8-bit masters (line 33); `tunnel_lights.png` ships unused; the `ASSETS.md` rows lack licence and master columns; the product page's lede is empty.
- Done when: each is fixed or reported again in the rework's handover with its reason.
- Done: no

### 6. Put the telemetry rework's states on the board and in review
No board, cold reviewer, blind read or blurred comparison exists for the driving line, brake cue, kerb, puddle, grip and lap timer states, and `preview-export` has no state for them.
- Done when: the Penpot page shows them, and the review covers them on cockpit composites.
- Done: no

### 7. Confirm the Data Out fields at real-game check C
`LINE_SIGN`, `BRAKE_CUE_SIGN`, `LINE_FULL_M`, the time units and what the race fields read in free roam are unverified; the new fields are not in the golden packets (closing line 2 no). Run the card GPU A/B with every feature forced on (hood drift had 0.066 ms of margin).
- Done when: each constant is confirmed or changed from a real capture, and the card figure with the features on is under 0.5 ms.
- Done: no

### 8. Remake the goldens on lavapipe in WSL
The eight goldens were made on the card (`goldens_v4`). DESIGN_BAR §5.5 and [docs/goldens.md](../../../../../docs/goldens.md) now give goldens to lavapipe in WSL only.
- Done when: the goldens are written on lavapipe in WSL and pass twice in a row without rewriting.
- Done: no

### 9. Answer V13 again
The cold reviewer could not name Tesla in either run. After the car and road rework, run the cold reviewer once with the logo masked in every frame (the first run's glance frames were not masked).
- Done when: the rework's `## Visual review` has a fresh V13 answer.
- Done: no

### 10. Rework the dash through the remaining steps
Steps 2 to 10 of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) on a `claude/rework-*` branch: board first, ComfyUI then Blender, direction check, verify (both views, parked and dimmed bench), product page, handover, closing review, a new six-lead panel, rule 16 merge.
- Done when: the Done rule holds on `origin/main` with the rework's handover sections and `MERGED TeslaAdas` is posted.
- Done: no

### 11. Fix the design sign-off board's findings (issue #103)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 48 findings. Each is a checklist item on [issue #103](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/103), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (director, HMI; C14) At the limiter the ego car (rank 4) is brighter than the shift strip (rank 1), and at idle the parked car is as bright as the speed and far larger.
- F2 (cold, HMI; C4) The data labels are under 4.5:1 at glance scale: the unit, the RPM and HP labels, TRACK MODE and the Japanese lines.
- F3 (cold, scout; C3) Below the first shift stage the pills fill grey with the revs (`REV_LEVEL` 0.24, `draw_shift`, `mod.rs:597-604`): 12 of 16 pills are lit at 60% in 02.
- F4 (cold; C2) The strip has no rpm scale and no redline or shift-point mark: `draw_shift` draws the 16 pills and nothing else.
- F5 (HMI; C28) In the luminance-only view the red stage pair is close to the grey rev fill: at f26 pills 7 and 10 read as dim grey beside pills 8 and 9 (`D:\FH6\dashes\tesla_adas\review\seat_ux\cvd_strip_sheet.png`, row "f26 lum").
- F6 (cold; C5, in part) G-meter: the rings are static at p95 0.174 and the ball is small (0.075 of the ring radius, about 7 px radius in the cockpit; `crates/fh6-clusters/src/common/gball.rs`).
- F7 (cold; C6, in part) The R · N · D row lights D for every forward gear (`draw_drive`), so it repeats the gear figure, and it has no P.
- F8 (cold; C7) The power line along the bottom has no label (`draw_power`, `mod.rs:611-633`); the cold reviewer could not tell what it measures.
- F9 (cold; C12) The speed is centred under the gear (`draw_drive`), so its block changes width with the digit count: in `D:\FH6\dashes\tesla_adas\review\seat_checker\c_right_02.png` "118" spans x 20 to 245 and the "4" above it x 65 to 190.
- F10 (HMI; C30) The hood layout is the cockpit layout compressed, not a wider and lower one: the hood groups reach −610 to 600 px inside the ±880 envelope (`mod.rs:225-242`), the same reach as the cockpit's inside ±720.
- F11 (HMI; C31, in part) The hood view has no keylines or black cores, only legibility pools drawn at alpha 0.5 (`mod.rs:561`).
- F12 (director; C20, in part) Hood: the logo zone starts 7 px under the pills (pill bottom −199, logo top −192; `mod.rs:183-214`), and at the limiter the strip's halo reaches it (`D:\FH6\dashes\tesla_adas\review\seat_director\hood_03_logo_strip.png`).
- F13 (director, HMI, scout, artist; C24) Held against the project's bar (TV1 and TV6 of `.claude/skills/fh6-visual-review/references/tjx-verdicts.md`), it reads as today's Tesla S/X display.
- F14 (director, scout; C15) The ego is about twice the reference size, and no deliberate change logs it.
- F15 (scout; C32) Board against render, state 04 (`D:\FH6\dashes\tesla_adas\review\seat_scout\board_vs_render_04.png`): the board has the 止まれ stop bar and a green regen fill at 0 HP; the render has no stop bar and 102 HP with a right-hand fill.
- F16 (scout; C33) The 止まれ stop bar (inventory row 11, change O) appears in no review state and no sequence frame.
- F17 (scout; C34) The type weights contradict each other: `RESEARCH.md:35` measures R1's speed as bold, `RESEARCH.md:116` and `:121` say a light speed and a medium gear, and the code sets Noto Sans 600 for the gear and 500 for the speed and labels (`mod.rs:430-432`).
- F18 (director; C18) The family spec does not match its pattern-setter.
- F19 (director, scout; C23) `RESEARCH.md` cites none of the five golden dashes and has no sibling-uniqueness section (nothing on `WindshieldHud`, `ArNavWayfinder` or `F35HelmetHmd`).
- F20 (cold, director, artist; C8, C47) The ego's paint reads as matte grey clay, not the clear-coated pearl the ledger names: an even grey ramp with no reflection of the softbox or the strips on the boot (`A.png`; `D:\FH6\dashes\tesla_adas\review\seat_artist\ego_rear_3x_02.png`).
- F21 (artist; C44) The door mirrors are bare scaled spheres with no stalk or base (`primitive_uv_sphere_add`, `tesla_adas.rs:442-452`), at the top corners of `D:\FH6\dashes\tesla_adas\review\seat_artist\ego_rear_3x_02.png`.
- F22 (director; C48) The key light is one fixed softbox baked into the sprites (`tesla_adas.rs:601-616`: the studio lights are fixed to the world).
- F23 (director, HMI, artist; C13) Bloom leaves the envelope plus 40 px in four states (`D:\FH6\dashes\tesla_adas\review\_prep.log` lines 28, 39, 93, 105): cockpit 03 has 86,932 px not off (25,919 lit), cockpit 04 has 41,453 (1,510 lit), hood 03 has 106,927 (19,087 lit) and hood 04 has…
- F24 (cold; C10, in part) At the limiter the underglow is a saturated violet disc that reaches well past the car's footprint (`D:\FH6\dashes\tesla_adas\review\seat_checker\scene_03.png`); the cold reviewer read it as pasted under the car.
- F25 (cold; C11, in part) The road's pool of light shows in `A.png` as a soft-edged dark ellipse that stops short of the lane lines (`D:\FH6\dashes\tesla_adas\review\seat_checker\stretch02_scene.png`); the cold reviewer read it as a pasted panel.
- F26 (artist; C46) The road pool's dark falloff shows 4 to 5 concentric rings at levels 1 to 8 of 255 in the stretched view (`D:\FH6\dashes\tesla_adas\review\seat_checker\stretch02_scene.png`).
- F27 (director, HMI; C22) The ego's tail lamp bar is red while cruising with no brake.
- F28 (HMI; C26) Hood: the static labels, the logo and the G rings are over the 0.20 static cap: p95 0.286 to 0.309 (`D:\FH6\dashes\tesla_adas\review\static_hood.txt` areas 1, 2, 4 and 7), against 0.174 in the cockpit (`D:\FH6\dashes\tesla_adas\review\static_cockpit.txt`…
- F29 (director; C19) Text and pills drawn on nothing are dimmed with alpha, not by their light: `roles.ink_label.fade(0.8)` for the unlit R and N (`mod.rs:736`), `.intensity(REV_LEVEL).fade(fill)` for a filling pill (`mod.rs:602`), and the `LINE_ALPHA` and `EDGE_ALPHA` fades…
- F30 (cold, HMI; C1) After the upshift the lit count falls while the revs rise.
- F31 (director; C16) In the limiter's off phase the strip is the same as idle: at f30 all 16 pills are at the unlit alpha, 10/255 (`mod.rs:589`).
- F32 (checker; C51) The upshift lands on the strobe's off phase: f42, the first frame of the new gear, shows a fully dark strip at 8600 rpm, and f43 jumps straight to the stages (`D:\FH6\dashes\tesla_adas\review\seat_checker\strip_26-50.png`).
- F33 (cold; C9) On pull-away a see-through car is drawn over the ego.
- F34 (HMI; C25) The G readout's last digit changes on every frame from f30 to f35 (`D:\FH6\dashes\tesla_adas\review\flash.txt` area 2: 417 px at 4K 1442,1931, 30 Hz).
- F35 (director; C21, in part) The ego's drift yaw is drawn from the nearest of 11 atlas cells, 8° apart, with no crossfade (`ego_cell`, `scene.rs:505-510`).
- F36 (HMI; C29, in part) Closing the OSD can play a gear roll. The host keeps the cluster while theme and view are unchanged (`crates/fh6-app/src/render_loop.rs:633-636`), its `closed()` (`:501-509`) resets nothing in the cluster, and the dash snaps the gear only on its first…
- F37 (director; C17) The brief's signature moments are not built: there is no upshift wake and no brake dive.
- F38 (artist; C43) An unused SDXL plate with defects is committed to the runtime folder.
- F39 (artist; C42) The recipe hand-rolls its car builder, materials and lights in bpy strings (`tesla_adas.rs:39-645`).
- F40 (artist; C41) No reuse inventory or prebuild note is recorded: `RESEARCH.md` has no prebuild, kit or hero inventory section.
- F41 (artist; C45, in part) The car masters are not 4K. The ledger's masters are one render per atlas cell (`assets/clusters/tesla_adas/ASSETS.md:37` and `:39`), and the cells are 1024 × 640 for the ego (`scene.rs:38`) and 336 × 232 for the traffic; `ego_parked.png` is 2048 × 1152.…
- F42 (scout; C39) No unit test covers extreme car specs (a high-rpm V12, an EV, a rotary).
- F43 (scout; C38) Facts the render is built on are from memory.
- F44 (scout; C37, in part) The R3 citation's URL returns 404 (`RESEARCH.md:89`).
- F45 (scout; C35) Inventory row 21 (`RESEARCH.md:115`) says red at the shift point, but the shift colour is violet (`#978DFC`, `data/design_tokens.json:383`; f27 is violet).
- F46 (scout; C36) Change N (`RESEARCH.md:153`) says 出力 over POWER, but the render shows 出力 over the unit, HP: `draw_status` passes `power_unit` (`mod.rs:697`).
- F47 (scout; C40, in part) Change M (`RESEARCH.md:152`) says the traffic is "two fastbacks and a kei box", and two yellow-plated kei boxes show, near-left and as the lead (`D:\FH6\dashes\tesla_adas\review\seat_checker\scene_03.png`).
- F48 (cold; C50, in part) The cold reviewer could not tell what the amber roadside markers are.

- Done when: every item is ticked on issue #103, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF TeslaAdas: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
