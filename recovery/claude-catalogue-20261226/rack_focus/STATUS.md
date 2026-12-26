# RackFocus (build #58, catalog row 38, Motorsport, Race Dash, cockpit + hood)

Updated 2026-12-22 06:45 UTC by the RackFocus build chat, which owns the dash until MERGED.
Director: Orchestrator · Motorsport (mail\orch-motorsport.md). My mailbox: D:\FH6\orchestrators\mail\RackFocus.md.

## Stage: plate v2 (film bar FG1-FG12) and code, side by side
- Worktree %USERPROFILE%\Documents\fh6-worktrees\rack_focus, branch claude/dash-rack_focus, draft PR T-J-X/Forza-Revampled-Telemetry#174.
- Plate v2 idea: a polished obsidian cabochon with a cine-lens barrel as its top lip. The ten pods sit in milled windows in the barrel, a strobe jewel sits between pods 5 and 6, and the T-stop ring turns with the focus pull. Look tests run in Blender on the 3070 lane.
- Code: rack.rs (focus pull, lens maths, learned trigger) is written; its 13 tests pass standalone. Not yet built in the workspace.

## Next
1. Plate v2 cockpit and hood, recipe in Rust, posts P4/P5, then Asset check and Lead · Design stage 4.
2. Board r7: RL13 fix (04L and 04Loff, both views, measured diff), real tile values, hood daylight, compact 1200 x 540. Then R0.
3. The cluster itself, compact layout, options, verify, READY FOR GATE.

## Last verdicts
- Board r6: stage table yes, hood backing yes, cockpit over plate yes, HOLD on RL13 (Lead · Design, 12-16). boards\r6_review_orch-reviewers\FINDINGS.md
- Plates v1: Lead · Design stage 4 PASS (b30928f8), Asset check round 2 PASS (ad1b3951); both are under the bar TJX set on 12-21, so they are being replaced.

## Blockers
- None. The build lane is about ten jobs deep, so compiles wait.
