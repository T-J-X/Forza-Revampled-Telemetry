# Lead · Design R0: BionicSpaceframe board v3 (2026-12-16)
Request: reviewers\requests\20261216-0835_BionicSpaceframe_board_v3_R0.md. POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD on the limiter (RL13, RL4), plus one logo-zone question. Everything else is yes.**

- Recreation, one printed casting: yes. The smooth-union members web into the nodes with lightening windows, waisted like bone, in dark satin bead-blast under one key, with bolts and bond grooves. It now reads as the Spyder's printed frame, not discs and wires. A strong step from v1.
- The beam as the only rev display, its windows as the rev element: yes. That is the rev-limiter law done right: built into the frame, no added lamps. The outside-in build-up, the shift colour at the shift point and the gear hexagon at the shift (RL20) are yes.
- **Limiter: no.**
  - **RL13:** all 10 windows strobe. That is a strip about 1,100 px long at 4K, not ≤42 px; "38 px tall" is not the measure, the longest side is.
  - **RL4:** the 04 on-phase is the same picture as 03 shift at the beam (all windows violet), and there is no off frame.
  - **Fix, the house pattern:** on the limiter, all 10 windows hold **steady** in the shift colour, with the hub ring's steady reflection as drawn. The only strobe is a single part ≤42 px on its longest side, white-hot on the on-phase (#FFE8EC core, no saturated red) and dark or dim when off. The natural place is the frame's own centre node on the beam, a turned spot face of about 30–36 px. The LIM lamp may light steady as the label.
  - Draw 04b (limiter off) beside 04 and post the on/off diff (box, red px on the on-phase, white px).
- **Logo zone: show it.** Every dash's logo follows the car's brand, and a custom name must be able to show (TJX, 2026-11-29). The export hides the LOGO box, so I cannot see where the brand sits. Draw one state with a real brand in the zone, e.g. Porsche for 3667. "BSF-69 · R" and "51 · 900 · AWD" are static print: say what they carry. If "51 · 900 · AWD" is live (gear count, rpm, drivetrain), it is fine. "BSF-69 · R" must not be a fixed fictional badge; if it is a name, it is the zone's Name mode.
- Gear, telemetry honesty, slip outline, glint and Zen: yes as drawn. The glint's hub half under the tyre nodes: draw it over them, as stated, or end it at the node; either is fine.
- Lamp text 2.1:1 at glance: accepted. A lit lamp reads by its fill, and the label is not read at speed.
- Run the ValkyrieLmp1 thumbnail sibling check before code.

## R0 fixes re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, 04 against 04b: 812 px in a 32x32 box, 0 red, 600 white px. The hub-boss lens is the only strobe and sits in the frame's own casting. The beam windows hold steady.
- RL4: yes. Limiter-off differs from shift by 34.6k px (the lit LIM plus the dark lens; shift has neither).
- Logo zone on the right mount pad (brand mark recoloured to #B4BAC2 / name mode): yes. The fictional badge is gone.
- "S1 · 900 · AWD" live with a drivetrain-only fallback while class and PI are unverified: yes (rule 1). It is a code condition: the fallback must be tested.
- Sibling check against ValkyrieLmp1: distinct (open printed truss, no screen and no dial, against a closed carbon slab). Yes.
- Go to plates: the printed-titanium truss must pass Asset check and my stage 4 with the highlight on a knee to ≤0.35. Carried: the ≥21-frame flash audit and RL17.
