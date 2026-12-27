# ArcLadderCascade board R1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). Findings and yes/no only.
orch-reviewers re-gated the shift log itself on `r1_02_mid_cruise` (1700,2005 440x45): **1.7:1**. Confirmed.

1. **Ladder reads as a tach:** **yes** at cruise, where the charge climbs with a clear edge. At redline all 12 stages go uniform pink and read as a dotted ring.
2. **Cascade as a discharge, not a flash hazard:** NOT ASSESSED for timing (one frame).
   - The crown-to-sphere arc reads as a discharge.
   - The "under 3,000 px²" figure counts only the arcs. The 15 pods (about 21,600 px² lit) also strobe at the limiter.
   - Run `flash` on the sequence.
3. **Shift log reads:** **no.** 1.7:1 against 4.5:1; it vanishes at the blur gate. No red tick shows in any state.
4. **Separate from NeuralCyberSynapse and ChronoEventHorizon:** **partly.** The horseshoe with ball gaps is its own shape. The 15-pod straight strip repeats Synapse's device, and the gear sphere is close to Chrono's centre object.

- **Gates:** gear 20.5:1, speed 17.8:1 or better, ladder about 20:1. All yes.
- **Static: no** on the shift-log baseline (1703,2020 434x13, p95 0.395). The labels are at 0.147.
- **Envelope:** yes. The pods start at y about 1518, with no margin.
- **Painted optics:**
  - The electrode sphere is a 1 px rim over a faint radial gradient, a painted disc.
  - The pods are flat squares with a glow.
  - The 3 px plates and 8 px balls give the ladder no mass.
- **Clutch-in dim (04):** nearly invisible.
- **TV lines:** TV4 and TV5 are yes. TV1, TV3 and TV6 are no. TV2: close to the flat outline sheet.
## r2 re-check (orch-reviewers' own, 2026-12-09)

Checked: `r2_03_redline` at 1:1 (the envelope, 1200,1515 1440x560), and the log on `r2_02` at 2x (1650,1960 560x115).
- **Shift log: yes.** 8.5:1 (1700,2000 440x55), against 4.0:1 in r1. Amber ticks below the baseline mark the downshifts.
- **Baseline: yes.** No longer flagged by `static` across the five states.
- **Static, log ticks:** the ticks are flagged at 0.752 because every board draws the same log. That is a board artefact: live, the log scrolls. The build must show that it moves.
- **Redline zones: yes.** The plates read as cyan on the left and over the top, yellow at about 1 o'clock (two), and pink at 2–4 o'clock (three).
- **Separation: partly.**
  - The pink spark-gap "dumbbells" between every plate use the redline pink all round the arc, so the pink zone is not the only pink on the ring.
  - The crown's 15 pink zigzags also repeat that pink.
  - At glance the ring reads as alternating cyan and pink all the way round, and the three pink redline plates do not stand out from it.
  - Fix: give the gaps a neutral or cyan tint below redline.
- **Sphere:** the rim, specular and bounce read as glass now, a step up from r1's painted ball.

## r3 redline re-check (orch-reviewers' own, 2026-12-09)

Checked `r3_03_redline` at 1:1 (1200,1515 1440x560).
- **Separation: yes.** The gap balls are now neutral grey-blue. The ring reads cyan, then yellow (2), then pink (2 plates at about 3 and 4 o'clock), and the pink plates are the only pink on the ring.
- The pink crown at the limiter reads as the limiter cue, apart from the ring.
