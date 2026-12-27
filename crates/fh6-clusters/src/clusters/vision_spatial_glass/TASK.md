# VisionSpatialGlass: task

## Now

- Stage: merged, rework
- On `main` since 2026-11-30 (`28a8a7d`). The car-aware revs landed on 2026-12-16 (`433af4cb`, merged in `08a41d8d`): the shift is steady and only the limiter strobes. No golden moved. That change passed Lead · Design's R0 on 2026-12-22. Its change panel is still owed and also covers the limiter's look below.
- Shared changes of 2026-12-22 to `mod.rs` here: PR 177 lets the blade's pods follow the driver's choice, Strobe, Breath or Steady; PR 183 holds the limiter's look for 0.5 s (`sig.limiter_held`); `claude/limiter-look-strip` (PR 231) gives the limiter its own look and the shift a paler colour. The strip, the tunnel's lines and the rev bars turn red and hold, and a white light flashes in the middle pod. Board v6 follows the ruling of 2026-12-22, 06:51 UTC. Take `main` into the rework branch before any work on `Strip`.
- The design sign-off board said no on 2026-12-01, with 33 confirmed findings (issue 98). Lead · Design said no to the rev limiter as merged, on R1, R2, R3, R6 and R8.
- Source qualification on 2026-12-27 uses `codex/qualify-vision-spatial-glass-7b2a3ed1` from `7b2a3ed1`. The original #98 closed on consolidation. Its findings still need visual review under #290. Board v6 still needs R0. The December 22 check found no `POSTS.md` or mailbox.
- All 18 scoped tests passed. F30 now covers a zero-idle EV with a 14,400 rpm setting and a car that shifts at 4,500 rpm with a 5,000 rpm cut. The EV still needs a visual check.
- The causes of the stripes behind the gear (F5), the pane's even outline, the grey in its middle (F21, by calculation) and the flat wings are found, on the renders of 2026-12-01 and in `mod.rs`: "Who you are" in [AGENTS.md](AGENTS.md) and the notes under the Blender plan in [SKILLS.md](SKILLS.md). No extra render is needed for them.
- GPU 0.418 ms p50 and 0.437 ms p99 (renders of 2026-12-01); the dash's own CPU 0.040 ms (live bench, 2026-11-30).
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `989ad2c4` on `main` and RESEARCH.md of `64e6f6f2`. The old ones are in `D:\FH6\dashes\vision_spatial_glass\archive\pages_2026-12-21\`.

## Next action

Draw sheet A of board v6, the held shift and the limiter, in Penpot over `D:\FH6\dashes\vision_spatial_glass\renders\VisionSpatialGlass\03_redline_strobe_cockpit.png`. Put these numbers in from the start: ring 15 is 12 px wide and grows inwards from its outer edge at y -318; the wings' outer centres stand at x 580 and their inner ends 20 px higher; the pane's core is solid; one rpm scale and no row of pods; one piece of ring 15 above the gear, at most 42 px, is dark at the shift and white-hot on the limiter; the other rings stand at 0.145 or less. Draw no blade: Lead · Design answered on 2026-12-22 that it goes. The proof is a squint pair at 960 x 540 where ring 15 is at least twice as bright as the brightest other ring, and two stills, shift and limiter, that differ without any motion.

## Left, in order

### 1. Board v6, full size in one round
Lane: Penpot, a review

| Sheet | Shows | Passes when |
|---|---|---|
| A. Rev limiter | rest, build-up, held shift and limiter at 1:1 and as squints; the shift point at 0.80, 0.90 and 1.00 of the OSD; no blade | RL1 to RL22; ring 15 alone has the shift colour; shift and limiter differ in a still in all three limiter styles; no pods; the wing track shows the shift zone at 0.18 or less |
| B. Depth | the drift state at -1 g and at +1 g, laid over each other | rings, wings, pane and puck each move by their own amount; horizon and puck's line lean the same way; wing tips and ring 15 no longer meet |
| C. Reading | One rpm scale with steps growing from 25 px at the pane to 47 px at the tip, labels at 28 px cap and the idle 0 centred. Keep rings clear of the logo. Remove the corner diagonals unless they carry data. | MPH, the rpm label and the logo reach 4.5:1 (today 1.9 to 2.7:1). Show the contrast table on the sheet. TJX’s white pearl logo (`assets/logos/own/tjx_dial.png`) must read at 1:1, including on the red palette. |
| D. Glass | pane, wing and puck at 1:1 and 3x beside film still `06-white-ceramic-G05692.png`: solid core, a puck that hides what is behind it, and the pane three times: straight sides, sides with a bow of 18 px, sides with a bow of 8 px. The bow has its yes, and so has the lower even base of the family's horizon ring in this dash's own studio map; draw both beside the straight pane. A visionOS window is the model: the bow may be felt in the light, never seen as a bulge. Lead · Design chooses there by eye (Lead · Design, 2026-12-22, no. 134) | no side of the pane has one brightness from corner to corner |
| E. Compact | the 1200 x 540 box over the GT-R and the Subaru at 1:1; gear cap at least 168 px, speed at least 84 px and Saira 500 or heavier (the thin one failed at 3.8:1) | gear at 7:1 and speed at 4.5:1 at the GT-R's scale |

New on sheet A: the gear carries a steady sign on the limiter, at 3:1 at the glance (RL20 as changed on 2026-12-22), and the ends of the rev bars may rest in a bounce as a needle may (RL13, the notes on needles) (Lead · Design, 2026-12-22 21:34, on the frames of PR 231). Older, on every frame of `main` too: beside each pod lies a dark blue patch with a straight upper edge (cockpit crop, y about 325). Sheet B shows the ground there without it. **The last build-up, the shift and the limiter stand on this board once more in the palette of a red brand,** the Porsche one, because the game gives `primary` the car's own colour (Lead · Design, 2026-12-22 22:55). No ring line runs through the small rev scales, the bead at the bottom says what it shows or goes, and the captions grow (the blind reader and the change panel of PR 231, 2026-12-22).

Section 6.3 of the rev-limiter spec keeps the blade's cells and strobes them as one bar. The rulings of 2026-12-16 and 2026-12-22 are newer and win.
Lead · Design must approve A–D together at R0. Keep sheet E for its own board and R0 after the full-size merge, as specified by the [shared compact-layout rule](../AGENTS.md).
- Done: no

### 2. Cabin plate, then the studio
Lane: the 3070, a review
The seam fix is on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first. The tiles and panoramas made between 2026-11-27 and that fix are damaged, with shards where the upscaler met leftover noise. The plate goes first and alone: a plate that has not passed Asset check is not used in a recipe. Then one bake of `cabin_env.png` takes the passed plate and the lower horizon ring together. The rims are judged in item 4, on the pane that sheet D chose: on today's straight sides no studio can pass.
Done when: the plate has no lettering, emblem or screen at 3x, and the plate and the new map have passed Asset check.
- Done: no

### 3. Code
Lane: none
`depth.rs` first: one eye offset, one horizon and one tilt, from which each ring, wing end, numeral and streak takes its place. Then the drawing in `mod.rs`: the blade out, ring 15 with the driver's limiter style, the solid cores, the pane's sides as sheet D decided, the one scale, roughness 0.02 on the `clear` glass. The compact layout follows its separate review in sheet E.
Done when: board v6 is in `mod.rs`, and tests cover the slab shift at 45 degrees, a car whose shift is at 4,500 rpm, an EV (F30), ring 15 alone in the shift colour at every OSD shift point, a still that differs between shift and limiter in all three styles, a ring that always moves less than the one behind it, a horizon and a puck's line of one sign at -1 g and +1 g, and a hop that stays off with reduced flash; GitHub's `check` is green on the head.
- Done: no

### 4. Verify, from one render run
Lane: the 3070, a build slot, WSL goldens
One `preview-export --cluster` run gives the states, both sequences and the GPU times. The glance, static, flash, motion and blind reads all use it, on the CPU. Look for the contour bands in the dark glass (F22) on the panel itself in the same live bench.
Done when: Lead · Design says yes to the rims at 1:1 beside film still 06, a blind read passes on the new render, the flash audit passes on the held limiter, each layer of the -1 g and +1 g pair moves by its own amount, the live bench is inside the budget active, parked and dimmed, and the new goldens match twice on WSL lavapipe.
- Done: no

### 5. Records, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
RESEARCH.md takes the housing section, the notes on the golden dashes, the siblings and the reuse inventory.
Done when: every finding of issue 98 is answered in `HANDOVER.md`, the panel has run, and `MERGED VisionSpatialGlass` is posted.
- Done: no

## While you wait

- Open the two missing records: `POSTS.md` in the dash's folder and `VisionSpatialGlass.md` in `D:\FH6\orchestrators\mail\`. Lead · Design and Asset check take no request without the first.
- Write `depth.rs` and its tests: the formulas and numbers are in AGENTS.md ("Who you are") and in the motion plan. It needs no `Painter`, no assets and no board.
- Write the new `PLATE_PROMPT`, set `job.refiner` before the fingerprint (F31), and ask the coordinator for two shared changes: `pub(crate)` on the cube-map helpers of `liquid_glass.rs` (F32), and an eye distance in the kit's glass (SKILLS.md, Gaps).
- Bring RESEARCH.md up to date: section 12 from `claude/scrim-carbon-plate-test`; lines 35 and 38 on the puck (F16); the golden dashes, the siblings and the reuse inventory (F14, F17, F33); the changed spacing, sway and tilt in section 9.
- Take the frames at 7:20 and 16:50 of WWDC25 session 219 as references R3 and R4, and write `SOURCES.md` beside them (F14, F15). Time how one highlight travels in them: the hop's 40 ms a layer has no source.
- Draft the table for F1 to F33 in `HANDOVER.md`: the finding, the sheet, test or render that answers it, and what is still open.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which pane does the dash get: straight sides, a bow of 8 px or a bow of 18 px? | Lead · Design, by eye, on sheet D (item 1) | 2026-12-22 |
| Part 2 of `claude/limiter-style` gives the blade's pods a new limiter picture, with a board, an R0 and a change panel of its own. This rework deletes the pods. May part 2 leave this dash out, and may the panel of the rework answer for the car-aware revs as well? | Project Lead | 2026-12-22 |
