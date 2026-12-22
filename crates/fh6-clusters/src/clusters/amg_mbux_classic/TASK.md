# AmgMbuxClassic: task

## Now

- Stage: verify. The direction check ended 2026-12-22 at 17:05 UTC with go: its three changes are in the code since `896b99e2` (board v3.8) and were seen on its render.
- The closing look at that render found three more small ones, in the code since `fba3d102` (board v3.9): the mirror floor under the two symbols and the logo, TYRE at FUEL's height, and the short red rules in the plain brand red. `122e311e` adds a tenth gear that keeps clear of the needle (state 10 of the same board).
- After that, the light between the dials: a fix of 18:05 (`342eab45`) was right on the plain pictures and too bright over the plate the game has under the dash. It is right on both now (HISTORY.md, Light over the game's cover plate); of the four plates only `page_land.png` changed.
- Stage 4 is complete: Lead · Design passed all four plates at 15:38 UTC, Asset check ring and landscape at 15:13, the two faces at 15:52. The landscape's last file (`1e306f68`) passed Asset check at 19:41, over the game's cover plate and over nothing.
- Not on `main`: `main` has the scaffold. Build 1 and build 2 (board v3.3) are gone from the branch.
- The closing render set of `fba3d102` was drawn, measured and looked at. It is drawn again on the head that has the new goldens; the answers are drafted in `D:\FH6\dashes\amg_mbux_classic\review\` (`CLOSING_draft.md`, `AUDITS_draft.md`, `HANDOVER_draft.md`), the evidence is in `review\closing\`.
- The eight goldens were drawn again on GitHub after the last fix, for `00c76e01` (run 51150231011), looked at one by one at 1:1 and committed; no other dash's golden changed.
- Needs: on the head that has them, the goldens a second time, the closing set and the live bench, all on that one head; then Orchestrator · Supercar's gate and a panel seat. The dash's code is that of `1e306f68`. A short bench of `122e311e` gave 0.24 ms GPU in every state and 0.10 ms CPU for the dash itself.

## Next action

Draw and measure the closing set with the program GitHub builds for the pushed head, and look again at what the last fix touches. Run the full live bench with the whole card, put its numbers into the handover and ask Orchestrator · Supercar for the gate.

## Left, in order

### 1. Plates v4 through their reviews
Lane: a review
Built on 2026-12-22 at 15:03 UTC and passed by Asset check at 15:13. The two faces were composed again at 15:34, on the processor: the glass ends in the car's clear edge. Lead · Design passed all four at 15:38 and does not need to see them again.
Done when: Asset check passes every plate, the ring with photos 01 and 02 beside it, and Lead · Design passes them at 1:1.
- Done: yes, 2026-12-22 15:52 UTC

### 2. The plates in the code
Lane: a GitHub check
`ac0285ee` has the code (`plates.rs`); its `dash_gates` passed on GitHub (run 51099202428).
Done when: the dash draws its four plates, still draws plainly without them, `dash_gates` passes, and `02_mid_cruise` beside board v3.7 differs only in logged points.
- Done: yes, 2026-12-22 16:56 UTC: run 51110730387 on `f0a2ff3f`; the drawing without files is `review\direction_check_v3_7\noassets.png`

### 3. Direction check with a cold reviewer
Lane: a review, then one render on the light lane
The reviewer ran once, 16:34 UTC. The answers are in `D:\FH6\dashes\amg_mbux_classic\review\direction_check_v3_7\`.
Done when: the three changes are seen on a render of the new head and the check is posted.
- Done: yes, 2026-12-22 17:05 UTC: go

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
Done when: the compact frames of board v3.7 are drawn in code, the digital speed 10 px further right than on v3.5, and its unit in the scale's letters as on v3.8.
- Done: no

## Done so far

- Board v3.9 is on the Penpot page; `README.md` lists its boards.
- Look test 2 chose the ring's finish and plates v4 are built, both on the local lane through the queue.
- The shared trip computer (PR 178) and the limiter hold (PR 183) are on `main` since 2026-12-22 12:52 UTC.
- The three questions v3.5 left open are answered (Lead · Design, no. 166 to 168 and 272): the unit over the gear, the open page, the speed scale that waits for a standstill.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do tyre temperature and fuel arrive in free roam? | a check in the real game | 2026-12-16 |
