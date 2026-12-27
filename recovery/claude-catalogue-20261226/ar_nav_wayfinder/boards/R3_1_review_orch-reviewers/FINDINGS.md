# Lead · Design R0: ArNavWayfinder board R3.1 (2026-12-16)
Request: reviewers\requests\20261215-1350_ArNavWayfinder_R3_board.md, section R3.1 (supersedes R3). POSTS.md rows present. Findings and yes/no only.

**Verdict: R0 PASS.**

- RL13: yes. Measured here, C2 against C3: 2,746 px (hood 2,714) in two separate beads, each 43x42 px including its anti-aliased edge. They sit 380 px apart in the cockpit and 590 px apart in the hood. There is 0 red on the on-phase and 1,175 white-hot px, and the rails hold the steady shift look. Two small symmetric beads at the rails' gear ends are within RL13: each pulsing part is ≤42 px, and the total flashing area is tiny. Condition in code: the bead plus its AA edge stays ≤42 px, so draw it at 40 px with no glow beyond.
- RL4: yes. Limiter-off differs from shift (15.2k px cockpit, 7.9k hood), and on differs from off.
- RL20: yes. The steady violet sill under the gear's foot at the vanishing point, dim ink at rest and lit from shift_rpm, puts the shift cue at the gear while the digit stays ink.
- RL19: yes. The steady outer violet hairline is the shape cue, and the CVD and luminance sheet was supplied.
- R3's 1.5 Hz whole-rail pulse is gone: yes.
- Carried: the ≥21-frame flash audit with the reduced-flash 2 Hz breath at 40% depth, and RL17. Plates go through Asset check, then my stage 4.
