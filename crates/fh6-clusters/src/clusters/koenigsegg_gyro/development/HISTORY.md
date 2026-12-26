# KoenigseggGyro: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-11-22 · Catalog row and scaffold
Phase 7 setup put the dash in the catalog as row 11 (a rebuild of a v1 cluster) and added its scaffold module, registry entry and per-cluster tooling. Evidence: commit `33dcc78a`.

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Hypercar category, build #52, Classic Analog family, cockpit, and registered its empty recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`. Evidence: commit `2d1f114a`.

### 2026-11-28 · Pre-build kit
The pre-build batches (pull request #18) made the kit: the `carbon_twill_12` and `brushed_titanium` swatches and the `instrument_ring_540` sprite (three light keys), with `manifest.json`, `README.md` and `sheet.png` in `assets/clusters/koenigsegg_gyro/prebuild/`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3), `ecc75e5e` (batch 3b re-render).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote `RESEARCH.md`: the Jesko SmartCluster feature inventory (R1 to R21), the brief checked against the real car, the steering and envelope maths, the pendulum G-meter, replacements for what the game cannot send, and three LIBRARY GAP lines. It found roll and pitch at 0 in all 20 golden packets. Evidence: commit `af2f8b84`.

### 2026-11-28 · Pre-research corrections swept into the brief
The catalog brief and `spec.md` gained the "Checked by pre-research" paragraph (±522°, the invented ring, horizon, W symbol and chevron pods, the 5:3 screen, roll unverifiable on the goldens). Evidence: commit `f21404ad`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Nothing local to copy: no thread, branch, board, master or render existed for this dash. `D:\FH6\dashes\koenigsegg_gyro\` holds `research\` (copies of `README.md`, `RESEARCH.md`, `spec.md`), `renders\goldens-main\` (the four scaffold goldens from `main`), and empty `boards\` and `masters\`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\koenigsegg_gyro\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\koenigsegg_gyro\research\references\`, and everything else to `D:\FH6\dashes\koenigsegg_gyro\masters\google-drive\`. On Drive the folder held: `hero_prebuild_koenigsegg_gyro_brushed_titanium`, `hero_prebuild_koenigsegg_gyro_carbon_twill_12`, `hero_prebuild_koenigsegg_gyro_instrument_ring_540`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build started (dash chat)
Orchestrator · Hypercar gave the GO. Frame ruling: variant A, tilt = steer x 0.1 clamped to 4 degrees. Took the Blender plates and recipe from `3657a49c`; replaced the scaffold with the board v3 build on branch `claude/dash-koenigsegg_gyro` (draft PR #147). Departures from board v3, to be checked: both rev rows fill upward to the gear; the coolant, fuel, oil and pressure corners carry throttle, brake, lateral and longitudinal G (no verified data for the others); on the limiter the arrows strobe and the band rim breathes at 2 Hz (RL13).

### 2026-12-22 · Board v5, full and compact, passes R0; the plates start again
TJX's bar moved to the film's Blender renders (2026-12-21: "it looks insane realistic compared to what you did"), and the hub-v1 plates and board v4 did not hold beside the car. Board v5 is measured off the rectified photos ref_02 and ref_03 (`RESEARCH.md` section 11): the 5:3 screen in a black chrome frame, the open recess with 8 px twill, the airbag's ring, the G-meter beside it. R0 PASS for the full layout at 06:51 UTC and for the compact one at 08:26 UTC, both by Lead · Design, each with small changes that are in the final boards (`D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\`). All movement moved into `motion.rs`, the geometry of both layouts into `geom.rs`. The recipe draws four new sprites. The static print keeps 0.45 of full light and the metal 0.30 with highlights to 0.75, as this recreation's own terms; the driver's Face light setting (Real, Dim, Dark) covers darker rooms.

### 2026-12-22 · The carbon tile was damaged by our own seam pass
Tools · ComfyUI found that every tile asset-forge made since 2026-11-27 keeps SDXL noise outside a cross through its middle. This dash's twill shows it (`D:\FH6\dashes\koenigsegg_gyro\renders\twill_tile_seam_noise.png`). It never shipped; it is made again once the pass is mended.

### 2026-12-22 · The frame is real chrome, lit as on photo 03; the tilt eases into its stop
Lead · Design ruled at 12:35 UTC that the whole frame is the ring's metal with the exposure lowered, that it keeps turning about its own centre, and that the crown may go dark. Orchestrator · Hypercar followed at 13:14 UTC: look test 4 beside photo 03 counts as the look test that ruling asks for, and the tilt is `4 x tanh(steer / 40)` in place of steer x 0.1 held at 4 degrees (board state 06 stands at 3.5 degrees in code, deliberately). Look test 5 showed photo 03's pointed reflections on the flanks. Since then the recipe hangs each side window as slats on one sphere, each slat where one strip of the flank mirrors it, with the start, the posts and the fall-off measured off the photo; a test traces the mirror rays. The streak across the crown was left out: it drew a stray curl where the crown's section changes. Every sprite passes the shared plate gate before the ledger is written.

### 2026-12-22 · The bounce off the limiter and the trip are the kit's
`main` brought the shared rule for an engine that bounces off its limiter (Lead · Design, the note under RL13; `Signals::light_rpm`, `limiter_light_on`, `shift_look_holds`). This dash's own bounce band of 8.5 % is gone: a lift of more than 10 % now ends the whole limiter look on its frame, the ring rests at the peak it reached instead of at full, and the rpm figure tells the truth through a bounce, where it used to rest on the peak. The first trip figure is the shared trip computer's (`Signals::trip`), so it goes on after a camera change and counts the miles driven while no dash shows. The windows' lamps in the recipe now end where the mirror ray of their strip crosses the photo's slanted line (`mirrored`): before, the innermost ones ended up to 75 px under it and drew a comb of teeth.

### 2026-12-22 · The carbon tile is made again, the housing has its yes, and the first plates are rendered
The mended seam pass made the twill again at 14:06 UTC (seed 52011, a new weave under it); `asset-forge tile-vet` calls it sound. Orchestrator · Scrim & dash fit said yes to the housing and to the compact box at 14:03 UTC: the frame may lean in the opening because it stands on black glass. The first two Blender looks (14:07 and 14:11 UTC) hold beside photos 02 and 03 for the G-meter and the ring. The frame showed three faults that the recipe's own light simulation had missed: the lip stayed dark at the left and right, because its mesh had one facet a side; the lamps over the carbon showed as grey wedges in the corners under the screen; and the windows were cut into slats wider than a pixel, which gave the light bands a toothed start. All three are changed in the recipe, and a test now watches each. Evidence: `D:\FH6\dashes\koenigsegg_gyro\renders\P4_blender_look2_2026-12-22.png`.

### 2026-12-22 · The metal is in code, and both reviews of the plates have answered
The four sprites of `9eca8f9f` went to both reviewers at 16:39 and 16:58 UTC. Tools · Asset check passed the G-meter, the pendulum and the carbon's light (16:57 UTC); Lead · Design passed the G-meter's metal, the ring and the carbon, our three differences from the photos, and the shape (17:00 UTC). Back came: the ring's leather, which let the carbon show through; a hard cut in the light on the frame's left edge; a weave that repeats every 192 px; the frame's light, which ran at one value from end to end where the car's rises and dies away; and a lime face that reads as olive. All of it goes into one render. `hardware.rs` now draws the sprites in place of board v3's metal: 47 tests, GPU p99 0.190 ms in the full layout, 0.181 in the compact one, 0.196 with the frame at its stop. The six old plates left the tree. At 17:17 UTC a loop without end in the recipe's new lamps took the PC's memory: every such loop counts in whole numbers now, and a room with over 3,000 lamps fails a test.

### 2026-12-22 · The light runs and dies away; one render for both lists
Rendered once with the points of both reviewers, look test first (18:26 UTC), done at 19:01 UTC. Every strip of the frame's light is cut into short lamps with a level of their own, so it has one brightest place and dies away towards both ends (photo 01); the crown's edge goes down to a third at the left corner and has one dark break on the right; the left edge falls softly where it used to stop. Every stretch of a tow shows one of four rolls of the tile. The leather inside the airbag's ring is opaque, and two crisp bars stand in its bright band. The lime face runs from 0.27 to 0.09 on the board's paint. Two lessons: of two lamps in one plane a mirror shows only the first, so the sunlit half of the left window hangs 12 px nearer; and a loop that stepped a float never ended and took the PC's memory at 17:16 UTC, so the loops count whole numbers now, a room holds 3,000 lamps at most, and new light code runs first with one thread under a 2 GB limit.

### 2026-12-22 · Every plate has passed; the first pictures of the code
Tools · Asset check passed the frame, the airbag's ring and the lime face at 19:12 UTC, Lead · Design the frame's light and the lime face at 19:15 UTC. The dash was then drawn whole for the first time, on five cars, with the frame at both stops, compact and at Face light Dark. Three things in it were not right, and all are fixed:

- **Held at the shift point the rpm figures and the end of the ring's light flickered at 30 Hz** (1,315 px, `visual-review flash`, frames 12 to 41). The figures held within 60 rpm, and the review's engine moves by exactly 60 from frame to frame. Figures and light now hold within 0.8 % of the limiter; 0 px flash. The light still climbs on the frame the revs do, and stands at most 0.8 % over them when they fall.
- **The chevrons' halo was some twenty times stronger than on board v5b.** It is fitted to the board's picture now (0.02 of the light, 4 px).
- **The mark on the panel was too small.** The shared pictures have a margin of their own (29 px of 1024 on each side), so a Porsche's word mark was 194 px long where the board has 206, a Toyota's badge 28 px tall, and on a Koenigsegg the maker's lettering 74 px where photo 03 shows 196. The zone now allows for the margin (206 px; badges 37), and the maker's own cars carry the lettering alone, 198 px long, with the line under it and the high i of the car's screen. Drawn first as board v5d (`boards/v5d_logo_panel/`, page 07 in Penpot).

The dash's row in `binnacle.rs` is in: a box on black glass, x -608 to 608, y -315 to 240, and one for the compact layout.

### 2026-12-22 · Beside TJX's film: the metal one stop darker, the picture behind glass
TJX at 20:08 UTC, for every dash: "keep going, make them all look like the blender renders". Beside a still of TJX's film the metal held, but it stood about a stop too bright, and the still was only a screen in a frame. Three changes:

- **The metal is developed darker, not rendered again.** One factor a part (frame 0.50, airbag's ring 0.415, G-meter 0.40, its bar 0.70), the lime face left alone. Highest p95 of still metal 0.195, brightest 0.309. Tools · Asset check passed the light at 20:33 UTC (Check 6).
- **The picture lies behind glass** (`glass.rs`, board v5e, ordered by the Project Lead at 20:10 UTC): the frame's shadow on the upper and left edge, and one soft window. Its first place, x 148 to 268, belonged to no lamp of the frame: the upper lip is lit at x 60 to 150. It now comes in right beside that light (128 to 246) and slides the way the lip's light does, so the two read as one lamp that breaks at the edge. While the frame leans it stays where it is in the room.
- **No white line at a cell's end.** The cold reviewer saw one, the first pixel of a cell that had just begun to fill. A cell's light now comes up over its first 1.5 degrees.

### 2026-12-22 · The light runs along the metal
Between two of the light's three pictures each reflection stood twice: once where it was going, once faintly where it had been. Lead · Design's list asks for each light once (materials L3), and so does TJX's film.

- **Straight sides:** both pictures are moved to one place before they are mixed (`mirrored.rs`). How far the light travels was read off the pictures, strip by strip: 74 px on the flanks, 86 on the outer edges, 145 on the left lip. The crown's edge and the airbag ring turn instead.
- **The left lip took two goes.** Its light was first moved 85 px, too short: the second picture set in with a step, and the lip's mitred tip kept a bright speck (look 8). With 145 px it runs all the way off, and the tip lights up last (look 9).
- **What still fades:** the upper lip, the right lip and the G-meter. Their light is too soft to be seen twice.
- **Two faults found on the way:** a one pixel line where an arrow's tail meets its head, and the screen's line in the ring's shoulder, at 0.51 beside lit cells (now 0.34 of the cell's light).

The direction check has three lines not met (V4 and V13 no, V10 in part). I first wrote "go"; the rule asks for yes on every line, so the ruling was asked of Orchestrator · Hypercar. Its answers and those of the three audits are in [HANDOVER.md](HANDOVER.md). TJX asked at 21:50 UTC what a dash stands on when the car's own display is only dimmed. My first answer, nothing more than its own case, was wrong for the Subaru, whose fuel gauge stands beside the screen: it is the black ground of its row.

### 2026-12-22 · The dash opens on the live values
`main` 4dcb523b loads a dash's pictures beside the frames. Until they are in, the dash gets the live values with its time standing still (`FrameInput::held`, `dt` 0). Its gauges, frame and pendulum stayed where they were first seen and would have caught up in view, and a gear change nobody saw would have played. A frame that takes no time now snaps every part, as a gap does (`motion.rs`; the test failed before the fix).

- **Every dash brings its own cover since the same merge:** ours is black glass over the whole binnacle (`binnacle.rs`, `SCRIM_FIT.md` 2c).
- **The four goldens are in git** (GitHub run 51183052569 on 5014d6ac).

### 2026-12-22 · What a fresh reader found in the code
One reader who had never seen the dash went over the module and its recipe with the `rust-review` skill: 16 findings, none of which my own tests had caught. Each was checked first and given a test that failed; all 16 with their outcome are in [HANDOVER.md](HANDOVER.md). The ones a driver would have seen:

- **POWER and BOOST read against the wrong full scale.** The dash kept its own peak, so after a change of camera any power filled the row, and the menu's sample engine stayed in it. POWER now uses the peak of the shared trip, and only driving moves either.
- **Five rpm figures ran into each other** on cars that rev past 9,999 rpm. Drawn first as board v5f.
- **The lamps over the metal swept in** for a moment when the dash came on in a bend.

One test was no test: it drew the core alone and so could not see it lean with the frame. It looks at the whole screen now, and fails when the core is put into the frame's turn.

### 2026-12-23 · The frame is a choice, and nothing outlives the upshift
Orchestrator · Hypercar ruled on the direction check ("go on, no new board") and sent three things back first; Lead · Design settled the third.

- **The chevrons faded for five frames over the new gear.** They followed the token's release. They are on or off now, dark on the frame the revs fall.
- **The rpm figures jumped while the engine bounced off its limiter,** beside a ring that stood still. Under power they rest on the highest value they reached; a lift, an upshift or the end of the hold lets them go.
- **The outside frame can be switched off** (TJX: "always keep as an option"). I had proposed the compact layout for that. Lead · Design turned it down, and rightly: a driver who takes the frame away wants the same display, not another one. So the display stands alone in its own polished rim, cut out of the frame's own picture. A fifth golden holds it.
- **Two things this moved elsewhere:** a menu test took this dash as its example of one without a housing, and the shared golden test learned to draw a dash with its housing off.
- **The recipe was run once more from the start** to prove itself: ring, G-meter and pendulum byte for byte, the frame within one level of 255.
