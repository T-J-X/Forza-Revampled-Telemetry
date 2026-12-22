# Gt7ModularTripod: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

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
