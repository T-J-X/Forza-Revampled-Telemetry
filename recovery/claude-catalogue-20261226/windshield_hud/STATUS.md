# WindshieldHud status (2026-12-16 07:08 UTC)

Owner: chat "Build WindshieldHud dash" (started by the Project Lead, directed by orch-apple-vision, local_cf08428d). Mailbox: `D:\FH6\orchestrators\mail\WindshieldHud.md`.
State: p3 recipe committed b317d418 (branch claude/windshield-hud, draft PR 172; clippy/fmt/tests green); Blender p3 queued on the local lane (2026-12-16 14:50, 5+ jobs ahead).

## Stage
Board done; stage 3/4 (plates) open. No dash code: `mod.rs` is still the scaffold.

## Last verdicts
- Board R4.1 (shift frame): R0 PASS, 2026-12-15 (Lead · Design). `D:\FH6\dashes\windshield_hud\boards\R4_review_orch-reviewers\FINDINGS.md`; boards in `boards\R4` and `boards\R4_1`; Penpot 07 · WindshieldHud, y 9600.
- Combiner plate p2: **BACK** (A4, A11, A7), 2026-12-15, Asset check. `D:\FH6\orchestrators\tools\asset-checks\windshield_hud.md`.

## Next step, when the order widens
1. Done: worktree .claude/worktrees/windshield-hud, recipe taken over and rewritten (b317d418).
2. Plate p3 (target board v2: boards\combiner_p3_target_v2\p3_target_v2.png, Penpot P3T2 45be1632-757a-8051-8009-1ab9a9c02ae9): face alpha 0.02 or less; crisp polished edge 2-4 px plus wedge ghost; one or two reflected streaks moving over 3 G-swing keys; Fresnel rise only in the last few % of height; static p95 0.20 or less (minimum over keys). Then Asset check, then Lead · Design 1:1.
3. Research items 2-4 of TASK.md still open.
4. Then first build and direction check (TASK.md item 9).

## Blockers
- Parked by TJX's usage order. No merge before plates pass stage 4.
- Shared-code asks for the coordinator: raised view in `Layout`; brake byte per trail node with allocation-free read in `fh6_core::trail`.
