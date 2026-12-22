# AmgMbuxClassic: task

## Now

- Stage: plates v4 are built and wait for their two reviews. Board v3.7 is in force: v3.5 and v3.6 passed R0 on 2026-12-22, and Lead · Design said yes to the ring and the glass of v3.7 at 14:34 UTC.
- In code since `bcd7b6db`: every part of the board that is light or print. The four plates are in `assets/clusters/amg_mbux_classic/` since `f0b63eb6`; the dash draws none of them yet.
- Not on `main`: `main` has the scaffold. Build 1 and build 2 (board v3.3) are gone from the branch.
- The parts that wait for the plates: faces, ring, the page's landscape, and the red light, star and glows that fall on them. They lie ready in `D:\FH6\dashes\amg_mbux_classic\code_draft\plates_v4\` and go in when the plates have passed stage 4 (orch-supercar, 2026-12-22 10:07 UTC: no look check, P6, goldens or panel before that).
- Needs: the verdict of Tools · Asset check, Lead · Design's stage 4, GitHub's checks and goldens, a panel seat.

## Next action

Read the verdict on plates v4: the row of 2026-12-22 15:10 in `D:\FH6\orchestrators\asset-check\INBOX.md`, and this dash's mailbox. On a PASS ask Lead · Design for stage 4 on the same photo sheet, `D:\FH6\dashes\amg_mbux_classic\review\plates_v4\fg1_sheet.png`. After that, from the worktree: `python D:/FH6/dashes/amg_mbux_classic/code_draft/plates_v4/apply.py D:/FH6/dashes/amg_mbux_classic/code_draft/plates_v4/plates.rs`, then `rustfmt`, commit, push, and the first full render with the program GitHub builds.

## Left, in order

### 1. Plates v4 through their reviews
Lane: a review
Built once, on 2026-12-22 at 15:03 UTC, and filed at 15:10 with the photo sheet, the FG answers and the landscape's base beside its master.
Done when: Asset check passes every plate, the ring with photos 01 and 02 beside it, and Lead · Design passes them at 1:1.
- Done: no

### 2. The plates in the code
Lane: a GitHub check
Done when: the dash draws its four plates, still draws plainly without them, `dash_gates` passes, and `02_mid_cruise` beside board v3.7 differs only in logged points.
- Done: no

### 3. Direction check with a cold reviewer
Lane: a review
The first look at build 1 came before the freeze, so two lines are already no. Give the reviewer a packet with the logo masked and photos 01 and 04, and ask for the revs and the gear.
Done when: the reviewer names it as an AMG Classic, reads both figures right, and the answers are in `D:\FH6\dashes\amg_mbux_classic\review\direction_check_v3_5\`.
- Done: no

### 4. Verify
Lane: the light lane, GitHub goldens, the live bench alone on the card
Done when: the flash count over one full second passes on a 60-frame limiter hold and on a bounce, the breath and the steady style look right, the blind read tells build-up, shift and limiter apart, a low and a high rpm car and a Porsche are looked at, the live bench is inside the budget, and the eight goldens pass on GitHub.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, the panel has run once, each confirmed finding is fixed or reported, `README.md` no longer calls the dash a scaffold, and `MERGED AmgMbuxClassic` is posted.
- Done: no

### 6. The compact layout, after the merge
Lane: a GitHub check
Done when: the compact frames of board v3.7 are drawn in code, the digital speed 10 px further right than on v3.5.
- Done: no

## Done so far

- Board v3.7 is on the Penpot page; `README.md` lists its boards.
- Look test 2 chose the ring's finish and plates v4 are built, both on the local lane through the queue.
- The shared trip computer (PR 178) and the limiter hold (PR 183) are on `main` since 2026-12-22 12:52 UTC.
- The three questions v3.5 left open are answered (Lead · Design, no. 166 to 168 and 272): the unit over the gear, the open page, the speed scale that waits for a standstill.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do tyre temperature and fuel arrive in free roam? | a check in the real game | 2026-12-16 |
