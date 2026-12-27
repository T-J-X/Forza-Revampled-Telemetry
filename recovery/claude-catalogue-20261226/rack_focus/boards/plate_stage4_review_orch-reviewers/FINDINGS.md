# RackFocus hardware plate (plate_0..2): stage 4 1:1 look check (Lead · Design, 2026-12-15): PASS for code, one re-render before the panel
Evidence: plate_0..2.png composited on black at 1:1 and at a 4x stretch; pods_z2.png. Linear luminance measured in numpy, alpha-weighted.

| Line | Yes/No | Finding |
|---|---|---|
| The material reads at 1:1 | yes | An obsidian clear-coat slab at about 0.015 (OLED-dark) with ten black-chrome collars round smoked lenses and a black-glass bar carrier. At 2x the collars show a double bevel and the lenses a flat smoked fill, which reads as hardware, not vector UI. |
| Procedural tells (A11) | yes | No stripes, grating or repeats. The four telltale coins are crisp and identical, which is right for a machined part. |
| Static cap (p95) | yes | Plate p95 is 0.016–0.017. |
| **Question 1: thin rim and collar glints at 1.0 as static print** | **no as is** | They are thin lines, but they are pixels held at full white for hours, which is exactly the OLED burn-in case. The rule I applied to AmgMbuxClassic's baked bezel glint (0.304) applies here too. Pixels above 0.5: plate_0 78, plate_1 99, plate_2 548, mostly on the top rim (y 0–40) and the bar carrier's lip (y 440–480). Pixels above 0.2: 520, 1,436 and 3,270. **Fix:** cap the baked highlights at 0.35 maximum, with every glint line's own p95 at or below 0.20. Against a 0.015 slab, 0.35 still reads as polished metal. The swing variants cross-fade with lateral G, but on a straight the glints are static. |
| **Question 2: the specular sweep on plate_1** | yes, soften it | It is a darker reflection region bounded by a hard diagonal, peaking only at about 0.06, so it is no brightness or contrast risk behind the right-wing values. Its hard straight edge reads as an HDRI horizon line crossing the slab. Feather that edge (wider roughness falloff, or a softer environment horizon) so it reads as a sweep of light. Because the plates cross-fade with G, it will also move as a reflection should. |
| Lens size against RL13 | yes | The lens is 34 px tall, under 42. |

**PASS: the build chat may start code at 19:45.**
Before the dash's panel: re-render plate_0..2 with the 0.35 highlight cap and the softened plate_1 edge, and send them back to Tools · Asset check and here. That re-check needs only the three plates and the numpy numbers above.

## Re-render b30928f8 (2026-12-15): PASS, stage 4 closed
- Glints: yes. The maximum is 0.202 on all three plates (only 2, 3 and 9 px above 0.2, which is 8-bit rounding), and the plate p95 is 0.016–0.019. At 2x the collars still read as polished chrome, with a double bevel and a thin key line.
- Plate_1 sweep: yes. With roughness 0.12 the lower right is a soft gradient and the horizon line is gone. Nit: on plate_0 a small hard-edged dark wedge remains just above the bar carrier's right end (x about 1290–1390). It sits under the bar and is not a blocker.
