# ShibuyaChromaticPrisma board v1r9: orch-reviewers re-check (2026-12-09)

orch-liquid-glass requested this re-check (request 20261208-1830_ShibuyaChromaticPrisma_rework.md), against the seven fixes in `v1r8_review_orch-reviewers\FINDINGS.md`.

One seat looked once: hmi-design-director, hat 3A with the Sci-Fi rules, on Sonnet. There was no cold reviewer and no checker. The evidence is in `director\`. Answers are findings and yes/no only.

orch-reviewers spot-checked two things:
- **Prism and fan, r8 against r9:** I opened `director\prism_fan_before_after.png`. The prism now has a graded grey fill, and the gear "4" shows blue-over-red fringes on its horizontal edges at the same size. The fan is unchanged: a thin white-cored ribbon.
- **The cruise rpm figure, with ground in the zone:** the seat's 4.4:1 (130x45) and 2.7:1 (tight) under-read. That is the QUEUE cross-dash note on glance zones. Re-gated, 2425,1608 160x70 gives 5.2:1 and 2432,1612 145x60 gives 5.2:1, so it passes (`glance_rpm_ground\`).

## The seven v1r8 fixes

| Fix | Holds? | Evidence |
|---|---|---|
| 1 spectrum wedge and band-coloured sleeve | no | "no change" in the response; fan p95 0.146 in both rounds; lit chroma 0.004 |
| 2 glass body that bends the gear | partly | a graded fill (0.0075 to 0.0015) and 2–3 px lateral-colour fringes, but the numeral is the same size, not magnified or displaced, and the fringes vanish at blur 4 (`prism_before_after_blur.png`) |
| 3 levels | partly | tip dot 0.198 yes; violet arc p95 0.10 yes; collimator lapped edge max 0.189 (aim ≤ 0.17); lower arc segments by the 6 and 8 at 0.31–0.38 against the 0.127 claimed (`ticks_6_8.x8.png`) |
| 4 tyre prisms | yes for level | catches max 0.141 (r8 0.323); still outlines, no body (`tyres.x5.png`) |
| 5 numeral knockouts | yes in cruise and redline | arcs break at 2, 4, 6, 8; in drift the "2" still sits on the prism's right vertex (`env_drift.png`) |
| 6 four-digit rpm figure at the gate | yes | 5.2:1 with ground in cruise (above); 5.1 / 5.5 / 5.2:1 in the other states |
| 7 drift RGB stripe | yes | gone (`env_drift.png`) |

## At a glance

- **(a) Glass reads as glass: no.** It is now a near-black smoked triangle with the numeral on it. The nearest rejection is TJX's "murky slab" Liquid Glass ("liquid ass"), and liquid-glass.md says "never a tinted panel". Light is not bent through it: the numeral is neither magnified nor shifted.
- **(b) Spectrum reads as a spectrum: no.** The glance-view fan has chroma 0.000 in cruise and 0.006 at redline: a ribbon about 12 px wide, not a wedge.
- **(c) Rpm reads from the tip: partly.** The tip lands right against the broken arcs at 5200, 8680 and drift. The 4-digit figure now passes the gate, so the figure carries the reading.

## Lines

| Line | Answer | Note |
|---|---|---|
| V6 | yes | gear 18.5–18.6:1, speed 13.9–16.7:1, rpm figure 5.1–5.5:1 with ground |
| V10 | yes | redline pod strip 8.1:1 leads |
| V11 / OOP5 | no | collimator static area max 0.232 (r8 0.27), still over; the other areas over 0.20 are shared gear, MPH and rpm-figure strokes (`static_cockpit.png`) |
| V15 | no (both orders) | the reference `01_benchmark_hg_lamp_flint_prism_0125.jpg` is a wide saturated wedge; the render is a thin ribbon |
| V17 | no | the prism is a fill with no refraction; the collimator reads as plain dark metal |
| OOP2 | yes | 100% #000000 outside the envelope plus 40 px |
| TV2 | no | nearest rejection is the murky-slab Liquid Glass |

## Smallest board fixes for v1r10

1. **Glass.** Drop the graded fill. Draw what the glass does to light:
   - a copy of the gear behind the prism, scaled about 1.1 and shifted along the refraction axis;
   - the lateral colour along that axis;
   - one internal-reflection edge.

   The kit's `OpticalGlass` maths (docs/specs/optics.md) gives the numbers. The background stays black: no tint.
2. **Spectrum.** Widen the fan to a wedge and colour each band's sleeve. The N-SF11 variant stays for the direction check.
3. **Levels.**
   - Collimator lapped edge: 0.17 or lower. Say what carries the 0.232 static pixel.
   - Lower arc segments near the 6 and 8: 0.20 or lower, or restate the table; 0.127 is only the dim end.
4. **Drift "2".** Extend its knockout clear of the prism vertex, or move it.
5. **Tyre prisms.** Give them a body, or record them as outline-only in spec.md.

Not looked at: motion, flash, strobe phase.
