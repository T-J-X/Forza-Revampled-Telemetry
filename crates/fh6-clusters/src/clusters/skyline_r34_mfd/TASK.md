# SkylineR34Mfd: task

## Now

- Stage: plates. Board v4.2 passed R0 on 2026-12-22 21:02 UTC; Lead · Design wants a quick proof of the whole Blender scene first, on the sheet of `beside_film.py`, with one limiter picture beside it
- On `main`: the scaffold, four scaffold goldens and the prebuild kit. Nothing of the design is merged.
- On the branch: the cluster code draws board v4.2 since 2026-12-22 (`27382cea`): both dials, the gear and speed windows, the limiter's parts, the three display pages, on plain bodies (`hardware.rs`) that stand in for the plates. The recipe is v4.2's since 2026-12-22: one scene, every plate out of it.
- Board v4.2 is drawn and checked (2026-12-22): `D:\FH6\dashes\skyline_r34_mfd\boards\v4.2\`, generator `gen42.mjs`, 22 states in `png\`, sheets and printed checks in `check\`, the photo measurements in `measure\`. Board v4.1 passed R0 on 2026-12-16; v4.2 follows Lead · Design's answers 175 and 176.
- Not one of the eight dashes at work this week (BRIEFING, 2026-12-22): TJX asked for it in this chat. Work that needs no lane goes on; the 3070 goes to the eight first.
- Needs: a build slot, the 3070, goldens and a panel seat.

## Next action

The unit stands as one scene in `tools/asset-forge/src/recipes/skyline_r34_mfd/scene.rs`. `R34_SCENES=<folder>` before `cargo test -p asset-forge skyline_r34_mfd` writes its two JSON files; `asset-forge hero-scene` draws them. The first lit look (`renders\2026-12-22_look-unit1`, sheet `sheet_film.png`) was a no beside the film: metal even and dark (median .023), wells, hood and housing lost in black. Since then the scene has three lights of its own (`own_lights`: a sheet over the panel, a bar above and one below), rolled black rings in the wells, a hollow hood and plastics of real dark grey (`32f74ffd`). `tools\light_points.py` on D: says how bright a point gets in 2 s, within 10 % of the render, so tune there first. Look test 2 is drawn (`renders\2026-12-22_look-unit2`; `a_film.png` and `b_film.png` have print, logo and lit needles): metal, hood and wells read as real parts, and b is the better one. Its lights against the code's: `bar_n` and `bar_s` twice, the four `cyc` half, `sky` 0.6, `sky2` 0.5, `sheet` 1.1 times. Still a no beside the film: no edge of the panel gleams, and the display's housing is flat and dark. Settle both with sketches: `R34_SKETCH=<folder> cargo test -p asset-forge the_unit_sketched`, with several looks in the folder's `looks.json` (first tries in `C:\fh6-targets\r34-sketch` and its folder `2`). Then b's lights and the new numbers go into `own_lights` and the materials, look 3 is drawn and laid out with `C:\fh6-targets\r34-after2.py`, and the photo `boards\v4.2\check\photo_tach.png` stands beside it. Then send the sheet with `boards\v4.2\check\env_rev_d_limiter_on.png` beside it to Lead · Design, before any high-quality render. In that message say that the torque row has no red mark unless the driver sets one. Ask too: may the red ticks start at the car's own red line (92 % of the limiter) when the shift point stands later? RL15 says no, and the code follows it since 2026-12-22. Say too: past 14,000 r/min only every second thousand has its figure; km/h gets a 0 to 320 face with the small mph scale inside; every preset's print stands at 0.45.

New orders of 2026-12-22 that count here: no letter or figure is baked into a plate; TJX's own logo (until its file is there, the name TJX: `preview-export --logo-zone Name`) stands in the brand zone of every new picture, never the Porsche's; the dash must look finished with its housing and without (BRIEFING section 6).

**The plates are split already** (`scene.rs`, `plate(Layer)`, tested): housing, fittings (what stays when the driver switches the housing off), and the two faces as sheen (black paint, added) and as paint (grey 0.8 minus the sheen, tinted to the face colour). All come out of the one scene at three angles of the light, without the needles. Needles: one sprite set for both dials, which are of one size. Their shadow is the needle's own shape moved by a fixed step away from the light, soft, so the kit draws it. Still to write: the build that renders and ships them (the old recipe `skyline_r34_mfd.rs` shows the pattern, `hero::ship` with `Ship::film` the finish), the needle's sprites and the REV. lamp's light. The Project Lead's five points on look 1 (22:31) are in the scene since `61323221`: crowned panel, black rings with a gleam, lighter plastics with grain, needles lit from their middle, TJX's logo (`compose.py` sets it).

**Next, in this order:** (1) the gleam on the edges and the display's housing, as above, until the film question is yes; then the proof to Lead · Design (draft: `review\draft_scene-proof_to_lead-design.md` on D:, open places marked). (2) Without the card: settle shape, light and layout with a sketch on the processor (`asset-forge --sketch`, `D:\FH6\orchestrators\tools\BLENDER.md`). The code that draws the plates waits until they have passed Asset check and Lead · Design at 1:1 (BRIEFING, stage 4). A draft of it, neither built nor tested, lies in `D:\FH6\dashes\skyline_r34_mfd\wip\plates-code_2026-12-22\`; it fits `74ae5fdf`. Every option as a picture: `R34_LOOKS=<folder> cargo test -p fh6-clusters --lib skyline_r34_mfd::looks` (`looks.rs`); the 22 board states are the measure, and the pages, the presets, km/h and no housing match it since 2026-12-22. (3) The dash's row in `binnacle.rs` comes with the goldens; the OSD writes the option rows.

## Left, in order

### 1. Board v4.2: everything still open, in one R0
Lane: a review
Drawn, checked and sent on 2026-12-22. It holds the car in all five places where it differed from v4.1 (no. 175), the mile face, the brand zone, the upright grain, the wells, the face screws, the red bar over its cap, the gear behind its cut, the odometer's pointed frame, the joined key pairs, the smooth joystick ring, one lens, the shroud that stands round the panel in the wheel delete, the four states, the rev stages, the presets, a 6,500 and a 12,500 rpm car, 231 mph past the scale and the two other MFD pages.
R0 PASS, all seven questions yes: 200 mph on every face, the print at one constant 0.45, the strobe on the limiter mark, the brand in the lamp bay, the taller speed window and the raised roof of the gear's cut. Its two changes are drawn: the red bow under the gear (5.1:1 at the glance) and the limiter mark black before the limiter. A third is mine: no red mark on the torque row unless the driver sets one.

Done when: Lead · Design has answered R0 for v4.2 with a yes or no on every point, and the Penpot page holds what passed.
- Done: R0 yes, 2026-12-22; the copy on the Penpot page is still open

### 2. The recipe, every part in one edit
Lane: a build slot
Work down the Blender plan in SKILLS.md, and straighten the panel's flanks (`panel_sdf`, `PANEL_BLEND`). Ask the coordinator for the grain direction before you start; the way round it is in SKILLS.md, "Gaps". The film's light, rims and finishes (`Rig::film`, `Plate`, `EdgeSpec`, `Screen`) are in this branch since `37c37583`, out of Tools · Blender's PR 268: use them, write none of your own. PR 268 has to be on `main` before this dash merges. One dark scene in layers: the case, the panel with real thickness, the wells with a wall, the faces below, needles with a body and a cast shadow. Give each correction a test: straight flanks, the bar longer than the cap, screws at 3 and 9 o'clock, no texture on the housing.
Done when: the recipe's tests pass, and `findstr` finds a new phrase of it in the built `asset-forge.exe`.
- Done: the scene in layers and the step that ships it, 14 tests (2026-12-22); still open: its look beside the film

### 3. Plates to the film's bar: one render, one check
Lane: the 3070, a review
The step is written: `asset-forge -- build --set skyline_r34_mfd` renders the plates, the needle in eight lights and the lamps' light (`recipes/skyline_r34_mfd.rs` says how the dash lays them over one another). No part uses a ComfyUI picture any more, `dial_print_v3` included: the car's own faces are a smooth printed film, and at their brightness no grain shows. All sprites in one job, in three light angles. First question, before the photo and the numbers: `beside_film.py` puts the plate beside TJX's film render at the size on the screen, and Lead · Design or the Project Lead says whether it is as real. One sheet at 1:1 shows the photo, film still 02 and the plate. One row in the Asset check inbox holds the exact paths and the answers to FG1 to FG12. Then stage 4.
Done when: `VERDICTS.md` says PASS for the print and every sprite, and Lead · Design has passed the plates at 1:1.
- Done: no

### 4. Code to the board, with the rev limiter in it
Lane: a build slot
Rewrite the drawing in `mod.rs`, `hardware.rs` and `mfd.rs`; keep `model.rs` and put the scale behind `TachScale::angle`. Remove the lamp row, the digital speed box and the pods. Add the OSD key for the MFD page. Red ticks from the live shift rpm to `limiter_rpm`, every numeral white, no red band; the white limiter mark strobes on `limiter_light_on(limiter_style)`, the REV. LED, the amber frame and the red bow read `limiter_held` and `shift_look_holds()`; `no_shift_cue` read, so top gear shows no shift state (carried from R0).
Done when: the dash tests, `dash_gates` and clippy pass, and RL1 to RL22 are answered.
- Done: the drawing, the housing switch and 31 tests; RL1 to RL22 answered for the code (`review\RL1-22_code_2026-12-22.md` on D:, seven wait for the final pictures); still open: every glow and every shadow that falls on a plate, the scrim row, the OSD rows

### 5. Verify, from one set of renders
Lane: the 3070, a build slot, WSL goldens
The same renders serve the direction check, the presets, the flash audit and the blind read.
Done when: the render matches the board in all four states and every preset; the flash audit passes on 21 limiter frames or more, reduced flash included; the blind read passes; the live bench is inside the budget active, parked and dimmed (the old layout measured 0.28 ms p50 on 2026-11-29); and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: issue #105 (F1 to F44) is answered line by line, the six-lead panel has run, each confirmed finding is fixed or reported (one about the hardware is always fixed), and `MERGED SkylineR34Mfd` is posted.
- Done: no

### 7. The compact layout, after the merge
Lane: a review, a build slot
Drawn new in its 1200 x 540 box (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`), never the big dash shrunk. The shared rules put it after the merge since 2026-12-22.
Done when: its board has passed R0 and the glance gate holds at the size in the car.
- Done: no

## While you wait

- Cut the photo half of the FG1 sheet at our size: panel edge with well, cap with needle, oil dial, odometer, joystick, REV. lamp. The plates then only have to be dropped in.
- **No `HANDOVER.md` in this folder before the dash is finished:** `crates/fh6-clusters/build.rs` then lists it as shipped in the OSD, and `review_panel_gate` asks for the panel. The answers to F1 to F44 of issue #105 stand in `D:\FH6\dashes\skyline_r34_mfd\FINDINGS-105.md` (2026-12-22) until then; its rows marked Code belong to the code for v4.2.
- Write the tests for the red zone, the REV. LED and top gear. (The dash's row in the telemetry matrix is right since 2026-12-22.)

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May `mat::brushed` get a direction key in the shared hero library? | Coordinator | 2026-12-21, not asked yet |
