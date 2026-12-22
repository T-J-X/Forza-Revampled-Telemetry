# AmgMbuxClassic: task

## Now

- Stage: plates v4. Board v3.7 is in force: v3.5 and v3.6 passed R0 on 2026-12-22, and Lead · Design said yes to the ring and the glass of v3.7 at 14:34 UTC.
- In code since `bcd7b6db`: every part of the board that is light or print. The recipe of plates v4 follows v3.7 since `c813f7bf`. No plate of it is rendered yet, and the dash draws none.
- Not on `main`: `main` has the scaffold. Build 1 and build 2 (board v3.3) are gone from the branch.
- The parts that wait for the plates: faces, ring, the page's landscape, and the red light, star and glows that fall on them. They lie ready as a patch and go in when the plates have passed stage 4 (orch-supercar, 2026-12-22 10:07 UTC: no look check, P6, goldens or panel before that).
- Needs: the 3070 for one build, a stage 4 review, GitHub's checks and goldens, a panel seat.

## Next action

Build plates v4 with the recipe of `c813f7bf`: `asset-forge` from the branch's own GitHub run (`gh-check.sh --forge <folder>`), on the local lane through `gpu-lock` with `--priority merge`. Take the ring's roughness and slopes from look test 2 first. Look at two things before the row to Tools · Asset check: the landscape (still dunes, no clouds, no road, its bright line along the horizon) and one crop of the ring beside photos 01 and 02 at one size. The ring is right when it is 5 px wide at the top, one crisp line at the sides with black outside it, and its brightest 10 degrees are at least 7 times its darkest.

## Left, in order

### 1. Board v3.7 on the Penpot page
Lane: Penpot
The page holds v3.5. Add v3.7: the states, the compact frame, one 4K frame.
Done when: the page holds v3.7 and `README.md` lists its IDs.
- Done: no

### 2. Plates v4, one render
Lane: the 3070, a review
The landscape from ComfyUI, the ring in Blender; the recipe composes the two dial faces and the page's picture from the landscape and lays the glass's bright line beside the ring. Send the 1024 px base of the landscape beside the master at 1:1 (Lead · Design, 13:07). Quote Lead · Design's yes to the ring at 0.68 (07:48) in the Asset check row: their limit reads 0.35 per key.
Done when: Asset check passes every plate, the ring with photos 01 and 02 beside it, and Lead · Design passes them at 1:1.
- Done: no

### 3. The plates in the code
Lane: a GitHub check
Done when: the dash draws its four plates, still draws plainly without them, `dash_gates` passes, and `02_mid_cruise` beside board v3.7 differs only in logged points.
- Done: no

### 4. Direction check with a cold reviewer
Lane: a review
The first look at build 1 came before the freeze, so two lines are already no. Give the reviewer a packet with the logo masked and photos 01 and 04, and ask for the revs and the gear.
Done when: the reviewer names it as an AMG Classic, reads both figures right, and the answers are in `D:\FH6\dashes\amg_mbux_classic\review\direction_check_v3_5\`.
- Done: no

### 5. Verify
Lane: the light lane, GitHub goldens, the live bench alone on the card
Done when: the flash count over one full second passes on a 60-frame limiter hold and on a bounce, the breath and the steady style look right, the blind read tells build-up, shift and limiter apart, a low and a high rpm car and a Porsche are looked at, the live bench is inside the budget, and the eight goldens pass on GitHub.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, the panel has run once, each confirmed finding is fixed or reported, `README.md` no longer calls the dash a scaffold, and `MERGED AmgMbuxClassic` is posted.
- Done: no

### 7. The compact layout, after the merge
Lane: a GitHub check
Done when: the compact frames of board v3.7 are drawn in code, the digital speed 10 px further right than on v3.5.
- Done: no

## Done so far

- The shared trip computer (PR 178) and the limiter hold (PR 183) are on `main` since 2026-12-22 12:52 UTC.
- The three questions v3.5 left open are answered (Lead · Design, no. 166 to 168 and 272): the unit over the gear, the open page, the speed scale that waits for a standstill.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do tyre temperature and fuel arrive in free roam? | a check in the real game | 2026-12-16 |
