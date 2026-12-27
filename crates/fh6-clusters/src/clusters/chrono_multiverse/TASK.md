# ChronoMultiverse: task

## Now

- Stage: plates
- Board r6.1 has R0 PASS for cockpit and hood (Lead · Design, 2026-12-22 09:10 UTC; the ruling is linked in AGENTS.md, "Where things are"). Asked next: the Blender crown beside the photo, black first, and the cores and the pole piece rendered again, all through Tools · Asset check and then to Lead · Design.
- Not done on the board: the upshift dip and the blind read of the stages (RL12).
- The chat is at work on the plates. Its branch `claude/dash-chrono-multiverse-ef8f46` stands at `135688ae` (2026-12-22 10:46 UTC), 16 commits ahead of `main`, pushed, with draft pull request #190. The recipe now holds the crown as one mesh, the rail with its slot, a ComfyUI room for the liquid to mirror, and the caps as a check of every plate.
- Its black-first light puts 20.5% of the liquid above 0.10 in cruise, against 34% on the board and 10% in the photo (the chat's own count on a CPU preview, posted 09:56 UTC). The Blender render is still to come, and the Asset check inbox has no row for this dash.
- At 10:59 UTC it laid the old metal plates beside real photos (`D:\FH6\dashes\chrono_multiverse\renders\2026-12-22_metal-parts\metal_now_vs_real.png`): the wire reads as stripes, the pole piece is almost black. It is rebuilding both as one film-grade scene.
- The live liquid needs a hook in the shared kit. orch-psychedelic said yes to it at 11:12 UTC and passed it to the coordinator, who says who writes it and on which branch. No kit code before that answer; plates, crown and recipe do not wait.
- Unchanged in the recipe at `135688ae`: iron at `[0.07, 0.07, 0.075]`, cores from 0° with six short coils, a spun disc from 8.5°, tips of 0.25 to 0.30 px. The six runtime images of cores and pole piece are those of 2026-12-08 (`a3fcb0f9`).
- On `main`: the scaffold, an empty recipe, the research note without section 11. No dash code exists anywhere.
- Needs: a build slot, the 3070, an Asset check, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `0d1e1fc2` and brought up to `135688ae` on 2026-12-22. The old ones are in `D:\FH6\dashes\chrono_multiverse\archive\pages_2026-12-21\`.

## Next action

Take five things into the rebuild of the metal, before crown and plates go to the card, so that one booking serves: iron in its real colour, `[0.530, 0.513, 0.494]`; one full coil a core; cores and disc from the crown's 9.5°; the disc's top lapped, without rings; tips of 1.1 px radius (`rho` in `liquid.rs` about 2.8 instead of 0.7). They need no lane. Then queue `--only room`, `--only crown` and `--only plates`. The proof is one sheet at one tip-to-tip distance: the Blender crown, the r6.1 trace and `Ferrofluid_large_spikes.jpg`, with the share of the liquid brighter than 0.10 under each (aim 20%).

## Left, in order

### 1. One scene: the room, the magnet, the crown study
Lane: a build slot, the 3070, a review
One recipe change, one build, one job, one request (SKILLS.md, Blender plan). Do not only turn the old plates down: at a gain of 0.35 the copper meets the cap and the iron foot falls to p95 .004 to .02 (measured on r6.1), and the old plates have the wrong camera, six coils and a starburst on the disc. New ones need real iron, a lapped disc and the rail with its slot. They also need one full coil a core, in place of r6.1's six short ones, and cores and disc seen from the crown's 9.5° (Lead · Design, 2026-12-22, no. 244). The room goes to Asset check the hour it is made, its 1024 px base beside the master at 1:1 (A12).
Bring two pictures of the shift to stage 4, both at 1:1 and at 960 x 540: the passed one, with orange inside the bodies, and one with the low light behind the crown turned to the shift colour, so that every spike carries it on its edges. Lead · Design expects to choose the second: the liquid is opaque, so the light belongs on the spikes' edges. The shift must stay the brightest frame (Lead · Design, 2026-12-22, no. 243).
Done when: p95 is at most .20 and the peak at most .35 in each light key, without a gain; about 20% of the crown is brighter than 0.10 and it holds 3:1 at the glance; a blind reader says ferrofluid or black liquid, not steel, comb or needles; a sheet with `02-natural-aluminium-G04351.png` of the film bar shows no flatter part; Tools · Asset check has passed each plate and Lead · Design stage 4.
- Done: no

### 2. The model and its tests (beside item 1)
Lane: a build slot
The recipe's `liquid.rs` (lattice, surface and tall spike as drawn) in a file of the dash without `Painter`, then what a still cannot show: birth at 43%, the loop, lean and dip.
The lean is the magnet's answer: 9.5° at 1 g, 14° at 1.5 g. In a calm cruise the crown then stands almost upright, and that is right, although the passed board draws 10° there (Lead · Design, 2026-12-22, no. 245).
Done when: the values of "Done means" in AGENTS.md pass at 60, 120 and 144 Hz steps, a spike stands at 43% on its first frame, and a noisy throttle does not make one flicker.
- Done: no

### 3. First build: cockpit and hood
Lane: a build slot, the 3070
The drawing of the liquid waits for the kit hook (Now).
Done when: the scaffold is gone, the render matches the board in every state, apart from what the rulings in items 1 and 2 change, nothing allocates per frame, the card stays under .5 ms p99, and the direction check is posted.
- Done: no

### 4. The compact layout (the merge does not wait for it)
Lane: Penpot, a review, a build slot
A third layout for cars with a small instrument opening, not the hood view: drawn new in a 1200 x 540 box, gear at least 168 units high, speed 84, any other figure 42. First a board over the GT-R at 1:1 and the Subaru, then its own R0, then code.
Done when: its R0 has passed and the layout is built.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Matrix row, `dash_gates`, engines from a diesel to 20,000 rpm, near-black stretch, flash on held shift and held limiter, the sheet beside its three siblings, live bench, goldens twice on WSL lavapipe.
Done when: the output of each is in `HANDOVER.md`.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, the panel has run on the final build, each confirmed finding is fixed, and `MERGED ChronoMultiverse` is posted.
- Done: no

## While you wait

- Write the row that the coordinator's mailbox still needs about the kit hook: the size of the texture, the GPU time expected at 4K (the whole dash has 0.5 ms), and the fixed list of values passed each frame.
- Trace the shift once more with `studio.back` in the shift colour and `under` at 0: the second picture that item 1 takes to stage 4.
- Trace the upshift dip in four frames: each spike down to 30% and back, left to right in 168 ms, the gear changed on the first frame.
- Run the blind read of the stages (RL12) on the nine frames of r6.1.
- Take `liquid.rs` over into the dash's model file and write its tests: the values of "Done means", birth at 43%, the loop, lean and dip. They need a slot only to run.
- Write into `RESEARCH.md`: the departures with r6.1's numbers (1.12 pitches, fitted flanks, the 150 px limiter spike, the 5 g, the 168 ms) and "Housing in the wheel delete"; into `spec.md`: the small labels.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The shift's light: inside the bodies, as on the passed frame, or on the spikes' edges, from the low light behind the crown? Lead · Design expects the edges (no. 243) | Lead · Design, at stage 4, with both pictures of item 1 | 2026-12-22 |
| r6.1's flanks are a soft maximum of cones fitted to the photo, while the settled line says the Rosensweig surface. Proposal: the theory sets spacing, threshold, height and loop, and the fitted flank is logged as a departure | orch-psychedelic, before the code | 2026-12-22 |
| Who writes the kit hook for the live liquid, and on which branch? | the coordinator | 2026-12-22 |

## Recovered branch checkpoint (historical, not a new approval)

The following records the original draft branch wording at `3d3e9f7c`. The current plan and gates above remain authoritative; verify any queued job, resource hold or claimed status before acting.

### Recovered passage 1

## State on 2026-12-22, 11:35 UTC

- Status on `main`: ☐ not started (`mod.rs` is the scaffold). The work is on `claude/dash-chrono-multiverse-ef8f46`, draft PR 190.
- Board r6.1 (Penpot page `07 · ChronoMultiverse`) passed R0 for the cockpit and the hood on 2026-12-22 09:10 UTC. The compact layout (1200 x 540, small instrument openings) gets its own board and R0 later.
- The recipe `tools/asset-forge/src/recipes/chrono_multiverse` is written: the room (ComfyUI), the crown's look-dev and the still parts in one scene per view (Blender). **No ComfyUI or Blender job has run yet.**
- Rulings that change the spec: one glowing seam in the rail instead of pole caps; at the limiter only the tall spike's tip flashes (`on_limiter`); the spike, the seam at 60% and the gear's rim read `limiter_held` (PR 183). The Blender crown is black first: about 20% of the liquid brighter than 0.10.
- Stopped at 11:35 UTC for the usage reset (13:00 UTC). No lock, seat or queue place is held.

### Next step

1. Push a commit without `[skip ci]` so that GitHub compiles the recipe, and fix what is red. The first compile (`978faf47`) stopped at one missing import in `studio.rs`. It is fixed, but nothing after that point (types, the tests, clippy) has been checked yet.
2. Queue the release build again (build lane; `build_crown.cmd`), then the four room candidates (`CHRONO_ROOM`; two prompts, two seeds), the crown looks and the metal looks (`CHRONO_METAL`) on the local card, one job at a time.
3. Metal light, found on the CPU with `studio.js` before any render: the parts mirror the sides of the studio, not what is overhead, so `Look::default()` in `hardware.rs` still lights them wrongly. `m1.json` reads as round copper wire and turned steel. Still wrong in it: the coil is only 29% lit, the gear magnet's face ends in a straight vertical edge, and its p95 is 0.23 (cap 0.20). Fix these, then write the light into `Look::default()`.
4. P4 post with a 1:1 crop and the FG1 sheet, Asset check row (with FG1 to FG12, and the room's 1024 px base beside its master for A12), then Lead · Design's stage 4.
5. One row in `mail\coordinator.md` for the kit hook: the texture's size, its GPU time at 4K and the values passed each frame. No kit code before the coordinator answers.
6. Correct the r6.1 R0 request once `visual-review stretch` on `r6_1_04_shift.png` has run; run the blind read; bring AGENTS.md, SKILLS.md, spec.md, README.md and HISTORY.md up to the board.

The CPU light tests are in `D:\FH6\dashes\chrono_multiverse\renders\2026-12-22_metal-light-test\src\`: `still/studio.js` with `m1.json` (metal), `crown/trace4.js`, `room.js` and `l6.json` (its first entry, N1, is the crown's chosen light).

### Recovered passage 2

### 3. Draw the Penpot board (step 2)
Page `07 · ChronoMultiverse`: board r6.1, cockpit and hood in every rev stage. R0 PASS on 2026-12-22 (`D:\FH6\dashes\chrono_multiverse\boards\r6_1_review_orch-reviewers\FINDINGS.md`). The compact layout is still to come.
- Done when: the page exists with its states per view, R0 has passed, and its IDs are in README.md.
- Done: no (R0 passed; the IDs are not in README.md and the compact board is not drawn)

### 4. ComfyUI and Blender assets (steps 3 and 4)
The room the liquid mirrors (ComfyUI, one pass without a mask); the still parts as sprites per view and light key (Blender); the crown's look-dev as the reference for the live crown. Nothing baked draws a spike.
- Done when: each asset is in `assets/clusters/chrono_multiverse/` with an ASSETS.md row and its master on D:, and Asset check and Lead · Design have passed them.
- Done: no (recipe written, nothing rendered)
