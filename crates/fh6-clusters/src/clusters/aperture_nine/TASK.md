# ApertureNine: task

## Now

- Stage: board
- On the branch `claude/orch-liquid-glass-d0376d` (PR 93, head `8e469a0c`, 2026-12-15 13:48 UTC, unchanged on 2026-12-22): research step 1 and the board records. On `main`: only the scaffold in `mod.rs`, the older research note and the rejected blade swatch. No dash code or plate exists, and nothing has been posted: there is no `POSTS.md`.
- Board v1r4 (2026-12-08) came back from the design review of 2026-12-09 with "no" on glass. Its layout is its own (yes), and contrast passed: gear 19.4:1, speed at least 15.4:1. R0 has not passed.
- Measured against the photos on 2026-12-22, v1r4 is also wrong as a mechanism: the opening turns the way its seams run out, and the seams are lighter than the blades. The numbers are in AGENTS.md, "Who you are".
- Lead · Design ruled on 2026-12-22: the gear is seen through the lens, at 1.15 times, and the iris ends its travel at r 138. RESEARCH.md still draws the gear over the glass (0.8) and ends the travel at r 128.
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC. The queue waits for PC memory: 1.8 GB free at 2026-12-22 10:11 UTC (`D:\FH6\orchestrators\efficiency\LOG.md`).
- Needs: Penpot, a build slot and the 3070 for the board round, then the 3070 for the plates, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\aperture_nine\archive\pages_2026-12-21\`.

## Next action

Draw the mid-cruise lens of board v1r5 as an SVG at 1:1 and render it with `visual-review.exe render-svg`: no Penpot seat and no GPU (GLASS_METHOD, "Drawing route"). It has matte blades of one tone near 0.03, dark seams that run out under the stop's lip, the opening turned against them, a ring lamp with a dark middle of r 118, and the gear under the glass (drawn at cap 174, seen at 200). The front glass is r 216 and bends the seams 4 px at their outer ends. The studio's window lies across blades, seams and barrel as on reference 03, at 0.35 at most and never over the gear. The painted dot and the teal tint of v1r4 go (Lead · Design, 2026-12-22, no. 213). Put the lens beside references 01, 03, 04 and 14a on one sheet. The sheet shows layered blades where v1r4 has thin arcs on a flat disc.

## Left, in order

### 1. Board v1r5: everything R0 has to answer, in one round
Lane: Penpot, a build slot, the 3070, a review
The set: rest, build-up, shift and limiter as the table in AGENTS.md describes, with the 15 pills gone; a fifth frame with gear "10"; the lens at 1:1; an `OpticalGlass` render of the front element over the seams; the compact frame. Without the pills the layout is 1190 x 512 px, so it fits the 1200 x 540 box at full size once it is centred there. Its 22 px labels are under that box's floor of 42 and are left out of it.
- The iris ends its travel at r 138. A ring 10 px wide is 2.5 px at the glance, and RL12 wants about 5. At the shift the ring of light is then 20 px wide, r 118 to 138, whole and steady. On the limiter one piece of at most 42 px flashes (shared rules, section 4), not a whole ring (Lead · Design, 2026-12-22, no. 214).
- "10" is seen at cap 170 in both layouts (Lead · Design, 2026-12-22, no. 215).

Done when: the four pictures differ at 960x540 and in grey, and nothing above 0.20 rests at idle; the front element reads as a lens in all of them; the barrel has steps; "10" stands inside r 118 (at cap 170 its ink reaches r 114; the review counted the corners of its box); the rim arc at (1774, 1599) is under 0.20 (0.215 on v1r4; it is the painted edge of the glass at r 237 to 240, not a blade chip); RESEARCH.md has its "Housing in the wheel delete" section and orch-scrim agrees; P1 is posted with its row in `POSTS.md`; Lead · Design has passed the round.
- Done: no

### 2. Plates in one request: panorama, studio map, lens body and blades, to the film's bar
Lane: the 3070, a review
What reads flat today: the barrel is one value from edge to edge, the ring's highlight is two grey wedges, and the blades have no thickness or shade. ComfyUI makes the panorama; one Blender session then bakes the studio map and renders the parts in SKILLS.md with the 32 steps of the iris.
Done when: beside the film's black titanium still and references 14a and 14b at the same size every face runs from dark to light and touching parts differ in finish (the nine blades are one finish on purpose); the nine seams have equal shadows; the light's shape can be named in the front element; one inbox row carries every master with FG1 to FG12 answered; Asset check and Lead · Design say yes.
- Done: no

### 3. First build
Lane: a build slot, the 3070
Done when: `mod.rs` draws the board in all states and the compact layout with no scaffold; tests hold the iris values (r 138 at 62 px, corner 140.61, never under 138, turned 5.74 degrees against the seams, outer ends inside 3.2) and the rev states; the matrix row lists every field used; the direction check is posted.
- Done: no

### 4. Verify
Lane: the 3070, WSL goldens
Done when: the blind read passes; the flash audit passes on the held limiter at scales 1.0 and 1.4; the live bench is inside the budget active, parked and dimmed; the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, the 3070, WSL goldens
Done when: every closing line is answered, orch-liquid-glass has run the gate and the six-lead panel, each confirmed finding is fixed, and `MERGED ApertureNine` is posted.
- Done: no

## While you wait

- Write the iris maths with no `Painter`: swing, opening, turn, seam ends, step index, level of the light. Write its tests with it: the values of item 3, nothing visible in the first 3 px, light 0.14, 0.25 and 0.70 at rest, half and shift.
- Write the recipe: the blade's outline, its pitch, nine copies by rotation, the 32 steps, and the letter outlines for the name ring.
- Lay out the FG1 sheet: the film's `03-black-titanium-G04621.png`, references 14a and 14b, and an empty field for our crop, all with the stop at one size.
- Step photo 5 of RESEARCH.md, a real iris going from f/2 to f/22 and back, frame by frame in the built-in browser. Write its start, speed and stop there: nobody has timed one.
- Draft "Housing in the wheel delete" for RESEARCH.md: what stands round a lens that has no panel of its own.
- Draft the row for the telemetry matrix: `rpm`, `idle_rpm`, `shift_rpm`, `limiter_rpm`, `gear`, `speed`, `g_long`, `g_lat`, `boost_psi`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Where does the one flashing piece of the limiter sit? The ring of light is whole at the shift (no. 214), and the piece stays dark until the limiter (shared rules, section 4), so it needs a place of its own. v1r5 proposes one | Lead · Design, at R0 | 2026-12-22 |
| Catalog wording: "nine edges touch the ring" for "one perfect circle", r 138 for r 128, and the Canon for the Leica, which now has 11 blades. No record that it was sent | Coordinator | 2026-12-01 |

## Recovered branch checkpoint (historical)

Preserved for continuity. The instructions above include the later board and review work; old commands, dates, and reported completion below are historical, not new authorization or proof of a current pass. Verify against the current tree and live review evidence.

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0, 26 points corrected; on PR 93 until it merges).
- Assets: the pre-build swatch `brushed_black_titanium_blade` (rejected for the blades in RESEARCH.md section 0). Board: Penpot page `07 · ApertureNine`, round 3, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); review parked under the pace rule. Code: none. Goldens: four scaffold goldens only.
- No thread, no branch, no pull request.

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Time photo 5 (the Hasselblad iris video) frame by frame; check the blade edge is a circular arc on photo 3; re-read the Zeiss ghost formula; look for a maker's figure on how far a rounded iris stays round. Re-run the §4.1 table. Fetch the 13 direct-URL photos to `D:\FH6\dashes\aperture_nine\research\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each point kept or corrected, and the photos are on the FH6 drive.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\aperture_nine\references\`; 15 photos; the blades are matte and the pre-built blade swatch is rejected (flat maps)

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: the blade swatch, the studio plate, `OpticalGlass`, `Profile::magnifier`, `VirtualLight`, `optics::multilayer`, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, `Hysteresis`, the fonts.
- Done when: the inventory has a yes or no per KPR line.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0 (KPR1–5 yes, KPR8 yes for the swatch, KPR6, 7, 9 not assessed)

### 4. Penpot board
Page `07 · ApertureNine` (drawn ahead on 2026-12-01; skeleton changed by RESEARCH.md section 0.7, "a lens on a horizon line": the brief's numbered 300° ring and blade-tip pointer made the arc-round-the-gear skeleton the siblings shared). The nine-blade iris is the tach: the opening closes from r 200 at idle to r 128 at the shift rpm, its seams unfurling into a pinwheel; at shift the flats touch an etched r 128 ring that lights in nine places. Light under the iris shows through the opening; the gear (cap 200, 160 for "10") sits on a black core; matte blades, a turned retaining ring carries the brushed highlight. Speed at (+420, −20) with the light-meter ladder under it, boost at (−420, −20), logo or name at (−420, +100), the 15-pill strip on top. Check that a 4-digit power value and a square emblem fit (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\aperture_nine\boards\`, write the zone table in `mod.rs`.
- Done when: the page holds the four states, IDs are in `README.md`, exports are on the FH6 drive.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 3; exports in `D:\FH6\dashes\aperture_nine\boards\`. Left for the thread: the zone table in `mod.rs` (code step)
