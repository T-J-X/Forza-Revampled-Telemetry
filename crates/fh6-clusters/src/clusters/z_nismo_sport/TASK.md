# ZNismoSport: task

## Now

- Stage: **board R5 waits for its R0.** TJX typed "start board R5" in this chat on 2026-12-22, so it did not wait for its line in `D:\FH6\orchestrators\ETA-ALL-DASHES.md`. The request is `D:\FH6\orchestrators\reviewers\requests\20261222-2142_ZNismoSport_board_R5_R0.md`, eight yes/no questions.
- The board: `D:\FH6\dashes\z_nismo_sport\boards\r5\v11\` (seven states, sheets, check output) and the Penpot page, where `R5 (2026-12-22) · 02_mid_cruise · layers` has every part as its own layer. All 18 sizes are within 3% of the photos, no gap is under 10 px, the glance test passes in every state and colour.
- On the branch, not on `main`: the pods v5 (`d719d09a`, 2026-12-16), then v5.1 of the pods and hub on top (rendered 2026-12-16 17:58 UTC, committed 2026-12-22), the plastic grain and their recipe. `mod.rs` is still the scaffold, on the branch and on `main`.
- v5.1 is a record, not a plate: its hub is too small, and its hoods cover the upper ticks and the 0.5 of the boost face. R5's numbers replace the recipe's.
- Passed: board R4 (Lead · Design, 2026-12-09); pods v5 at Asset check (2026-12-16), sent back by Lead · Design on hub and hoods.
- Light, since 2026-12-22 20:05 UTC: metal p95 at most 0.20 and never over 0.35, the ring's highlight too. The 0.75 is gone. Print stands at one constant 0.50.
- Needs: R0 answers, then the 3070, a build slot, goldens, a panel seat.

## Next action

Read `D:\FH6\orchestrators\mail\ZNismoSport.md` for orch-retro's R0 answer. On a yes, put the row into Lead · Design's mailbox yourself. Fix the findings in one round, together with the two points under item 1. No plate before both have said yes.

## Left, in order

### 1. Board R5, the R0 round
Lane: a review, then Penpot for the fixes
How to go on from what is drawn, in `D:\FH6\dashes\z_nismo_sport\boards\r5\`: `NOTES.md` says what each file does. `rerun.sh V OPT CHECKDIR` renders and checks everything in two minutes, `full_run.sh` paints the housing first, `pen_layers.py` and `pen_pictures.py` cut the layers for Penpot, `serve.mjs` hands them to the tab.
- The lit grooves measure 0.51 at idle and cruise; the cap for a live reading is 0.50 (RL18). Take `groove` in `LV` from 0.85 to 0.82.
- One more light to choose: the standard Z's own, a white ring with a blue flare (`ref_02`).

Done when: orch-retro and Lead · Design have passed R5 and the eight questions have their answers.
- Done: no

### 2. Plates, all in one render session
Lane: the 3070, a review
The table in [SKILLS.md](SKILLS.md), from the dash top to the flare; R5's painted housing (`zn_hw_r5.py`) is the pattern for shape and place, the film for light and depth. The light that the ring throws on the metal is a plate of its own, because it moves with the revs. Proofs beside the photos and the film first (`beside_film.py`), then one Asset check and one look by Lead · Design for all of them.
Done when: Asset check has passed every new key, and Lead · Design has said yes to the pods beside reference 01 and to the screen beside reference 15 and the stills in `D:\FH6\shared\references\film-bar_2026-12-21\`, with no part that reads flatter.
- Done: no

### 3. Build, then the direction check
Lane: a build slot, the 3070, a review
The modules written while waiting go together in `mod.rs`: the dash's own angle function for the uneven rev scale, the logo in the centre and the name at the "nismo" place (the shared zone's Brand, Name and Both), still parts drawn for `common::face_light`, the tyre temperature checked in the game or its fallback used, and the colour options for pod needle, face and lamp under the dash's own keys.
Done when: `mod.rs` has no `Scaffold::new`, the dash tests assert the values of RESEARCH section 4, the options are listed in `spec.md` and `mod.rs`, the cruise render matches board R5, and orch-retro has said yes to the look.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: `dash_gates` passes, the flash audit passes on a held limiter, a low-rev and a high-rev car are rendered, GPU is under 0.5 ms, and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
- Before `ready`: this branch still carries orch-retro's old batch (up to `10b28616`) with 37 files of other Retro dashes. Do not delete them here and merge this branch. Tried out on 2026-12-22: Git then puts the README, RESEARCH and spec of the other branches from that batch back to old text, and shows no conflict. Make a new branch from `origin/main` instead, bring over only this dash's paths (`git checkout claude/dash-z-nismo-sport-98858e -- <path>`) and open its pull request.
- After every merge of `origin/main`: `RESEARCH.md` still has its section 11. If not, another Retro branch was merged the wrong way, and `git checkout 943f76d4 -- <path>` brings this dash's README, RESEARCH and spec back.

Done when: every closing line is answered, orch-retro has run the six-lead panel, each confirmed finding is fixed, and `MERGED ZNismoSport` is posted.
- Done: no

## While you wait

- Write `scale.rs` and its tests. The real scale is uneven, so `DialMode::Track` does not fit: 0 stands at 126 degrees from noon, 2/7 of `shift_rpm` at 180, `shift_rpm` at 360; even steps in between. Test it for limiters of 6,500, 7,500 and 9,500 rpm.
- Write `row.rs` and its tests: the four pairs, the whole row red on the frame of the needle at noon, the release 120 rpm under, nothing red with `no_shift_cue`.
- Write `needles.rs` and its tests at 60, 120 and 144 Hz: no overshoot, the stepper's top speed, the G pod held at its end stops, 14.7 psi = 1.01 on the boost face, power that never divides by zero.
- Write the recipe for all the plates on the hero library, up to the render call. It needs no lane until it renders.
- Cut the evidence sheets on the CPU: references 01, 12 and 15 and frames 45, 165 and 265 of `ref_19`, each at the size its part has on the board.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The eight questions of the R0 request, above all: may the screen's print stand at 0.50 like the pods', and may the housing be pressed together in height? | orch-retro, then Lead · Design | 2026-12-22 |
