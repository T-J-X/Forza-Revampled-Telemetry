# ZNismoSport: task

## Now

- Stage: board. Resting since 2026-12-22: it is in line 6 of `D:\FH6\orchestrators\ETA-ALL-DASHES.md`. Start when Lead · Efficiency rings, and look at `codex\BOARD.md` first.
- On the branch, not on `main`: the pods v5 (`d719d09a`, 2026-12-16), then v5.1 of the pods and hub on top (rendered 2026-12-16 17:58 UTC, committed 2026-12-22), the plastic grain and their recipe. Nothing is left open in the worktree. `mod.rs` is still the scaffold, on the branch and on `main`.
- v5.1 is a record, not a plate: its hub is too small, and its hoods cover the upper ticks and the 0.5 of the boost face. Levels, for the next round: housing p95 0.100, max 0.327; hub p95 0.063, max 0.076. Sheet beside the photo: `D:\FH6\dashes\z_nismo_sport\renders\2026-12-16_v51\P5_ref01_v5_v51.png`.
- Passed: board R4 (Lead · Design, 2026-12-09); pods v5 at Asset check (2026-12-16). Lead · Design sent v5 back on two shapes, the hub and the hoods. v5.1 has both in the sizes of that day, which were wrong (item 1), and its hood hides the print: do not send it.
- Back from plates to the board since 2026-12-22. Measured against references 01, 15 and 19, R4 itself is off: pod faces, scales and spacing, dial angle, emblem, ring and shift row. A fix starts on the board.
- Ruled on 2026-12-22 (Lead · Design, 07:40 UTC): the gear stays at the car's own place, and the driven car's logo takes the place of the chrome Z, in the same chrome.
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `d719d09a`. The old ones are in `D:\FH6\dashes\z_nismo_sport\archive\pages_2026-12-21\`.

## Next action

Merge `origin/main` if it has moved (last merged 2026-12-22, `19e7474b`). Then copy `zn_board_r4.mjs` and `render.sh` from `D:\FH6\orchestrators\orch-retro\board-generators\` into the dash's own `boards\r5\` folder, name the first one `zn_board_r5.mjs`, and put in the pod and dial numbers of [SKILLS.md](SKILLS.md). Both run without a lane. Proof: the cruise picture beside `ref_01` and `ref_15` at the same size, every measured ratio within 3% of the photo.

Lifting the hood of v5.1 first would be lost work: the faces, scales and spacing under it change on R5.

## Left, in order

### 1. Board R5, everything in one round
Lane: Penpot, a review
- The pods and the dial by the measured numbers, with the white zone arcs, the white grooves and the trapezoid row.
- The hub as on `ref_01`: a black dome of 0.31 of the face with the needle over it. The 20 px of 2026-12-16 was wrong (Lead · Design, 2026-12-22, no. 190).
- The hoods as on `ref_01`: they end near 2:35 and 9:30. The 4 and 8 o'clock of 2026-12-16 was wrong (Lead · Design, 2026-12-22, no. 191).
- The pod numerals white at one constant level, 0.50 to begin with, and the ring's highlight up to 0.75 through a knee. Gear and speed stay the brightest things. The answer is yes; name photo `ref_01` in the request, and Lead · Design confirms it with the R0 of R5 (Lead · Design, 2026-12-22, no. 192).
- Four limiter pictures: rest, build-up, the needle at noon with the whole row red, and the limiter as an on frame, an off frame and their difference.
- The driven car's logo in the centre, in the chrome of the Z: on the board the Porsche, as its dial logo, because the free centre is 96 px wide and a wordmark would be 7 px high there. The name TJX, up to 220 px wide, where no needle crosses it.
- Twin-gauge needles that stop at 0.37 of their radius, before the figures; the 1200 x 540 layout; the colour options.
- The open question below, in the same request.

Done when: the strobe box is 42 px at most, glow included, the logo reads at 1:1, orch-retro and Lead · Design have passed R5, and the open question has its answer.
- Done: no

### 2. Plates, all in one render session
Lane: the 3070, a review
The table in [SKILLS.md](SKILLS.md), from the dash top to the emblem. Proofs beside the photos first, then one Asset check and one look by Lead · Design for all of them.
Done when: Asset check has passed every new key, and Lead · Design has said yes to the pods beside reference 01 and to the screen beside reference 15 and the stills in `D:\FH6\shared\references\film-bar_2026-12-21\`, with no part that reads flatter.
- Done: no

### 3. Build, then the direction check
Lane: a build slot, the 3070, a review
The modules written while waiting go together in `mod.rs`, with the tyre temperature checked in the game or its fallback used, and the colour options for pod needle, face and lamp under the dash's own keys.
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

- Write `scale.rs` and its tests: the `DialMode::Track` angles for limiters of 6,500, 7,500 and 9,500 rpm, with `shift_rpm` at 0 degrees each time.
- Write `row.rs` and its tests: the four pairs, the whole row red on the frame of the needle at noon, the release 120 rpm under, nothing red with `no_shift_cue`.
- Write `needles.rs` and its tests at 60, 120 and 144 Hz: no overshoot, the stepper's top speed, the G pod held at its end stops, 14.7 psi = 1.01 on the boost face, power that never divides by zero.
- Write the recipe for all the plates on the hero library, up to the render call. It needs no lane until it renders.
- Cut the evidence sheets on the CPU: references 01, 12 and 15 and frames 45, 165 and 265 of `ref_19`, each at the size its part has on the board.
- Correct `RESEARCH.md` on the branch (part P6, sections 3, 9 and 11.2) with the measurements of 2026-12-22, and log it in `HISTORY.md`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do the pod levels of item 1 hold on the drawn board: numerals at 0.50, the ring's highlight up to 0.75? | Lead · Design, with the R0 of R5 | 2026-12-22 |
