# ArNavWayfinder: task

## Now

- Stage: board. R3.1 passed R0 on 2026-12-16 and is on Penpot. R3.2 turns the flat rails into light kerbs that light the road. Its first pictures were posted on 2026-12-22 (08:23 UTC cockpit, hood and compact; 08:52 the cockpit at 1:1); it has not been sent for R0. Lead · Design said yes to the look test's four questions that day and gave five points for the board.
- Plates v3 failed the chat's own check (ground too dark, the gate one flat grey), so nothing is with Asset check. New plates come from the look test's parts, after R3.2.
- The code without drawing is on the branch with its tests: `road_memory.rs`, `view.rs`, `revs.rs` and `guide.rs` (`b397ab07`). `mod.rs` still draws the scaffold.
- The branch is at `2b71dac4` (2026-12-22 10:22 UTC, with `main` merged in, pushed). Recipe v3, its runtime files and a bench under `tools/bench-render/src/bin/` are uncommitted in the chat's worktree.
- Found for these pages on 2026-12-22, numbers in `AGENTS.md`. Put right since then: the gate is 1.0 m tall, the bare kerb face is dark, the memory takes the slope off. Still open: the light picture holds stones that stand still, the kerbs end 7.8 m ahead, and the memory's direction comes in steps of 0.5 m.
- Needs: Penpot and a review now, with the 3070 for one look test; then the 3070 for the plates, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- These pages were rewritten on 2026-12-21 from `origin/claude/dash-ar-nav-wayfinder-c8d1eb` at `6671b848`. The old ones are in `D:\FH6\dashes\ar_nav_wayfinder\archive\pages_2026-12-21\`.

## Next action

Hold `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2\posts\P1_R32_cockpit_1to1.png` against the "You send it back when" lines of [AGENTS.md](AGENTS.md). Then finish R3.2 for one R0 request: the light picture of the road without `stones` and `grit` (one look test on the 3070, one to three minutes), UNCHARTED as one fading line, and a pair of pictures for each of open questions 1 and 2.

## Left, in order

### 1. Board R3.2, everything in one round
Lane: the 3070, Penpot, a build slot, a review
- Lead · Design's five points: the bare kerb face, the fade at gear and sill, one picture in a slide, feet with mph, hood and compact.
- The gate at 110, 74, 48 and 20 m, one of them seen once (dashed) and one passed.
- UNCHARTED: one line, no gate, no target gear, and no lap delta, because no road is matched (RESEARCH 10.2 item 3).
- Both versions for open questions 1 and 2.
- The colour-vision sheet again: R3.1 passed RL19 with an outer hairline at the shift, and the look test shows none.
- The pane for the no-wheel cockpit, and the compact 1200 x 540 layout: gear cap at least 168 px, speed at least 84 px in its own pixels (72 and 36 px over the GT-R).
- The road's GPU time: its pictures and its grain in a small kit build, timed by `preview-export`. Over 0.5 ms the road's texture goes first.
Done when: orch-apple-vision and Lead · Design say yes to both views and the compact layout in one R0, the logo or the name TJX reads at 1:1 in every picture, and `RESEARCH.md` holds their answers and the departure from the family page.
- Done: no

### 2. Plates v4, one job on the 3070
Lane: the 3070, a review
The look test's parts in the recipe, for both views: road standing and running, kerbs, beads and gate, and the ComfyUI photo for the road's seams and patches. One build, one contact sheet (P3, P4), one row for Asset check with every master in it and a named photo of a real light kerb. Write the verdict on v3 into `HISTORY.md` first. A new ComfyUI photo waits until the fix of `claude/tools-comfy-tile-seam` is on `main`: the tiles and panoramas that asset-forge made since 2026-11-27 are damaged, with shards where the upscaler met leftover noise (Project Lead, 2026-12-22 10:17 UTC).
Done when: Asset check says PASS to every master, and Lead · Design's 1:1 look is a yes: kerb and gate beside `03-black-titanium-G04621.png`, the road beside `ref_01`.
- Done: no

### 3. Memory, camera and gate rule, tested without drawing
Lane: none
Still to write: the direction between two steps, the gate's 64 px floor and its fades, the grain, and a fixture drive for the review states with one road twice, a crossing, a rewind, a slide and a hill. GitHub's `check` runs the tests.
Done when: `cargo test -p fh6-clusters ar_nav_wayfinder` passes with the memory's tests and one for each of these: a steady 10% climb stays flat on the picture; in a steady hairpin of 12 m radius the road's far end moves by the same amount every frame, within 2 px; a gate at 48 m is 99 px wide; a gate at 20 m has its lintel below the horizon; a grain mark ends where the next frame's begins.
- Done: no

### 4. World position, checked in the real game
Lane: TJX
The charted half of this dash rests on bytes 244 to 255, which no test packet carries. Lightpainter asks the same question. The app can record every packet (`FH6_WheelDash --capture-packets <folder>`, `674c7e12`, made for the rev-limiter's check C, which orch-osd runs). Ask there whether a drive is recorded, and have one road driven twice, a hill and a rewind in it, so that TJX drives once for both dashes.
Done when: a recording from the game shows the position following the car over one road twice, up a hill and through a rewind, `RESEARCH.md` says so, and the tests of item 3 pass on it.
- Done: no

### 5. First build
Lane: a build slot, the 3070
Done when: `mod.rs` has no `Scaffold::new`, the review set shows CHARTED, a dashed gate, a solid gate, the target gear, a slide and the compact layout in both views, and the direction check is posted with P6.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the flash audit passes on 21 or more limiter frames, top gear shows no shift look, the parallax pair proves two depths in both views, `dash_gates` passes with the matrix row updated, GPU and CPU are in budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, orch-apple-vision has run the panel, each confirmed finding is fixed, and `MERGED ArNavWayfinder` is posted.
- Done: no

## While you wait

- **The view's code.** Write the direction between two steps and the gate's floor and fades of item 3 in files without a `Painter`, then push them, so that GitHub tests them.
- **The grain.** Write it as one function: place, speed, slip angle and frame time in, both ends of the mark out.
- **The gate sheet.** Draw the next gate at 110, 95, 74, 48, 31 and 20 m in both versions with the R3.1 generator, at 1:1 and at 960x540: the evidence for open question 1.
- **UNCHARTED.** Change that state in the generator to one fading line without a delta, in both views.
- **A real light kerb.** Open the links in the R3.2 request (only search summaries were read) and in `PLATE_REFS.md`, and name one photo for Asset check's A4.
- **`RESEARCH.md`.** Write the section "Housing in the wheel delete", which it lacks, and answer RL1 to RL22 for the kerbs.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| 1. The next gate: the agreed 64 px floor, or its true size with a mark of constant size above it, the way MBUX pins its street flag over the turn? With the floor it does not grow from 110 to 74 m, and at 95 m its lintel stands 41 px above the horizon | Lead · Design, on R3.2 | 2026-12-22 |
| 2. The kerbs stand still while the road runs. May they be plain along their length and leave the picture at the bottom corners, instead of ending 7.8 m ahead in a plate with screws? The run grows from 398 to 585 px, on the hood from 304 to 608 px | Lead · Design, on R3.2 | 2026-12-22 |
| 3. Past 20° of slip the road's far end is outside the picture (1978.18 x tan 20° = 720 px). Is that wanted up to the 25° limit? | Lead · Design, on R3.2 | 2026-12-22 |
| 4. Should the road take the field of view of the game's camera (`WheelLessCockpitFOV`, `BonnetFOV`), so that a bend looks as tight in the dash as in the windscreen? | Lead · Design, on R3.2 | 2026-12-22 |
| 5. Do bytes 244 to 255 hold the world position, which way does height run, and what does a rewind do to them? | a recording from the game (item 4) | 2026-11-28 |
| 6. Does the memory live in `fh6-core`, shared with Lightpainter, or in the dash? Is it kept between sessions? | Coordinator | 2026-11-28 |
