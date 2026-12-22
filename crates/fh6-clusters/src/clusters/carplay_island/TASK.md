# CarplayIsland: task

## Now

- Stage: plates
- **Board R8.2 is in force:** R8.1 (R0 yes, Lead · Design, 2026-12-22 07:48 UTC) with three corrections measured on Apple's photo: the light runs through the foot of the dial, speed and gear stand on one baseline, and the speed scale has a tick every 2 mph. It is on the Penpot page and in `D:\FH6\dashes\carplay_island\boards\R8_2\`; `P2_R8_2_vs_apple.png` there lays it under Apple's display at one size.
- **The code follows R8.2** since `6a2646e3` (2026-12-22): unit tests green here, the first picture in `D:\FH6\dashes\carplay_island\renders\2026-12-22_code4\`, drawn with small preview plates.
- **The plates are final** since `3260bb88` (third card visit, 16:12 UTC) and lie at Asset check since 16:14 UTC: the last row but later ones in `D:\FH6\orchestrators\asset-check\INBOX.md`. Sheets and printed checks are in `D:\FH6\dashes\carplay_island\renders\2026-12-22_plates\`.
- **Both layouts are in one dash** since `7b660874`, with its row in `crates/fh6-clusters/src/binnacle.rs`.
- Passed so far: board R8.1 (R0, 2026-12-22).
- Needs: Asset check's answer, Lead · Design (stage 4), the 3070 for the timing, the goldens and a panel seat. Tests and clippy run on GitHub.

## Next action

Stage 4 of R8.2 is answered (Lead · Design 16:40, Asset check 16:30, 2026-12-22): dials, scale light, cabin scene, studio, metal, crystals and Inter Tight pass. Two parts came back, and both are fixed in the source: the cut edge of the pane and the island (`edge.rs`), and the car's light (`car.rs`).
1. Render the car's four pictures on the 3070 with `ready\asset-forge5.exe` (built by `build5.cmd` beside it), run the gate, and file only those four at Asset check.
2. Draw one sheet for Lead · Design with these two parts only (edge beside the sketch `renders\2026-12-22_stage4\review_lead-design\pane_now_and_direction.png`, car beside the board).
3. Then render r4 with `ready\preview-export5.exe` on the light lane and answer item 3 on it. The second direction check waits until both parts have their yes.

## Left, in order

### 1. Three corrections on board R8.1
The light through the foot, one baseline and the 2 mph ticks are on board R8.2 and in the code; what Apple's light does was measured on three of its pictures (RESEARCH.md 10.10). The numerals the light has passed stay dark, as on Apple's display (Lead · Design, 11:19 UTC). The five "send it back" lines of AGENTS.md are answered with crops on the first render with the final plates (item 3), and the lines of the frozen list that R8 changes are in `HANDOVER.md`.
- Done: yes (2026-12-22, board R8.2 and `6a2646e3`)

### 2. The plates, in one visit to the 3070
Lane: the 3070, a review
All of them are made and in git: the cabin scene and the studio, the three dials' bodies with the light in their channel, the car from above and its brake lamps. One row is at Asset check, with the named real photos and the scene's 1024 px base beside its master; one stage 4 request follows.
Done when: each plate has its PASS on A1 to A12 with its FG answers, and Lead · Design says yes to glass, metal and car beside film still `06-white-ceramic-G05692.png` and the car of reference 04.
- Done: no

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

- The typeface: R8 sets every figure in Inter Tight; R7 and the family use Saira and Titillium Web. The request on R8 lists this as a change without asking, and the answer does not name it. The R0 of R8.1 does not name it either. Lead · Design decides, at stage 4.
- The gear at cap 124 beside the speed at 80, with the driven wheels as a word under it: asked in orch-apple-vision's mailbox (2026-12-22 12:41 UTC); it stands unless the answer is no.
- The gear keeps its slow 2 Hz pulse on the limiter while only the 36 x 14 px centre piece strobes: the same question to orch-apple-vision.
- The review telemetry sets the driven wheels only on the race page, so the plain review states read FWD (`review.rs`, shared): ask its owner before the goldens.

## Next round

- A top speed in the shared trip computer (`TripTotals`), so that the mark on the speed scale outlives a restart of the dash.
