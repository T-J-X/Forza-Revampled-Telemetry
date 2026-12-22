# RetroCyber: task

## Now

- Stage: merged, rework
- On `main`: the first build (PR 9, 2026-11-28), and since 2026-12-16 its red marks and strobe on the car's real shift and limiter rpm (`ca29d2b3`, merged with `08a41d8d`). The sign-off board said no on 2026-12-01: 36 findings, issue #102. No six-lead panel ever ran.
- Board R2.3 is the design in force: Lead · Design passed R2.2 and then R2.3 on 2026-12-22 (mails of 08:10 and 08:13 UTC). It has the real meter's colours, one bar per 100 rpm, digits in the real proportions and print at 0.25.
- On the branch, pushed, not on `main`: the recipe with Asset check's three fixes (`a60269ca`), the dash rewritten to R2.3 (`a84cc865` to `9b927573`), `RESEARCH.md` measured again on four photos of lit meters (`34192a03`), and the shared limiter style and hold (head `517ecea6`, 2026-12-22 10:03 UTC). `34192a03` also edits the old versions of these pages, so expect a conflict there when `main` brings these in.
- GitHub's check was red on `a84cc865` and `9186c017`: a name that did not compile, a clippy finding, a test of the lens edge, a shared test. `9b927573` and `517ecea6` answer all four. On `517ecea6` lint and the release builds were green at 10:15 UTC; the tests still ran at 10:19.
- Asset check sent plates v2 back on 2026-12-22: glints at 1.0, a cut corner on the hood, a grain 8 times too strong. Its first grain fix (coarser grains) is withdrawn: the addendum of 06:30 UTC counts, and it passes the lip's metal (record: `D:\FH6\orchestrators\tools\asset-checks\retro_cyber.md`). The corrected recipe is not rendered yet.
- The only render of the rework is from 2026-12-16 17:56 UTC, before R2.1, with `--car 460`, in `mockups\RetroCyber\` of the worktree `dreamy-mcnulty-b6b098`. GPU 0.59 to 0.60 ms in the cockpit view and 0.54 in the hood view: over the 0.5 limit.
- The car-aware revs on `main` went in without a board, R0 or panel. The Project Lead ruled on 2026-12-22 that Lead · Design looks at them after Bugatti; the panel is the one that closes this rework.
- Needs: a review for the list, the 3070 for the plates, then WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 from `434889e6`, and corrected on 2026-12-22 to board R2.3 and `517ecea6`. The old ones are in `D:\FH6\dashes\retro_cyber\archive\pages_2026-12-21\`.

## Next action

See GitHub's check of the branch's head (`517ecea6`, run 51029528124) through to green; what is red is fixed on the branch and pushed again. Meanwhile send Lead · Design the list of item 1 on one sheet: its answers decide what goes into the recipe before the plates are rendered. Neither step needs a lane. Then fetch `asset-forge` from that run (`gh-check.sh --forge`) and start item 2. Proof: `ALL GREEN <sha>`, and the answers as a row in the mailbox.

## Left, in order

### 1. One list to Lead · Design: where R2.3 still differs from the real tubes
Lane: a review
R2.3 passed with these six points in it. Each is a yes or a no, on one sheet with `bench_lhd.jpg`, a bare tube and R2.3 at one scale:
- the slanted gauges at about 24 degrees, now 15;
- the unlit hundreds cell without its upper left segment, now a whole 8;
- unlit cells in cream and ochre, now 7% of the lit colour;
- the moulding as a shoulder, a ledge, a land and a wall: the first render had an even grey outline with hairlines that never end;
- the print moves under G while mesh and wires stay, now the reverse;
- no scan lines: the boards show none, the family spec asks for them, the code draws them.

Done when: each line has its answer, and every yes is on one sheet that Lead · Design has passed.
- Done: no

### 2. Plates v3: the three fixes and the moulding in one render
Lane: the 3070, a review
The fixes are in the recipe. If the moulding gets its yes, put the profile in before the render, so that Asset check and stage 4 look once, not twice. `asset-forge` comes from GitHub's build of the branch (`gh-check.sh --forge`).
Done when: `VERDICTS.md` has a PASS for all four surrounds and the phosphor, and Lead · Design has passed them at 1:1 beside `bench_lhd.jpg` and film still 02.
- Done: no

### 3. The code beside R2.3, GPU under 0.5 ms
Lane: the 3070, a review
Render both views in four states once, with the new plates and the default Porsche. `main` measured 0.506 ms p50 and 0.512 ms p99 on 2026-12-01; the rework 0.60 ms on its first render, with 36 bars. The new code draws up to 121, but the glass along the lens's edge only, and it is not measured yet: read the GPU time first. The shared Face light setting takes over the levels of frames and print once it is on `main`. No word of 7 px under a small emblem (R0 of R2.1).
Done when: both views in four states stand in `POSTS.md` beside board R2.3 and `bench_lhd.jpg`, each difference is fixed or listed, Lead · Design has said yes to the render, and every state, parked and dimmed too, is under 0.5 ms p50 and p99.
- Done: no

### 4. Verify in one pass
Lane: the 3070, WSL goldens
One render set settles all of it: RL1 to RL22; the flash audit carried from R0, on 21 limiter frames or more, in all three limiter styles; no light that changes over a limiter hold in Steady (coordinator, 2026-12-22); the blind read (the first build failed on the rpm zone); the static check on seven states; the sector boot in the review sequence (finding F29); the eight goldens.
Done when: all of it passes in both views on one head, the goldens twice on lavapipe.
- Done: no

### 5. Records
Lane: Penpot
The Penpot page gets board R2.3. The OSD gets a row for `RetroCyberPhosphor` (through orch-osd). `RESEARCH.md` is rewritten on the branch (`34192a03`): check that it has the selector's place, the white numerals 7 and 8 and the hundreds cell without its upper left segment.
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

- **Write the moulding's profile** in the recipe with `Part::mesh`, and a unit test on the width of each band. The "opening" in step 4 of `film-grade-hardware` gives the proportions.
- **Finish the phosphor plate.** It is computed on the CPU: check sd/mean at drawn size (0.03) and equal tails, then give it its own row in Asset check's `INBOX.md`.
- **Log the evidence.** R2.2 names four photos of three cars; `SOURCES.md` lists two. Add the others and the teardown link, so that A4 and the panel can open them.
- **Time the real meter** from an owner's video in the browser: tach steps, digit refresh, the order of lighting at the ignition. `RESEARCH.md` has no timing. Our readings stay live either way.
- **Answer issue #102** line by line in `HANDOVER.md` from what the branch already proves.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which of the six points in item 1 does the board take over? | Lead · Design | 2026-12-22, not asked yet |
| What does the limiter look like in the new Steady light style? The shared code in this branch holds it lit at the level of the shift lamps | Lead · Design (coordinator's mail) | 2026-12-22 |
