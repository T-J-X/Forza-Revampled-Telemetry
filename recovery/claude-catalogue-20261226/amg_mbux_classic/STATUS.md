# AmgMbuxClassic: status (2026-12-22 21:20 UTC)

Owner: the "Build AmgMbuxClassic dash" chat. Directed by orch-supercar.
Worktree: .claude\worktrees\dash-amg-mbux-classic, branch claude/dash-amg-mbux-classic, draft PR 145.

## Now
- **The look is being changed.** Order of the Project Lead, 2026-12-22 20:10 UTC, on TJX's words of 20:08 ("keep going, make them all look like the blender renders"): the real display's frame and cover glass as a film plate, on by default; the dials as wells with a rim and depth; the needle with a body and its glow on the glass (`D:\FH6\orchestrators\reviewers\film-bar\README.md`).
- **TJX in this chat, 2026-12-22 20:08 UTC: "keep going until it's merged".** To go into HISTORY.md with the next commit.
- Data, layout, motion, limiter and print stay as they are at `fdf80f83` (pushed 19:53, check and goldens green). That head is the safe point; its closing set is the "before".
- Board v4.0, outline and section: `boards\v4_0\outline_and_section.png`. First proof 20:50: not yet as real (`review\film_bar\proof1_beside_film.png`). Second look test in the card's line: `renders\2026-12-22_look-film2\`.

## Next, in order
1. Second proof beside the film; the yes of Lead · Design or the Project Lead on the sheet of `beside_film.py`.
2. Board v4.0 in Penpot, plates in the recipe with the library's film light (branch `claude/tools-blender-film`), Tools · Asset check.
3. Code: one opaque plate under the live print, needle sprite, the needle's light on the rim; the housing switch stays.
4. `origin/main` in, GitHub check, goldens twice, closing set, live bench once, OSD picture, handover.
5. Orchestrator · Supercar's gate, the panel, `ready` to the coordinator, merge.

## Blockers
None.

# Older notes (12-15 and 12-16)

## Stage (as of 12-22 06:22)
**ACTIVE again 2026-12-22 06:22 UTC** (RESTART-2026-12-22.md; the organising chat's order). The 12-16 pause is over.
1. Board v3.4: the TRAIL page becomes the real MBUX TRIP page (Lead · Design 12-16 14:33), plus the logo zone the 12-16 brand rule asks for. Then P1, P2 and the R0 re-check.
2. Code after the R0: the Trip page replaces the dead-reckoned trail (build 2, c3e05501, never compiled). Telemetry part and tests first.
3. Plates v4 to the film bar (FG1 to FG12, lip light follows the key), then Tools · Asset check and Lead · Design.
4. Merge origin/main, gates, preview-export, P6, direction check, goldens, closing review, panel, merge.

## Last verdicts
- Board v3.3 R0: PASS (Lead · Design, 12-15): D:\FH6\dashes\amg_mbux_classic\boards\v3.2_review_orch-reviewers\FINDINGS.md ("v3.3 re-check"). Board: D:\FH6\dashes\amg_mbux_classic\boards\v3_3\
- Plates v1 (orch-supercar 1:1 read, 12-15): NOT PASSED. Sheet: D:\FH6\dashes\amg_mbux_classic\review\plates_v1\sheet_masters.png
  - Faces grey, not navy; blotchy scratch texture (A11); rim lift 1.05-1.09x, needs about 2x.
  - Lips and arc tubes right in form; arc_fuel_0 static p95 0.238 > 0.20, so the run stopped before the page glass edge and needle.
  - Not yet sent to Tools · Asset check or Lead · Design.

## Plates v2 (rendered 12-16 07:40, commit 7713088f, draft PR 145)
- Faces: smooth matte navy, radial grade; centre sRGB (4.7,5.4,14.2), ring (8.8,15.2,26.5) vs board (5,7,14)/(8-10,14-16,26-29); lift 2.5x. SDXL grain dropped (A11).
- Static p95: speedo 0.13, tach 0.14-0.15, arcs 0.04-0.17 (arc_fuel was 0.238), page 0.03-0.05. Blade exposure -2 stops, 0% clipped.
- Copies + sheets: renders\2026-12-16_plates_v2\; v1 masters kept in masters\plates_v1\.
- Filed: Tools · Asset check INBOX row (12-16 07:43), orch-supercar mailbox row. Waiting for Asset check, then Lead · Design 1:1.

## Next step
1. Asset check verdict (A4, A11); fix any BACK.
2. Lead · Design 1:1 look.
3. Then stage 5: first build and direction check (TASK.md item 7), the dash's TASK/HISTORY/AGENTS files brought up to date on the branch.

## Original plan (for reference)
1. Own worktree (slug dash-amg-mbux-classic); bring 6dc53738 from origin/claude/orch-supercar-a5cb30.
2. Recipe: navy smooth dish with about 2x rim lift, no baked lip glint, lower arc_fuel power or roughen it.
3. Rerender on the 3070 (GPU lock), then page glass edge and frosted needle (8 angles).
4. Tools · Asset check (A4 against TJX's reference, A11), then Lead · Design 1:1.
5. Code; carried to R1: WCAG one-second flash count on a 60-frame limiter hold, blind read, RL15 tests on other shift/limiter pairs, TRAIL from our driven path (never a map).

## Blockers
TJX's usage order (parked). No technical blocker.

## Stale repo notes
TASK.md, HISTORY.md and AGENTS.md "Where things are" still say 12-01 (not started). Update them on the branch at the first build turn.
