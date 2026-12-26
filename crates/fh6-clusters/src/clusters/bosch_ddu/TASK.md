# BoschDdu: task

## Now

- Stage: merged, rework
- On `main`: the rebuild (PR 8, 2026-11-28), the race page (`4540c821`, 2026-12-10) and the car-aware revs (`3d8b5b64`, merged in `08a41d8d`, 2026-12-16); nothing newer at `aa0fb3a2` (2026-12-22). The code keeps running meanwhile.
- The sign-off audit of 2026-12-01 said no, with 40 confirmed findings (issue 101). The dash merged before the six-lead panel existed.
- Measured on 2026-12-22 on Bosch's photo, turned to a front view: our outline, lights, gauge, horizon, beam and print are not the DDU 10's (AGENTS.md, "Who you are"). RESEARCH.md calls most of them matched, and is wrong there.
- **Two limiter changes, neither of them this dash's to code.** The car-aware revs passed Lead · Design's R0 on 2026-12-22. The limiter's own look (AGENTS.md, "The rev limiter") passed as a drawing the same day and is built on `claude/limiter-look-strip` (PR 231). One change panel covers both (HANDOVER heading "Change panel: car-aware revs"), and the goldens are rewritten there.
- **No chat and no branch yet.** orch-motorsport wrote the start card on 2026-12-22 (`D:\FH6\orchestrators\orch-motorsport\START-BoschDdu.md`): branch `claude/rework-bosch-ddu`, mailbox `D:\FH6\orchestrators\mail\BoschDdu.md`, start after RackFocus, Gt7ModularTripod, SimPitWall and SimInputTrace have merged, or earlier if Penpot and memory are free.
- GPU 0.272 ms p50 and 0.275 ms p99 (2026-12-01); DESIGN_BAR records frames over 0.5 ms while dimmed.
- Needs: Penpot and a review, then the 3070, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 from `9cdcf267`. The old ones are in `D:\FH6\dashes\bosch_ddu\archive\pages_2026-12-21\`.

## Next action

Draw board v3's front view in Penpot on the photo's lines, the outline first, then lights, gauge, horizon, beam and print. The photo's front view laid over it at one screen size, with nothing more than 4 px off, proves it.

## Left, in order

### 1. Board v3: everything in one R0
Lane: Penpot, a review
One request to Lead · Design, each picture with the photo's front view beside it. It names `ddu10_press.jpg` and asks for the recreation terms (AGENTS.md, "Settled decisions"). Lines that AGENTS.md does not give, in px from the screen's top left corner:

| Part | Photo | Ours today |
|---|---|---|
| Glass edge | 780 x 521; the brow one arc of R 1760, its crest 94 above the screen; lower corners R 29 | 798 x 536; a rise of 10, crest 106 above; R 44 |
| Top lights | pitch 36, 64 between groups, the middle of the row 64 above the screen | 38, 66, 80 above |
| Side lights | the first level with the screen's top edge (y 3), pitch 36 | the first 18 above it, pitch 38 |
| Gauge | centre y 190, scale ring r 135, closed hairline r 141, horizon 33 under the centre | y 165, r 114, none, 48 |
| Band | 16 solid, then 18 falling inwards, a white hairline on its outer edge | 22 wide, no hairline |
| Fuel ring | 270 degrees from half past seven, like the rev gauge | a full circle from twelve |
| Beam | 43 wide at the horizon (y 223), 235 at the foot | 64 and 240 |

- **Four free-roam states and the race page.** PEDALS and ENGINE read 1.5 to 1.6:1 at the glance today. The scale numerals are twice the photo's size, which cost the ring its room. Brighter print may let them shrink: give the ring all that the 2.5:1 glance leaves, and log the rest as a departure.
- **Four rev pictures:** rest, build-up, shift, limiter, the last in Strobe, Breath and Steady as ruled.
- **New on this board:** the gear carries a steady sign on the limiter, at 3:1 at the glance (RL20 as changed on 2026-12-22): here the two white LEDs sit above the screen, away from the gear, so they are not that sign. The end of the rev band may rest in a bounce as a needle may (RL13, the notes on needles) (Lead · Design, 2026-12-22 21:34, on the frames of PR 231).
- **The last build-up, the shift and the limiter stand on this board once more in the palette of a red brand,** the Porsche one, because the game gives `primary` the car's own colour (Lead · Design, 2026-12-22 22:55).
- **The limiter's red at the glance:** at 0.60 of the alarm red the eight lights read under 3:1, and more would take the white cores under 3:1 beside them. This board brings both to 3:1. The small captions, and the ENGINE column, which reads cramped, get more size or room (the blind reader and the change panel of PR 231, 2026-12-22).
- **The lit lights:** the kit draws them, each a flat, even core with square ends, a halo of at most 6 px that ends before the metal, and no light on the brow. The dark windows stay in the plate. Spec 6.1 gives way to the photo (Lead · Design, 2026-12-22, no. 88). With that halo a light is 33 px wide at the photo's size and 40 px at 28: both fit RL13's box of 42.
- **The figures:** regular Saira for rpm, speed and lap times, spaced so that they stand 0.95 of their height apart, as on the photo. Show it with this board (Lead · Design, 2026-12-22, no. 89). Built on 2026-12-22 for all figures, the gear included, after TJX's "Way better font".
- **The layouts in the car.** Lead · Design, 2026-12-22 07:58: a car gets the full layout where it reads at its size there, by the glance gate (gear 7:1, every live figure 4.5:1), and the compact one elsewhere. By cap height only the Alpine takes ours (`D:\FH6\orchestrators\scrim\compact\FULL-LAYOUT-FITS.md`), because our smallest live figure has cap 18. Draw the small figures larger: cap 21 is the least for the Skyline (scale 0.85), 27 for the Subaru (0.66). Read the board at those scales. The GT-R (0.43) and the 992 (0.44) need the compact layout in any case.
- **The compact layout** in the 1200 x 540 box: gear cap at least 168, speed at least 84, anything read at least 42, all light inside, over the GT-R at 1:1 and over the Subaru.

Done when: Lead · Design says yes (R0) to all of it, headings read 4.5:1, the Porsche logo or the name TJX reads at 1:1, and the same sheet shows the lit lights, the figures and the bevel's light (item 3) as ruled.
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
Merge a `main` that holds the limiter look (PR 231) first. It edits this dash, so the goldens are rewritten once. Also: true steps for the ninth and tenth light; on a gear change the lights fall straight to the data; the tick and the red zone end at the car's own limiter, not at the next thousand; the band turns back on the release frame, and on the limiter it reads the kit's `sig.limiter_held` (PR 183; test: revs bouncing 3% at 8 Hz); the ring's print at the level R0 gives it (p95 0.206 today, over the cap); 70 rpm of hold from the shift point on for the rpm figure and the band's end, because the figure flips between 8560 and 8620 at a held shift; the power figure changes at 8.6 Hz in a deep bounce: hold it at its highest while `sig.limiter_held` (the blind reader and the change panel of PR 231, 2026-12-22); the shared Face light setting, which the recreation terms need.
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

## While you wait

- Write the outline into `housing_outline()` and `GEOM`, the five bands into `body_profile()`, and change their tests (`the_outline_has_the_arch_the_corners_and_the_edges`, `the_profile_climbs_from_the_back_round_to_the_pocket`). GitHub compiles and tests them at the first push.
- Write the code of item 4 that no board decides, with its tests: the light steps, the limiter tick and red zone, the band's release.
- Turn `ddu11_press.png` to a front view too. What both units share is the page's own form; what only one shows is that photo's.
- Make the sheets every gate asks for: photo, board and render at one screen size; the outline overlay; the bevel's level round the case at 12 points; the corner at 4x beside the film's black titanium.
- Draft the answers to the 40 findings of issue 101 in HANDOVER.md: which one board v3 settles, which one the code settles, which one goes to Lead · Design.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May this dash's full closing panel also cover the car-aware revs and the limiter picture, as ruled for RetroCyber on 2026-12-22? It would save one panel. | Project Lead | 2026-12-22 |
