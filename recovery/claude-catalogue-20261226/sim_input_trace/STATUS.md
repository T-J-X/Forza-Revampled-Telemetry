# SimInputTrace: status (rewritten 2026-12-22 11:09 UTC)

**Owner:** the dedicated build chat "Build SimInputTrace dash" (`local_f3e25f66`), category 1 Motorsport, until MERGED. Directed by orch-motorsport (`local_b28595dd`). Mailbox: `D:\FH6\orchestrators\mail\SimInputTrace.md`.
**State:** ACTIVE.
**Stage:** plates. Boards r5.1 and compact have the R0 pass (Lead · Design, 12-22 07:48); board r5.2 (only what moves on the chart) is with Lead · Design since 10:48.
**Worktree:** `.claude/worktrees/dash-sim-input-trace`, branch `claude/dash-sim-input-trace`, draft PR 186. The current task list is `TASK.md` in the dash's folder there.

## Done
- Boards r5.1, compact and r5.2 on Penpot, page `07 · SimInputTrace`; pictures in `boards\`, generators in `boards\src\`.
- The logic of the dash on r5.2 (trace, rev rule, layout, line pieces, shading, pedal numbers): 73 tests. GitHub green on 12919a5f (run 51037990657).
- The plate recipe: compiles, its tests pass, dry run with stand-ins complete. Not rendered yet.
- PR 179 (a dash keeps its memory over a camera change) and PR 182 (a review still is driven up to its state): green on GitHub (run 51022421122), place 4 in the merge line.

## Next
1. Look test of the metal on the 3070 (in line), then the choice of prompt and seed, P3 post.
2. The full plate set, once the corrected ComfyUI tile step (`claude/tools-comfy-tile-join`) is on `main`. Then Asset check, then Lead · Design at 1:1 (stage 4).
3. The drawing code: after stage 4, or the chart, numbers and print earlier if Lead · Design says yes (question 5 of r5.2).
4. PR 179 and PR 182: goldens twice on the Coordinator's ring, then one push on the Coordinator's word.

## Blockers
- The tile step on `main` (full plate set only). Waiting in line on the 3070.

---

# Earlier status (2026-12-16)

**Owner:** the dedicated build chat "Build SimInputTrace dash" (category 1, Motorsport), from now until MERGED. Directed by orch-motorsport (`local_b28595dd`). Mailbox: `D:\FH6\orchestrators\mail\SimInputTrace.md` (empty at intake).
**State:** ACTIVE for the board step only (TJX in this chat, 12-16 ~07:3x UTC: "if penpot free then go for it"). Waiting on R0 re-check. No plates, GPU or code until R0 PASS and the order covers them.
**Stage:** board (stage 2), r4 limiter fix. No plate recipe, no dash code, no branch or worktree of this chat.

## Last verdicts
- r3 R0 (request `orchestrators\reviewers\requests\20261216-0011_SimInputTrace_board_r3.md`): **HOLD on RL13 only** (all 16 lenses strobe as one 469x34 px strip, over 42 px). Findings: `dashes\sim_input_trace\boards\r3_review_orch-reviewers\FINDINGS.md`.
- Required fix: on the limiter the lenses hold steady violet with red zone and mark lit; only the last <=42 px at the limiter end strobes white-hot on / dark off behind a one-lens gap; redraw 04L/04Loff in both views and post the diff. Also label the hatch lane "LIMIT" (static cap). Check-C items stay undrawn. Plate hold stands.
- Everything else in r3 passed (RL4, RL19, static cap, rank order, hood daylight, section 7).

## r4: on disk, not submitted
- `dashes\sim_input_trace\boards\`: r4_04L, r4_04Loff, r4_hood_04L, r4_hood_04Loff (+ _guide), r4_limiter_sheet.png, r4_onoff_diff_sheet.png.
- `boards\r4_review\` holds flash, glance and on/off diff output folders; their results were not checked against FINDINGS (orch STATUS lists the flash run as not done).

## Next step (only when the order widens)
1. Check the r4 exports against FINDINGS.
2. Place r4 on Penpot (page `d7533802-800c-8041-8009-10e25c22e32a`), seat through gpu-lock.
3. Run and read the flash audit.
4. File the r4 R0 request and the lead-design mail row (BOARD-QUEUE row 3).
5. After R0 PASS: `PLATE-RECIPE.md`, `BOARD-READY.md`, row marked BOARD READY, rows to orch-motorsport and project-lead.

## Blockers
- TJX usage order (park).

## Notes
- The orchestrator's subagent a7a5bfaf166655b25 drew r4 and was stopped; this chat does not resume it.
- penpot-4 seat was freed at 06:37 (holder's process gone); take a seat fresh.
- This folder's `TASK.md` and `HISTORY.md` date from 12-01 and do not record the boards. Update them at resume, in this chat's own worktree and here.

## 2026-12-16 07:54 UTC: r4 placed and filed
- Penpot page 07 · SimInputTrace: 4 boards "r4 · ..." (cockpit x 3600, hood x 5200), 1:1 crops at the r3 offsets (cockpit 1180,1520 1480x560; hood 1020,1520 1800x440). Exports match the source pixels (diff 0.0). The stray "c_04L.png"/"c_04Loff.png" images were removed. Seat penpot-4 released.
- Flash audit was already done: yes in both views (r4_review\flash_10hz_hold_*).
- R0 re-check: D:\FH6\orchestrators\reviewers\requests\20261216-0754_SimInputTrace_board_r4.md (lead-design mail row). Disclosed: LIMIT label 1.7:1 glance at the static cap.
- P1/P2 post: boards\r4_P2_r3_vs_r4_1to1.png (POSTS.md).
- Next: on R0 PASS, PLATE-RECIPE.md, then BOARD-READY.md (step 6), only if the order covers plates; on HOLD, fix and re-file.
- Seat 4 note: a findShapeById call and export_shape stalled the tab twice; the watchdog reopened it. Use page root children and penpot-export.mjs --copy N for exports.
