# CarplayIsland: task

## Now

- Stage: board R8.3 (the film's look) passed, the code follows it, its plates in the 3070's line
- **Board R8.3 is in force** (R0 pass, full and compact, and the film yes for the whole dash: dials, pane, bar; Lead · Design, 2026-12-23 01:23 UTC, `D:\FH6\dashes\carplay_island\boards\R8_3\review_lead-design\FINDINGS.md`). It keeps the layout of R8.2 and gives it the look of TJX's film render.
- **The code follows R8.3**, first as a prototype with the real kit, since 2026-12-23 in this module. Until the new plates are in `assets/`, the dash draws its stand-ins for them.
- The plates of R8.2 passed (Asset check, 2026-12-22 16:30 and 18:29 UTC). Of these the car and the cabin scene stay; dials, pane and bar are rendered anew.
- **Both layouts are in one dash** since `7b660874`, with its row in `crates/fh6-clusters/src/binnacle.rs`.
- Passed so far: board R8.3 with its film yes (2026-12-23), the car's plates. Stage 4 comes once more, with the final plates.
- Needs: the 3070 for the timing, the goldens and a panel seat. Tests and clippy run on GitHub.

## Next action

**Stopped here on 2026-12-23, 01:46 UTC: the week's allowance is used up. After the reset, in this order:**
- **The render ran (before 02:22 UTC, `renders\2026-12-22_look-film\plates1.log`); the recipe's own gate refused it, so nothing goes to Asset check yet.** Every scene is in the cache, so both points need no card: (1) `bar.png` has its p95 at 0.268 instead of 0.195: set `LAMPS` for the bar to the mix that has the yes; (2) each dial has 0.36 to 0.43 % of its part in one even lit tone. That was the old gate: `main`'s counts such a tone only where it fills over 30 % of its smooth area, so build asset-forge from the merged branch and run it again before changing a light. The pictures lie uncommitted in `assets/clusters/carplay_island/`; do not commit them before they pass.
- GitHub's check of `2cb3c407` (`main` merged in, clippy clean and 78 tests green on the PC): read its result with `gh-check.sh`.
- The lettering picture of step 2. The changed prototype, its script and the kit copy's script are in `boards\R8_3\src\letters\` on the dash's folder on D:. Build both viewers with one kit (`kit277.sh`, then `letters_build.sh`), draw cruise and limiter with each, old above new, run the glance gate on both layouts (weight 600 in the compact layout is not measured yet), then one row to Lead · Design.

TJX, 2026-12-22 20:08 UTC, about every dash: "keep going, make them all look like the blender renders" (the film of the Bugatti; `D:\FH6\orchestrators\reviewers\film-bar\README.md`). TJX again at 20:30 UTC, in this dash's own chat, on the sheet with its three drawn parts beside the film: "Exactly looks how realistic my blender render is and for the film, for sim dash this is whet we aim for". Beside the film this dash holds half: the metal rings and the car are real, three parts still look drawn (Project Lead, 20:14 UTC). This comes before r4, the goldens and the panel.
1. **The plates.** The recipe's own full build is in the 3070's line since 2026-12-23 00:12 UTC (`ready\asset-forge-film.exe --masters carplay_island build --set carplay_island`, log `renders\2026-12-22_look-film\plates1.log`): every lamp of the glass is a picture of its own, so the balance in `LAMPS` (`carplay_island.rs`) needs no card. When it is done:
   - `git restore` the four ledgers, copy `assets/clusters/carplay_island/*.png` into a plates folder of the prototype, hold the dials against the passed ones at idle, set `LAMPS` to the mix that has the yes (`boards\R8_3\src\glassmix.py`), and draw both layouts;
   - mend two readings: the fuel value under hard braking (4.4 of 4.5) and the gear at the held shift in the compact layout at 0.43 (6.8 of 7);
   - row to Asset check with FG1 to FG12 and the film sheet, then one sheet beside the film to Lead · Design (stage 4).
   - look first at the pane's two lit corners: in the look test the light broke at both ends of each corner (0.02 to 0.04 between 0.15 and 0.31; orch-apple-vision, 01:32 UTC), because corner and sides had a lamp each. The recipe has one long lamp for all three. Take only the weights from `glassmix.py`, not its gaps.
2. **From Lead · Design's findings on R8.3:** the bar rests in a cool grey on every car (done), in the top gear it stays at rest until the limiter (was so, tested), TJX's logo at 0.55 of its light in our pictures (done). **Open:** the speed stands by its ink, because 118 falls apart into 1 18: `TextStyle::set_figures()` with `Painter::number` (`Figures::Set`, PR 277). One line in `draw.rs` as soon as that is on `main`.
   - The rev band's light stops at 0.55 in the build-up and jumps to 0.75 on the shift's first frame (RL12 as changed on 2026-12-23).
   - **The modern lettering** (`D:\FH6\orchestrators\reviewers\modern\dashes\carplay_island.md`, from TJX's "Way better font", "Just fucking modern bro"): Inter Tight 600 for gear, speed and words, `mph`, `mi`, `rpm` in lower case as on Apple's own display, the speed by its ink. A passed board keeps its letters until Lead · Design says yes to one picture, old above new: drawn with the prototype (`check_shim\proto_letters`, PR 277's kit), handed in with the film sheet. Then the board first, then the code.
   - The compact layout gets a picture at rest, on the board and in r4.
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
