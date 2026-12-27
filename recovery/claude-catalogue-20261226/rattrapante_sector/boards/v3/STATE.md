# RattrapanteSector board v3: state at pause (2026-12-16 00:10 UTC, Project Lead's pace order)

## Done
- Board v3 is built in this folder: 7 states × cockpit and hood at 4K, plus the sheets, the catch-up filmstrip and the limiter on/off sheet. Generator: `gen3.mjs` + `build3.mjs`. `README.md` has the numbers and the answers to the v2 findings.
- Self-review checks run (fh6-visual-review), output in `check\`:
  - glance: gear and speed pass in every frame; the lit rev track passes in 03–06
  - static: structure p95 0.168 (masked), max 0.344
  - flash: passes; 0 red px; tallest flashing area 28 px
  - stretch and cvd
  - the sheet against the siblings
  - one cold-reviewer run; its findings were fixed afterwards
- Penpot: page `07 · RattrapanteSector`, 16 boards (IDs in README.md). Seat penpot-4 released; no seat held.
- R0 request: `D:\FH6\orchestrators\reviewers\requests\20261215-2354_RattrapanteSector_board_v3_R0.md`. Row 2026-12-15 23:54 in `D:\FH6\orchestrators\mail\lead-design.md` (open).
- Plate recipe drafted: `PLATE-RECIPE-DRAFT.md` (text only, nothing rendered).

## Pending
1. The Lead · Design verdict: a FINDINGS.md under `..\v3_review_orch-reviewers\` or a row in `D:\FH6\orchestrators\mail\orch-hypercar.md`. None had arrived by the pause.
2. Fix every NO, then resubmit as v3.1, v3.2… until R0 PASS. `node build3.mjs` rebuilds everything; `--sweep --film` rebuilds the static sweep and the filmstrip.
3. After PASS, finalize the recipe as `<final board>\PLATE-RECIPE.md`:
   - check the hand profile against `geom::blade`, which widens linearly; the board's shaft-then-lance outline may need its own `Part::mesh`
   - pick the rose-gold value; `mat::metal` has no ROSE_GOLD constant
- RL17 is NOT ASSESSED until the host flag exists.

## Update 2026-12-16 07:50 UTC (the dash's own chat, "Build RattrapanteSector dash")
- R0 **PASS** (Lead · Design 06:07): `..\v3_review_orch-reviewers\FINDINGS.md`. Pending 1–2 above are done.
- TJX "work" (07:12) resumed the dash. The plate recipe is now code: `tools/asset-forge/src/recipes/rattrapante_sector.rs` on branch `claude/dash-rattrapante_sector` (worktree `Documents\fh6-worktrees\rattrapante_sector`). Hand: own lance mesh (not `geom::blade`). Rose gold [0.80, 0.50, 0.38] (toned x0.55 batons, x0.3 hand). No ComfyUI texture (library finishes only).
