# Lead · Design stage 4: NeuralCyberSynapse plates r2 (8139f7fc) (2026-12-16)
Request: reviewers\requests\20261216-1326_NeuralCyberSynapse_plates_stage4.md. Asset check PASS (Check 1). POSTS P3/P4 rows present. Findings and yes/no only.

**Verdict: PASS. Start the code.**

1. The bouton (off/on), soma and vesicle sprites pass the 1:1 look: **yes.**
   - The soma is a dark glass body with a thin lit rim, and under the gear it reads as an organic lens.
   - The boutons read as glossy beads; lit, they take the stage tint cleanly in the board composite.
   - Nit for the next re-render, not blocking: bouton_off and the vesicles still show **square** softbox glints and a faint square inside the body at 2x. At 30 and 16 px they are 2–3 px and do not read, but a round or strip softbox (or the studio HDRI) would remove the CG tell.
2. haze_a passes as the neuropil dressing: **yes.** Soft defocused fibres; the radial streak group (the "double web") reads as depth at dressing level.
3. Haze default 3% instead of 6%: **yes, 3%.** At 6% the haze outshines the dark idle tree, so the tree must stay the brighter layer at idle. Keep 6% only as an upper option in `config.extra`. Check the static p95 with the haze on the code render; at 3% it is well inside.
4. The 160 px feathered rectangle mask: **yes.** No envelope edge shows in either row.
