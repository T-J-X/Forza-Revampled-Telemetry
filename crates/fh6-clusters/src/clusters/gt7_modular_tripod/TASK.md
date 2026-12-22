# Gt7ModularTripod: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Thread: "Build Gt7ModularTripod dash". Branch `claude/dash-gt7-modular-tripod`, draft pull request #149.
- Board r5.1: R0 PASS (Lead · Design, 07:09 UTC). Plate v2 passed both plate checks on 12-16; plate v3 (better metal, the garage in the glass, larger lamp lenses, a logo window) is in the recipe and not rendered yet.
- Code: complete, on the shared limiter hold, limiter style, Face light and keyline. GitHub run 51019285839 is green on `ba7730af`: lint, every test, the dash gates, parity, the release tools.
- Compact layout for a car's own binnacle: R0 PASS (Lead · Design, 10:20 UTC); its hardware is in the plate recipe, so cockpit, hood and compact render in one batch, and its code is in `compact.rs`. It shows when the host gives the dash the binnacle's box as its envelope; the shared side (pull request 130 and what follows it) does not do that yet.
- Goldens on the branch still show the scaffold.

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
