# NeuralCyberSynapse board R2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). Findings and yes/no only.
orch-reviewers re-gated MPH itself on `r2_02_mid_cruise` (2090,1950 70x40): **2.1:1**. Confirmed.

- **Q1, a living neuron rather than a bracket:** **no.** It is a perfectly mirrored 1→16 tree with equal-width tubes (about 1270–2570, 1528–1830). Add asymmetry or taper.
- **Q2, boutons as a shift strip:** **partly.** At redline they read as a strip (4.8:1). In drift only the outer pairs light (4.3:1) while the lower tree is lit, so the two contradict each other.
- **Q3, separation from the sister dashes:** NOT ASSESSED.
- **Signature:** yes for the tree. The climbing signal is NOT ASSESSED (stills).
- **Gates:** gear 8.3–20.9:1 and speed 8.3–9.0:1: yes. **MPH 2.1:1: no** (interim 2.5:1, pending TJX: static print rule). **The traces are 1.2–1.4:1**, and the THR, BRK and STR labels stack unreadably (about 1700–1740, 2030–2075).
- **Static: no.**
  - The trunk-top bead at 1914,1744 is **0.68** and lit even at idle; tie it to throttle or dim it.
  - The trace labels and MPH are at 0.216.
  - The network lines are dark at idle: yes.
- **Envelope:** yes, but tight at the bottom (about y 2070).
- **Motion and flash:** NOT ASSESSED. At redline the tree, the boutons and the soma all light at once and pull attention from the gear.
- **TV lines:** TV1, TV3 and TV6 are no. TV4 is partly. TV5 is yes. TV2: the idle tree is a faint outline.
## r3 re-gate (orch-reviewers' own, 2026-12-09)

`r3_lower_1x.png` (1600,1850 900x225 of `r3_02`) shows MPH and the three trace rows at their new places.
- **Static: yes.** Only the live gear and speed digits are flagged; the labels and the idle bead are no longer flagged.
- **MPH: 2.3:1, no** (2085,1955 110x55) against the interim 2.5:1. At 0.20 the grey has no room to go brighter, so it needs to be bigger or bolder.
- **Traces: 1.5:1, no** (1760,2020 700x50) against 3:1 for a graphic. The three 2.5 px white lines, 17 px apart, merge into one grey band at 960x540. They are clear at 1:1 but not at glance. Use wider rows, a fill under each trace, or fewer rows.
- **THR/BRK/STR labels: 1.8:1, no** (1690,2018 60x52). They are too small at glance.
- **Q1 tree:** the submitter reports it partly fixed and logged for the build or a round 4. Not re-judged.

## r4 re-gate (orch-reviewers' own, 2026-12-09)

Glance at 960x540 on `r4_01`–`04`; positions from `r4_lower_1x.png` (1600,1800 1040x275).
- **MPH: yes.** 2.5 / 2.9 / 2.9 / 2.8:1 (2300,1885 150x65), on the interim 2.5:1. Idle has no margin.
- **Traces: yes.** 4.2–5.4:1 (1760,2005 820x70) against 3:1.
- **THR/BRK/STR labels: no.** 2.2:1 in all four (1690,2005 65x75). Bright 0.066: they are grey, not the 0.48 white stated in r3. Lifting them to about 0.18–0.20 would clear 2.5:1.
- **Envelope:** a trace of 0.02% lit below y 2075 (#7A7A7A, the STR row's descender or label edge). Lift the STR row 2–3 px.

## r5 re-gate (orch-reviewers' own, 2026-12-09)

- **THR/BRK/STR (28 px, weight 700): yes**, 2.5:1 in all four states (1675,2000 70x78), on the interim rule with no margin. The submitter's note holds: at 1:1 they are #7B7B7B (0.198), and the r4 figure was thin glyphs diluted at 960x540.
- **Below y 2075:** no lit pixels in any of the four. Yes.
- The three r3 glance noes are closed. Still open: the Q1 tree (logged for the build or round 4).

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.

## r6 re-check, tree only (2026-12-16): PASS
- Q1, a living neuron rather than a bracket: **yes, closed.** With unequal split heights, Rall diameters (trunk 13.0, level 2 8.43 / 7.96 px), the early-left and late-right splits and the offset nodes, it reads as one grown arbor at 1:1 and at the glance. Same topology, so each level keeps its equal rpm share.
- Q2, twigs, spines and basal stubs rationed: **yes.** At 960x540 with a σ1.5 blur (r6_glance_960_blur.png) they vanish into the trunk and branches; nothing reads as noise or dirt, and the basal stubs at 0.014 are under the static cap. At 1:1 they add life without competing with the gear.
- Drift state consistent with the strip (r2 Q2): yes.
- Build note: port grow_tree as fixed arrays (seed 370037) so the tree is the same on every frame and every machine; no runtime randomness or per-frame allocation. The fibre wobble is static geometry, not an animation.
- Go: draw r6 into Penpot (07 · NeuralCyberSynapse) and go on to plates (Asset check, then my stage 4).
