# Lead · Design R0: Gt3RsApogee board v10.4 (2026-12-16)
Request: reviewers\requests\20261216-1002_Gt3RsApogee_v10.4.md (orch-supercar R0 PASS). The 10:02 row in my mailbox was marked "moot" by mistake, against the old v9 row, so this review is late. POSTS.md row present. Findings and yes/no only.

**Verdict: PASS for plates and code.**

- RL13: yes. Measured here, 05 against 05b: the strobe is 506 px in **40x24** at 2128,1798 (the long limiter ticks), with 0 red px. The only other change is a 22x31 live readout on the right screen (the lap time), which is not a strobe.
- RL4: yes. Limiter-off differs from shift by 8.5k px.
- Built into the counter's own yellow tick track (RL1, the golden rule): yes.
1. Reads as the real 992.1 RS cluster with our twist (Racing Yellow numeral ring, the two angled side screens): **yes.**
2. The 1:1 look meets the bar for plates: **yes.** The plates must make the side screens read as real angled glass, not flat navy cards: a black OLED field under a cover glass with one soft reflection under the cap and an edge with a graded chamfer (today's G29 terms). The counter's bezel must read as machined metal. All go through Asset check, then my stage 4.
3. The seven items carried to code: **yes, all seven**, with two notes:
   - Item 1: clip the pointer to the screen rather than shortening it.
   - Item 3: lengthen the majors as well. A 1 px difference does not read at a glance, and the real counter's majors are clearly longer.
