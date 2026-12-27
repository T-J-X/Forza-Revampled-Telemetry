## 2026-12-22 20:42 UTC (build chat)

- **Resting, everything saved and pushed.** Head of the branch: `0cb43f6b`. Nothing runs, and no seat, lock or ticket is held. Lead · Efficiency rings when a place is free (group 4).
- The block of 11:33 below is out of date. The stop at 11:31 was the Project Lead's, not TJX's (mailbox 11:47). The half merge is put back (each of its 56 files was compared with git's own merge first: nothing of this dash was in it), and `main` is merged instead (`d28fae01`).
- New in the code: the hub's lens follows the driver's Limiter light setting; the windows, the hexagon, the hub ring and LIM hold while the engine bounces off its limiter; the trip is the app's own.
- **Not compiled and not tested on the PC.** GitHub checks `0cb43f6b` since 20:40; its result was not read. The last green result is `f883c5c0`.
- Next: `TASK.md`, Next action. It starts with reading GitHub's result.
- The script that writes the look scenes lies beside them now: `renders\2026-12-22_look-light\dump32.sh`.

## 2026-12-22 11:33 UTC (build chat)

- **Stopped.** TJX stopped the chat at 11:31 in the middle of a merge. Do not go on with the merge before TJX says how.
- **The worktree is half merged.** `git merge origin/claude/limiter-hold` was killed while it wrote its files: about 50 changed and 5 new files from that branch, no MERGE_HEAD, and an empty `index.lock` of 11:31:31 with no git process behind it. None of it is this dash's work. Nothing was cleaned up.
- **Safe:** all of this dash's work is in local commit `a6e018fd` (board v3.2 in code, recipe and docs). It is formatted, not compiled, and **not pushed**; the pushed head is `f883c5c0` (GitHub run 51034658622, all green).
- Board v3.2 is in Penpot since 11:31 (eleven states and the spec board, exit 0). Its sheet `boards\v3.2\sheet_states.png` is not posted yet.
- Lead · Efficiency asked at the same time to save and stop until 13:00 UTC. Done: the card ticket is cancelled (the Blender look test did not run), the plate chain and both watchers are stopped, no seat is held. Not done, because of the half-merged tree: the next step in `TASK.md`, a commit, a push.
- **Next, once TJX says go:** clean the tree back to `a6e018fd`, push it, then merge `claude/limiter-hold` as orch-hypercar asks (mailbox 11:16) and run `adopt.mjs limiter,trip,hold`. One fix to that patch: the hub ring's reflection must follow `limiter_held`, not the strobing state; add the bounce test for 3, 5 and 8 % at 8 Hz.
- Before plate v3 renders: read the specialist's three new pages (`.claude\worktrees\project-folder-org-7c7149\`, this dash's folder) and check the grain against photo 05 (1.9 %). They advise a relief of 0.05 px; the recipe is at 0.02 already. Then queue the look test again (`renders\2026-12-22_look-light\`, scenes redrawn with v3.2's shapes at 11:21).

## 2026-12-22 10:05 UTC (build chat)

- First GitHub run (51020903114, d407b0b4): fmt, clippy, the other crates and both tools green; three dash tests red. Two of them were right: R, N, three-digit speeds and long tile values outgrew their hexagons. Fixed on the board first (v3.1, `boards\v3.1\sheet_v3_v31.png`), then in the code (44d41e10, pushed; GitHub is checking it).
- The release build of `asset-forge` with the plate v3 recipe is ready (09:57). The plate v3 render is in the local lane's queue and starts by itself; its measurements and sheets follow by themselves.
- Board v3.1 goes into Penpot by itself once 2.4 GB of RAM is free (`boards\v3.1\penpot_update.mjs`).
- If the chat stops: `gh-check.sh --wait 45` for 44d41e10, look at `masters\plates\v3\`, then `TASK.md` step 1.

## 2026-12-22 09:00 UTC (build chat)

- The recipe's finish, light and web shape were changed after a CPU preview (commit 5d116c45, pushed, not compiled yet). Before and after: `renders\2026-12-22_look-cast\post_p4_before_after.png`.
- A Blender look test of the same scene takes the plate render's place in the local queue until the recipe is built (`renders\2026-12-22_look-light\`, about 2 minutes; Tools · Blender's yes of 08:36).
- Still queued: the build gate (build lane, 6th at 08:44) and the plate render. No seat or lock is held.
- If the chat stops: look at the look test's pictures, put what they show into the recipe, then `TASK.md` step 1.

## 2026-12-22 07:30 UTC (build chat)

- Board v3 R0 PASS. Plate v3 recipe and the dash's code are written and pushed (`claude/dash-bionic_spaceframe`, draft pull request 167), not compiled yet.
- Queued: the build gate (build lane), and the plate v3 render (local lane), which goes back to the end of its line until the recipe is built and at least 2 GB of RAM is free. Both run without the chat; the plate is measured and its comparison sheets are made as soon as it is rendered (`masters\plates\v3\`).
- If the chat stops: run the build gate of `TASK.md` step 1 again, then step 2. Nothing else is running and no seat is held.
- Next for others: Tools · Asset check and Lead · Design stage 4 on plate v3.

# BionicSpaceframe status (build chat "Build BionicSpaceframe dash")
- Board v3 drawn; P1 posted (POSTS.md); R0 requested at Lead · Design (reviewers\requests\20261216-0835_...). Waiting on R0.
- Plate recipe v1 written (branch claude/dash-bionic_spaceframe), tests on the build lane; renders only after R0 PASS.
- Next: R0 fixes if any → plate render (local gpu.lock) → P4 → Asset check row → Lead · Design stage 4 → code + draft PR.
- Penpot: board goes on page 07 · BionicSpaceframe when a seat frees.

## 2026-12-16 09:45 UTC
- R0 (Lead · Design, 08:38) was a HOLD on the limiter (RL13, RL4) and the logo zone; everything else was yes.
- Both are fixed on board v3:
  - The limiter now has one 32 px strobe in the hub's top boss; the windows hold steady and the LIM lamp stays lit.
  - The logo zone shows the car's brand (Porsche) or the driver's name. The fictional badge is gone, and the "S1 · 900 · AWD" plate text is live data.
- The Valkyrie sibling check finds the two dashes distinct.
- P2 is posted. The re-check is filed at requests\20261216-0940_BionicSpaceframe_board_v3_R0_fixes.md.
- Recipe v1 now carries the fixes: the strobe seat and lens, longer pads, the pad bolts at ±104, and 2 new tests. Tests, clippy and fmt are queued on the build lane.
- No plate render until R0 PASS.
- 09:37 R0 PASS (Lead · Design). Carried items: the ≥21-frame flash audit, RL17, and a code test for the drivetrain-only fallback. Next: build → plate (local lane) → Asset check → stage 4.
- 11:05 plate v1 rendered (local lane, 91 parts; masters in masters\hero_bionic_spaceframe_plate_cockpit; copies in plates\v1).
  - Self-check: too bright and flat. The median lit colour is #6C6E70 against the board's #2F3033, and p95 0.19 sits at the 0.195 cap.
  - Not sent to Asset check.
  - Fix in the recipe: rig ×0.4, overhead skies ×0.35 more, skin F0 0.22 rough 0.5, spot face 0.36, lens rough 0.22.
  - Rebuild + re-render chained on the build and local lanes. The shared ledgers the run touched were reverted (not ours to commit).
- 11:58 recipe committed 35d94017 and pushed. Draft PR T-J-X/Forza-Revampled-Telemetry#167 (https://github.com/T-J-X/Forza-Revampled-Telemetry/pull/167).
  - asset-forge: 264 tests pass; clippy -D warnings clean; fmt clean.
  - Plate v2 (satin rig) is chained on the build and local lanes.
- 14:10 plate v2: median lit #3E3F40, p95 0.114. Committed 0c57b2e3 (PR 167), P4 posted, Asset check INBOX row filed. Waiting: Asset check, then stage 4.
- 14:30 Asset check PASS (Check 1; nit: wells flat paint, optional frost). Stage 4 requested at Lead · Design.
- 14:50 stage 4 PASS for code (Lead · Design 13:20). The condition before goldens: knee 0.12 → ceiling 0.30, p95 ≤0.20, post the top bins. The recipe is changed, and the rebuild and re-render are chained. Code starts now.
- 15:05 PAUSED (Lead · Efficiency: usage hold for Bugatti and the OSD until the 12-22 reset or the Project Lead's ring). The build and plate jobs are stopped and no gpu-lock seat is held. WIP committed: the recipe (knee 0.12/0.30, not yet rendered) and the first draft of the dash mod.rs (not yet compiled). Resume steps: TASK.md "Paused 2026-12-16".
