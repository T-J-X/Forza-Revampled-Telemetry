# Lightpainter: task

## Now

- Stage: plates, with the code that touches no plate beside them.
- Board R3 passed R0 on 2026-12-22 at 07:58 UTC. R3.2 has its corrections and rulings 142 and 143, and orch-apple-vision asked for no new R0 (22:09 UTC). R3.3 adds stones measured on the benchmark photo, TJX's own logo, the black glass under the dash and the viewfinder's corners as a choice: `D:\FH6\dashes\lightpainter\boards\R3\out33\`.
- The recipe (`tools/asset-forge/src/recipes/lightpainter/`) is finished and its seven ComfyUI pictures are chosen. The first look test (stones and viewfinder) waits for the card. The stones' first render was thrown out on 2026-12-23: mirrored boulders, too flat. `masonry.rs` now builds split stones after the photo's grain.
- The kit's ribbon, a strip with a width, a texture place and a tint for each point, is PR 278 from `claude/kit-ribbon`. The coordinator read it on 2026-12-23 (00:19 UTC) without a finding and takes it into the shared train (PR 243): push nothing more to that branch. Still owed: its times with `--alone` in the text of PR 278, by 12:00 UTC.
- Code with its tests: `trail.rs`, `odometer.rs`, `stops.rs`, `film.rs`, `lens.rs`, `shots.rs`, `light.rs`, `road.rs`. `mod.rs` still draws the scaffold.
- No figure or letter goes into a plate and no new font is chosen until `D:\FH6\orchestrators\reviewers\modern\MODERN.md` is there (BRIEFING.md, section 6).

## Next action

When the look test has run: look at the stones beside the photo and at the viewfinder beside TJX's film at 1:1, then send the film sheet to Lead · Design and the plates to Asset check. While the card is busy: draw the road from `road.rs` as ribbons (`strips.rs`), with a table of the places in `road_atlas.json` that a test holds against the file. The lamp lines take the Screen blend, everything else Normal: nine states of the drawing model come closer to the board that way (`D:\FH6\dashes\lightpainter\boards\R3\kit33s\`), and stop light with Screen under the asphalt turns the road mint green.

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
- **Time `Road::lay`:** 40 to 140 µs on the busy PC (2026-12-22, 23:39 UTC) of the 300 µs the dash has. Facing and place of each node are worked out more than once.
- **Send the coordinator one row** with the catalog's wording: the scale is in stops, "−3 stops to the limiter".

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do bytes 244 to 255 hold the world position, which way does height run, and what does a rewind do? | a check in the real game | 2026-11-28 |
