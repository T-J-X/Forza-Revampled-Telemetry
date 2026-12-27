# CarplayIsland: task

## Now

- Stage: plates
- Board R8.1 passed R0 on 2026-12-22 at 07:48 UTC (Lead · Design), the compact layout too, with the logo back under the car (done at 08:00). The plates come next, and stage 4 lays them beside Apple's photo. The verdict: `D:\FH6\dashes\carplay_island\boards\R8_1_review_orch-reviewers\FINDINGS.md`.
- The boards lie in `D:\FH6\dashes\carplay_island\boards\R8\` and `D:\FH6\dashes\carplay_island\boards\R8_1\`: five states, a sheet beside Apple's display, and the compact box over the GT-R. The dials on R8.1 are first Blender renders. The studies of the car and of the dial's body are in `src\` of R8 (`car_study.py`, `dial_study.py`). No plate of R8 has gone to Asset check.
- Why R8: the direction check on r3 (2026-12-22 06:28 UTC) said no to the look. The cold reviewer did not recognise a car display, no material could be named, light left the envelope, and the held limiter took 0.536 ms of GPU against 0.5. The layout and the data stay. All answers are in `HANDOVER.md` on the branch.
- The branch's head is `788bbd68` (2026-12-22 10:15 UTC, pushed): board R8.1 in code, the recipe of the car and of the dial, and the telemetry row. It holds `claude/limiter-hold` and `claude/limiter-style`, so it reaches `main` only after them. The first picture of that code (09:27 UTC) was drawn on the processor, with the board's drafts as plates; on the one of 10:14 UTC the chat still names the hard end of the highlight at the top right corner. `main` has the scaffold and four scaffold goldens.
- Passed so far: board R7 (R0, orch-apple-vision, 2026-12-15) with its studio plate (Asset check, 2026-12-15) and stage 4 (Lead · Design, 2026-12-15); board R8.1 (R0, 2026-12-22). No plate of R8.1 yet.
- Needs: the 3070 and Penpot now, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- These pages were rewritten on 2026-12-21 from `26f76cd8` and brought up to board R8.1 on 2026-12-22 (07:41 UTC). The old ones are in `D:\FH6\dashes\carplay_island\archive\pages_2026-12-21\`.

## Next action

Before the dial's plate is rendered for Asset check, put three corrections on the board first and then into `light.rs` and `geom.rs`: light the channel all the way round, so that the light runs on through the foot (99 degrees wide; the code fades it over 38); set speed and gear on one baseline (43 px apart on the board); draw a speed tick every 2 mph (`geom.rs` has them, the board has not).

## Left, in order

### 1. Three corrections on board R8.1
Lane: Penpot
R8.1 is passed and needs no new R0. Measured on its cruise state against reference 01, three things are still off. The foot is as dark as the unlit track, where the real one glows at 0.06 to 0.11; this goes into the dial's plate, so settle it before that render. Speed and gear have caps of 82 and 160 on two baselines, although the direction check asked for closer sizes on one. The speed scale has 45 ticks instead of 111. The page also holds the housing in the wheel delete, and reference 01 beside the cruise state at one scale.
Done when: each of the three corrections is on the board, or logged as deliberate; the board stands on the Penpot page; the five "send it back" lines of AGENTS.md are answered with crops; the lines of the frozen list that R8 changes (F5, F6, F8, F11, F12, F13) are logged in `HANDOVER.md` with their reasons; and each new reading (tyre load, trip, top-speed mark) names its packet field.
- Done: no

### 2. The plates, in one visit to the 3070
Lane: the 3070, a review
This runs beside item 1. One queue entry makes the car from above, the dial's body (seat, lip, light channel lit all the way round) and a preview of cruise and limiter with the new lens section. One row at Asset check, then one stage 4 request.
Done when: each plate has its PASS on A1 to A12 with its FG answers, and Lead · Design says yes to glass, metal and car beside film still `06-white-ceramic-G05692.png` and the car of reference 04.
- Done: no

### 3. Code R8.1, in one build
Lane: a build slot, the 3070
The code is on the branch since `994db548`: the scale, the ink, the glass section and the island's light. One `preview-export` (r4) with the passed plates shows whether look, light and budget are right. Without the bloom the glow stays inside the glass, and the 0.05 to 0.1 ms that the kit guide gives for one come back.
Done when: tests show the light resting on the peak through a bounce, snapping after a gap of 0.09 s, never past the data, and sharing its angle with the ink; tests hold the island at its rest width in the fast reversal of RESEARCH.md section 4 (R7: 200 px, and 182.5 without the clamp) and the rim's bend at 1.46 times its base; the scale's front stays at 0.75 at every reading, and Face light dims it; the widest and the tallest of the 91 dial logos fit the 220 x 36 zone; and on r4 nothing is lit more than 40 px outside the envelope, the island's glow has no cut at 3x, the speed is centred with one, two and three digits, and GPU p99 is under 0.5 ms in the sequence, on the held limiter, parked and dimmed.
- Done: no

### 4. Second direction check, then verify on the same build
Lane: a review, the 3070, WSL goldens
Ask the lines that were no on r3 first: V6, V10, V13, V17, V19, V20, F5, F8, F10, F12. A yes goes straight on to the rest with the same build.
Done when: a fresh cold reviewer names a car's cluster, F1 to F14 are yes with crops, orch-apple-vision has answered on the look; a low-rev car, a high-rev car and an EV read right; the flash audit passes on the held limiter; the live bench is inside the budget; four new goldens match twice on WSL lavapipe; `dash_gates` and the telemetry matrix row are current.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a panel seat, a review
Done when: every closing line is answered, the panel has run and each confirmed finding is fixed, and `MERGED CarplayIsland` is posted.
- Done: no

### 6. In the real game
Lane: TJX
Done when: fuel, tyre temperature, tyre load, trip and cylinders are checked on a full tank, after a long drive and in an EV, and each gauge is kept or falls back as RESEARCH.md section 5 says.
- Done: no

## While you wait

- Write the test that ties the scale together: band, ticks and numerals take the same head angle at every reading, on both dials.
- Read GitHub's `check` on the branch head and put right what is red.
- Hold the studio's cabin plate (seed 18203) against its 1024 px picture at 1:1: the tiles and panoramas that asset-forge made since 2026-11-27 are damaged, with shards where the upscaler met leftover noise (Project Lead, 2026-12-22 10:17 UTC).
- Work out the tach for four cars from `fh6_core::shift_sim` (low-rev, 9,000 rpm, 12,000 rpm, EV): tick count, which numerals fit at radius 165, and the angle from shift point to limiter. On r3 it was 300 rpm, 9 degrees.
- Unroll both dials of reference 01 and of the board's cruise state with `unwrap` (SKILLS.md, "Commands") and set the strips under each other: it is the evidence sheet for items 1 and 4.

## Open questions

- The typeface: R8 sets every figure in Inter Tight; R7 and the family use Saira and Titillium Web. The request on R8 lists this as a change without asking, and the answer does not name it. The R0 of R8.1 does not name it either. Lead · Design decides, at stage 4.
- How far may the gear shrink to meet the speed's baseline? About 130 is the most that fits; R8.1 has 160. orch-apple-vision decides, with item 1; the gear stays the largest.
- Does the gear keep its 2 Hz pulse on the limiter, now that the centre piece strobes? R8.1 closes the accent ring round the gear instead. On WindshieldHud's board Lead · Design let one small piece flash in place of the gear's pulse (2026-12-22). orch-apple-vision confirms it for this dash.
