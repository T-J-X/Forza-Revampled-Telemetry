# ZNismoSport board R2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `02_full.png`. Findings and yes/no only.
Request: `requests\20261201-1820_ZNismoSport_board.md` (Round 2). Renders: `..\r2\`. References: ref_01, ref_15, ref_17.

## Questions

- **Q1, gear in the dial or at the real position (evidence only; the choice is TJX's or the orchestrator's):**
  - Both pass: gear 17.8–19.2:1.
  - Dial centre covers the Z emblem and the flare that ref_15 shows there.
  - The real position (`02_mid_cruise_option_gear_left_crop.png`) matches ref_15's upper-left "P" and restores the Z, but the "4" sits about 10 px above ACCEL, so it can read as that gauge's value, and it is far from the shift strip.
- **Q2, pods as period stepper gauges:** partly.
  - The scales are believable (BOOST against ref_01), and the needles and hubs are right.
  - The housings are grey gradient rings on a dark halo, not ref_01's deep matte cowls that shade the face.
  - POWER and G have no real counterpart.
- **Q3, is the NISMO ring the only glow?** No, but the flare and the redline strip glow as on the real screen. The speed, twin gauges and pods are flat white or orange on black.
- **Q4, twin gauges:** the structure matches ref_15 and ref_17, but the arcs are flat red fills. **The ACCEL/BRAKE and TYRE red arcs are always on, which is red as structure:** it breaks V12 and modern-digital.md's "no red for structure" (confirmed in `02_full.png`).
- **Q5, apart from GtrNismoMfd and HakosukaS20:** yes by layout (a central ring, three pods above, side twins). orch-reviewers has all three R2 boards on file.

## Reads as the real RZ34 screen? It is a clean reduction, not the screen

- The ring is a 4 px pink stroke with a glow, where ref_15 has a thick light-filled rim, a dark textured track, fine tick bands and a striated redline.
- The Z is a grey italic glyph with a smear, not the chrome logo with its lens flare.
- **The rounded-rectangle outline panel** (`02_full.png`, about 250..1190 x 185..555) is a backing panel the real screen does not have.
- In 03 the needle is a stub starting at the gear, not a long pointer from the hub.
- The speed, twin gauges and labels are flat white on black, the AmgOneF1 first-build pattern.

## V lines and the static cap

- **V6:** yes.
  - gear 17.8–19.2:1;
  - speed 16.8–17.9:1;
  - strip 3.5–4.6:1;
  - ACCEL 5.6:1;
  - TYRE 4.5–4.6:1, with no margin in 03.
- **V8:** yes for gear and speed. The 42% and 74°C readouts are about 17 px, borderline.
- **V11 / #7C:** **no.** Static p95 is 0.913: white ticks, numerals and labels, the two twin-gauge rings and the pink ring are static at up to 1.0. Fix: take the static numerals, ticks and rings to 0.18 or less, with the live data on top.
- **V12:** **no** (static red arcs, the pink ring).
- **V15:** yes.
- **V14:** partly.
- **V17:** no.
- **V7, V10, V20:** NOT ASSESSED.
- **TV1:** no. **TV2:** closest to AmgOneF1 (flat zones), partly saved by the ring light. **TV3:** no. **TV4:** NOT ASSESSED. **TV5:** no (traces ref_15). **TV6:** no.

## Open before Blender

1. Q1, gear position (choice); if the real position is chosen, separate the gear from ACCEL.
2. Static white numerals, ticks and rings to 0.20 or less.
3. Red arcs only on state.
4. Drop the outline panel.
5. A light-filled ring rim and track, and the chrome Z (Blender or ComfyUI).
6. A long needle from the hub.
7. Matte pod cowls.
