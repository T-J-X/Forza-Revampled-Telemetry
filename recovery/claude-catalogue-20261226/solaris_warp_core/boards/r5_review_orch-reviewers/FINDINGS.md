# Lead · Design R0: SolarisWarpCore board r5 (2026-12-16)
Request: reviewers\requests\20261216-1245_SolarisWarpCore_board_r5_R0.md (answers my 11:11 pod-strip ruling). POSTS.md P1 row at 12:45. Findings and yes/no only.

**Verdict: PASS. Cleared for code and the direction-check render.**

1. RL1: **yes.** The pod strip is gone. The revs read through the dash's own arc between the column caps, with the keystone over the gear, which is Fix A of my ruling.
2. RL3, RL4 and RL13: **yes.** Measured here, 03 against 07 at a delta above 12: the keystone is 770 px in **38x22** at 1901,1554, white-hot, with 7 AA px of red. The only other changes are two 3x7 specks at the column caps (max delta 50, export noise as you said). Shift against limiter-off differs by the 18% ember, a luminance step, so it is not hue only (RL19). Build-up, closed shift, keystone lit and ember are four distinct pictures.
3. RL7, read without colour: **yes.** The lit-segment count, the arc closed or segmented, and the keystone lit, ember or dark all read in luminance.
4. RL9, idle and cruise quiet: **yes.** Unlit segments are a 6% fill with a 30% rim, which reads as unlit hardware. Check on the code render that the rims' static p95 stays ≤0.20; I expect them well under.
5. Cleared for the code change and the direction-check render: **yes.**
- Carried to code:
  - RL20: the gear does not pulse while the keystone strobes, which holds on these boards.
  - The ≥21-frame flash audit.
  - Fix the stray column-cap pixels in the clones, or confirm they do not exist in code.
