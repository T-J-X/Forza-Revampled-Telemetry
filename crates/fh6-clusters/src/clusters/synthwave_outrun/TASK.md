# SynthwaveOutrun: task

## Now

- 28 December. R4 remains a test drawing. Check the two full views at idle, held shift and limiter when an explicit race-off packet reaches the dash. Compare the return to idle before the first scheduled row with an uninterrupted drive. Keep the R3 painter in use. Hardware request 738 and Lead Design stage 4 still gate the plates.
- 23 December at 09:39 UTC. One hardware request on the shared board, 738, covers all six R4g sets at 2947587c. Run 51295139536 passed all nine jobs. The 38 runtime pictures and generated ledger remain outside the commit pending clearance. See masters/v42/full294/PLATE-REVIEW-20261223.md.
- The faintest edge contrast is 7.17 to 1 on the hood and the brightest opaque pixel is 0.191442. The 594 interpolated positions each have one highlight. In 90 staged pictures the brightest steady point outside the readout boxes is 0.18567.

### Earlier rounds

- 23 December. The full273 build at a9b6f103 completed both versions of the cockpit and hood. The last compact light had more than 8 percent of its lit surface in long flat strips, so production stopped and no set was filed. See full273/all.log. The before289 snapshot contains a mixture of old and new files. Never use it for a release.
- The compact moulding has a separate studio. Trials 288 and 290 varied only the strip angles. At 320 samples the wide rig in trial291 returned 2 percent flat area on all three keys and at least 10.19 to 1 on the edges. The south rig reached 11 percent on the second key. The wider arrangement was used in full294. The major and minor radii, window, reflectivity, power and orbit remain unchanged.

- On 23 December the exposure change alone at 6a26dfe4 failed four daylight checks. Production at full256 used the same 24 raw Blender passes as full228. The highest 32 px p95 dropped to 0.1954, but the inner wall lost shading in the cockpit and compact views. Keep both sets for comparison.
- Trials 259 to 266 isolated the key light on the smooth ABS wall. Lowering lamp power lost the required rim contrast. Keep the studio unchanged and use the gloss setting in trial266. At 48 samples the lowest measured edge ratio in the three front views was 7.48. The new test covers the daylight and lamp materials in all six sets. All 22 recipe tests and Clippy passed locally. Full273 tested the extra directions.

- 23 December, 08:22 UTC. The six sets from d660d3ec passed the complete-plate check and all 36 edge profiles. Corner checks then found a small bright patch at the lower left of the cockpit and hood. Its 32 px sample reached 0.305 at p95. The 100 × 80 check reached 0.098. The recipe keeps the capture and the film knee, with a softer response above it. Verify the new finish before requesting Asset check. The old and new light studies stay separate.
- In `masters/v42/full228`, the wall proof corrects the ends of 596 reflected lines using the Blender shape. See `returns.png`, `verified244.log`, `static247.txt` and `highlights.json`. All six 15-state groups passed the overall stationary-light check. Inspect isolated strokes against the live series. No plate is connected to the running dash.

- 23 December, 07:41 UTC. Production set 65ea84d4 passed 18 daylight checks and 594 reflection samples. The new measurement follows the true opening and fascia in ten-degree sectors. Two hood positions fell below 7 on the roll and some seats read below 4. With the side strips balanced and a slight reflection on the black seat, the 320-sample s208 studies clear 7 in all 36 edge readings. The lowest ratio is 7.24 on the hood. The single window travels 18.12–23.07 px without reversal in 594 samples. See masters/v42/trial219 and the six s208 folders. All 20 recipe tests and Clippy passed after the shared merge c1d50db8. These are light studies. The next production render also needs the revised wall response to each of the three light groups. No new hardware has been linked into the dash.

- 23 December, 06:53 UTC. The first production run revealed a second reflection on the bare glass. A narrower fill now rakes across the tube. The hood and compact slits keep the cockpit window's radiance within 2%. In the four studies in masters/v42/exact155/stability166.json, the one reflection travelled 19.0 to 23.05 px over 33 positions at each of three thresholds. All 19 recipe tests and Clippy pass. Verify this light on all six production sets at 320 samples before review.

- 23 December, 05:53 UTC. The clean branch passed all nine checks at b29b2517. At 320 samples the visor cleared all three positions but the cabinet and compact return had long even faces. In the new scene the lip has a 12-section roll. A smaller studio window stays inside the cap. Four strips sit closer to the compact tube, which covers less of the same sphere. The master stays at capture exposure. The daylight keys receive +1.2 EV before the film curve. The three separate lamp maps stay at 0 EV. All 19 recipe tests and Clippy passed. Local checks in masters/v42/exact130 recorded 7% on each compact position after 13%, 14% and 13%. The cockpit centre study gave 3%. The production check still needs all six sets at 320 samples. Keep the legacy runtime assets until an independent review.
- 23 December, 04:41 UTC. PR 268 is on main at b8fcd1c7. The previous branch passed GitHub run 51244818284 at c135c7ae. See masters/v42/studio10/film for the three daylight keys on each of the six cabinets and rims. Across 594 checks at three thresholds the reflection stayed single and travelled in one direction, from 19.35 to 23.19 pixels. This remains a study until the full production set passes.
- 23 December 2026. R0 passed for R4g cockpit and hood and R4i compact. See the board messages 217, 276, 295 and 298. Full layouts keep their 8 px limiter horizon. Compact alone uses 14 px at 0.85. Compact code follows the merge. One return per road crossing and two fixed warning bands remain required.
- The first Blender study of d081cebe and all nine corners failed the film comparison. The full cabinet median was 0.003 and p95 was 0.009. The left inner wall was at 0.0009. Reflections hid the shape. Keep those originals in masters/v42/film-d081cebe. All lighting trials in studio1 use the old cabinet for comparison. No hardware has passed. The current recipe keeps both closed caps inside the rolled seat, exports full and bare versions at the same framing, and separates the three sources of spill. Both 4096 px stock materials and their vet records remain in masters/r4f.
- GitHub run 51229770705 passed all nine checks on dd4f87ff. The road samples through the centre of each band. See road4r for the taper question in message 463. The approved lettering and the single return at each crossing still stand.
- Frost has polished glass outside, a scattering surface inside and filtered 16-bit detail from both stock materials. See masters/v42/studio9/film/travel-1x.png and stability71.json. The standard turn dropped the window behind the rim. With a turn of 1.25 degrees each way and a lower window on the hood, 33 linear blends per layout show a single reflection moving 21 to 22 px at native size. The two other detection thresholds agree to 0.1 px. All 16 hardware tests and Clippy passed. The small lamp proofs now share the production coverage calculation.
- GitHub run 51236291344 passed all nine checks on 443d58b1. Its first lamp study failed visually. See masters/v42/build73/film/fields-1x.png and spill.json. All 18 maps showed the calibration lamps reflected back from the glass. Only the moulding now faces the camera in the lamp pass. The glass and deposit still shade it. The render checks the whole curved opening with a two-pixel allowance for filtering. All 18 hardware tests and Clippy passed.
- GitHub run 51237633820 passed all nine checks on 4fdf2836. The aperture is clean on both seats in all three layouts. See masters/v42/build75/film/before-after.png, spill.json and daylight/align-1x.png. That study exposed fixed horizontal lines from the road calibration in the cheek returns. These have been removed. Only the 4 px horizon ends remain, with the right side at 40% after the speed key at x 630, 636 or 488. The moving grid still needs one live reflection at each Contact. All 18 hardware tests and Clippy passed again.
- GitHub run 51239519233 passed all nine checks on a032a072. See masters/v42/build78/film/sides-1x.png, horizon.json and spill.json. The six full side peaks now land on the horizon. Below it 712 rows previously passed 0.002 and now none do. The aperture is clear in all 18 maps. The bare rim light stays below the film tool threshold. Native fallback pairs are labelled low. No static lamp covers a moving road contact.
- See boards/r4_codex/road4s/cadence.png and cadence.csv. On a 60 m/s straight, intervals alternating between 30 and 60 fps switched the R4 cross lines between the mean and full contrast 29 times in 30 frames. The revised sampling holds the mean, then restores full contrast in 0.20 s after regular frames resume. 600 measured samples cover both screens and reverse. All 65 local dash tests and Clippy passed. Keep the timing state and zero-time reset with the road when removing its test guard after stage 4.
- Daylight studies show the equivalent of 1.5 stops above the standard master. After PR 268 reaches main, verify the release and apply `Ship::gain(1.5)` to the daylight plates if the reported headroom allows it. Keep the lamp maps separate. Send the complete set together for film, Asset check and Lead Design under message 171. No hardware has passed.
- On the current screen, Face light now controls the fixed speed unit. Changing car resets the motion and the height trail. The trail samples every 5 m from speed even when the distance packet is stuck. See road4q for the crest, both apertures and the change of car. The ODO uses positive packet distance, then the receive thread's trip for this car.
- The 62 local dash tests and Clippy passed. The R4 picture is still under test. The last step before shift and the shift itself are at the same speed and gear in check4n. The narrowest fit changed 9,040 pixels with 4,000 required. All 96 readout checks passed. The lens4M studies cover the moving road and the edge of the cover. R4L records six Penpot exports of the housing pairs and R4K has the 240 readout boxes. The historical timings in HANDOVER.md need a new bench.
- The approved shift is brighter than the held disc. Keep the slat ends readable in white, green and red independently of the brand. Face light on source 15 lettering is settled in messages 332 and 360. Keep the original pearl with one 0.47 factor, per messages 406 and 440. Once PR 281 lands, apply it only in this dash. PR 277 owns Saira 800 and the common reader. Use type420/weight-1x.png with the next design request.
- Active branch claude/dash-synthwave-outrun-r4 starts at b8fcd1c7. All 27 Synthwave paths were transferred from c135c7ae, including only this dash’s own rows in face light, housing and telemetry. The old Retro batch 10b28616 is absent as required by board 143. PR 157 is an archive. Its history is unsafe to merge. Boards and references stay in boards/r4_codex.

## Next action

Check the hardware response to 738 and ask for stage 4 on these same files. While the independent decision is open, preserve the masters and verify the 5K capture separately. Use the hardware in code only after both decisions. Keep the eight changed goldens of the old housing out of this branch.

## Left, in order

### 1. R4g cockpit and hood
See proof4g, ref4g and penpot4g. The earlier cold read got gear and speed on eight of eight. Repeat on motion with the lit and dark warning. The R4i warning and mirror studies accompany the compact packet.

Lead Design passed both layouts with the two follow-up points in message 217.
- Done: yes

### 2. All plates from one scene, in one Asset check request
Lane: the 3070, a review
The phosphor grain and ABS stipple are in masters/r4f. The new scene and exposed seats are in the full294 report. The old recess had looked like generic plastic.
Done when: Asset check has passed every master from one request with FG1 to FG12 answered, and Lead · Design has said yes to the plates at 1:1 beside references 01 and 16 and the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\`.
- Done: no

### 3. One code pass, one render
Lane: a build slot, the 3070
Board R4, the plates, one mask for the bright and one for the dim layer, shared cross lines, the gear without its repaint, the light on the shroud. Then one `preview-export` run that answers everything: both views, the held shift, the held limiter, a low-rev and a high-rev car, parked and dimmed.
Done when: the render matches board R4; every state is under 0.5 ms; `stretch` is black outside the housing; a blind reader gets gear, speed and rev zone in 8 of 8 frames (the rev zone was 3 of 8 on the first build) and calls it a picture tube; orch-retro has said yes to the look.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the limiter hold passes the flash audit over a full second, the live bench is inside the budget and explains the 4.6 ms sequence p99 of fix1, `dash_gates` is green, and the GitHub goldens match on this commit.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
`sci-fi.md` still lists this dash as a VFD and keeps magenta for shift and limiter, while the sun's base is magenta.
Done when: every closing line is answered, the family page describes the picture tube and the sun's colour role, orch-retro has passed its gate and run the six-lead panel, each confirmed finding is fixed, and `MERGED SynthwaveOutrun` is posted.
- Done: no

### 6. Compact layout after merge
The compact group passed in message 276 after the GT-R and Subaru checks. Implement the approved line width and light after the merge. Repeat both cars with the final glass.

## While you wait

- The tests for the two scan weights and each slat run in scene::raster. Carry the geometry into the pre-integration paint tests. Wire the case only after stage 4.
- Two masks beside photo 06 passed the PNG check. Confirm the beam profile on the actual text when integrated.
- The geometry tests cover the cap, both closed layers, the three frames and the three channels of spill. Inspect the rendered returns against 01.
- Lay out the FG1 sheet: reference 01's tube, reference 16's recess, a film still, and a free place for our crop.

## Questions answered on 2026-12-22, see Now

| Question | Who answers | Since |
|---|---|---|
| May the picture shrink from 1400 x 520 to about 1328 x 493 with a bowed edge, to make room for a shroud that mirrors it? | Lead · Design | 2026-12-22, approved for board R4 |
| The sun's base is magenta, which `sci-fi.md` keeps for shift and limiter. Does this dash get a colour role of its own there? | Lead · Design | 2026-12-22, approved for board R4 |
