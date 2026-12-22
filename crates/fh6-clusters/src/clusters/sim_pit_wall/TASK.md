# SimPitWall: task

The dash's chat keeps this page current, at every step and before it stops. What was done is in [HISTORY.md](HISTORY.md).

| | |
|---|---|
| **Stage** | board r5b passed R0 on 2026-12-22 (07:48 UTC, full and compact); the dash is in code; the plates are being made (steps 3 and 4 of CLUSTER_PROMPT) |
| **Branch, pull request** | `claude/dash-sim-pit-wall`, draft PR #148. It holds branches that are not on `main` yet and go there first: PR #176, #177, #179, #180, #182 (the review drive) and #183 (limiter hold) |
| **Lanes it needs** | local: the granite and the plates (about 6 minutes), then `preview-export` (about 5). build: only for what GitHub cannot build |
| **Now** | paused since 11:35 UTC on 2026-12-22, until Lead · Efficiency rings (eight dashes work at a time, `DASH-PIPELINE.md`). The card job for the granite and the plates gave up its place in the line at 14:20 UTC after four hours: nothing was rendered. The last commits are saved with `[skip ci]` and have not been compiled as a whole |
| **Next action** | 1. Merge `origin/main` once. It brings the three pages a specialist wrote for this dash: take main's copies and add what this branch did since (the motion plan in SKILLS.md, this page). 2. Lead · Design's four answers of 12:35 UTC (`mail\SimPitWall.md`, questions 92 to 95) go onto the board first, then into the recipe and the code: hold-down slots in the granite rim after `ref_14`, the scales, the raised bands lit for 1.5 s, the landing tag in the rail's black window. 3. Check the pen's speed on those pages against `motion.rs`. 4. Step 3 below. 5. Push without `[skip ci]`, wait for green, then a new card ticket for the granite and the plates |

## What is left, in order

### 1. ComfyUI: the granite (step 3)
One SDXL macro of a lapped black granite surface plate, seed 650501, no seam repaint (`GRANITE` in the recipe). It is cut into the rim of the g-g bed and the two ends of the rev bed.
- Done when: Tools · Asset check has passed it (A1 to A11), it is visible as granite at 1:1 on the rim, its master is in `D:\FH6\dashes\sim_pit_wall\masters\comfyui\` and its row in `assets/clusters/sim_pit_wall/ASSETS.md`.
- Done: no

### 2. Blender: two plates and six sprites (step 4)
`plate`, `compact`, `arm`, `pen`, `slide`, `tip`, `compact_arm`, `compact_pen`, each at three light angles, by `tools/asset-forge/src/recipes/sim_pit_wall.rs`. The recipe refuses a set that breaks a brightness limit. SKILLS.md gets a Blender plan with the numbers that were measured, not the ones that were planned.
- Done when: FG1 to FG12 (`film-grade-hardware`) are answered yes at 1:1 on a posted sheet beside the film stills and `ref_14_coulter_xy_recorder_ii.jpg`; Asset check has passed all eight; Lead · Design's look check (stage 4) is a yes.
- Tell Lead · Design at stage 4 what differs from the board: the dots of the trace stay on the paper, one for each place; the trace and the power curve take the family's #00B4FF from the palette, not the board's #3B8BFF; in frame 04 the pen stands on the left, because the review packet is a left-hander.
- Done: no

### 3. The review pictures start after a practice lap
A dash that draws what it has learned is empty on its first frame. PR #182 (in this branch since `c9ea8c11`) drives a dash up to every review state if it returns `Cluster::history()`, so no shared code has to change for this dash. My own change to the shared review code is withdrawn. The Coordinator agreed on 2026-12-22 at 11:32 UTC: the lap stays in `stint.rs`, in one commit of its own on top of PR #182, with a test that no other dash drives a lap; `History` may get one more field, off by default, if its `road` function turns out not to be enough.

What to write: `history()` in `mod.rs` returns 31.6 s for the lap and 12 s for the drive's own last part, and its `road` function in `stint.rs` writes the lap into the packets of the first 31.6 s. It reads the time from the packet's own clock (`timestamp_ms` starts at 17), so it keeps no state: the G comes from the keys of `LAP`, the speed from their integral, and the gear from this table, worked out for `RPM_PER_MPH` from 2nd at 17 mph (seconds → gear): 4.52 → 3, 6.88 → 4, 10.32 → 3, 15.68 → 4, 17.10 → 3, 18.45 → 2, 20.52 → 3, 26.30 → 4. `Stint` and its ways to a state then go. The 60-frame and the held sequence still open on an empty sheet, as in the game.
- Done when: the test `a_practice_lap_fills_the_sheet_for_every_review_picture` feeds the dash through `review::Driver::settle` and passes for all four states.
- Done: no

### 4. First render and the direction check (steps 5 and 6)
- Done when: the four states, the 60-frame sequence and the held limiter are rendered at 4K with the new plates, compared with board r5b at 1:1, the checklist of `fh6-visual-review` is answered, and `DIRECTION CHECK SimPitWall` is posted.
- Done: no

### 5. Verify (step 7)
- Done when, with the real output in HANDOVER.md: the flash audit passes over a held limiter of 21 frames or more; the motion lines IM1 to IM12 are answered; the static parts keep the brightness caps over seven states; the glance test passes; the dash costs under 0.5 ms of GPU at 4K, parked and dimmed too, and under 0.3 ms of CPU on the live bench (tell TJX before it starts); the goldens on lavapipe in WSL are the same twice; GitHub's checks are green on the exact head.
- The matrix's sentence "Ten dashes have their own code today" counts this dash from its merge on.
- Done: no

### 6. Product page and handover (steps 8 and 9)
- Done when: `mockups/SimPitWall/index.html` exists; HANDOVER.md has every section of the template, the Penpot ids, the KIT GAPs by name, and the departures from RESEARCH.md.
- Done: no

### 7. Closing review, panel, merge (step 10)
- Done when: the closing checklist is answered, RL1 to RL22 included; the six seats and the checker have run on the final build; every confirmed finding is fixed; PR #177 and PR #183 are on `main`; the merge has followed rule 16 and `MERGED SimPitWall` is posted.
- Done: no

### 8. The compact layout in code
Its board and its R0 are done, and its plate and sprites come with step 2. Orchestrator · Scrim & dash fit decides how a dash is told which layout to draw; there is no such switch in the code yet, and no dash waits for it.
- Done when: the dash draws board `C01` to `C04L` in the 1200 x 540 box when the host asks for it, and the glance test passes at 0.438x, the size in the GT-R.
- Done: no

## Open questions

None that only TJX can answer.
