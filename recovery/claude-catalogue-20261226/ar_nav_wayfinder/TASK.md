# ArNavWayfinder: task

## Now

- Stage: plates. R3.1 passed R0 on 2026-12-16. R3.2 turns the flat rails into light kerbs that light the road. It passed R0 on 2026-12-22 at 11:54 UTC, cockpit, hood and compact, with four changes and no new R0. Lead · Design also answered the four questions about it (items 1 and 3).
- Plates v3 failed the chat's own check (ground too dark, the gate one flat grey), so nothing is with Asset check. New plates come from the look test's parts, after R3.2.
- The code without drawing is on the branch with its tests: `road_memory.rs`, `view.rs`, `revs.rs` and `guide.rs` (`b397ab07`). `mod.rs` still draws the scaffold.
- The branch is at `2b71dac4` (2026-12-22 10:22 UTC, with `main` merged in, pushed). Recipe v3, its runtime files and a bench under `tools/bench-render/src/bin/` are uncommitted in the chat's worktree.
- Found for these pages on 2026-12-22, numbers in `AGENTS.md`. Put right since then: the gate is 1.0 m tall, the bare kerb face is dark, the memory takes the slope off. Still open: the light picture holds stones that stand still, the kerbs end 7.8 m ahead, and the memory's direction comes in steps of 0.5 m.
- Needs: Penpot now, with the 3070 for one look test; then the 3070 for the plates, a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- These pages were rewritten on 2026-12-21 from `origin/claude/dash-ar-nav-wayfinder-c8d1eb` at `6671b848`. The old ones are in `D:\FH6\dashes\ar_nav_wayfinder\archive\pages_2026-12-21\`.

## Next action

Write the kerbs and the gate's light of item 1 into the board's scripts and the recipe, with the other changes of the R0. That needs no lane, and the plates wait for it. Then render them on the 3070 in one look test (one to three minutes), with the light picture of the road without `stones` and `grit`, and draw UNCHARTED as one fading line. Hold the cockpit at 1:1 against the "You send it back when" lines of [AGENTS.md](AGENTS.md), then go on to item 2.

## Left, in order

### 1. Board R3.2, everything in one round
Lane: the 3070, Penpot, a build slot, a review
R3.2 passed R0 on 2026-12-22 at 11:54 UTC. Its four changes stand in `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2_review_orch-reviewers\FINDINGS.md`; one picture of the four goes to Lead · Design with the plates.
- Lead · Design's five points: the bare kerb face, the fade at gear and sill, one picture in a slide, feet with mph, hood and compact. Drawn on R3.2.
- The gate at its true size, so that it grows as it comes. The mark of constant size is the amber light on the road at its foot, never under 64 px wide. Nothing above the gate, where the gear stands. Its lines stay 3 px thick or more (Lead · Design, 2026-12-22, no. 138).
- In the cockpit and the compact layout, plain kerbs that leave the picture at both bottom corners: picture B of `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2\R32_ruling139.png`. They fade out before the envelope ends, so no cut edge shows. The hood keeps its end plates (Lead · Design, 2026-12-22, nos. 139 and 274).
- The gate at 110, 74, 48 and 20 m, one of them seen once (dashed) and one passed.
- UNCHARTED: one line, no gate, no target gear, and no lap delta, because no road is matched (RESEARCH 10.2 item 3).
- The colour-vision sheet again: R3.1 passed RL19 with an outer hairline at the shift, and the look test shows none. Drawn on R3.2.
- The pane for the no-wheel cockpit, and the compact 1200 x 540 layout: gear cap at least 168 px, speed at least 84 px in its own pixels (72 and 36 px over the GT-R). Drawn on R3.2.
- The road's GPU time: its pictures and its grain in a small kit build, timed by `preview-export`. Over 0.5 ms the road's texture goes first.
Done when: the points not yet drawn are drawn, Lead · Design has the picture of the four changes, the road's GPU time is known, the logo or the name TJX reads at 1:1 in every picture, and `RESEARCH.md` holds their answers and the departure from the family page.
- Done: no

### 2. Plates v4, one job on the 3070
Lane: the 3070, a review
The look test's parts in the recipe, for both views: road standing and running, the kerbs of item 1, beads and gate, and the ComfyUI photo for the road's seams and patches. One build, one contact sheet (P3, P4), one row for Asset check with every master in it and a named photo of a real light kerb. Write the verdict on v3 into `HISTORY.md` first. Before a new ComfyUI photo: the seam fix is on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first. The tiles and panoramas made between 2026-11-27 and that fix are damaged, with shards where the upscaler met leftover noise.
Done when: Asset check says PASS to every master, and Lead · Design's 1:1 look is a yes: kerb and gate beside `03-black-titanium-G04621.png`, the road beside `ref_01`.
- Done: no

### 3. Memory, camera and gate rule, tested without drawing
Lane: none
Still to write: the direction between two steps, the gate's fades and the light at its foot (item 1), the grain, and a fixture drive for the review states with one road twice, a crossing, a rewind, a slide and a hill. GitHub's `check` runs the tests.
- The view swings with the slip, up to 25 degrees. The road runs out through the soft edge of the picture, as on the slide frame `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2\R32_E_slide.png`; it is never bent back to keep its far end in view (Lead · Design, 2026-12-22, no. 140).
- One fixed camera for every car. The road does not take the game's field of view: kerbs, gates and tarmac are rendered for one camera, and the player can change that field of view (Lead · Design, 2026-12-22, no. 141).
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

- **The view's code.** Write the direction between two steps and the gate's fades and foot light of item 3 in files without a `Painter`, then push them, so that GitHub tests them.
- **The grain.** Write it as one function: place, speed, slip angle and frame time in, both ends of the mark out.
- **UNCHARTED.** Change that state in the generator to one fading line without a delta, in both views.
- **A real light kerb.** Open the links in the R3.2 request (only search summaries were read) and in `PLATE_REFS.md`, and name one photo for Asset check's A4.
- **`RESEARCH.md`.** Write the section "Housing in the wheel delete", which it lacks, and answer RL1 to RL22 for the kerbs.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| 1. Do bytes 244 to 255 hold the world position, which way does height run, and what does a rewind do to them? | a recording from the game (item 4) | 2026-11-28 |
| 2. Does the memory live in `fh6-core`, shared with Lightpainter, or in the dash? Is it kept between sessions? | Coordinator | 2026-11-28 |
