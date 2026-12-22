# AmgMbuxClassic: task

The dash's chat keeps this file current. Each step has a "Done:" line that is yes or no. What happened before is in [HISTORY.md](HISTORY.md).

## State on 2026-12-22

- Chat "Build AmgMbuxClassic dash", branch `claude/dash-amg-mbux-classic`, draft PR 145; directed by orch-supercar (`D:\FH6\orchestrators\mail\orch-supercar.md`; this dash's mailbox is `mail\AmgMbuxClassic.md`).
- Board v3.5 has its R0 PASS, full and compact, from Lead · Design (09:38) and orch-supercar (09:41).
- Code: every part of the board that is light or print is written (orch-supercar's yes of 10:07), green on GitHub and rendered once; three faults from that render are fixed. GitHub checks each push; `bash ~/Documents/Dash_Tools/bin/gh-check.sh` shows the result.
- The board is on Penpot page `07 · AmgMbuxClassic` (y 18690 and down), and as PNGs in `D:\FH6\dashes\amg_mbux_classic\boards\v3_5\after_r0\`.
- The look test of plates v4 (landscape and ring) waits in the graphics queue with merge priority; the final set follows it. The code that draws the plates is written and built outside the branch.

## What is left, in order

1. **GitHub's check of the new code is green.** Head dc9cf791, [run 51046581285](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51046581285). Done: yes
2. **Look test of plates v4.** Hold the landscape against its picture before the 4x upscale at 1:1. Check the ring against photos 01 and 02 (FG1 to FG12). Settle `LAND_SEED`, `LAND_DENOISE` and `RING_ROUGH` in the recipe. Done: no
3. **Final plates.** Then a row in Tools · Asset check's inbox that names photos 01 and 02 and Lead · Design's yes to a ring of 0.68, then Lead · Design's look check at 1:1. Posts P3 and P4. Done: no
4. **The code that needs the plates:** ring, faces, landscape, page frame, the red light and the star on the ring, the glow of the needle and of the shift and limiter blocks, the figures' soft shadow, and the light that turns with lateral G (then `g_lat` joins the telemetry row). Done: no
5. **Shared branches.** PR 178 with PR 183, on the coordinator's word. Done: no
6. **Renders and direction check.** `preview-export --cluster AmgMbuxClassic`, post P6, the direction check (freeze the expectations first), the flash audit on the held sequence, frames 12 to 41 and 45 to 71. Done: no
7. **Goldens** on lavapipe in WSL, twice, and the live bench. Eight pictures: the four states, and the same four in a race (`review::RACE_PAGE`), where the gauges have a value. Done: no
8. **Compact layout** from the compact board, once a compact interface is on `main`; move the digital speed 10 px to the right there. Done: no
9. **Handover, closing review, panel, merge** (root `AGENTS.md` rule 16), then `MERGED AmgMbuxClassic · <sha>`. Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
