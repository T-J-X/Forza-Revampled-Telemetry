# CarplayIsland: task

## Now

- Stage: plates, again for the film's look
- **Board R8.2 is in force:** R8.1 (R0 yes, Lead · Design, 2026-12-22 07:48 UTC) with three corrections measured on Apple's photo: the light runs through the foot of the dial, speed and gear stand on one baseline, and the speed scale has a tick every 2 mph. It is on the Penpot page and in `D:\FH6\dashes\carplay_island\boards\R8_2\`; `P2_R8_2_vs_apple.png` there lays it under Apple's display at one size.
- **The code follows R8.2** since `6a2646e3` (2026-12-22): unit tests green here, the first picture in `D:\FH6\dashes\carplay_island\renders\2026-12-22_code4\`, drawn with small preview plates.
- **The plates are final** and passed (Asset check, 2026-12-22 16:30 and 18:29 UTC). Since then the eleven dial pictures are packed into three, from the same renders; the proof that they show the same is in `D:\FH6\dashes\carplay_island\renders\2026-12-22_plates3\`.
- **Both layouts are in one dash** since `7b660874`, with its row in `crates/fh6-clusters/src/binnacle.rs`.
- Passed so far: board R8.1 (R0, 2026-12-22), every plate, stage 4 whole.
- Needs: the 3070 for the timing, the goldens and a panel seat. Tests and clippy run on GitHub.

## Next action

TJX, 2026-12-22 20:08 UTC, about every dash: "keep going, make them all look like the blender renders" (the film of the Bugatti; `D:\FH6\orchestrators\reviewers\film-bar\README.md`). TJX again at 20:30 UTC, in this dash's own chat, on the sheet with its three drawn parts beside the film: "Exactly looks how realistic my blender render is and for the film, for sim dash this is whet we aim for". Beside the film this dash holds half: the metal rings and the car are real, three parts still look drawn (Project Lead, 20:14 UTC). This comes before r4, the goldens and the panel.
1. **Look test:** the dial faces as wells below the rim, in its shadow, the swept part as lit glass with an edge; the pane and the small bar as thick slabs of glass with a soft reflection; one Blender scene with the film's light. Try 1 is done (`D:\FH6\dashes\carplay_island\renders\2026-12-22_look-film\try1\`, its `beside_film_a3.png` went to orch-apple-vision and Lead · Design at 21:11 UTC): rims, wells, crystals and the slab's body are as real as the film; the lit band and the pane's long edges are not. Try 2: a cut glass edge on the band that carries more light, turned lines under it, a well about 44 px deep; long near lamps for pane and bar alone, and a flat middle in the slab's mesh (its mirror has a kink). Lead · Design, 20:52 UTC: the glass may be a render, with three light keys that follow lateral G, the gleam and the rim's shadow in a pass over the figures, no live glass on top, and on the board the gear's steady sign on the limiter (the ring round it).
2. On a yes: the board (R8.3) on Penpot, then the recipe, the plates (Asset check), the code. The board also shows the gear's own sign on the limiter (RL20 as reworded on 2026-12-22; terms of orch-apple-vision, 22:09 UTC): the violet ring round it, closed and 9 px wide at the shift, stands in eight steady blocks from 103 to 120 px from the centre, each 0.66 of its share of the turn, with gaps at 12, 3, 6 and 9 o'clock. Measured in the viewer (`limiter_ring_blocks.png`): 11 px clear of the 5's corner, 3.41k light against the closed ring's 3.48k, 4.1:1 at the glance against the middle. Gear 10 is 106 px high instead of 124 and is drawn once on the board. TJX's pearl logo (`D:\FH6\shared\logos\tjx\tjx_dial.png`) stands in the logo zone instead of the Porsche. No letter is baked into a plate any more: "RPM x 1000" on the seat becomes live print or goes; the lettering itself waits for `reviewers\modern\MODERN.md`. Print, numerals and live graphics stay drawn, and each dial stays one packed picture.
3. **Graphics time:** the shift took 0.51 ms with the lean drawing (`aade9895`, `renders\2026-12-22_r4\ab2.log`); the packed dials are not measured yet. Rendered glass would take the live glass out (0.16 ms). The kit itself can draw every dash about 30 % faster: `renders\2026-12-22_r4\kit_patch\README.md`, for the coordinator.
4. Merge `main`, build `preview-export` with `--release`, render r4 (`renders\2026-12-22_r4\r4.sh`: `set`, `revs`, `looks`, and `time` with `--alone`), answer item 3 below on it, then the second direction check with its fresh reviewer (item 4).

## Left, in order

### 1. Three corrections on board R8.1
The light through the foot, one baseline and the 2 mph ticks are on board R8.2 and in the code; what Apple's light does was measured on three of its pictures (RESEARCH.md 10.10). The numerals the light has passed stay dark, as on Apple's display (Lead · Design, 11:19 UTC). The five "send it back" lines of AGENTS.md are answered with crops on the first render with the final plates (item 3), and the lines of the frozen list that R8 changes are in `HANDOVER.md`.
- Done: yes (2026-12-22, board R8.2 and `6a2646e3`)

### 2. The plates, in one visit to the 3070
Lane: the 3070, a review
All of them are made and in git: the cabin scene and the studio, the three dials' bodies with the light in their channel, the car from above and its brake lamps. One row is at Asset check, with the named real photos and the scene's 1024 px base beside its master; one stage 4 request follows.
Done when: each plate has its PASS on A1 to A12 with its FG answers, and Lead · Design says yes to glass, metal and car beside film still `06-white-ceramic-G05692.png` and the car of reference 04.
- Done: yes (2026-12-22, Asset check 16:30 and 18:29 UTC, Lead · Design 16:40 and 18:39 UTC)

### 3. The dash with the final plates, in one build
Lane: a build slot, the 3070
The code is written. One `preview-export` (r4) with the passed plates shows whether look, light and budget are right. Before the new light the held shift took 0.41 to 0.42 ms beside another job (2026-12-22); measure again with `--alone`.
Done when: the five "send it back" lines of AGENTS.md are answered with crops; the flash audit passes on bounces of 3, 5 and 8 % at 8 Hz in all three limiter styles; the glance gate, the light outside the envelope and the parts that never move are measured again; the widest and the tallest of the 91 dial logos fit the 220 x 36 zone; and on r4 nothing is lit more than 40 px outside the envelope, the island's glow has no cut at 3x, the speed is centred with one, two and three digits, and GPU p99 is under 0.5 ms in the sequence, on the held limiter, parked and dimmed.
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

- Read GitHub's `check` on the branch head and put right what is red.
- Work out the tach for four cars from `fh6_core::shift_sim` (low-rev, 9,000 rpm, 12,000 rpm, EV): tick count, which numerals fit at radius 165, and the angle from shift point to limiter. On r3 it was 300 rpm, 9 degrees.
- Unroll both dials of reference 01 and of the board's cruise state with `unwrap` (SKILLS.md, "Commands") and set the strips under each other: it is the evidence sheet for items 1 and 4.

## Open questions

- The typeface is answered: Inter Tight passed at stage 4 (Lead · Design, 2026-12-22 16:40 UTC).
- The gear at cap 124 beside the speed at 80, with the driven wheels as a word under it: yes (orch-apple-vision, 2026-12-22 20:22 UTC). Three sizes lie outside the token minimums (gear 124 of 150, speed 80 of 84, speed 944 px from the gear where 460 is the most), as on Apple's own display; orch-apple-vision asked Lead · Design for the exception at 20:22 UTC. The answer goes into HANDOVER.md.
- The review telemetry sets the driven wheels only on the race page, so the plain review states read FWD beside a Porsche logo (`review.rs`, shared): the coordinator was asked on 2026-12-22 20:50 UTC; it has to be in before the goldens.

## Next round

- A top speed in the shared trip computer (`TripTotals`), so that the mark on the speed scale outlives a restart of the dash.
