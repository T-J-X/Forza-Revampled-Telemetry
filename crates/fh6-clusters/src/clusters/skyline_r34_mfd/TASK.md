# SkylineR34Mfd: task

## Now

- Board v4.2 passed R0 on 2026-12-22 at 21:02 UTC. Lead · Design still needs the whole Blender scene beside the film and one limiter picture. The plate review remains open.
- Signed main `7b2a3ed1` already contains the v4.2 drawing and Forge recipe. Both dials, the windows, the limiter and three display pages still use plain bodies in `hardware.rs`. The older sprites in the asset folder cannot establish approval of these plates.
- Keep the accepted 200 mph face, 250° V-Spec scale and steady REV. lamp. The red bow stays on through the hold. Only the white mark can pulse. Use the v4.2 R0 answers below when reading older board notes.
- Board v4.2 is drawn and checked (2026-12-22): `D:\FH6\dashes\skyline_r34_mfd\boards\v4.2\`, generator `gen42.mjs`, 22 states in `png\`, sheets and printed checks in `check\`, the photo measurements in `measure\`. Board v4.1 passed R0 on 2026-12-16; v4.2 follows Lead · Design's answers 175 and 176.
- Scope of this source check on 2026-12-27 — `tests/v_spec.rs` exercises the existing dash through a persistent signal smoother. It changes no live drawing, plate, profile or OSD behaviour.
- Open gates include film and plate review, all seven outstanding image checks, performance, goldens and the six-lead panel.

## Next action

Recheck the original look 3 inputs and assemble the proof requested by Lead · Design. The recovered A and N layers register at cruise (5,200 rpm, 118 mph). A brighter B and a matched limiter pose still need provenance and registration. Keep the originals separate. Measure the upright grain at native size with the original 8–12% method, compare at 3×, and show the complete unit beside the film and on its dimmed ground. The earlier proof sheets and the plain-body test frames cannot stand in for this check.

For the code check run `cargo test --locked -p fh6-clusters --lib skyline_r34_mfd::tests::v_spec`. The four cases cover the bent scale, a profile edit across a gear change, limiter styles and suppressed shift cues. They inspect state and coordinates. Verify the painted ticks, label clearance, steady REV. lens and limiter mark separately on the final plates. Keep the flash sequence, blind review and other gates below.

## Archived look 3 instructions from 2026-12-23

The queue position and local command paths below record the original proof method. They do not describe a live job.

**Look test 3 is in line for the card** (`C:\fh6-targets\r34-look3.sh`, its log beside it; `a` is the code as committed, `b` has a little more light, `n` is the light of the needles and the REV. lamp alone). Changed since look 2, each measured on the photos: the panel's lines at twice their strength (`streak` 2), the needle as wide as the real one with its black carrier only round the tail, the stick (a cone-shaped satin ring, a dome in it, a collar that swells out of the fascia), a bead round the speed window. Lead · Efficiency sorts that line (`efficiency\LOG.md`): at 01:24 it stood 10th. Keep the ticket, ask nobody. After a change to the recipe, before the job starts: `R34_SCENES=C:/fh6-targets/r34-scenes4` with the recipe's tests, then `python -I C:/fh6-targets/r34-scenes-swap.py --go`. It lands in `D:\FH6\dashes\skyline_r34_mfd\renders\2026-12-23_look-unit3\`. Then `python -I C:/fh6-targets/r34-after3.py` makes every sheet in one go (print, limiter, film, six details beside their photos, the dial beside its photo, the dimmed car) and prints the light; `tools\on_hull.py <x>_4k.png <sheet.png>` on D: shows it on its ground, black in the outline of both units (`spec.md`). Answer the film question yes or no. Check first that the lines on the metal now differ by 8 to 12 % (`python C:/fh6-targets/r34-grain.py <look.png>`; look 2 had 5 to 7 %) and look at them beside the photo at 3 times. On a yes: finish `review\draft_scene-proof_to_lead-design.md` on D: (open places are marked OPEN) and file it. On a no: name what is missing, settle it with a sketch, draw again.

The unit stands as one scene in `tools/asset-forge/src/recipes/skyline_r34_mfd/scene.rs`. Shape, light and layout are settled without the card: `R34_SKETCH=<folder> cargo test -p asset-forge the_unit_sketched` draws every look in the folder's `looks.json` in about 30 s, and writes `hero_<look>.json` for `asset-forge hero-scene` beside it. `tools\light_points.py` on D: says how bright one point gets. **The whole build is tried without the card, too:** `R34_TRIAL=<folder> cargo test -p asset-forge the_build_on_trial` runs `build --set skyline_r34_mfd` with sketches in place of the renders, about 4 minutes, and `tools\lay_plates.py` on D: lays its pictures over one another as the dash will. On 2026-12-23 it went all the way through (28 pictures), after it had shown that the housing's picture covered the dials and the display. A sketch does not know the shadow on the display (`screen_shadow`) and shows one angle of the light.

What the looks taught: look 1 was a no beside the film (metal even and dark, wells, hood and housing lost in black). Look 2 was a no as well (metal, hood, wells and lit needles real; no edge gleamed, the display's housing flat and dark). Since then the panel's edge is 3 px, bright and polished, the hood's lip rolls over up to 10 px, the plastics are slate grey, the fascia falls away to its border, and the light runs from the upper left to the right flank: a lamp from below at 42 degrees made the metal an even light grey, at 9 degrees it does not.

New orders of 2026-12-22 that count here: no letter or figure is baked into a plate; TJX's own logo (until its file is there, the name TJX: `preview-export --logo-zone Name`) stands in the brand zone of every new picture, never the Porsche's; the dash must look finished with its housing and without (BRIEFING section 6).

**The plates are split already** (`scene.rs`, `plate(Layer)`, tested): housing, fittings (what stays when the driver switches the housing off), and the two faces as sheen (black paint, added) and as paint (grey 0.8 minus the sheen, tinted to the face colour). All come out of the one scene at three angles of the light, without the needles. Needles: one sprite set for both dials, which are of one size. Their shadow is the needle's own shape moved by a fixed step away from the light, soft, so the kit draws it. The step that renders and ships them, the needle's sprites and the REV. lamp's light are written too (`recipes/skyline_r34_mfd.rs`), and not run yet. The Project Lead's five points on look 1 (22:31) are in the scene since `61323221`: crowned panel, black rings with a gleam, lighter plastics with grain, needles lit from their middle, TJX's logo (`compose.py` sets it).

**After the proof:** the plates in high quality, `asset-forge build --set skyline_r34_mfd`, then Asset check. The display's ground is one of them since 2026-12-23: its blue-black fall-off with what the glass mirrors, dithered, so it shows no bands (F29). The code that draws the plates waits until they have passed Asset check and Lead · Design at 1:1 (BRIEFING, stage 4). A draft of it, neither built nor tested, lies in `D:\FH6\dashes\skyline_r34_mfd\wip\plates-code_2026-12-22\`; it fits `74ae5fdf`, and its `README.md` says what has changed since. Every option as a picture: `R34_LOOKS=<folder> cargo test -p fh6-clusters --lib skyline_r34_mfd::looks` (`looks.rs`); the 22 board states are the measure, and the pages, the presets, km/h and no housing match it since 2026-12-22. The dash's row in `binnacle.rs` comes with the goldens; the OSD writes the option rows.

## Left, in order

### 1. Board v4.2: everything still open, in one R0
Lane: a review
Drawn, checked and sent on 2026-12-22. It holds the car in all five places where it differed from v4.1 (no. 175), the mile face, the brand zone, the upright grain, the wells, the face screws, the red bar over its cap, the gear behind its cut, the odometer's pointed frame, the joined key pairs, the smooth joystick ring, one lens, the shroud that stands round the panel in the wheel delete, the four states, the rev stages, the presets, a 6,500 and a 12,500 rpm car, 231 mph past the scale and the two other MFD pages.
R0 PASS, all seven questions yes: 200 mph on every face, the print at one constant 0.45, the strobe on the limiter mark, the brand in the lamp bay, the taller speed window and the raised roof of the gear's cut. Its two changes are drawn: the red bow under the gear (5.1:1 at the glance) and the limiter mark black before the limiter. A third is mine: no red mark on the torque row unless the driver sets one.

Done when: Lead · Design has answered R0 for v4.2 with a yes or no on every point, and the Penpot page holds what passed.
- Done: R0 yes, 2026-12-22; the Penpot page holds its 12 boards since 2026-12-23

### 2. The recipe, every part in one edit
Lane: a build slot
Work down the Blender plan in SKILLS.md, and straighten the panel's flanks (`panel_sdf`, `PANEL_BLEND`). Ask the coordinator for the grain direction before you start; the way round it is in SKILLS.md, "Gaps". The film's light, rims and finishes (`Rig::film`, `Plate`, `EdgeSpec`, `Screen`) are in this branch since `37c37583`, out of Tools · Blender's PR 268: use them, write none of your own. PR 268 has to be on `main` before this dash merges. One dark scene in layers: the case, the panel with real thickness, the wells with a wall, the faces below, needles with a body and a cast shadow. Give each correction a test: straight flanks, the bar longer than the cap, screws at 3 and 9 o'clock, no texture on the housing.
Done when: the recipe's tests pass, and `findstr` finds a new phrase of it in the built `asset-forge.exe`.
- Done: the scene in layers and the step that ships it, tried from end to end without the card, 18 tests (2026-12-23); still open: its look beside the film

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
- The red zone, REV. lamp and top gear now have source tests in `tests/v_spec.rs`. Confirm their visible result through each limiter style, including a held cut without a shift cue.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May `mat::brushed` get a direction key in the shared hero library? | Coordinator | 2026-12-21, not asked yet |
