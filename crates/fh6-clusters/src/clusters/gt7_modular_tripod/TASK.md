# Gt7ModularTripod: task

## Now

- Stage: plates
- Source check on 2026-12-28 against `383fa6c9`. Run `cargo test --locked -p fh6-clusters --lib gt7_modular_tripod` and `cargo test --locked -p asset-forge --bin asset-forge recipes::gt7_modular_tripod::tests`. The 0.86 strip is exercised in a test rig only. A full strip one rpm before shift must leave the suggestion blank. The 60-frame comparison checks the tach value before drawing. Inspect both painted band ends separately.
- Keep the current 0.93 setting, 276° dials and white digit as references while qualifying the changes below. Recover the matching `gt7mt_pit_garage_base.png`, `gt7mt_pit_garage.png` and `gt7mt_pit_garage.fp` from the look 5 texture cache before reusing its garage. Check the new black digit against the actual tile in each light. Use 4.5:1 after blur and include gear 10.
- Board r5.1 passed its R0 on 2026-12-22 at 07:09 UTC, and plate v3 may go. r5 was held at 06:42.
- Plate v3: five look tests are posted. Look 5 (08:48 UTC) has the final light and the garage made in ComfyUI, and the chat chose masters at 3x. A soft streak still runs between 80 and 100, one beside the 5, and one in both upper corners of the page window. No full render is posted.
- Pushed (PR 149, `ba7730af`, 09:12 UTC): the code of both views and the six pages, its tests, and the recipe of plate v3. GitHub's check is green on that head (run 51019285839): fmt, clippy, all tests, `dash_gates`. No render of this code is posted, and goldens and live bench are still to do.
- The runtime plates on the branch are still v2 (`4d28de08`). At 09:34 UTC the chat committed its own README, HISTORY, RESEARCH and three pages there (`872a7309`): whoever merges second joins them with these by hand.
- The compact layout is drawn: six states inside the GT-R's own binnacle at real size, posted at 09:50 UTC (`D:\FH6\dashes\gt7_modular_tripod\boards\compact\sheet_gtr_1to1.png`). It passed R0 at 10:20 UTC, all four answers yes, with the name TJX one weight heavier. The plate may render cockpit, hood and compact in one batch.
- Measured on GT7's own stills on 2026-12-22: ten details in which r5.1 differs from GT7 ([AGENTS.md](AGENTS.md), "Who you are"). Lead · Design ruled on five of them the same day, and on the steering dot, the tyre block and the garage (items 1 and 2). Two of the five change the plate: the dials' sweep and the red tile. The other five details are still to ask (item 1).
- Needs: the 3070 and a review, then Penpot, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 and again on 2026-12-22. The older ones are in `D:\FH6\dashes\gt7_modular_tripod\archive\pages_2026-12-21\`.

## Next action

Put the answers that change plate v3 into its recipe before the full render: the dials' sweep of 270 degrees and the red tile for a black digit (item 2). It needs no lane: GitHub compiles the recipe and runs its tests at every push. Beside it, draw the one picture of the pod for Lead · Design (item 1). Proof: a green run on the pushed head with both answers in the recipe.

## Left, in order

### 1. The answers on the board, and the points still open
Lane: a review
Draw each answer into the board's source, `gt7mt_board_r51.mjs.txt`:
- the strip starts at 0.86 of the shift point, with the two other GT7 dashes (Lead · Design, 2026-12-22, no. 100), as one shared constant (no. 86);
- speed and gear in one wide face, the same on all three GT7 dashes: Michroma, widened 1.25 times, stroke at 0.13 of the height (no. 91). One picture of the pod is enough for Lead · Design, no new round (Lead · Design, 2026-12-22, no. 101);
- the digit in the gear+1 box is black on GT7's red (Lead · Design, 2026-12-22, no. 103);
- printed red lies on the band at rest, at a luminance of 0.10, over the full band width, from the live shift point to the limiter. It is TJX's red arc (Lead · Design, 2026-12-22, no. 104);
- the steering dot comes back, in white with the fixed grey centre mark, on the strip's bow. It reads the steering and never the revs (Lead · Design, 2026-12-22, no. 105);
- the tyre block gets a page of its own, the seventh, as TJX's override names it: GT7's car of two arcs and a capsule with four white pills (Lead · Design, 2026-12-22, no. 106). ref_03 shows it at the lower left.

Five details have no answer yet, all live only: a run that turns from red to lilac; the hairline with three ticks between the numerals; tach numerals at cap 26; the pedal bracket between bar and page with three marks; ten fine ticks on the boost gauge's vacuum side. Ask for a yes or no on each, and for the word on AGENTS.md's unlogged departures, in the request that brings the picture of the pod.
Done when: Lead · Design has the picture of the pod and has answered each open point yes or no, and each yes is in the board's source with r4's limiter box unchanged.
- Done: no

### 2. Plates v3, to the film's bar
Lane: the 3070, a review
One job for both views, the box and the red tile. Three answers go into the recipe first:
- the sweep is 270 degrees from 225 instead of 276 from 222: `SWEEP` in the recipe, `START_DEG` and `SWEEP_DEG` in `geom.rs`. It comes with the next render of the plate, which is this one, and not for its own sake: three degrees at each end are not worth a render (Lead · Design, 2026-12-22, no. 102);
- the red tile is GT7's red, bright enough for the black digit of item 1;
- the pit garage that the metal mirrors is the ComfyUI asset, so the rule of one own ComfyUI asset per dash is met. It stays: it was made without the seam repaint, so it is not damaged. Its 1024 px base lies beside it at stage 4, as for every picture (Lead · Design, 2026-12-22, nos. 107 and 276).

Cure first what the Blender plan lists: strips behind the numerals, and dial windows without depth. Take in Lead · Design's two fixes of 2026-12-16: a turned streak along the lip, and a roll-off that starts early enough that no pixels pile up under the cap.
Done when: a sheet with the film still, a photo of turned steel and our crop at one scale is posted, and Asset check and Lead · Design pass the plates.
- Done: no

### 3. Take the answers into the code
Lane: none
The code builds and its tests pass on GitHub. Two of them carry GT7's name and hold our values: `the_alert_progress_is_gt7s` 0.93 and `the_dials_turn_gt7s_276_degrees` 276. Set them to 0.86 and 270 (items 1 and 2). For a limiter of 8,000 (shift 7,760) a start of 0.86 gives 0.300, 0.577 and 0.761 at 7,000, 7,300 and 7,500 rpm; at 270 degrees 67 mph on 200 is 90.45 degrees past the start. Add one test: each band ends within 1 mph or 100 rpm of the packet's value. Write the black digit, the printed red, the steering dot and the seventh page as item 1 has them. Check the four live fixes by the blur gate: the LAP gap on its red tile at 4.5:1 (it was 3.9; the code has a darker tile), the gear+1 digit at 4.5:1 (it was 3.9 in white; black on GT7's red reads 5.0:1), the G figure one step heavier (4.4), the G ring labels at 0.60 (1.9). Once PR 180 is on `main`, add the dash to `common::face_light::supported` and to its test's `LISTED` (Coordinator, 09:07 UTC).
Done when: the tests hold the answers of items 1 and 2, and GitHub's check is green on the pushed head.
- Done: no

### 4. Both views over plates v3
Lane: the 3070
One export with every state and page of both views. Look at the speed scale too: it grows when a car's gearing is learned, and its numerals must not slide in the middle of a pull.
Done when: the export matches `r51_cockpit_sheet.png` and `r51_hood_sheet.png` with each yes of item 1, speed and gear read over a white bonnet, every part shows a real value or is hidden, and the direction check beside ref_12 is posted.
- Done: no

### 5. The compact layout
Lane: Penpot, a review
It is on a board, and its R0 was asked on 2026-12-22 at 10:03 UTC. Once it passes, its plate goes into the one job of item 2.
Done when: the layout of the shared rules for small binnacles has passed on the board and is in code.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the held limiter passes the flash audit over 21 frames or more with only the tip flashing; no band ends more than 1 mph or 100 rpm from its figure in the sequence; 8 blind frames read right; a car with no shift cue and top gear behave; the bench is inside the budget; goldens match twice on WSL.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: `HANDOVER.md` lists every departure with Lead · Design's answer, every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED Gt7ModularTripod` is posted.
- Done: no

## While you wait

- Take the full `RESEARCH.md` by path from `ad1b3951`, add the measurements as section 12, and correct section 1, point 11 (the digit in the red box is black) and section 4 (the start is 0.86, the sweep 270 degrees). To repeat the measurements in ref_03, 06, 10, 11 and 12 (1920 x 800): tach centre (1408.0, 553.1), speedometer (512.0, 553.1), outer radius 172.2 px, 0 at 225 degrees clockwise from 12 o'clock, 1 px is 1.393 px at 4K.
- Take the strip's start in `rev.rs` off the token `stage3`, which other dashes share: it is 0.86 from the one constant of the three GT7 dashes (shared code, so ask the coordinator for it).
- Write the printed red in `dials.rs` (item 1), and the hairline and the three tick lengths ready for their answer.
- In the recipe, raise the frames of the logo, odometer and drivetrain windows to 3.3 px and move the garage's tubes off the numerals; a CPU draft at 16 samples shows both.
- Lay the real ring that look 4 was judged by (a Lexus LFA's) beside film still 03 and our crop at one scale, for the FG1 sheet.
- Look for one video of GT7's Normal View at 60 frames a second and count what no still shows: how fast the strip blinks at its top, and what the dials do in the first second of a race.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which of the five details that item 1 still lists does the dash take, and are the departures that AGENTS.md calls not logged accepted? | Lead · Design, with the picture of the pod (item 1) | 2026-12-22 |
| 8. What turns the panel's pages? The code has a saved setting and one jump, to BRAKE on a locked wheel. Is that enough, as the game sends no D-pad? | the coordinator | 2026-12-01 |
| 10. When are the slip, kerb, fuel, distance, handbrake and lap fields checked in the real game? The throttle bar's red share waits for it. | the coordinator | 2026-12-22 |

## Recovered branch checkpoint (historical)

Preserved for continuity. The instructions above include the later board and review work; old commands, dates, and reported completion below are historical, not new authorization or proof of a current pass. Verify against the current tree and live review evidence.

## State on 2026-12-22

- Thread: "Build Gt7ModularTripod dash". Branch `claude/dash-gt7-modular-tripod`, draft pull request #149.
- Board r5.1: R0 PASS (Lead · Design, 07:09 UTC). Plate v2 passed both plate checks on 12-16; plate v3 (better metal, the garage in the glass, larger lamp lenses, a logo window) is in the recipe and not rendered yet.
- Code: complete, on the shared limiter hold, limiter style, Face light and keyline. GitHub run 51042259203 on `30b8f8a1` (with the compact layout): lint, the dash gates, every other test, parity and the release tools are green; one unit test of this dash failed, `rl13_the_strobe_changes_a_box_of_at_most_42_px`. The fault was in the test (it took the kit's bounds of an arc, which leave room for round ends, 51 px, for the tip's five lenses, 34 px with their glow). It is corrected in the commit after that one, which has not been compiled yet.
- The plate recipe also keeps what SDXL drew before the 4x model (`gt7mt_pit_garage_base.png`), for the asset check A12. Not compiled yet either.
- Ten details in which r5.1 differs from GT7 were measured on GT7's own stills by the page writer of the "Project folder organization" chat (12-22): see "Next action".
- Compact layout for a car's own binnacle: R0 PASS (Lead · Design, 10:20 UTC); its hardware is in the plate recipe, so cockpit, hood and compact render in one batch, and its code is in `compact.rs`. It shows when the host gives the dash the binnacle's box as its envelope; the shared side (pull request 130 and what follows it) does not do that yet.
- Goldens on the branch still show the scaffold.

## Next action (saved 2026-12-22 11:35 UTC, at the week's usage limit)

1. Push once without `[skip ci]` and read GitHub's check: the strobe test and the recipe's base picture are unchecked.
2. Before plate v3 is rendered: check the ten measured details on the photos (`ref_02`, `03`, `04`, `06`, `10`, `11`, `12` in `D:\FH6\dashes\gt7_modular_tripod\research\references\references\`), then send Lead · Design one sheet with questions 1 to 7: r5.1, r5.1 with the ten details, and GT7's ref_12, at one dial size, in cruise and at the shift. Two answers change the plate: the dials' sweep (270 degrees, not 276) and the red key (bright enough for a black digit). The others are live: the strip's start (0.86 of the shift point, not 0.93), one colour that turns from red to lilac, speed and gear in one wide face, a hairline with three ticks between the numerals, tachometer numerals at cap 26, printed red on the band from the shift point to the limiter, the pedal bracket between bar and page with three marks, ten fine ticks on the boost gauge's vacuum side. The pages that measure them: `AGENTS.md`, `SKILLS.md` and `TASK.md` of this dash on `main` once that chat has merged them, until then in its worktree `project-folder-org-7c7149`.
3. Take each yes into the board's source, the code (`geom.rs`, `rev.rs`, `dials.rs`, `pod.rs`, `display.rs`), its tests (`the_alert_progress_is_gt7s`, `the_dials_turn_gt7s_276_degrees`) and the recipe.
4. Then the programs, built on this PC in the build lane (`asset-forge` and `preview-export`, release), the plates, all three layouts in one batch, and step 5 below.

## What is left, in order

| # | Step | Done when | Done |
|---|---|---|---|
| 1 | Research, benchmarks, reuse, departures | `RESEARCH.md` §1 to §10 | yes |
| 2 | Penpot board, both views, R0 | r5.1 R0 PASS | yes |
| 3 | ComfyUI garage, computed matrix | `ASSETS.md` rows, masters on D: | recipe yes, final render no |
| 4 | Plate v3 in Blender | rendered at 3x; caps hold on all three keys (0.35 and 0.195); Tools · Asset check PASS and Lead · Design's look check at 1:1 | no |
| 5 | First code render and direction check | `preview-export` review set, the four live fixes of R0 measured (gap figure 4.5:1, box digit 4.5:1, G figure one step heavier, G ring labels 2.5:1), `DIRECTION CHECK Gt7ModularTripod` posted, also with a round or square badge and with the name TJX | no |
| 6 | Compact layout for the binnacle | drawn again on the board for the 1200 x 540 box (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`), R0, then code; its first picture needs the host's side and is a round of its own after the merge | board, R0 and code yes, picture no |
| 7 | Verify | GitHub green on the exact head; GPU under 0.5 ms in both views; goldens written and checked twice on lavapipe; live bench (tell TJX first); flash audit over 21 or more limiter frames; blind set; OSD row and thumbnail | tests yes, the rest no |
| 8 | Handover, product page, closing review | `HANDOVER.md` with the DGM and IM lines and the run number; `READY FOR GATE` in `mail\orch-motorsport.md` | no |
| 9 | Gate, six-lead panel, merge | root `AGENTS.md` rule 16, `MERGED` posted, rule 17 | no |

Shared changes this dash waits for or asks for:
- Pull requests 176, 177, 180 and 183 (keyline, limiter style, Face light, limiter hold) are merged into this branch and must reach `main` first.
- Once Face light is on `main`: add `ClusterTheme::Gt7ModularTripod` to `common::face_light::supported` and to its test's `LISTED` (the coordinator's yes, 2026-12-22 09:07 UTC).
- To ask later: a per-car store for what a full pull showed about boost (it lives only as long as the dash), and a race review set for the LAP page.
- After check C in the real game: switch on the throttle bar's red share (`THROTTLE_CUT` in `lamps.rs`).

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
