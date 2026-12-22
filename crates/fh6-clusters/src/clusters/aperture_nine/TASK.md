# ApertureNine: task

## Now

- Stage: board
- On the branch `claude/orch-liquid-glass-d0376d` (PR 93, head `8e469a0c`, 2026-12-15 13:48 UTC, unchanged on 2026-12-22): research step 1 and the board records. On `main`: only the scaffold in `mod.rs`, the older research note and the rejected blade swatch. No dash code or plate exists, and nothing has been posted: there is no `POSTS.md`.
- Board v1r4 (2026-12-08) came back from the design review of 2026-12-09 with "no" on glass. Its layout is its own (yes), and contrast passed: gear 19.4:1, speed at least 15.4:1. R0 has not passed.
- Measured against the photos on 2026-12-22, v1r4 is also wrong as a mechanism: the opening turns the way its seams run out, and the seams are lighter than the blades. The numbers are in AGENTS.md, "Who you are".
- Lead · Design ruled on 2026-12-22: the gear is seen through the lens, at 1.15 times. RESEARCH.md 0.8 still draws it over the glass.
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC. The queue waits for PC memory: 1.8 GB free at 2026-12-22 10:11 UTC (`D:\FH6\orchestrators\efficiency\LOG.md`).
- Needs: Penpot, a build slot and the 3070 for the board round, then the 3070 for the plates, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\aperture_nine\archive\pages_2026-12-21\`.

## Next action

Draw the mid-cruise lens of board v1r5 as an SVG at 1:1 and render it with `visual-review.exe render-svg`: no Penpot seat and no GPU (GLASS_METHOD, "Drawing route"). Draw it twice, with a front glass of r 216 and of r 240. In both: matte blades of one tone near 0.03, dark seams that run out under the stop's lip, the opening turned against them, the studio's window lying across blades and barrel, a ring lamp with a dark middle of r 118, the gear under the glass (drawn at cap 174, seen at 200), no teal fill and no painted dot. Put both beside references 01, 04 and 14a on one sheet. The sheet shows layered blades where v1r4 has thin arcs on a flat disc.

## Left, in order

### 1. Board v1r5: everything R0 has to answer, in one round
Lane: Penpot, a build slot, the 3070, a review
The set: rest, build-up, shift and limiter as the table in AGENTS.md describes, with the 15 pills gone; a fifth frame with gear "10"; the lens at 1:1; an `OpticalGlass` render of the front element over the seams; the compact frame. Without the pills the layout is 1190 x 512 px, so it fits the 1200 x 540 box at full size once it is centred there. Its 22 px labels are under that box's floor of 42 and are left out of it, and "10" is under its floor for the gear (Open questions).
Done when: the four pictures differ at 960x540 and in grey, and nothing above 0.20 rests at idle; the front element reads as a lens in all of them; the barrel has steps; "10" stands inside r 118 (its ink reaches r 107 at cap 160 and r 114 at 170; the review counted the corners of its box); the rim arc at (1774, 1599) is under 0.20 (0.215 on v1r4; it is the painted edge of the glass at r 237 to 240, not a blade chip); RESEARCH.md has its "Housing in the wheel delete" section and orch-scrim agrees; P1 is posted with its row in `POSTS.md`; Lead · Design has passed the round.
- Done: no

### 2. Plates in one request: panorama, studio map, lens body and blades, to the film's bar
Lane: the 3070, a review
What reads flat today: the barrel is one value from edge to edge, the ring's highlight is two grey wedges, and the blades have no thickness or shade. ComfyUI makes the panorama; one Blender session then bakes the studio map and renders the parts in SKILLS.md with the 37 steps of the iris.
Done when: beside the film's black titanium still and references 14a and 14b at the same size every face runs from dark to light and touching parts differ in finish (the nine blades are one finish on purpose); the nine seams have equal shadows; the light's shape can be named in the front element; one inbox row carries every master with FG1 to FG12 answered; Asset check and Lead · Design say yes.
- Done: no

### 3. First build
Lane: a build slot, the 3070
Done when: `mod.rs` draws the board in all states and the compact layout with no scaffold; tests hold the iris values (r 128 at 72 px, corner 130.82, never under 128, turned 6.67 degrees against the seams, outer ends inside 3.7) and the rev states; the matrix row lists every field used; the direction check is posted.
- Done: no

### 4. Verify
Lane: the 3070, WSL goldens
Done when: the blind read passes; the flash audit passes on the held limiter at scales 1.0, 1.26 and 1.4; the live bench is inside the budget active, parked and dimmed; the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, the 3070, WSL goldens
Done when: every closing line is answered, orch-liquid-glass has run the gate and the six-lead panel, each confirmed finding is fixed, and `MERGED ApertureNine` is posted.
- Done: no

## While you wait

- Write the iris maths with no `Painter`: swing, opening, turn, seam ends, step index, level of the light. Write its tests with it: the values of item 3, nothing visible in the first 3 px, light 0.07, 0.14 and 0.70 at rest, half and shift.
- Write the recipe: the blade's outline, its pitch, nine copies by rotation, the 37 steps, and the letter outlines for the name ring.
- Lay out the FG1 sheet: the film's `03-black-titanium-G04621.png`, references 14a and 14b, and an empty field for our crop, all with the stop at one size.
- Step photo 5 of RESEARCH.md, a real iris going from f/2 to f/22 and back, frame by frame in the built-in browser. Write its start, speed and stop there: nobody has timed one.
- Draft "Housing in the wheel delete" for RESEARCH.md: what stands round a lens that has no panel of its own.
- Draft the row for the telemetry matrix: `rpm`, `idle_rpm`, `shift_rpm`, `limiter_rpm`, `gear`, `speed`, `g_long`, `g_lat`, `boost_psi`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| "The blades bent where they cross its edge" cannot be drawn: the blades end at r 200, v1r4's glass at r 240. Is a glass of r 216, with the studio's window across the blades and the seams bent 4 px at their outer ends, the proof instead? v1r5 shows both | Lead · Design, at R0 | 2026-12-22 |
| The ring of light starts at r 118 instead of r 112. Is 10 px wide enough for the shift cue? If not: r 112 to 128 steady at the shift, and only its outer 12 px strobe, without glow (19% at the worst scale) | Lead · Design, at R0 | 2026-12-22 |
| "10" is settled at cap 160, but the compact box asks at least 168 for the gear (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`). At cap 170 its ink still ends inside the dark middle of r 118. Is it 170 in both layouts? | Lead · Design, at R0 | 2026-12-22 |
| Catalog wording: "nine edges touch the ring" for "one perfect circle", and the Canon for the Leica, which now has 11 blades. No record that it was sent | Coordinator | 2026-12-01 |
