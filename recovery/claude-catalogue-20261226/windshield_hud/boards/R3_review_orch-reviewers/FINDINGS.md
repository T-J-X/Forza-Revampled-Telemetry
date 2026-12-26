# WindshieldHud board R3: re-check (orch-reviewers' own, 2026-12-09)

The submitter's figures are in `R3\CHANGES.md`. orch-reviewers spot-checked them on `R3\frames\` with the same zones, and looked at `R3_A` at 1:1 (1200,1275 1440x800).

- **Ribbon C: yes.** 4.5:1 (1780,1680 270x140), the figure CHANGES.md gives. **Ribbon E over the sky:** 4.5:1, yes.
- **The submitter's other figures are not re-run** (crown 4.8–8.6, gear over the sky 13.6/15.6, ribbon A/B/D, hood). The spot checks match the table.
- **Ruling, "PREDICTED":** it is a fixed annotation, so the static print rule applies (PM Update 11): at or under 0.20 static and at least 2.5:1 at 960x540. It is not a live readout, so not 4.5:1. Logged in STATUS.md.
  - **On black (`R3_A`): no, 2.4:1** (1460,1695 270x60; #707C88). That is 0.1 short; a bolder weight or about 10% larger clears it.
  - **Over the sky (`R3_E`): no, 1.2:1.** The probe 1470,1705 245x40 is 98% lit, at a median of #2D302E. The keyline doesn't carry it over a bright sky. Give it the same soft dark pad as the gear.
- **Scrim dome:** the submitter reports the crown straddles the dome's top edge, and the dark rail keeps it readable on both. Not re-measured.
- **Board note:** the footnote text (about 2200–2625, 1795–1825 in `R3_A`) is a board annotation inside the frame. Make sure it is not drawn at runtime.
## R3 refill re-gate (orch-reviewers' own, 2026-12-09)

- **PREDICTED: yes.** 2.6:1 on black (`R3_A`) and 2.5:1 over the sky (`R3_E`), in zone 1460,1695 270x60, with no margin over the sky. Static p95 0.196 across the five cockpit frames.
- The hood figures (2.6/2.5) are the submitter's and were not re-run.
- **Footnotes: yes.** Nothing is lit at 2190,1785 450x50 in `R3_A`.
- **Every item from the R2 re-check is closed on the board.** Still to come: the Blender combiner-glass plate (hardware). Under the 2026-12-08 rule the dash holds for it before merge.

