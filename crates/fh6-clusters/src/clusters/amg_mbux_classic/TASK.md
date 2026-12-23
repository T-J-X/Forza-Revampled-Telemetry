# AmgMbuxClassic: task

## Now

- Stage: the film's look, on its way to the merge. TJX asked for it on 2026-12-22 (HISTORY.md, The film's look, and the frame as a choice): a metal frame that the driver can switch off, machined rims over real wells, a needle with a body.
- Beside TJX's film: yes for both versions (Project Lead, 22:27 UTC). Board v4.0: R0 PASS for both (Lead · Design, 23:38 UTC). Plates v5 are in the code; Asset check passed all four files (2026-12-23, 01:02 UTC) and Lead · Design has said yes to them (01:23). Board v4.2, with the gear in the dials' letters and the needle's star and red back on the rim, has Lead · Design's yes (01:56) and is in the code.
- Not on `main`: `main` has the scaffold. `fdf80f83` is the last head of the old look, with a green check and two green golden runs. Everything drawn or measured on it is the "before" now.
- The branch holds the commits of `claude/tools-blender-film` (PR 268), which the plates need: that one merges first, or comes with this branch.
- Needs, on one head: the check, the goldens twice, the closing set and the live bench; then Orchestrator · Supercar's gate and a panel seat.

## Next action

GitHub drew the eight goldens of board v4.2 on `c637fdaf`: look at each at 1:1, commit them, then the check and a second golden run on that head. Then the closing set on it. The flash audit over the 3, 5 and 8 % bounces (Lead · Design, 01:56) is a yes since the needle waits on the limiter; it runs once more with GitHub's program.

## Left, in order

### 1. Plates v5 through their reviews
Lane: a review
Done when: Asset check passes both plates and both sprites, and Lead · Design has seen them (metal at p95 0.195 or less).
- Done: yes, 2026-12-23 01:02 and 01:23 UTC

### 2. The new look in the code
Lane: GitHub's check and goldens
Done when: the render of both versions beside board v4.2 differs only in logged points, `dash_gates` and the whole check are green, and the eight goldens are looked at, committed and drawn the same a second time.
- Done: no

### 3. Verify again
Lane: the light lane, then the card alone for the live bench
Done when: the closing set of the head with the goldens is measured, every answer in the drafts under `D:\FH6\dashes\amg_mbux_classic\review\` is true for the new look, the dash is seen in the OSD with the frame on and off, and the live bench is inside the budget.
- Done: no

### 4. Handover, gate, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, the gate has passed, the panel has run once, each confirmed finding is fixed or reported, and `MERGED AmgMbuxClassic` is posted.
- Done: no

### 5. The compact layout, after the merge
Lane: a GitHub check
Done when: the compact frames of board v3.7 are drawn in code with v4.0's rims, wells and needle, the digital speed 10 px further right than on v3.5, and its unit in the scale's letters as on v3.8.
- Done: no

## Done so far

- Board v4.2 is on the Penpot page; `README.md` lists its boards.
- The old look, all of it on `fdf80f83`: direction check with one cold reviewer (go, 17:05 UTC), plates v4 passed, goldens green twice, closing set measured. A short bench of `122e311e` gave 0.24 ms GPU in every state and 0.10 ms CPU for the dash itself.
- The shared trip computer (PR 178) and the limiter hold (PR 183) are on `main` since 2026-12-22 12:52 UTC.
- The three questions v3.5 left open are answered (Lead · Design, no. 166 to 168 and 272): the unit over the gear, the open page, the speed scale that waits for a standstill.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do tyre temperature and fuel arrive in free roam? | a check in the real game | 2026-12-16 |
