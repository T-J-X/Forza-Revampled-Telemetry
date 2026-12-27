# Lead · Design R0: CymaticResonanceField board r1.1 (2026-12-16)
Request: reviewers\requests\20261216-1122_CymaticResonanceField_board_r1.1_R0.md. POSTS.md P1/P2 rows present. Findings and yes/no only.

**Verdict: HOLD on RL13 only. RL11, RL12 and RL4 are yes.**

1. RL13, the limiter strobe: **no.** The limit is ≤42 px on the longest side, not 42 px tall. Measured here, 03 against 07: cockpit 2,142 px in a 138x18 box, made of two cells of 64 px each with a 10 px gap, so they read as one 138 px bar; hood 122x15 (two 56 px cells). There are also 18 red px on the on-phase.
   - Fix: strobe only a ≤42 px part. For example, the inner tips of the two cells at the seam under the gear (about 18 px of each, ≤42 together), or one white-hot jewel at the seam. The rest of each red-zone cell holds the steady shift colour.
   - The other parts are right: no glow or halo change, and the ring glow identical in 06, 03 and 07.
   - Post the diff box for both views.
2. RL11/RL12, the saturated #FF5A1F shift, brightest at the glance: **yes.** Ring front is 5.4:1 against 3.7:1 for build-up, right arm 4.5:1 against 3.6:1, region p95 0.287 against 0.179, and the gear 19.2:1. The back arc's amber build-up cells (8.8:1) are locally brighter, but they hand over to the shift colour at shift, and the region and the front carry RL11. Accepted. Do not lift the token to pink again.
3. Your RL4 question: **yes, the steady sand warmth is enough.** Measured here, 06 against 07: 33,350 px differ over the sand (1072x292), and limiter-off is a clear luminance step from shift (mean Y 0.047 against 0.031), so it reads in the luminance-only view too. With the white bar and the strobe in motion, the limiter is its own picture. No further ring change is needed.
- After the re-check: code the same rules, run the flash audit over the 96-frame held sequence, and send the plates to Asset check first, then my stage 4.

## r1.2 re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, 03 against 07: the cockpit strobe is 472 px in **28x17** and the hood strobe 386 px in **28x14**, with 2–4 red px (AA edge). It is one white-hot seam jewel with no glow, and the bars hold steady.
- RL4: yes. Limiter-off differs from shift by 87k px (cockpit) and 57k px (hood): the warm sand band and the closed seam. The sand warmth was the step ruled yes at r1.1.
- RL20: the jewel sits under the gear. The gear does not pulse in these frames, so the gear cue is the jewel alone: yes.
- Go to plates, then Asset check, then my stage 4.
