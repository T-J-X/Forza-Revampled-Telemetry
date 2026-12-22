# MclarenSlimDisplay: task

## Now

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

## Next action

Run `--only look` from the exact checked build. Put the rest keys beside the film before measuring the aperture, shadow, ring, tips, car and plane of the glass. Compare the numbered shoulder tests to photo 05.

## Left, in order

### 1. Board v4.1, everything in one R0
Lane: Penpot, a review
One request holds the hood and the cockpit at idle, cruise, shift and limiter; the folded state; the fold's key frames, with gear and speed on exactly one face in each; free roam with no lap and no tyre values, never dashes; a car with boost and one without; the compact layout of 1200 x 540; and the Porsche logo or TJX, readable at 1:1, in every frame. Beside it: photo 05, photo 09, a film still and crops of the drawn hardware at one scale. The same request asks the rulings under "Open questions", so that nobody has to ask twice. Not on the sheet of 09:48: free roam, a car without boost, the three blocks beside the swelling band, the name TJX.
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
Lane: research
Done when: the opening is measured frame by frame from McLaren's film and set in `fold.rs`, or RESEARCH.md says that it cannot be measured and 0.6 s is our choice.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the flash audit passes on at least 60 limiter frames with at most three flashes in any second and names no 30 Hz part, every still part stays at the level that R0 passed, the pointer shows no double image between two keys, the blind read is 8 of 8, the live bench is inside the budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-supercar has run the six-lead panel, each confirmed finding is fixed, and `MERGED MclarenSlimDisplay` is posted.
- Done: no

## While you wait

- **Pointer and digits:** write a `readout.rs` with no `Painter`: a pointer on the `needle` token that rests on the peak, and `Hysteresis` for power and boost. Test it at 60, 120 and 144 Hz and through a limiter bounce.
- **Fold:** give `fold.rs` a function that places a group at its own height. Test 0.91 at 45 degrees, and that gear and speed are always on exactly one of the two faces.
- **Recipe:** write the v4 shapes into `tools/asset-forge/src/recipes/mclaren_slim_display.rs`: spear, ring with wedge seats and tab, fan blades, cowl with brow and throat, soft edge, short knuckles. Shapes need no render.
- **Folded state:** run `visual-review glance` on the drafts `v41_slim_cruise.png` and `v41_slim_shift.png`, and at 0.74 of their size on all four layouts. Note the result in `HANDOVER.md`.
- **RESEARCH.md:** section 11.10 on the branch corrects the speed's box and the band. Still wrong in 11.3: the caps in photo 05 are 0.21 h for the gear, 0.17 h for the speed and 0.075 h for the numerals, not 55, 40 and 30%. Add from the Senna handbook the shift lights, the swap of gear and speed, the moving red number and the four fold settings (page 4.15), and from photo 10 the fold's direction.
- **Evidence:** open `HANDOVER.md` with RL1 to RL22 and what is already measured: strobe box 28 x 31 px, GPU 0.130 to 0.214 ms, gear and speed 8 of 8 in the blind read.

## Questions recorded before the 11:55 ruling

Lead · Design and orch-supercar answered the questions of 07:30 UTC between 07:38 and 07:51 UTC on 2026-12-22. The questions below record the earlier alternatives. Follow the v4.1 findings and the v4.2 hood ruling above.

- **Shift device (Lead · Design):** the car's green, red and blue blocks, or the band that swells to one lamp? The golden rule takes the device from the reference. Green at 0.85, red at 0.93 and blue at the shift point keep live red to stage 3 (RL18). Pure blue carries a tenth of green's light, so it has to be lightened until the shift frame is the brightest (RL11).
- **Pointer in white lacquer (Lead · Design):** the car's is white at every angle; the chrome one passed on 2026-12-16.
- **Alcantara hood in the cockpit (orch-scrim):** the opening is settled: ±710 from the centre, top -315 and bottom +222 from the anchor, in a carbon case with this dash's own outline (08:59 UTC). Does the car's Alcantara hood go into that case? Inside our frame it would cut the ring from 250 to 203.
- **Free roam (orch-supercar):** what stands in for the lap and the tyres before their first value.
