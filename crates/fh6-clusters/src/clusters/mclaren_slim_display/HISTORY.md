# MclarenSlimDisplay: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Added to the catalog and scaffolded
One of the 24 dashes added on 2026-11-28 after TJX asked for "some hypercars and supercars inspiration clusters" (CATALOG.md), inspired by the McLaren 765LT's display. The code re-cut scaffolded it as catalog row 70, Supercar (shelf 8), Modern Digital 2027 family, `inspired`, cockpit and hood, build #65 (commit `2d1f114a`).

### 2026-11-28 · Pre-build kit
The computed surfaces `antiglare_matte_grain` and `alcantara_black` reached `assets/clusters/mclaren_slim_display/prebuild/` (commits `f8f65dde`, `e59abb14`, `ecc75e5e`), made on the branch `claude/project-thread-ib67x9` (its merge commit `77339b13` is in `main`'s history).

### 2026-11-28 · Pre-research written
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md) (commit `d6da2e8a`): the 765LT and Senna have the Folding Driver Display; the slim strip is a second screen with a mode slot and shift lights; the `default` spring cannot carry a 600 ms fold (trapezoid motor profile instead); the true perspective fold with test values; three LIBRARY GAP lines.

### 2026-11-28 · Corrections swept into the brief
Commit `f21404ad` added the "Checked by pre-research" line to the brief and `spec.md`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md` (TJX, 2026-12-01, recorded in that thread: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"). Nothing local to copy: no local work for this dash was found on the PC. No thread, branch, pull request, board, bespoke asset, cloud spend or TJX verdict exists for this dash yet.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\mclaren_slim_display\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\mclaren_slim_display\research\references\`, and everything else to `D:\FH6\dashes\mclaren_slim_display\masters\google-drive\`. On Drive the folder held: `comfyui`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 · TJX's words on this dash
In Orchestrator · Supercar's chat TJX picked the "Real display + slim strip photo" direction: "Yes but as we know we make a big twist and customise them way better than original", then "Yes animation wild crazy unique". On the hood view (`LEAD-STATE.md`, 11:35): "i want both for mclaren, and the others no add more", so the hood shows the full display and the slim strip.

### 2026-12-15 and 12-16 · Board v3.3, plates v3.2, first build
Hood board v3.3 passed R0. Plates v3.2 (`33e18007`) passed Asset check and Lead · Design's stage 4. The first build of both views is `a9ff648f`: live limiter, fold, strobe and 13 unit tests; `dash_gates` 15 of 15. On 12-16 Orchestrator · Supercar ruled that the cockpit is v3.3 re-fit into 1440 x 560, board first.

### 2026-12-22 · Direction check on the first build: no-go on the look
The files are in `D:\FH6\dashes\mclaren_slim_display\review\direction_check_2026-12-21\`. The code structure stays. The look goes: board v3.3 came from a misreading of the photo ([RESEARCH.md](RESEARCH.md) 11.10), so its ring is about a third of the real size and has no numerals. It also predates the film bar of 12-21.

### 2026-12-22 · Board v4 drafted
The real 720S display as hardware, for cockpit, hood, folded hood and compact box, drawn on the CPU from the measurements (`D:\FH6\dashes\mclaren_slim_display\boards\v4\`). The direction question went to Lead · Design and Orchestrator · Supercar; Penpot follows their answer.

### 2026-12-22 · Direction yes for board v4, with changes
Orchestrator · Supercar (07:38 and 07:51 UTC) withdrew the ruling of 12-16: the cockpit is board v4, not v3.3 re-fit. Lead · Design (07:48 UTC): go with changes. The terms: the whole band is lit, 0.20 ahead of the needle and 0.45 behind it; at the shift the rim's end turns red, the band is full and the gear goes white while the lamp stays dark; on the limiter the lamp flashes and the band drops to about 60%; the white rim line comes back; the hood's strip is its only rev device, so the ring below it loses its needle and frames the gear; the left panel is a drift fan, not a G dish; boost and power stand where the car has them. Files: `boards\v4_review_orch-reviewers\FINDINGS.md` and `review\orch_direction_v4\NOTES.md` in the dash's folder on the FH6 drive. No plate renders before both have passed the Penpot page (R0).

### 2026-12-22 · Board v4.1 drawn
Cockpit, hood, slim and compact redrawn to those terms, with the fold as one mechanism: the head with the strip sinks while the glass tips away behind it, and the gear and the speed step into the strip as it makes room. New against v4: the car's own START/STOP tab closes the ring ([RESEARCH.md](RESEARCH.md) 11.11), and the left gauge shows torque on a car that has no boost (11.13).

### 2026-12-22 · Board v4.1 on the Penpot page, sent to R0
41 boards on page `07 · MclarenSlimDisplay` ([README.md](README.md)). Orchestrator · Scrim agreed the cockpit opening (x +/-710 from the envelope's centre) and corrected the size a fitted car gives the dash: 0.74 in the Alpine, 0.84 in the Subaru, 0.85 in the Skyline. So the live figures grew to a 24 px cap (boost and power 25), which is 17.8 px at 0.74, and the pedal bar and the tab text got brighter. Two faults found on the way and fixed: the torque figure of the default 911 GT3 stood 3 px from the limiter lamp, and an electric car had a red end on its scale although it has no shift point.

### 2026-12-22 · McLaren's film measured, R0 on v4.1, v4.2 begun
The film answers what the photos could not ([RESEARCH.md](RESEARCH.md) 11.14): the display tips towards the driver, the Track screen has a wide band and no ring, and the ring unrolls into that band. Board v4.1 had the first two wrong, so its hood, slim and fold boards are out of use. Orchestrator · Supercar's R0 (11:01 UTC, `review\R0_v4_1\R0.md`): cockpit and compact pass with five small points; hood, slim and fold wait for v4.2. The v4.2 drafts were begun the same morning and stopped at 11:15 UTC on the save-state order (weekly usage).

## 2026-12-22 – full set passed design review

The cockpit and compact passed at 11:55 UTC. The Track band, slim face, folding sequence and opening passed at 19:12. The revised scale and blade passed at 19:28 with one change at implementation, the red block must dim to the same 0.60 linear light as green and blue. New look checks start with the first render from code.

The coordinator cleared the visibility-only change for the shared recipe helpers (#102). Tools approved the optional carbon floats (#104) after measuring the original shared shader fingerprint f56a9099db9e3f45 for all existing variants. The five-name option list from #103 was retained on merge. The closed speed box of v3 is gone from the design, because the apparent box in photo 09 is the digit zero. In the full and folded views the screens select the speed and gear together at 60 degrees.

### 2026-12-22 · McLaren 4.2 geometry and readouts

The aperture and outside of the narrow cowl do not turn at the same rate. Matching equal arc lengths reversed 96 spans. Matching the curved shoulders removed all reversals. Tests check each corner of every band on both panels. Nine hardware tests and asset-forge Clippy passed before rendering. The previous generator remains in Git at 7528aae8.

The limiter now has one source of peak rpm. A tracking spring guides the pointer between samples. The three blocks hold at 60% and the lamp keeps the kit clock. The two panels share the same gauge readings. Power and pressure use hysteresis. Torque uses power divided by angular velocity until the current car has shown positive boost and the driver lifts. Drift ignores speeds below 10 mph. This was a code checkpoint before the plate review. The live picture, performance and closing reviews are still due.

Board #159 superseded the metal exception before the first render. Use the film at the actual size, with the standard 0.20 and 0.35 hardware limits. A separate close-up compares nine pairs of key size and exposure on the actual folded shoulder. No post-render exposure lift. The 0.75 maximum remains for the static print from the car.

### 2026-12-22 · Track the last sample of a sweep
29d2a2cb passed 519 cluster tests with one failure. At 60 Hz the rate reversed before the sample finished rising. The feed forward cancelled the last frame. Restricting the rate to the direction of travel passed all 22 local McLaren tests. The model still showed excess error with a 40 ms filtered rate. Readout now combines the current sample interval and the filtered rate only when they agree. Two tests cover a 1,100 to 8,100 rpm rise and fall at 14,000 rpm/s. Neither may overshoot or lag by 120 rpm or more. The motor test and artist checks on the finished panel remain separate.

### 2026-12-22 · Turn the front towards the driver
1fefef0e passed GitHub run 51161214767, including the readout tests. The new motor follows RESEARCH 11.14. A driver request takes 2.10 s with 315 ms ramps and no rebound. The welcome keeps 0.60 s. The new projection is under test beside the approved v4.2 sequence. Both faces share one joint and the strip owns gear and speed from 60 degrees. The film briefly shows two sets of numbers. We deliberately show them once. All 29 local tests passed. The drawing still awaits the v4.2 plates.

TJX at 20:08 UTC, reported by the project lead on the board in 171, "keep going, make them all look like the blender renders". The cover glass, reflection and shadow now count in the same comparison as the housing. For the next look, compare at 1:1 with the film first and then the photos.

### 2026-12-22 · Recess and cover

The first cockpit opening left just 5.8 px for 1877 HP. Moving the upper corner of the return, leaving the board fixed, takes the least clearance to 14 px across 11 frames. Track and the slim face clear 11 and 9 px on their own eight and six frames. The three panels now have separate black backings and coated glass. The ledge stays above the glass even at the tips. Eleven geometry and recipe tests pass. The black Alcantara passed tile-vet on both axes with 0.02 drift and the outer blocks correlate at 0.94 median with the base. These are source and fit checks. Film, plate and live checks remain open.

### 2026-12-22 · Put stationary parts behind the cover

The first layout put the channel and relief car in separate renders, so neither could shade the screen. Set the backing 14 px down for both dial layouts and seat the parts there. Keep the axle tab, ring and car below the pane. Only the two moving needles need independent light keys. The smaller opening has a 252 px ring 2 px below centre, a taller gear and no car. Its spear reaches inward to 0.56 R, the main one to 0.43 R. Both have the same 0.845 R shoulder and 0.985 R root. Five compact images join the first 25 in the fit check. The last live build still draws the earlier face.

### 2026-12-22 · First film light trials

Board 195 cleared the shared draft d3eadb37 for comparison. Keep both optional features in bpy.rs, floats and unseen. The six output scenes use the shared film rig at the centre of their camera frame. The study compares twill at 0.21, 0.29 and 0.37 paired with satin gunmetal at 0.24, 0.33 and 0.42. The lamp drive preserves its lit core while the enamel uses the same exposure as the dial. The full set must wait for PR 268 on main. The geometry tests and 33 dash tests passed before the rig change.

### 2026-12-22 · Sport, Track and slim light

The drawing commands for the dial, scales, lamps and side fields use the board dimensions. A wgpu NOOP device recorded their scene signatures in the unit tests. It checks which page carries gear and speed. The actual screen and its frame still need to be measured together. The older live picture remains in place until the housing review. Gear changes use an immediate whole glyph, as in the film. An extra entry animation would make the number change size at the handover.

54 tests passed, including pressure to torque selection, pedal reversals and precise stops at 60, 120 and 144 Hz. The kit already filters slip. Only its number uses a dead band. Each tyre has its own held number. The raw sample drives the warning at 100 °C and the coloured mark, even if the displayed number stays the same. The measured 2.10 s fold and the separate 0.60 s welcome remain in force. See masters/v42/mc-lcd8.log.

The desk supplied the film lettering in message 229. TJX asked for "Only the words the extracted in this font and color" and "At the same size a car logo or name would be shown". In the first Sport study the 1024 × 457 source occupies 127.72 × 57.00 in the original zone. See masters/v42/pearl/side.png. Keep the in-game logo driven by the car and the menu.

## LCD tests and first film light, 22 December 2026

Messages 258 and 263 supersede the earlier logo level. Only the source pearl lettering is used at 0.60 in the current proofs. The logo's lowest measured contrast in the four small studies is 4.5. The two dimmed-car tests agreed at every opaque pixel. The first red block sample included neighbouring lights. The folded brow and white scale also raised the dark reading under blur. Lead Design measured the block against black, passed it in 313 and requested the same red as Track in both views. Keep the blocks at 60% linear on the limiter.

Lead Design answered the fully lit red rail in 277. Keep the last number printed and light the sector only between shift and cut. At the far end of the line show the cut in the same white as the tick marks. The extension uses 0.375 of the resting red under all three Face light settings. Even a held peak from above a new limit ends at the cut. The stage tests pass at nine limiters and three shift settings. See HANDOVER for the complete list.

The 5eaaab9a light trial used the program of GitHub run 51170645712. The ring, coupe and rolled sill disappear at the first exposure. The edge of the reflecting card shows in the lower right pane. The six first views and nine shoulder finishes remain on the drive with their film sheets. A second studio trial investigates the source size, angle and exposure. These pictures are evidence of what needs to change.

Messages 306 and 313 approve the more legible small values at the original positions. Track uses Saira 700 for drift, power, boost and the 22 px best time. The Sport best time is 24 px. Both best times use white live figures. The long pedal outline shows only at rest, leaving a dark gap beside the active bar.

### 2026-12-23 · Carbon across the folded lower rail

Run 51200205929 passed on 4976623b, including the new red match. Photo 05 and the approved study both show the same woven finish above and below the slim display. The first shell had extended the upholstery over the lower face. It now stops at the underside. With the aperture and surface positions fixed, an independent check over 1,399 central sections found 20.81 to 23.27 px of visible twill and 3.09 to 3.46 px of suede below. The Rust test checks for at least one complete 19 px repeat. All twelve assembly tests passed locally. The nine initial roughness samples and the studio trial still refer to the old material assignment.

## Housing switch study, 23 December 2026

The layout helper correction passed GitHub run 51207262398. Message 361 confirmed the outer housing switch on every panel and through the fold. The four paired boards share 1,890,556 identical interior pixels. All eight Penpot exports matched the source colours. The folded brow study gave 2.9 above the red emitter with carbon and 3.6 with only the seat. Message 370 records this risk for the material check. The seat takes 14 stations from the original cross section and adds a vertical side at its outer land. The physical comparison remains open.

## Checking the edge of the back sheet, 23 December 2026

The seat in 254d5b39 matched at every station and all nine GitHub checks passed. The independently scaled polariser still showed outside that seat. Both layers now follow the local land. A new test checks the glass and backing polygons, including the straight spans between vertices. All 15 assembly checks and Clippy passed. The four housing pairs and their earlier sources went to the private Drive backup in message 394.

## Shift brightness and film comparisons, 23 December 2026

GitHub passed the revised seat in ac18fab0. Studio 1 softened the cover reflection but left the car and the lower trim too flat. The next study tests a lower key and two finishes. The approved pearl drive is 0.50 across all layouts.

The growing Sport sector and the first two strip emitters now use 55 percent light before shift. The steady limiter uses 60 percent of peak. The last build frame is held against the shift at 96 mph in adjacent58. All four pairs passed the area check. With the two red factory palettes the recorded commands matched the reference across three phases on Sport, Track and Folded. All 60 local tests and Clippy passed. The folded red contrast needs another check on the final plate.

## 23 December 2026, controls for the glass and the dimmed cockpit

The dark gap in the folded strip depends on both adjacent surfaces. In the test before the cue, the wide red zone read 1.9. Omitting the upper return gives 2.7 and omitting the white sweep gives 3.2. Lowering the emitter makes the measurement count the brighter white. The lamp stays in its approved position and uses the Track dye. Check the red against the black above and report the wider box separately in the first complete render.

Sport and compact were placed over both standard 73 percent cockpit photos with and without the surround. On those boards the gear and speed read 8.7 and 12.7 in Sport, 9.9 and 16.5 in compact. The current d92c29bb cover was checked independently in the McLaren cockpit. All 720 configurations preserved its layout, seat and over 90 percent geometric coverage at the measured dial edges. The far right edge of the Skyline warning box reaches 93.06 percent. Message 457 identifies the exact coordinates for Scrim. No change to shared code.

## 23 December 2026, car relief and dial light

The Sport board and photo 09 show an uninterrupted dark canopy. The earlier relief placed an enamel rectangle on top of it. The new mesh samples the finish at each face centre, carries the glass over the whole roof and incorporates the shoulders at the mirrors. The tyre centres are now at x 429.5 and 495.5, y −68.5 and 37.5. The old front pair sat 4.25 px above the live markers. The new tests check the four bounds, canopy coverage and clearance below the glass.

At 1 to 1 the old studio light gave a brightest to dimmest outer lip ratio of 4.84. Cut raised this to 11.94. A broader light on the roof lowered it to 6.55. Leaf reached 11.58 with the revised geometry. Look at studio5/film before choosing the remaining surfaces. Keep the assembled approval separate from these individual studies.

## 23 December 2026, light over the fold

The nose now turns continuously across the original outline. The Track cheek rolls around its long axis while both edges stay on the measured rails. The upper light at −49 degrees picks out the ridge in the nose and both turned lips. Moving every light by twelve degrees each way kept the full and compact dial over seven to one across the measured sectors in all six proofs. Both wide panels use softer light and the same twill. The folded strip gets a longer reflection along its top edge.

The test compares the lamps of every dressed and bare pair. It also checks the key power and distance, the overhead angle, and the travel of all three keys. The two pointers retain their eight original lighting angles. Daylight proofs alone preview a lift of 1.5 stops. These settings still need the final hardware checks.

## 23 December 2026, carbon reflection

Nine roughness trials left a hard rectangle in the clear coat. The procedural weave controls the finish of the fibres under that coat. A graded studio window now supplies the reflection itself. Four lights taper into a continuous room with a dark floor and no longitude seam. Both folded seats share the window at every angle. It stays out of the three other openings and both pointers.

The 40 sample checks at the three light positions stayed inside the normal limits on both folded faces. A separate check of the red bed against the glass directly above it at native size found a minimum of 3.89 to 1. It keeps the approved colour. The sixteen live needle checks passed separately.

## 23 December 2026, Sport car at 5K

The original four Blender files and twelve renders from 1544b499 are archived on Drive. At 5,760 px the glass followed whole faces. A first pass cut only the glass. The intake ellipses and lamp ends still stepped. The second pass splits the shell at each material change, including the four vents and the thin bonnet ribs. A test at the lamp tip found one face with four crossings. Its centre now decides the diagonal. The cut keeps the exterior outline, front and rear axle positions and material values.

The controls are review/codex-5k-20261223/edge383.png and detail397.png. The companion logs in optical390/evaluation cover both Sport seats. The six daytime images passed at display size. The archive in masters/blender-5k remains the original geometry. No substitution in the live set.

## 28 December 2026, lower edge of the test projection

The shadow used to switch on at the first nonzero angle and off when the strip took the readings. At y = 198.5 that changed opacity by 0.975 at a single step. The new test failed on the original calculation at 0.01°. Shading now follows the projected overhang, which peaks at 24.91 px. The hard stop, 60° transfer and motor times stay in place.

The v4.2 review and `work/post_r0.py` establish the 20 px fade at 24°. The earlier 42B pictures still show the lower edge on both sides of the transfer. They cannot settle the new motion. This is a test proposal only. Asset check and the Stage 4 design review remain open.
