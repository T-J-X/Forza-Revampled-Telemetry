# VernierLoupe: task

## Now

- Stage: paused
- `main` holds only the scaffold. The built dash is on `claude/dash-vernier_loupe`, head `ff0b7a3c` (2026-12-15), pull request 55, open. It was 37 commits behind `main` on 2026-12-22.
- Passed on that head: orch-liquid-glass's gate (2026-12-15 17:25 UTC); Asset check on the plate and the studio map (withdrawn on 2026-12-22, see below); goldens twice on WSL lavapipe; GPU 0.28 to 0.42 ms per state, 0.254 ms parked, 0.319 ms dimmed.
- Failed: the six-lead panel said no at 18:45 the same day, with 63 findings, 62 of them confirmed: 3 on the rev limiter, 7 on hardware, 18 on design and optics, 9 on code, 26 on documents.
- The design sign-off board's issue 107 (40 findings on v1, 2026-12-01) is still open on GitHub.
- It last resumed on 2026-12-15, after the usage reset (TJX via the TJX desk: "reset is in 4 hours lets do a little").
- Lead · Design answered the panel's seven design calls on 2026-12-16 06:10. None is on a board or in code.
- New since the panel: Lead · Design's rule of 2026-12-22 on the strobing piece. The coded ring does not meet it (AGENTS.md, The rev limiter).
- On hold since 2026-12-15 19:30, stopped in the panel stage: the Project Lead put "fix now or hold" to TJX. No answer was on file on 2026-12-22. If TJX starts this chat on the list, that is the answer.
- Needs: TJX, then a review, then Penpot, then a build slot, then the 3070, then WSL goldens, then a panel seat.
- The bench plate and `loupe_studio_env.png` are made again before the goldens, with the same lamps: Asset check withdrew both on 2026-12-22, because the seam step of asset-forge had damaged the plate (SKILLS.md, Blender plan). Code does not wait for them.
- These pages were rewritten on 2026-12-21 from `ff0b7a3c` on the branch and extended on 2026-12-22. The old ones are in `D:\FH6\dashes\vernier_loupe\archive\pages_2026-12-21\`. When `main` is merged into the branch, keep these three.

## Next action

Once TJX says go, draw the whole fix board of item 1 offline, as one SVG over `D:\FH6\dashes\vernier_loupe\renders\2026-12-15_final_f22d5dd8\VernierLoupe\02_mid_cruise.png`, with `render-svg` (SKILLS.md, Commands). That needs no Penpot seat, no build and no card. The proof is a 1:1 crop of the loupe with a white reading at 7:1 or more at the 960 x 540 glance, a lit vernier line at 5,200 rpm, and no reflection within 175 px of the centre.

## Left, in order

### 1. One fix board with everything on it
Lane: a review, Penpot
Both views. States: cruise at 5,200 rpm, held shift, limiter lit and unlit, one whip frame. On it:
- the seven calls, with the logo inboard (the Porsche logo or the name TJX, readable at 1:1) and the hood reading up from 4.2:1
- the loupe as a cap instead of half a ball, with its polished step; figures at the tape's 1,000s; lines 0 and 10 lit at a whole hundred. Yes to all three. The dash is on hold until TJX says so (`BRIEFING.md`); this counts when it starts again (Lead · Design, 2026-12-22, no. 197)
- the white rpm reading at most 0.50 in cruise and at idle, full from the shift point on (Lead · Design, 2026-12-22, no. 199). At 0.50 it reads about 6.5 to 9:1, computed from the 4.8 to 6.6:1 of today's 0.34, so measure the 7:1 on the board
- ticks that fade in a pull, the tape inside the field, the whip as thin strokes
- a clear step in brightness from build-up to shift
- on the limiter one piece of at most 42 px flashes, the last 8 degrees of the ring, dark until then; the ring holds steady. This replaces the ruling of 2026-12-15, by which the whole ring strobed (Lead · Design, 2026-12-22, no. 198)
- the speed slab's bevel at 10 px or less, with the mph tape running under it

R0 judges the offline PNGs, so it is asked once. Penpot gets the final in one sitting after the yes.
Done when: Lead · Design's R0 is yes on every state in both views.
- Done: no

### 2. The board in code
Lane: a build slot
Merge `main` first. Then, in one build round:
- the loupe: cap, step, a print that no longer shrinks, colour spread 0.04 or less, the key at 40 degrees
- the print: figures, tick fade, a vernier lit only at rest
- the seven calls, with a numeral that stays still and a ripple in its glass
- the rev limiter: delete the old gear echo (`mod.rs`, lines 1376 to 1389 at `ff0b7a3c`), keep the digit white in both views, name or fix the upshift frame where the ring is lit and the echo is off; the strobing piece and the light of the reading as in item 1, the rest of the ring steady on `limiter_held`
- the code findings 54 to 58, 60 and 61 (60 and 61 may become requests in the handover)

Done when: each finding has its commit, and a test fails if the echo is drawn twice, if a whole hundred lights no line, if a tick is sharp past half a pitch a frame, or if the swelled reading folds.
- Done: no

### 3. One render that settles the glass
Lane: the 3070, a review
One `preview-export` run for both views and both held stages, then `unwrap` and 1:1 crops. The new studio map passes Asset check first. Change the studio only if a bevel of the speed or gear piece still reads as a flat hairline (taper the strips), or the loupe as an empty black disc (add one smooth gradient, as on the faces of `ref_04` and `ref_05`). Then the new map goes to Asset check before any code uses it.
Done when: the loupe and the gear piece at 1:1 beside film still `06-white-ceramic-G05692.png` and `ref_04_cyclops_close_up_over.jpg` have Lead · Design's yes, no line of "You send it back when" (AGENTS.md) is true, and the held shift and held limiter differ in a grey still by more than hue.
- Done: no

### 4. Numbers and goldens
Lane: the 3070, WSL goldens
Both held stages, gear 10, reduced flash (the breath dims by `bezel::level_alpha`), no assets, the hood over white, the base-hue badge on chromatic pixels only, and the live bench on a quiet PC (the last one, on a loaded PC, gave +0.153 and +0.332 ms). What the cap costs on the GPU is not known yet.
Done when: each has a file named in the handover, the flash audit is clean over frames 12 to 41 and 45 to 71, the GPU is under 0.5 ms in every state, the dash's CPU share is under 0.3 ms, the goldens match twice on WSL lavapipe, and no other dash's golden is changed by the branch's kit parts.
- Done: no

### 5. Records
Lane: none
The document findings (21, 25 to 53, 59, 63), the sibling and golden-dash checks for v2, the glass's colour spread in RESEARCH.md section 15 and optics.md, a brief in `spec.md` that matches v2, and the section "Housing in the wheel delete": the dash has no case of its own, so it stands on the black glass panel (shared rules, section 6).
Done when: each line of `CHECKER.md` has its answer in the handover, and issue 107 is answered.
- Done: no

### 6. Gate, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: orch-liquid-glass's gate has walked the old findings one by one, a new six-lead panel has run on the final head, and `MERGED VernierLoupe` is posted.
- Done: no

### 7. The compact layout
Lane: a review, Penpot, a build slot, the 3070, WSL goldens
It has its own board and R0, and the merge does not wait for it (shared rules, section 6). In the 1200 x 540 box the gear is the hero and the loupe's rpm comes second (Lead · Design, 2026-12-22). It needs a gear cap of at least 168 (112 today), a speed cap of at least 84 (64 today), any other figure at least 42 (so the tape's figures grow or go) and all light inside. That changes the sizes of the three pieces.
Done when: the board over the GT-R at 1:1 has the gear at 7:1 and the speed at 4.5:1 and passes R0, and the layout is on `main`.
- Done: no

## While you wait

- Write the cap in `mod.rs` and its trace test: at the swell the reading's corner lies near 166 px and leans about 20 degrees, and the image never folds inside the outline.
- Write the vernier and the tick fade as pure functions of the rpm and the rpm moved in the frame, with their tests: 0 and 10 at 5,200, line 4 at 5,240, nothing in a pull. Add one that holds the strobing piece inside 42 px in both views.
- Measure the step on `ref_04` and `ref_05` at 4x (width, which side is bright, which dark) and lay out the comparison sheet with `ref_06`, with an empty slot for the render.
- Find a photo of a domed magnifier standing on a printed scale in the built-in browser, and write into RESEARCH.md section 15 where its reflections lie and how its print bends.
- Write the v2 inventory, the five-golden and sibling checks (findings 27, 28, 30, 31) and the new brief in `spec.md`.
- Start the answer table for `CHECKER.md` in the handover, one line per finding, with the crop each one waits for.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Work the panel's 62 findings now, or hold this dash while a higher-priority one takes its slot? | TJX | 2026-12-15 |
