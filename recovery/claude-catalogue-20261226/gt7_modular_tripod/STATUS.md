# Gt7ModularTripod (#40, Motorsport): status, 2026-12-22 11:35 UTC (saved and paused until the usage reset at 13:00 UTC)

**Owner:** its build chat, [Build Gt7ModularTripod dash](#local_ec955651), until the merge. Orchestrator · Motorsport directs it.
**Branch:** `claude/dash-gt7-modular-tripod`, draft pull request #149, saved with `[skip ci]`, so its last two commits are not checked yet.
The current rule files, research and history are the ones in the repository on that branch; `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md` in this folder are copies of 2026-12-01.

## Stage by stage
| Step | State |
|---|---|
| Research, benchmarks, reuse | done |
| Board, cockpit and hood (r5.1) | R0 PASS, Lead · Design, 12-22 07:09 |
| Board, compact layout for a binnacle | R0 PASS, Lead · Design, 12-22 10:20 |
| Plate v2 | passed both plate checks on 12-16; v3 replaces it |
| Plate v3 (cockpit, hood, compact in one batch) | recipe pushed; held until Lead · Design has answered questions 1 to 7 on ten details measured on GT7's stills, as two of them change the plate |
| Code, full layouts | done; GitHub green on `9bc22fe5` (run 51033295734) |
| Code, compact layout | pushed in `30b8f8a1`; GitHub run 51042259203: all green but one unit test, whose own measure was wrong; corrected, not checked yet |
| First code render, direction check | waits for plate v3 |
| Verify, handover, closing review, panel, merge | after that |

## What it waits for
1. The usage reset at 13:00 UTC (Lead · Efficiency, 11:32). No ticket and no seat is held meanwhile.
2. Lead · Design's answers to questions 1 to 7.
3. A build slot on this PC for `asset-forge` and `preview-export`, then the graphics card, about 5 minutes.
4. For the merge: pull requests 176, 177, 180 and 183 on `main`.

## Next step
1. Push once without `[skip ci]` and read GitHub's check.
2. Check the ten measured details on the photos, then one sheet for Lead · Design before the plate: r5.1, r5.1 with the ten details, GT7's ref_12, at one dial size, in cruise and at the shift, with questions 1 to 7. The list is in `TASK.md`, "Next action", on the branch.
3. Each yes into the board, the code and the recipe; then the plates.
