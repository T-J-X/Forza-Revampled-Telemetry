# Lightpainter: task

## Now

- Stage: board R3.4 finished, not yet sent; plates, with the code that touches no plate beside them. Resting since 2026-12-23, 02:00 UTC, until the weekly allowance is back (Lead · Efficiency).
- Board R3.4 (`D:\FH6\dashes\lightpainter\boards\R3\out34\`, tools `r3_board.py`, `r3_ring.py`, `r3_old_new.py` in `src\`) takes the modern look of `reviewers\modern\dashes\lightpainter.md`: gear, speed and words in Manrope, "mph" in lower case, and the exposure scale as the focus ring of a lens with a steel index and a lens lamp for the limiter instead of the arrows. The whole slot burns violet at the shift. Glance 177 of 177 yes; step to the shift 34,080, 38,512 and 7,840 px (cockpit, hood, compact in the GT-R) of the 4,000 the rule asks. The viewfinder's corners stay as the outside frame that can be switched off.
- The recipe (`tools/asset-forge/src/recipes/lightpainter/`) holds that ring, the index and the split masonry. The look test (stones, ring, index, corners) waits in the card's line and runs by itself; `C:\fh6-targets\lightpainter\work\asset-forge.exe` already has the ring.
- The kit's ribbon, a strip with a width, a texture place and a tint for each point, is PR 278 from `claude/kit-ribbon`; it goes to `main` with the shared train (PR 243): push nothing more to that branch. A fix for a hole in tight bends seen from low down is PR 284 (`claude/kit-ribbon-turn`), green, for the next train. Still owed: the ribbon's times with `--alone` in the text of PR 278.
- Code with its tests: `trail.rs`, `odometer.rs`, `stops.rs`, `film.rs`, `lens.rs`, `shots.rs`, `light.rs`, `road.rs`, `atlas.rs`, `strips.rs`. `mod.rs` still draws the scaffold. `strips.rs` draws nine of the board's roads almost as the board does (correlation .96 to .99).

## Next action

1. Board R3.4, two small things: raise the TJX logo's mean light from 0.49 to about 0.60 with its peak at 0.75, and make compact's star at the shift 140 px instead of 150, so that its ray clears the speed. Draw and measure again (`round34.sh` in the scratchpad: `r3_board.py` for eight states and three views, `vr glance`, `check.py board --before`).
2. Send Lead · Design one request: `OLD_NEW_cockpit.png`, `_hood`, `_compact`, `ON_DIMMED_cockpit.png`, `BESIDE_FILM.png`, the printed numbers, black glass as the ground, and the ring as a drawing whose render follows. One row to orch-apple-vision.
3. When the look test has run: stones beside the photo, ring and index beside a named photo of a lens and beside TJX's film at 1:1; then the film sheet to Lead · Design and the plates to Asset check. The ring has no named photo yet.
4. Code: the painter's pen for `strips.rs`, the limiter's veil (a Multiply rectangle of 0.60 over the finished road) and `draw()`; then make `Road::lay` and `strips::paint` faster: together 0.23 to 0.60 ms on the busy PC, and the whole dash has 0.3 ms.

## Left, in order

### 1. Board R3.1: four corrections and two rulings, then Penpot
Lane: Penpot

The four corrections (a leg towards the lens 2.6 to 3.4 times as bright as the leg away from it, a braked stretch no darker than an unbraked one, the thread at rest at 0.20 or less, the label "SLIP 31° · ×6") and two rulings are in R3.2 and measured. The rulings:
- The tail lines stay, because the two pairs show the slide, but as dim amber with at most a third of the head lamps' light. Full red only while braking (Lead · Design, 2026-12-22, no. 142). R3.1's drift frames still have them red without the brake.
- The time spent counts too: the trail is brighter where the car was slow, by at most one stop between fast and slow. The same light on a narrower line is brighter, so width and light tell one story. The throttle keeps its 0.75 stop on top, and the head of the trail stays the brightest place (Lead · Design, 2026-12-22, no. 143).

Then bring the three views into Penpot.
Done when: the four corrections and the two rulings are in the pictures and measured, the logo or the name TJX reads at 1:1, and the Penpot ids are in `README.md`.
- Done: no

### 2. Save the work
Lane: none

Commit the recipe with explicit paths, without the shared ledgers and without R2's viewfinder plates. Push it with `68a5ccd8`, which is on the PC only.
Done when: the recipe is on GitHub, and the `check` workflow is green on that head.
- Done: yes

### 3. Plates, in one GPU session
Lane: the 3070, a review

Two ComfyUI tiles (asphalt, guard stone), then in Blender the lit road strips, the viewfinder of all three views and the gear numerals, by the plan in [SKILLS.md](SKILLS.md). File them with the computed star, lamp and grain tables in one row of `asset-check\INBOX.md`, with the FG1 sheet and the one picture of the new shift and limiter that Lead · Design asked for. The seam fix is on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first. The tiles and panoramas made between 2026-11-27 and that fix are damaged, with shards where the upscaler met leftover noise.
Done when: Asset check says PASS on every file, Lead · Design passes the three views at 1:1 in one look, and P3 and P4 are posted.
- Done: no

### 4. First build, with its fixture
Lane: a build slot, the 3070, a review

Ring, road strip, camera, rail, star, chevrons, gear, speed and logo in all three layouts, and a review path with stacked hairpins, braking, a drift and a camera move. The first `preview-export` then shows everything at once.
Done when: `mod.rs` has no `Scaffold::new`, the dash tests pass (stops, width, split, fade, jump reset), the review set holds the four events in both views, the compact gear and speed keep caps of at least 168 and 84 px in the 1200 x 540 box, and the direction check is posted with P6.
- Done: no

### 5. Verify
Lane: the 3070, a build slot, WSL goldens

Done when: the flash audit passes on 21 or more limiter frames, top gear shows no shift look, `dash_gates` passes with the matrix row updated, GPU and CPU are in budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a panel seat, a review, a build slot, WSL goldens

Done when: every closing line is answered, orch-apple-vision has run the panel, each confirmed finding is fixed, and `MERGED Lightpainter` is posted.
- Done: no

## While you wait

- **Port the review path** into a Rust fixture: `road()` of `r3_live.py` (9 km of pass, B-road and highway) and `drive()` of `r3_scene.py`.
- **Make `Road::lay` faster:** 103 to 216 µs on the busy PC (2026-12-23), and `strips::paint` 128 to 382 µs, of the 300 µs the dash has. Facing and place of each node are worked out more than once.
- **Send the coordinator one row** with the catalog's wording: the scale is in stops, "−3 stops to the limiter".

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do bytes 244 to 255 hold the world position, which way does height run, and what does a rewind do? | a check in the real game | 2026-11-28 |
