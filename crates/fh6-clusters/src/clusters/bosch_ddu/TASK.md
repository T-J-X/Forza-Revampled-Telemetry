# BoschDdu: task

## Now

- Motorsport rework on signed `7b2a3ed1`. Owner is orch-motorsport. The isolated source study is on `codex/qualify-bosch-ddu-7b2a3ed1`, with no new PR. Issue #101 closed into #290. The 40 findings still need answers and the first full panel is outstanding.
- The running dash includes the original build (PR 8), race page, car-aware revs and PR 231 limiter look. Preserve the 22 December approvals on the revs and the limiter drawing and the combined change panel in HANDOVER. The full rework still needs its own R0.
- Board v3 is next. Bosch Motorsport’s DDU 10 photograph is registered and its lamp arc, joint, gauge and horizon are measured in [HISTORY.md](HISTORY.md). RESEARCH still needs item 2. The original Penpot page and a first race board are needed.
- Item 4 has a signal and angle study under `#[cfg(test)]` only. It leaves the active drawing, Forge recipe, plates and goldens intact.
- GPU 0.272 ms p50 and 0.275 ms p99 (2026-12-01); DESIGN_BAR records frames over 0.5 ms while dimmed.
- Remaining gates include the Penpot board, R0, plate and stage 4 reviews, live bench, WSL goldens and panel. The cloud study supplies no hardware result.
- These pages were rewritten on 2026-12-21 from `9cdcf267`. The old ones are in `D:\FH6\dashes\bosch_ddu\archive\pages_2026-12-21\`.

## Next action

Draw board v3 in Penpot over `ddu10_press.jpg` at 624 × 374 screen size. Trace the joint and the glass edge separately, especially the lower right near (674,405) relative to the screen. Keep the full glass outline within 4 px of its own edge in the photo. Follow the arched top row and label both gauge rings. Show the proposed 36/64 lamp spacing beside the existing 38/66 at R0.

## Left, in order

### 1. Board v3: everything in one R0
Lane: Penpot, a review
One request to Lead · Design, each picture with the photo's front view beside it. It names `ddu10_press.jpg` and asks for the recreation terms (AGENTS.md, "Settled decisions"). Lines that AGENTS.md does not give, in px from the screen's top left corner:

| Part | Photo | Ours today |
|---|---|---|
| Glass edge | 780 x 521; the brow one arc of R 1760, its crest 94 above the screen; lower corners R 29 | 798 x 536; a rise of 10, crest 106 above; R 44 |
| Top lights | pitch 36, 64 between groups, the middle of the row 64 above the screen | 38, 66, 80 above |
| Side lights | the first level with the screen's top edge (y 3), pitch 36 | the first 18 above it, pitch 38 |
| Gauge | centre y 190, scale ring r 135, closed hairline r 141, horizon 33 under the centre | y 165, r 115, none, 48 |
| Band | 16 solid, then 18 falling inwards, a white hairline on its outer edge | 22 wide, no hairline |
| Fuel ring | 270 degrees from half past seven, like the rev gauge | a full circle from twelve |
| Beam | 43 wide at the horizon (y 223), 235 at the foot | 64 and 240 |

- **Four free-roam states and the race page.** PEDALS and ENGINE read 1.5 to 1.6:1 at the glance today. The scale numerals are twice the photo's size, which cost the ring its room. Brighter print may let them shrink: give the ring all that the 2.5:1 glance leaves, and log the rest as a departure.
- **Four rev pictures:** rest, build-up, shift, limiter, the last in Strobe, Breath and Steady as ruled.
- **New on this board:** the gear carries a steady sign on the limiter, at 3:1 at the glance (RL20 as changed on 2026-12-22): here the two white LEDs sit above the screen, away from the gear, so they are not that sign. The end of the rev band may rest in a bounce as a needle may (RL13, the notes on needles) (Lead · Design, 2026-12-22 21:34, on the frames of PR 231).
- **The last build-up, the shift and the limiter stand on this board once more in the palette of a red brand,** with TJX’s pearl on the chin, because the game gives `primary` the car's own colour (Lead · Design, 2026-12-22 22:55).
- **The limiter's red at the glance:** at 0.60 of the alarm red the eight lights read under 3:1, and more would take the white cores under 3:1 beside them. This board brings both to 3:1. The small captions, and the ENGINE column, which reads cramped, get more size or room (the blind reader and the change panel of PR 231, 2026-12-22).
- **The lit lights:** the kit draws them, each a flat, even core with square ends, a halo of at most 6 px that ends before the metal, and no light on the brow. The dark windows stay in the plate. Spec 6.1 gives way to the photo (Lead · Design, 2026-12-22, no. 88). With that halo a light is 33 px wide at the photo's size and 40 px at 28: both fit RL13's box of 42.
- **The figures:** regular Saira for rpm, speed and lap times, spaced so that they stand 0.95 of their height apart, as on the photo. Show it with this board (Lead · Design, 2026-12-22, no. 89). Built on 2026-12-22 for all figures, the gear included, after TJX's "Way better font".
- **The layouts in the car.** Lead · Design, 2026-12-22 07:58: a car gets the full layout where it reads at its size there, by the glance gate (gear 7:1, every live figure 4.5:1), and the compact one elsewhere. By cap height only the Alpine takes ours (`D:\FH6\orchestrators\scrim\compact\FULL-LAYOUT-FITS.md`), because our smallest live figure has cap 18. Draw the small figures larger: cap 21 is the least for the Skyline (scale 0.85), 27 for the Subaru (0.66). Read the board at those scales. The GT-R (0.43) and the 992 (0.44) need the compact layout in any case.

Done when: Lead · Design says yes (R0) to all of it, headings read 4.5:1, TJX’s own white pearl reads at 1:1, and the same sheet shows the lit lights, the figures and the bevel's light (item 3) as ruled.
- Done: no

### 2. RESEARCH.md: the housing section and the wrong rows
Lane: none
orch-motorsport approved orch-scrim's draft on 2026-12-22 with one sentence to change; the start card has the new wording. Land it in one commit with the corrected rows 1, 3, 6 and 8 and changes H, K and L.
Done when: RESEARCH.md has "Housing in the wheel delete", every row holds the measured number and how it was measured, and change K describes the ruled limiter.
- Done: no

### 3. Plates: case, joint, windows and trough in one render
Lane: the 3070, a review
One scene, three keys, one row to Tools · Asset check with the FG1 to FG12 answers and the FG1 sheet, then stage 4 on the same files. Lit lights need no pass, because the kit draws them. The bevel has the photo's own levels, by rule A: 0.26 at the top and left, 0.05 at the right, 0.03 at the foot, no outline anywhere. The chamfer of the scrim follows the same light (Lead · Design, 2026-12-22, no. 87). Send orch-scrim the new outline and these levels as soon as item 1 has its R0: its case and plate wait for them.
Done when: Tools · Asset check passes masters of 3840 px or more on all three keys, Lead · Design passes stage 4, and a 1:1 sheet beside the photo and the film's black titanium shows no flatter part.
- Done: no

### 4. Code: boards and plates in one change
Lane: none
Keep PR 231’s approved brow and core clock. After R0 and stage 4, check the ten true steps, immediate gear-change response, one tick at the actual cut, red ending there and a band that takes `sig.limiter_held` and releases with the cue. The 50 ms tracking window used in `board_v3.rs` covers the review pull. Check slower changes and irregular packets before adoption. Check the final tick against nearby ticks and the cap spacing at high odd-thousand scale ends. With the current cap widths on R135 an 8,740 cut overlaps the ordinary 8,750 mark by 1.79 px. Resolve that pair at R0, preserving the true cut.

Still to do after approval are the ring print (p95 0.206 at audit), 70 rpm hold from shift on for the digits and band end, peak power during `sig.limiter_held` and shared Face light. Retest the 8,560 to 8,620 rpm wobble, 3% bounce at 8 Hz and 8.6 Hz power flicker from the change panel.
Done when: the render matches the boards, the dash's tests and `dash_gates` pass, and both flash audits show only the strobe.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: a low-rev, a high-rev and a top-gear picture are read; the live bench stays under 0.5 ms active, parked and dimmed; all goldens match twice on WSL lavapipe.
- Done: no

### 6. Closing review, first panel, merge
Lane: a review, a panel seat, WSL goldens
The first panel takes `bosch_ddu` off the list `BEFORE_THE_PANEL` in `crates/fh6-clusters/tests/review_panel_gate.rs`, or the gate fails.
Done when: every finding of issue 101 is fixed or answered, orch-motorsport's gate and the six-lead panel are all yes, and `MERGED BoschDdu` is posted.
- Done: no

### 7. Compact layout after the full rework merges

Draw the 1200 × 540 layout with all light inside, gear cap at least 168, speed 84 and other readings 42. Show it over the GT-R at 1:1 and the Subaru. It needs its own R0 under [the shared fit rule](../AGENTS.md#6-cockpit-scrim-and-fit).
- Done: no

## While you wait

- Write the outline into `housing_outline()` and `GEOM`, the five bands into `body_profile()`, and change their tests (`the_outline_has_the_arch_the_corners_and_the_edges`, `the_profile_climbs_from_the_back_round_to_the_pocket`). GitHub compiles and tests them at the first push.
- Make the sheets every gate asks for: photo, board and render at one screen size; the outline overlay; the bevel's level round the case at 12 points; the corner at 4x beside the film's black titanium.
- Draft the answers to the 40 findings of issue 101 in HANDOVER.md: which one board v3 settles, which one the code settles, which one goes to Lead · Design.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May this dash's full closing panel also cover the car-aware revs and the limiter picture, as ruled for RetroCyber on 2026-12-22? It would save one panel. | Project Lead | 2026-12-22 |
