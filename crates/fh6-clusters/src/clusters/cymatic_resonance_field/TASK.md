# CymaticResonanceField: task

## Now

- Source qualification on 27 December 2026, Psychedelic. Work from `main` at `7b2a3ed1` on `codex/qualify-cymatic-resonance-field-7b2a3ed1`. PR 57 is historical. Issue #290 retains the findings of #106. Owner signing, Asset check and visual review remain open.
- Board r1.3 keeps its R0 and macro B keeps its separate approval. The signed checkout contains `grains.bin` and no production plate or sand PNGs in the cluster folder. Keep the fallback. The recipe guard passed 42 scoped tests.
- Preserve the signed table. A clean sheet build changes 7,849 of 24,000 indexed positions, including 1,411 at K8. The difference starts at byte 620, counting from zero. Do not pair the resulting sheets with a different flight table for production.
- A private comparison with the signed table and recovered hardware gave **2.947749:1** on the hood at K8, −10°, fourth gear, 8,439 rpm on the 8,700 rpm car. The required median is 3:1. Keep this diagnostic and the earlier 3.040 straight result separate until the original inputs and sampling coordinates match.

## December 23 handover

- Stage on 23 December. The joined glass on 3c006dea clears the upper-left light check in both views. The four engine ranges were rendered from the release tools. The new settled figures passed all twenty median checks in a private preview and await release verification. All original plates, lamp passes, sheets, flight table and ledger remain in the intake archive.
- Merged 61c273fc at 36669969 without conflicts in the dash. Applied the kit's final-digit spacing and lowercase unit. All 47 focused tests, the 19 dashboard gates and Clippy passed locally. No runtime image is staged.
- On the branch, not on `main`: the ring's four states as on board r1.2 (the jewel at the seam strobes, the ring holds at half its light), the settled sand as files out of the recipe, the sand macro, the plate recipe that renders lamp by lamp. `main` was merged in on 2026-12-22 20:1x UTC (`0329c5e2`), no conflict.
- Out of git until Asset check passes them: the cockpit's plates, cells and jewel, and the sand sheets (`assets/clusters/cymatic_resonance_field/*.png`, untracked). Without them the cluster draws its procedural plate and 2,400 still grains for each figure.
- **Board r1.3: R0 PASS from Lead · Design, cockpit and hood, 2026-12-22 23:08 UTC, no new board.** Its ten points for the code: `D:\FH6\dashes\cymatic_resonance_field\boards\r1.3\review_lead-design\FINDINGS.md` (sand 1.9 times lighter, the ring lights the bars' outer third, the limiter's sand at the ring's hue, a figure holds until 3 % past its border, the lip brightest at the upper left and at least 5 times its lower right, the pane's edges from light to dark, TJX's logo from the file, the hood once over a light bonnet).
- Passed: board r1.2 (R0, Lead · Design, 2026-12-16 11:40); sand macro b (Tools · Asset check, 2026-12-16). Render of `a90aa5e4`: GPU p50 0.198 ms, p99 0.230 ms; its flash audit said no (the whole ring strobes). Whether the unit tests and `dash_gates` pass on that head is not recorded.
- Kept out of git on purpose: the six runtime plates of 2026-12-16, because they never passed Asset check. Copies: `D:\FH6\dashes\cymatic_resonance_field\renders\2026-12-16_plates-r1_runtime\`. The next render replaces them; until it passes, the cluster draws its procedural plate.
- From Asset check, 2026-12-22 06:35: the sand keeps its PASS; real grains vary more in brightness, p95/p5 2.7 against our 2.0. The new sheets use 2.7.
- On board r1.3, for the code: rule G (a brand colour under 60° of hue from the orange gives way to the family's pale blue; the orange gets brighter along its own hue only).
- New for every look check, Project Lead, 2026-12-22 20:00 UTC: first the sheet of `reviewers\film-bar\beside_film.py`, the plate beside TJX's film at its own size: as real, yes or no.
- Needs: the 3070 and a Penpot seat, then a build slot, goldens on GitHub, a panel seat. This dash is not one of the eight at work (BRIEFING section 1), so it takes normal priority on every line.
- These pages were rewritten on 2026-12-21 from `4d44bd62`. The old ones are in `D:\FH6\dashes\cymatic_resonance_field\archive\pages_2026-12-21\`.

## Next action

Recover the December 23 intake ledger, the preview's `sand_cockpit.png`, `sand_hood.png`, matching `grains.bin` digest and crest and flank coordinates. Verify that the lapped and black lamp passes reproduce the measured plate keys before adjusting any lights. Follow [the isolated sheet comparison](SKILLS.md#isolated-sheet-comparison). Repeat all twenty medians at straight and at both signs of 10° and 20°. Check the assembled dashboard with limits of 8,700, 9,000, 12,100 and 18,000 rpm. Keep the revised type in the board and engine comparisons. Use neutral 11 for N and zero for reverse when showing 4, 8, N, R and 10. Prepare the photo and film comparisons for Asset check before staging runtime images.

### The items

1. **The second plate render** finished at 02:12 UTC. It includes the two separate lamp bands, the knurled satin nut and the new grain faces. Its files and hashes are in review/codex-20261223/intake. All four shared ledgers were clean on takeover.
   - Lead · Design, 2026-12-23 01:43 UTC: that is enough ComfyUI, no panorama in the lip and the nut; the dimmer sand in the air is right too.
   - Verify the fitted flags of each view (`LAMPS_ON_RIM`, `ABOVE_ON_RIM`, `BELOW_ON_RIM`) to the lip's light by angle: upper left .30, front left .12, lower right .03 to .04. That only joins cached renders again.
   - Gate, 1:1 and 3x, the six states composed with the board's lights, glance, static, flash; the sheet beside TJX's film; then the row to Asset check with FG1 to FG12.
2. **The cluster draws r1.3 without a plate.** Its stills of 2026-12-23 00:30 UTC (`renders\2026-12-23_r1.3_code_b\`, code of `3c280074`) were looked at 1:1: single grains, no specks, the sand at the sheet's own pixels and light. At the glance on cruise the side bars read 3.1:1, the front bar 3.7:1, the back bar 3.9:1. On the limiter the outer ring reads 2.8:1 in front, 2.0:1 at the side and 1.6:1 at the back, the crossings 3.2:1, the jewel 4.7:1; its hue is 38 to 40 degrees. Tell Lead · Design with the plate look. The flying grains' maths takes 0.03 ms a frame, measured alone; the live bench has to confirm the whole.
   - **The motion, seen for the first time on 2026-12-23**, failed the flash audit twice: first because the light of crossing streaks added up (`..._code_c\`), then because each grain blinked at the top of its hop and when it touched the plate (`..._code_e\`: the worst field was inside the limit, 19,467 px² of 21,526 on the held shift and 14,532 on the held limiter, but areas 87 and 46 px tall flickered against 42 allowed). Since 01:33 UTC a flying grain stays under a luminance of 0.095, solid, in the sand's own colour, and a band change begins at most every 0.35 s. The audit on that (`..._code_f\`) says yes on the held shift (12-41), the held limiter (45-71) and the quick one (30-41): only the jewel flashes, 28 x 18 px. In the pull and the gear change it names the speed's last digits, which count, and nothing on the plate.
   - The ring's glow is the board's (bloom 0.3; the tokens' 0.8 ran 20 px past the envelope): red light 8 px under the ring's foot 0.018 against 0.019, seen to y 2097 of 2115 in the cockpit and to 1980 of 1980 in the hood. Summed light 27.8 thousand on the shift, 25.2 on the limiter (RL11).
   - Left: no picture of the sequence shows a figure that leans to the left.
3. **The hood's pane of black glass** (`pane.rs`): Lead · Design's yes of 2026-12-23 00:30 UTC (`boards\r1.3\hood_light_bonnet\review_lead-design\FINDINGS.md`), 94 % black, no new board. In code since 00:41 UTC. The cockpit's pane has no reflection on its face, only its ground edge and the glint at the lit corner, so the hood has those, and its face is 88 % black at the upper left corner, back at 94 % before the gear: that shows over a light bonnet and not at night. The kit's own render over a white bonnet reads 18.1:1 at gear and speed and 5.4:1 at MPH, and over a dark road only the edge shows (`renders\2026-12-23_r1.3_code_c\P4_hood_pane_white_and_night.png`; `preview-export` writes no transparency, so the pane's known darkness is put back in). The panel is on the Penpot page. Left: send Lead · Design the picture with the plate look.
4. **Ready for the plates' pass:** the cockpit's pane comes from the kit through a `pane(..)` row in `binnacle.rs`, with its light-to-dark edge (`docs/design/SCRIM_FIT.md` §2c); that row needs the dash's goldens.
5. **One family of letters** (TJX, 2026-12-22 21:39, "Way better font"; Project Lead 01:32 and Lead · Design 01:43 UTC, 2026-12-23; `D:\FH6\orchestrators\reviewers\modern\FACES.md`): Inter Tight, gear 700 at cap 150, speed 600 at cap 112, `mph` in lower case on the speed's line at cap 28, 1 to 8 at cap 32. In code since 01:50 UTC; the speed moved left to 460 (hood 350), so that its unit ends where the speed ended. Every numeral stands 20 px from the lip, one that would touch the gear is left out (a 9 at 9,000 rpm), and past about 11,000 rpm only every other thousand has one.
   - Left: the same letters in the twelve Penpot boards of r1.3 and a small panel for the numerals of other engines; one picture, old above new, at 1:1 with a 4, an 8, N and 10, in the same request as the plate look, before the goldens.
   - The shared kit now supplies set_figures and label_lower. The new gear stands still on its first frame.

## Left, in order

### 1. One plate render with everything in it
Lane: the 3070
The sand's ring of the face (0.60 to 0.97 R) has a p95 of 0.05, 0.72 and 0.60 on the three cockpit keys, and 0.07, 1.0 and 0.67 in the hood. The sand needs a median of 0.004 and a p95 of 0.013 there. The lip is black plastic with torn blotches at the upper left, the chamfer hardly shows, and the rim's light edge breaks into short pieces with hard ends and goes out at the front. The film still keeps an unbroken edge round every part. One job settles all of it. In the recipe since 2026-12-22 20:35 UTC: each lamp group a render of its own, once with the lapped face and once with the face black, joined in `recipes/cymatic_resonance_field/compose.rs`; a lip that lets 44% through, with a full round on top; lamps placed along the line of the room that the chamfer and the upright glass mirror (an upright wall mirrors what lies 14° under the plate, so the nine lamps 30° up that this page asked for would have shown in the round top only); the light of the lit cells and of the jewel as two pictures to add over the plate.
Done when: the recipe's own check gives at most 0.004 (median) and 0.013 (p95) on the ring and 0.05 (p95) inside 0.55 R, on all three keys in both views; the three keys side by side read as one black plate with a moving sheen; the rim's edge can be followed all round; and a sheet at one scale with photo 01, `02-natural-aluminium-G04351.png` of the film bar and our plate shows no part that reads flatter, posted as P4.
- Done: no

### 2. Board r1.3: every visible change in one round
Lane: Penpot
Draw it while the render waits in its queue, and finish it with the real plates under it. It carries the sand as single bars of upright grains with a bare centre; the ring's light on the face; three frames of the throw and one of a band change; the shift and limiter pair again, with the ring at half its light on the limiter; the small box (1200 x 540); and what hides the factory dials round the plate.
Done when: both views and the small box stand on one sheet beside photos 01 and 02, the bars read 3:1 at the glance over the real plate, and it is posted as P2.
- Drawn on 2026-12-22 (`D:\FH6\dashes\cymatic_resonance_field\boards\r1.3\`, six states a view, motion, brand colours, a pane of black glass as its own ground), posted as P2. New sizes: rev numerals 32 px ExtraBold, MPH 28 (hood 26), "MODE" removed, hood speed and logo beside the gear. Left: the real plate under it, and Lead · Design's word on the bars from left to right (1.9:1). The small box comes after the merge (shared rules).
- Done: no

### 3. Asset check, then one question to Lead · Design
Lane: a review
The request row names a real photo for each material (black plate at a low angle, smoked glass edge, knurled nut). Lead · Design gets the plate look and board r1.3 in one row.
Done when: `VERDICTS.md` has PASS for both plates, and Lead · Design has said yes to the look and to r1.3.
- Done: no

### 4. The sand in code
Lane: a build slot, the 3070
The recipe settles each figure offline and writes the two sheets and flight table. The reflection now follows each grain on the black face. In the 8,700 rpm preview the lowest medians were 3.585 in the cockpit and 3.040 on the hood, both at shift. Keep the low-angle photo of dry sand, views beside photos 01 and 02, release measurements and independent Asset check open.
Done when: a sheet beside photos 01 and 02 shows single dotted bars and a bare centre, and each of the ten figures reads 3:1 at the glance in both views, as a median along its lines.
- Done: no

### 5. Ring, limiter, throw and small box in code
Lane: a build slot, the 3070
Built on 2026-12-22: the jewel at the seam (28 px, no glow), the ring in the family's shift token and at half its light while the limiter is held, no stage colours in the top gear, a ring at rest at any steady rpm. The throw and the hops since board r1.3 (`flight.rs`): every grain its own height and time under one gravity, 34 px at most, and the figure it lands on may change until 60 ms after the gear. The ring lights the ends of the bars (`tint.rs`). Left: its light on the face. No replay after the OSD or a pause: done on 2026-12-22 (`comes_back`). One `preview-export` run serves items 4 and 5.
Red on GitHub at `2a6553aa` (run 51159051270, `dash_gates`), fixed in code on 2026-12-22; GitHub's run on the new head has to confirm it:
- `g2_g3` and `the_face_light_changes_the_listed_dashes_and_no_other`: one cause, the nine sand maps were made at load and got new image ids on every build. They are files now.
- `the_steady_limiter_style_never_flashes`: the ring breathed in the Steady style. It reads the driver's limiter style now.
Done when: the on/off box measures at most 42 px on its longest side in both views, held shift and held limiter are told apart in a blind read, frames 42 to 50 show one figure at a time and end on the lower mode, with a test for it and for the replay, and the small box draws.
- Done: no

### 6. The sign-off list and the records
Lane: none
Go through the 34 findings of issue 106: fix, or mark as replaced by r1.2 or r1.3. Log in `RESEARCH.md`: tilt, sizes, 14,000 grains, the grains sown again, no bow mark, no throttle sharpness, no road hop, no post under the plate, 1024 px sand master. Add the housing section.
Done when: each finding has its line, and sections 11 and 18 match the code.
- Written on 2026-12-23: `RESEARCH.md` sections 19 (departures), 20 (the reuse plan as carried out) and 21 (housing). Section 22 has a line for each finding. Left: F1, F10, F16 and F17 (the second plate), F31 (the goldens).
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Matrix row, `dash_gates`, mapping tests for the seven engines of section 14, load time and memory of the sand, live bench active, parked and dimmed, flash on both held states, goldens twice on WSL lavapipe.
Done when: the output of each is in `HANDOVER.md`.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, orch-psychedelic has run the panel, each confirmed finding is fixed, and `MERGED CymaticResonanceField` is posted.
- Done: no

## While you wait

- `HANDOVER.md` is a draft since 2026-12-23: every line that says "open" needs its evidence.
- Make the pictures of the six states from the real plate as soon as its files are there (item 1 of "Next action").

## Gaps in shared code (for the handover)

- KIT GAP: `scrim::from_key` and the stops of the pane's chamfer are private, so `pane.rs` holds a copy of both.
- KIT GAP: an `ImagePaint` chooses its smaller copy from the square root of the area's scale. A round picture that is laid down as a flat ellipse gets one that is far too small and turns soft. The sand is drawn as polygons in unsquashed space for that reason (`draw_figure`).
- TOOL GAP: `preview-export` lays every still on black, so `visual-review glance --over` cannot show a hood dash over a white bonnet. The hood's pictures get the pane's known darkness put back in by hand.

## Open questions

- For Lead · Design, with the plate look: the code prints a red line, 3 px, at the foot of the cells past the shift point (RL15); board r1.3 shows only the mark at the seam.
- For Lead · Design, with the plate look: the limiter's rings read 2.8:1 in front, 2.0:1 at the side and 1.6:1 at the back, against the 2.9:1 of the call. At 40 degrees of hue more light would turn them pale.
