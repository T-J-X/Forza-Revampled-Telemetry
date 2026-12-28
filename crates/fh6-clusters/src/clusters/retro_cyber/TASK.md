# RetroCyber: task

## Now

- Orchestrator · Retro owns the review. The cloud builder prepared [the R2.6 study](SKILLS.md#r26-sheet) on `codex/qualify-retro-cyber-383fa6c9` from signed `383fa6c9`. No new PR. R2.5 retains R0. The v2 plates remain rejected.
- The first build is active. The #102 rework remains in development under #290. On 2026-12-27 the inactive Asset Forge recipe gained the stepped moulding and geometry tests in item 2. [DEVELOPMENT.md](DEVELOPMENT.md) identifies what changed since the source transfer. No revised plates have been rendered.
- The active dashboard came from PR 9 on 2026-11-28. Since 2026-12-16 its red marks and strobe follow the car's real shift and limiter rpm (`ca29d2b3`, merged with `08a41d8d`). The sign-off board declined the first build on 2026-12-01 with 36 findings in #102. The six-lead panel has yet to run.
- Board R2.5 is the design in force: Lead · Design passed R2.2 to R2.5 on 2026-12-22 (mails of 08:10 to 11:19 UTC). It has the real meter's colours, one bar per 100 rpm, digits in the real proportions, print at 0.25, and side gauges with the real lean, mirror and step.
- The 2026-12-22 branch handoff recorded the recipe with Asset check's three fixes (`a60269ca`), the dash rewritten to R2.3 (`a84cc865` to `9b927573`), `RESEARCH.md` measured again on four photos of lit meters (`34192a03`), and the shared limiter style and hold (`517ecea6`, 2026-12-22 10:03 UTC). The R2.4 and R2.5 changes (`d33de189`, `fd5c35e0`) were uncompiled at handoff. The recovered cluster and recipe are now in separate, unregistered `development/` directories.
- GitHub's check was red on `a84cc865` and `9186c017`: a name that did not compile, a clippy finding, a test of the lens edge, a shared test. `9b927573` and `517ecea6` answer all four. On `517ecea6` lint and the release builds were green at 10:15 UTC; the tests still ran at 10:19.
- Asset check sent plates v2 back on 2026-12-22: glints at 1.0, a cut corner on the hood, a grain 8 times too strong. Its first grain fix (coarser grains) is withdrawn: the addendum of 06:30 UTC counts, and it passes the lip's metal (record: `D:\FH6\orchestrators\tools\asset-checks\retro_cyber.md`). The corrected recipe is not rendered yet.
- The only render of the rework is from 2026-12-16 17:56 UTC, before R2.1, with `--car 460`, in `mockups\RetroCyber\` of the worktree `dreamy-mcnulty-b6b098`. GPU 0.59 to 0.60 ms in the cockpit view and 0.54 in the hood view: over the 0.5 limit.
- The car-aware revs on `main` went in without a board, R0 or panel. The Project Lead ruled on 2026-12-22 that Lead · Design looks at them after Bugatti; the panel is the one that closes this rework.
- R2.6 review and the specialist correction come before v3 rendering. Plate review, performance, WSL goldens and a panel seat are still outstanding.
- These pages were rewritten on 2026-12-21 from `434889e6`, and corrected on 2026-12-22 to board R2.3 and `517ecea6`. The old ones are in `D:\FH6\dashes\retro_cyber\archive\pages_2026-12-21\`.

## Next action

Review the private `RetroCyber-R2.6-review.png` at 100% with Lead · Design. Check the six answers below and the last cell in both views. It emits only on the limiter. The red scale and cut mark stay visible. Check the halo against the [original flash boxes](SKILLS.md#r26-sheet) before accepting a diffuser. Record the decision and the specialist correction before rendering v3.

The two-cell study leaves a one-cell case open. At a manual shift point of 8,526 rpm, the dormant layout can fit only one cue. Decide how shift remains distinct without lighting the tip early. Recheck top gear and the falling side of the hold in motion.

## Left, in order

### 1. One sheet to Lead · Design: the six answers on the board
Lane: a review
All six points have their answer, judged against `bench_lhd.jpg` at 5x (Lead · Design, 2026-12-22, no. 177):
- the slanted gauges stay as passed on R2.5;
- the hundreds cell stays a whole 8, because km/h passes 400 here;
- the unlit cells keep the dark teal and go from 7 to 4%: nearly gone as on the photo, not cream;
- the moulding gets its shoulder, ledge, land and wall: the first render had an even grey outline with hairlines that never end;
- the print moves under G by at most 2 px and the lit cells stand still; the code does the reverse;
- no scan lines, a tube has a mesh; the code still draws them. The family spec gives way on this point.

What a still can show of this goes on one sheet: `bench_lhd.jpg`, R2.5 and the changed board at one scale.
Done when: every change is on one sheet that Lead · Design has passed.
- Done: no

### 2. Plates v3: the three fixes and the moulding in one render
The inactive recipe contains the three corrections and a `Part::mesh` profile with tests for band widths, contour errors and lip alignment. The evidence so far covers geometry only. Verify the draft in an isolated checkout against the current hero library. A normal build skips this source.

After the specialist correction and R2.6 approval, review the corrected recipe and build it on the approved revision. Keep the four plates together, with cockpit and hood each under −160° and −110°. Check the shoulder, ledge, land and wall at 3× and the width at glance size for #102 F23. Keep the 0.35 glint ceiling per key, 0.20 static p95 cap and 0.03 drawn grain target. Check the phosphor alongside the four surrounds.

Done when: `VERDICTS.md` has a PASS for all four surrounds and the phosphor, and Lead · Design has passed them at 1:1 beside `bench_lhd.jpg` and film still 02.
- Done: no

### 3. The code beside R2.5, GPU under 0.5 ms
Lane: the 3070, a review
First the answers of item 1 go into the code, and the limiter in the light style Steady: the last piece lit and steady, white-hot, at the level of the strobe's lit frame, and nothing else blinks. It differs from the shift because that piece is dark until the limiter (Lead · Design, 2026-12-22, no. 178). Today the last red segment lights red with the others at the shift: leave it dark there.
Render both views in four states once, with the new plates and a Porsche (`--car 3667`). `main` measured 0.506 ms p50 and 0.512 ms p99 on 2026-12-01; the rework 0.60 ms on its first render, with 36 bars. The new code draws up to 121, but the glass along the lens's edge only, and it is not measured yet: read the GPU time first. The shared Face light setting takes over the levels of frames and print once it is on `main`. No word of 7 px under a small emblem (R0 of R2.1).
Done when: both views in four states stand in `POSTS.md` beside the board in force and `bench_lhd.jpg`, each difference is fixed or listed, Lead · Design has said yes to the render, and every state, parked and dimmed too, is under 0.5 ms p50 and p99.
- Done: no

### 4. Verify in one pass
Lane: the 3070, WSL goldens
One render set settles all of it: RL1 to RL22; the flash audit carried from R0, on 21 limiter frames or more, in all three limiter styles; no light that changes over a limiter hold in Steady (coordinator, 2026-12-22); the blind read (the first build failed on the rpm zone); the static check on seven states; the sector boot in the review sequence (finding F29); the eight goldens.
Done when: all of it passes in both views on one head, the goldens twice on lavapipe.
- Done: no

### 5. Records
Lane: Penpot
The Penpot page gets the board in force. The OSD gets a row for `RetroCyberPhosphor` (through orch-osd). `RESEARCH.md` is rewritten on the branch (`34192a03`): check that it has the selector's place, the white numerals 7 and 8, and the hundreds cell without its upper left segment, which ours keeps whole (item 1).
Done when: all three are done.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
The shared limiter style and hold have to be on `main` first (`D:\FH6\orchestrators\MERGE-ORDER.md`).
Done when: issue #102 is answered line by line, the six-lead panel has run, `retro_cyber` is off `BEFORE_THE_PANEL`, and `MERGED RetroCyber` is posted.
- Done: no

### 7. Compact layout for the binnacle
Lane: a review, a build slot
One 1200 x 540 layout by `D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`, board over the GT-R first. Orch-scrim calls it not urgent, and the kit on `main` has no compact view yet.
Done when: its board has R0 and the layout is in code.
- Done: no

## While you wait

- **Finish the phosphor plate.** It is computed on the CPU: check sd/mean at drawn size (0.03) and equal tails, then give it its own row in Asset check's `INBOX.md`.
- **Log the evidence.** R2.2 names four photos of three cars; `SOURCES.md` lists two. Add the others and the teardown link, so that A4 and the panel can open them.
- **Time the real meter** from an owner's video in the browser: tach steps, digit refresh, the order of lighting at the ignition. `RESEARCH.md` has no timing. Our readings stay live either way.
- **Answer issue #102** line by line in `HANDOVER.md` from what the branch already proves.

## Open questions

- Are the original flash dimensions upper bounds or a target? Compare the [narrower glow](SKILLS.md#r26-sheet) at native and glance sizes.
- With room for one cell, what carries the shift cue before the cut? Keep the tip for the limiter.
