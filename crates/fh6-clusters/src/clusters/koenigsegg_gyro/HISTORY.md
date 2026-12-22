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
