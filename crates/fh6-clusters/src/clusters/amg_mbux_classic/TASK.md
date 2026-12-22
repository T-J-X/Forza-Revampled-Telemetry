# AmgMbuxClassic: task

## Now

- Stage: the whole board is in the code, plates included, since `ac0285ee`. No picture of it with the plates exists yet. Board v3.7 is in force: v3.5 and v3.6 passed R0 on 2026-12-22, and Lead · Design said yes to the ring and the glass of v3.7 at 14:34 UTC.
- Plates v4 passed Lead · Design's stage 4 at 15:38 UTC, all four. Asset check passed ring and landscape at 15:13; the two faces, built again at 15:34, are back with them.
- Not on `main`: `main` has the scaffold. Build 1 and build 2 (board v3.3) are gone from the branch.
- Needs: Asset check's verdict on the faces, GitHub's checks and goldens, a panel seat.

## Next action

Render every review state with the program GitHub built for `ac0285ee` (light lane), as soon as Asset check has passed the two faces (the row of 2026-12-22 15:36 in `D:\FH6\orchestrators\asset-check\INBOX.md`; no look check before that, orch-supercar 10:07 UTC). Lay it over board v3.7, look at the dark patches behind the numerals and at the red light on the ring, fix what differs, then the direction check.

## Left, in order

### 1. Plates v4 through their reviews
Lane: a review
Built on 2026-12-22 at 15:03 UTC and passed by Asset check at 15:13. The two faces were composed again at 15:34, on the processor: the glass ends in the car's clear edge. Lead · Design passed all four at 15:38 and does not need to see them again.
Done when: Asset check passes every plate, the ring with photos 01 and 02 beside it, and Lead · Design passes them at 1:1.
- Done: no

### 2. The plates in the code
Lane: a GitHub check
`ac0285ee` has the code (`plates.rs`).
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
