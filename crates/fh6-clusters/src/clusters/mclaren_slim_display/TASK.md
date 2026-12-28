# MclarenSlimDisplay: task

## Now

- 28 December. The test projection now shades the bottom of the glass by its overlap with the slot. The 24° board keeps its full 20 px fade. Passing 60° changes which face carries speed and gear without switching the shadow. `mod.rs` still limits the projection to tests. The live display and hardware keys are unchanged.

- 23 December. The menu dyno now shows the selected Full or Slim position even before the first drive. The app and preview host label simulated data separately. The packet's race flag and the first-drive welcome stay independent of the menu. The Full preview and thumbnail show the body and speed. In a 3840 × 2160 comparison the explicitly selected Slim preview had no pixels over ΔE 3 against the previous strip.
- All 62 McLaren tests, 19 shared dash gates and cluster Clippy passed locally. The two new tests cover a preview before the first race, the welcome after it and Slim while the real hinge is in motion. This change does not adopt the new hardware renders or settle their pending asset review.

- 23 December, 10:46 UTC. The 1544b499 archive preserves all twelve 16-bit high resolution images and four editable Blender files. All four reopened with three scenes, a packed centre image and their complete shift board. The Sport relief showed a stepped windscreen and intakes.
- All 23 recipe tests and Clippy passed for the new cut profiles. The 26,962 faces have consistent winding. All six replacement images passed local preflight with zero flat blocks, peak 0.338 and p95 at most 0.040. The lowest of their 18 ring ratios was 8.07. At display size no alpha sample changed. The greatest difference in linear luminance beyond the car box was under 0.0036. The other 34 keys stay as measured in full127. See review/codex-5k-20261223/optical390 and detail397.png.

- 23 December, 06:39 UTC. GitHub 51257667236 passed all nine checks on 1544b499. All 40 masters are 16-bit at 2x. The three Track keys matched track118 and the other 37 matched full111. The 24 stills passed preflight, with max 0.338 and p95 at most 0.061. Each of 36 ring light ratios was at least 8.07. The 16 moving pointers passed the separate live gate. Asset check has the full127/PLATE-REVIEW-20261223.md packet. The kit shadow still needs checking with the pointer in the live build. Keep the new keys separate from the current ledger and live assets.
- The final panel heights at half coverage are 398 px on Track and 143 px on the strip, equal to the projection constants. The additional projection check in full127/motion158 ran the current fold and projection sources across 13 refresh rates. All 5,667 samples held the seam. In 39 passes the reading changed faces once each time. At 60 Hz the strip took over on frame 81 of 126. The 0.60 s welcome stopped after 36 intervals.

- 23 December, 05:35 UTC. All nine checks passed on 6f72675a, GitHub 51253562780. The release produced 24 daylight keys and 16 unchanged pointer files. Its 40 masters matched baseline104. The live gate passed all pointers and the minimum red reading across 48 checks was 3.90 to 1. Preflight flagged only the lower Track cheeks, 12, 11 and 15 flat blocks. The original fabric remained after the texture scale trials. The roll now continues down the lower sides, tapering out before the hinges. All 22 recipe tests and Clippy passed. A local 320 sample rerender of Track passed the static checks on all three keys, 3, 0 and 3 flat blocks. See masters/v42/full111, return116 and track118. The 19 legacy assets and the original ledger stay in place until hardware review.

- 23 December, 05:08 UTC. All nine GitHub checks passed on a49566f4 (run 51249183751). The production recipe at 320 samples made 40 unboosted 16-bit keys. All eight static hardware sets cleared the film limits and reported room for +1.5 EV across each set of three keys. Both moving needles passed at their native light. Keep all 16 pointer keys unchanged. See masters/v42/baseline104 for the results and checksums. Apply the measured gain at export only. No live integration until review.

- 23 December, 04:41 UTC. PR 268 is on main at b8fcd1c7 and included here. On 19f67d5d GitHub 51244305824 passed. In masters/v42/build89 all 17 normal and two live study images passed the updated gates. The folded lighting map matches the approved study. The sixteen red patch comparisons in build89 were at least 3.91 to 1. The earlier studio19 minimum was 3.89 across 24 comparisons.
- 23 December. The d92c29bb cover is on this branch. See fit60 for the two cockpit photo pairs and measured/measure.csv for the separate check of the shared cover. The actual measured cover belongs to the cockpit. Track and the folded screen are hood layouts. The latter leaves dial ends visible when deliberately laid on the older cockpit photos. Keep its black backing with the outer housing off.
- GitHub runs 51217267231 on ac18fab0 and 51221421159 on ef49fbd6 passed all nine checks. The LCD reserves peak brightness for the shift. All 60 local tests and Clippy passed, including two red factory palettes with three phases on each of the three current screens. The paired design boards pass RL12 in all four views. Check the folded red patch again through the production glass. Keep the approved colour and position. See rail59 for the effect of the two neighbouring surfaces.
- GitHub run 51240115863 passed all nine checks on fd937967. The eight seats and both pointers are in masters/v42/build81. Both pointers passed every live key in studio15. The first three strong clear coat trials in studio14 failed. A graded studio window now follows the twill, isolated to cowl and cowl_rim. See studio19/film/paired-1x.png and studio19/red.json. All six 40 sample trials passed the normal gate. The lowest local contrast against the row above the red bed was 3.89 to 1 in 24 comparisons. This uses the earlier board light and new unlit glass at matching positions. Repeat the contrast check in the assembled display. Locally 21 hardware tests and Clippy passed.
- GitHub run 51234542833 on 682c9db1 passed all nine checks. The revised Track shoulder rolls into the sill and the rounded 720S nose keeps its original silhouette. Each face has a calibrated room and the same room with the housing off. See masters/v42/studio12/film/paired-1x.png and studio13/film/fold-1x.png. At a 12 degree swing the worst of 18 ten-degree sector ratios was 7.17 on the full rim and 7.60 on the compact. These are 40 sample studies. All 19 local hardware tests and Clippy passed. Only the daylight proofs use the extra 1.5 stops. The spear and short pointer keep eight keys at the original exposure.
- GitHub run 51229424825 passed all nine checks on 36d91131. The latest car relief has one uninterrupted canopy, two mirror shoulders and four wheel centres aligned with the LCD. All 17 local hardware tests and Clippy passed. See masters/v42/studio5/film for the 1 to 1 comparison with the board and photos. Leaf restored the outer lip ratio to 11.58 and Silk removed the hard patch on the folded cowl. The Track cheeks and reflected nose light needed another pass. These are lighting studies. No production plate has passed. Message 406 settles the pearl drive at 0.50. Message 420 retains the approved lettering.

- 23 December, 01:16 UTC. The 254d5b39 housing set passed all nine jobs in GitHub run 51213585061. A subsequent outline check found a backing overhang on all four bare seats. Each layer now follows the lip. The exact geometry test passed at 4,096 sections per panel with the other 14 assembly checks and Clippy. See masters/v42/seat_check/fit.png and seat-clearance.json. Use this new outline on the first studio rerender.

- 23 December, 00:57 UTC. All 14 assembly tests and the asset-forge Clippy check passed. The dressed and bare mesh share 229,376 identical seat positions. The 176-file housing archive under masters/design passed readback. Message 361 covers the shared switch when the mounted code is wired.

- 23 December, 00:49 UTC. GitHub run 51207262398 passed on 6502db09. This recipe adds four rim-only sets on the same glass and backing. Keep the 5eaaab9a studio pictures for lighting only. Compare the new shell, both switch positions and the changed folded sill on the same rig. No final render before the shared film work reaches main.
- See boards/v4_2_codex/seating361C for the switch study. All 1,890,556 interior pixels agreed across the four pairs. The separate Penpot exports matched the source RGB exactly. The narrow red test is still marginal on the carbon brow. See carbon/sweep.csv and message 370 before deciding on roughness.

- 23 December, 00:20 UTC. The test host now asks the shared placement helper for its layout. This was the only failing target on 07aed903. Message 361 confirms the outer frame switch. Keep the screen at its original position and scale in both modes, including during the fold. Keep the dark bevel, the glass and the dial rim. Compare both modes at full size with the next material proof.

- 23 December, 00:01 UTC. All 58 LCD tests passed, then all nine GitHub jobs on 4976623b (run 51200205929). Main has moved since then. The first shell lost carbon under the opening, where the entire lower rail had been assigned suede. Photo 05 and the approved v4.2 drawing show a woven face. Now the rail carries a complete four-tow repeat with the suede tucked under the roll. All twelve assembly tests pass. See masters/v42/film-5eaaab9a/fold-material-focus.png.
- Studio 1 uses the first shell to isolate the light. Recheck the newly woven sill on the corrected geometry. Nothing from the studio study is runtime art.

- 23:32 UTC. The first 40 sample run on 5eaaab9a produced six parts and nine finish tests. The housings fail the film comparison at 1:1. The lid's lower right reflects a sharp corner and the metal and model car are too dark. All 15 first sheets and their release fingerprint are under masters/v42/film-5eaaab9a. The white lacquer and edge are separate from the unlit housings.
- See HANDOVER.md for the RL1 to RL22 evidence, the earlier folded drafts at 1.00, the four layout checks at 0.74 and the original wide red probe and the ruling on its placement. The approval in message 277 is implemented in the LCD tests. The scale beyond the cut uses stationary print and the cut is marked in white. All 57 tests passed on this revision. The subsequent small type changes are in the same test path under messages 306 and 313. Keep Track red on the folded strip.
- Materials and kit work remain separate. A look test cannot go into the live kit. Pass the actual plates with the film, the real-car photos, asset review and Lead Design first.

- 2026-12-22, 19:28 UTC. Lead Design passed the Track page, slim display, opening and fold in v4.2. The revised strip has a continuous 9 px sweep to the blade. Use 60% linear light for **all three** blocks during the hold. Check the red block on the first render. The follow-up board under revision60 measures 0.602, 0.601 and 0.602. The printed white copied from the car is capped at 0.75 with Face light. The fan stays at 0.20. Only the 26 px warm-white lamp flashes.
- Source of truth after R0 is the post_r0 sheet under boards/v4_2_codex/review and the two findings there and under review/R0_v4_1_review_orch-reviewers. The main merge at c85185e2 includes the fixed tile path, batch Blender, and five optional features in the scene builder. See the shared approvals in HISTORY.md.

- 2026-12-22. Cockpit and compact passed R0 with Supercar at 11:01 and Lead Design at 11:55. See D:\FH6\dashes\mclaren_slim_display\review\R0_v4_1_review_orch-reviewers\FINDINGS.md. The five minor terms apply without resubmission. Preserve the 12 px needle clearance, 16.5 px labels, TRIP, fixed orange and 24 px figures down to 0.74 scale.
- Board v4.2 is in boards\v4_2_codex. The first 32 boards are on Penpot page 07 with exports under penpot\export. The one-piece fold carries gear and speed on the main face through 59 degrees and on the strip from 60. Check review\handoff.png. The film comparison is review\film.png.
- First blind storyboard reading recovered gear, speed and shift state on all eight frames, rev band on five. The reader could not name the make. The follow-up in work\candidate.py enlarges the pointer, makes the blocks nearly contiguous, moves speed and HP inward and quiets the folded cowl. See review\feedback.png and review\candidate2.log. This is still a board. The live motion read and final gates remain open.
- Use the later hood ruling in AGENTS.md. In code preserve the per-car boost latch, change to or from torque only at closed throttle and reset on car change. Register the measured cockpit opening with the scrim owner, minimum 0.74, compact for smaller openings. Use y 1540 to 1940 for the hood. Check the old 30 Hz flicker in both needle and digits.

- Board #159 applies the film comparison at 1:1, before all other checks. No higher hardware cap for a recreation. The five new hardware scenes live in the McLaren recipe. Nine geometry and material tests passed, as did Clippy on asset-forge. The corrected cowl is in masters/v42/cowl-check.png. The checked tile and plate proofs are still due.
- Readout logic now follows one peak for the pointer and all three shift blocks. Pressure latches on a positive reading and only replaces torque with the pedal shut. The display in this checkpoint is still the old layout while the hardware is in review. Recheck the final appearance on the new plates.
- Board #152 permits the McLaren name in both lists in common/face_light.rs. Board #153 asks for a cased row in binnacle.rs in the same commit as the first verified goldens. Measure the lit bounds and prove 0.74 before adding it.

- The sweep at 29d2a2cb missed the top by a frame in the 60 Hz reversal test. The new readout blends the observed interval and the kit estimate when they agree. Test both the raw reversal and the 40 ms filtered signal against 120 rpm at 60, 120 and 144 Hz. See masters/v42/sweep-40ms.png for the model.

- Readout 1fefef0e passed GitHub run 51161214767. The two-face geometry and revised motor pass all 29 local dash tests. A first start takes 0.60 s. A driver request takes 2.10 s from end to end. The projection tests use 901 angles. Wire the new geometry into the drawing when the actual surfaces are ready.
- Message 171 extends the film requirement to every screen. Model the cover with the frame and capture its projected shadow in the look check. See masters/v42/fold-handoff.png for the six approved design frames. The design moves both main readings at 60 degrees.

- The 4096 px black nap and 1024 px base passed tile-vet, preflight and the 12-block test. See masters/v42/McLaren-tiles.txt and McLaren_a12.png. Keep the two source files together. External Asset check will see them with the render.
- The three frames each seat a 3.5 px coated cover over the black matrix. The revised corner gives 14 px minimum on 11 cockpit boards. Track has 11 px on eight states and the strip 9 px on six. See masters/v42/clearance.txt, power-clearance.png and fitpanes2.log. All 11 recipe tests pass. Recheck on the rendered keys and after fitting to the car.

- The two compact and full dials now sit behind the cover. Each has its own seated axle tab and pointer. The full one shares its light with the car. The five compact board images clear the inner edge by 7 px. See masters/v42/compact-clearance.txt and needle-fit.png. The last GitHub pass at c1336575 predates the glass. Run the assembly tests again on the new head.

- All 11 assembly tests pass, including the cabin air gap, the compact and both needles. All 33 movement, calibration and readout tests pass. At 0, 90, 200, 330 and 450 ms, the model is within 0.225 px of the printed arc on median. See masters/v42/rail-fit.log and mc-calibrate1.log. Integrate the new calibration with the live face after the material review.
- Board 195 cleared d3eadb37 for light trials in the draft. PR 268 must reach main before the production run. The six proofs use the same Rig::film and the same virtual eye offset. The nine shoulder crops isolate the roughness of the twill and satin land under fixed lighting.

- 22:24 UTC. The lamp and scale, type placement, both side gauges, fan and tyre lights now have 54 passing dash tests. The NOOP device records the three pages and checks the handover. There is no new live screenshot at this step. `dial.rs`, `lcd.rs`, `gauges.rs`, `instruments.rs`, `projection.rs` and `rev_scale.rs` stay test-only until the plates pass stage 4. See masters/v42/mc-lcd8.log and pearl/side.png.
- Message 229 supplied the pearl TJX dial logo. Review it in each zone, without a second line or tint. The shared code comes from main. Test the bevel over the dimmed Alpine and Subaru with the vehicle-specific cover in place.

## Next action

Verify the new Sport keys against the release build on the same commit. Send the six corrected plates with the other 34 originals to Asset check. Follow with the Lead Design Stage 4 check on the same physical sources. Hold the live integration until both reviews pass. The code review must check the pointer shadow and the lower fold clipping at every rate.

For the Sport comparison use the six corrected `binnacle` and `binnacle_rim` keys (k0 to k2) from the 85b6cc71 release with its master and key checksums. Keep the earlier six as controls. At the later live check, follow both trims through the start of travel, 19–24°, the edge clearing the slot near 40°, 48° and 59–60° in both directions. Include a mid-turn reversal and the welcome. Watch the moving rim and its final faint row separately from the mask at a fixed screen row.

## Left, in order

### 1. Board v4.1, everything in one R0
Lane: Penpot, a review
One request holds the hood and the cockpit at idle, cruise, shift and limiter; the folded state; the fold's key frames, with gear and speed on exactly one face in each; free roam with no lap and no tyre values, never dashes; a car with boost and one without; the compact layout of 1200 x 540; and the review badge, readable at 1:1, in every frame. Beside it: photo 05, photo 09, a film still and crops of the drawn hardware at one scale. The same request asks the rulings under "Open questions", so that nobody has to ask twice. Not on the sheet of 09:48: free roam, a car without boost, the three blocks beside the swelling band, the name TJX.
Done when: every zone passes its glance line (gear 7:1, live 4.5:1, printed 2.5:1), a blind read names build-up, shift and limiter, the strobe box is at most 42 px, and orch-supercar and then Lead · Design say yes.
- Done: yes, v4.1 and v4.2, 2026-12-22.

### 2. Plates v4, one batch
Lane: the 3070, a review
The Alcantara from ComfyUI first, then one Blender scene with every row of the plan in [SKILLS.md](SKILLS.md). Look at the ring, the pointer and the brow at 1:1 before the rest is rendered at full samples.
Done when: a sheet of film still, photo and plate shows no part that reads flatter, one Asset check row passes every file on every light key, and Lead · Design passes the look.
- Done: no

### 3. Code v4
Lane: a build slot, the 3070
New geometry and plates; the folded state; the fold's free edge narrower than its hinge; pointer, strip cursor and digits steady on the limiter; the cockpit's own layout in place of the hood's at 0.82; the hood's envelope from y 1540, not 1560; the limiter's hold from the kit (PR 183); one row for this dash in `crates/fh6-clusters/src/binnacle.rs` with the outline of the 720S screen (PR 130; orch-scrim, 2026-12-22 08:59). Each row marked "proposal" in the motion plan is built, or refused with a reason in `HISTORY.md`.
Done when: the render matches v4 at 1:1 in both views and folded, and the dash's tests and `dash_gates` pass on the head.
- Done: no

### 4. Time the fold
The film runs at 25 fps. It starts moving at 13.45 to 13.55 s and stops at 15.55 s. RESEARCH 11.14 and the motor tests cover the measured 2.10 s travel. Only the welcome uses our 0.60 s choice.
- Done: yes

### 5. Verify
Lane: a build slot, the 3070, GitHub goldens
Done when: the flash audit passes on at least 60 limiter frames with at most three flashes in any second and names no 30 Hz part, every still part stays at the level that R0 passed, the pointer shows no double image between two keys, the blind read is 8 of 8, the live bench is inside the budget, and the new goldens pass on GitHub on the same head.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-supercar has run the six-lead panel, each confirmed finding is fixed, and `MERGED MclarenSlimDisplay` is posted.
- Done: no

## Work during the plate review

The measurements, Senna handbook findings, fold direction and RL record are now in RESEARCH and HANDOVER. Retest the projection and readings after every fit change. Keep each print and light layer detached from the moving hardware until the approval of the plates.

## Questions recorded before the 11:55 ruling

Lead · Design and orch-supercar answered the questions of 07:30 UTC between 07:38 and 07:51 UTC on 2026-12-22. The questions below record the earlier alternatives. Follow the v4.1 findings and the v4.2 hood ruling above.

- **Shift device (Lead · Design):** the car's green, red and blue blocks, or the band that swells to one lamp? The golden rule takes the device from the reference. Green at 0.85, red at 0.93 and blue at the shift point keep live red to stage 3 (RL18). Pure blue carries a tenth of green's light, so it has to be lightened until the shift frame is the brightest (RL11).
- **Pointer in white lacquer (Lead · Design):** the car's is white at every angle; the chrome one passed on 2026-12-16.
- **Alcantara hood in the cockpit (orch-scrim):** the opening is settled: ±710 from the centre, top -315 and bottom +222 from the anchor, in a carbon case with this dash's own outline (08:59 UTC). Does the car's Alcantara hood go into that case? Inside our frame it would cut the ring from 250 to 203.
- **Free roam (orch-supercar):** what stands in for the lap and the tyres before their first value.
