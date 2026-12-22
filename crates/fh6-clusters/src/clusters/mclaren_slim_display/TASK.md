# MclarenSlimDisplay: task

## Now

- Stage: board
- On `main`: the scaffold only. On the branch, not on `main`: the first build with plates v3.2 (`a9ff648f`, 2026-12-16 15:06 UTC) and the records up to `69df6e7f` (2026-12-22 10:00 UTC).
- Direction check of that build, by this dash's chat, 2026-12-22 06:33 UTC: NO-GO on the look, P6 posted. The code for limiter, fold and strobe stays, with its tests.
- Board v4 has its yes on the direction, with changes: orch-supercar at 07:38 and 07:51 UTC, Lead · Design at 07:48. The terms are in [AGENTS.md](AGENTS.md), "Settled decisions". No plate renders before the Penpot page has passed R0.
- Board v4.1 carries them and stands on the Penpot page, posted as P1 at 09:48 UTC (`v41_penpot_sheet.png`): hood open and folded over a white bonnet, compact in the GT-R and the Subaru, shift, limiter, the drift fan, the fold at 24, 48 and 70 degrees, the cockpit without a wheel. The chat's own contrast checks pass at full size, but for the empty pedal bar at idle. No R0 request was on file at 10:08 UTC.
- Seen on that sheet and on the drafts at 1:1 while these pages were checked:
  - Fold: the frame at 48 degrees shows neither the gear nor the speed, on the strip or on the glass.
  - Weave: the tows are still far coarser than the car's 16 to the window's height, and read as bricks.
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.

## Next action

Put two things right on board v4.1 before the request goes out: the fold at 48 degrees, where neither face shows gear or speed, and the weave, whose tows read as bricks. Hold the rest to the other lines of "You send it back when" in [AGENTS.md](AGENTS.md), and read the smallest live figure at 0.74 of its size, the smallest scale in a real car (orch-scrim, 09:52 UTC, in place of the 0.77 of 08:59). Then file R0 with orch-supercar, and after that with Lead · Design, with the photo behind each bright part named.

## Left, in order

### 1. Board v4.1, everything in one R0
Lane: Penpot, a review
One request holds the hood and the cockpit at idle, cruise, shift and limiter; the folded state; the fold's key frames, with gear and speed on exactly one face in each; free roam with no lap and no tyre values, never dashes; a car with boost and one without; the compact layout of 1200 x 540; and the Porsche logo or TJX, readable at 1:1, in every frame. Beside it: photo 05, photo 09, a film still and crops of the drawn hardware at one scale. The same request asks the rulings under "Open questions", so that nobody has to ask twice. Not on the sheet of 09:48: free roam, a car without boost, the three blocks beside the swelling band, the name TJX.
Done when: every zone passes its glance line (gear 7:1, live 4.5:1, printed 2.5:1), a blind read names build-up, shift and limiter, the strobe box is at most 42 px, and orch-supercar and then Lead · Design say yes.
- Done: no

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

## Open questions

Lead · Design and orch-supercar answered the questions of 07:30 UTC between 07:38 and 07:51 UTC on 2026-12-22. Still open, for the R0 of v4.1:

- **Shift device (Lead · Design):** the car's green, red and blue blocks, or the band that swells to one lamp? The golden rule takes the device from the reference. Green at 0.85, red at 0.93 and blue at the shift point keep live red to stage 3 (RL18). Pure blue carries a tenth of green's light, so it has to be lightened until the shift frame is the brightest (RL11).
- **Pointer in white lacquer (Lead · Design):** the car's is white at every angle; the chrome one passed on 2026-12-16.
- **Alcantara hood in the cockpit (orch-scrim):** the opening is settled: ±710 from the centre, top -315 and bottom +222 from the anchor, in a carbon case with this dash's own outline (08:59 UTC). Does the car's Alcantara hood go into that case? Inside our frame it would cut the ring from 250 to 203.
- **Free roam (orch-supercar):** what stands in for the lap and the tyres before their first value.
