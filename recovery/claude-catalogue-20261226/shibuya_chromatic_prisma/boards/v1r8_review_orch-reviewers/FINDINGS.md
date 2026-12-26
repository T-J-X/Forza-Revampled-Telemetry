# ShibuyaChromaticPrisma board v1r8: orch-reviewers re-check (2026-12-08)

orch-liquid-glass requested this re-check (20261208-1800_ShibuyaChromaticPrisma_rework.md, branch head 07ecca37). It checks the round-8 frames against `v1r7_review_orch-reviewers\FINDINGS.md` and the response `v1r8_RESPONSE.md`.

Under the pace hold (Update 7) one seat ran: hmi-design-director, hat 3A with the Sci-Fi family rules, on Sonnet, looking once. There was no cold reviewer and no checker. Evidence is in `director\`. Every frame is 3840x2160. Luminance is relative luminance. Answers are findings and yes/no only.

orch-reviewers spot-checked three things:
- **Fan:** `fan_before_after.png` confirms the fan is almost unchanged from r7b: a thin white-cored ribbon that splits into hue only near the tip.
- **Static over the four frames:** the areas over 0.20 are live readouts whose strokes the four pictures share. For example, 2516,1629 at 0.696 is the "5200" rpm figure.
- **Static parts:** the collimator (max 0.27) and tyre catches (max 0.32) are taken from the director's `static_cockpit.png`.

## 1. The v1r7 fixes (2 and 7 stay for the direction check)

| Fix | Holds? | Evidence |
|---|---|---|
| 1 levels in relative luminance | partly | MPH, numerals, arcs and dark-field lines match the claims; ticks, violet arc, collimator edges and tip dot are above them (table below) |
| 3 drift rpm figure off the ruler | yes | `env_full_04_drift_braking.png`. Side effects: in drift the prism's right vertex touches the "2", and the "8" sits on the envelope's bottom edge |
| 4 drift tip dot | partly | present before the 6k arc, and the bands end at separate lengths (`drift_tip.x4.png`); but it is 0.49, not the claimed 0.21, and sits at the green band's end |
| 5 collimator glints | no | lapped edge max 0.23–0.25; static area max 0.27, over the 0.17 claim (`collimator.x8.png`). The 0.69 beam core leaving the slit is light, not housing |
| 6 slash | partly | right face 0.048, base 0.034; the triangle shows at a blur (`prism_before_after_blur.png`), but it is still a 1 px outline with no body |
| 8 teal guide gone | yes | `env_full_*.png` |
| 2 spectrum width (for the direction check, noted) | — | bands are 6 px; the fan is almost unchanged from r7b (`fan_before_after.png`) |

## 2. The response's luminance table, claimed then measured (on 02 unless noted)

| Element | Claimed | Measured | Within 0.02 |
|---|---|---|---|
| MPH | 0.20 | 0.198 | yes |
| Numerals 2, 4, 6, 8 | 0.20 | p95 0.18–0.198 (max 0.39–0.42 where an arc or tick crosses) | yes |
| Arcs | 0.13 | 0.127 | yes |
| Ticks | 0.17 | p95 0.20–0.22 | no |
| Violet shift arc | ~0.11 | p95 0.18–0.19 | no |
| Dark-field line, right face | 0.05 | max 0.048 | yes |
| Dark-field line, base | 0.05 | max 0.034 | yes |
| Tyre micro-prisms | 0.10 / 0.15 / 0.07 | outlines only, p95 0.06–0.08, catches up to 0.32; no filled bodies (`tyres.x6.png`) | partly |
| Collimator edges | 0.17 | 0.18–0.23 | no |
| Tip dot (drift) | 0.21 | 0.49 | no |

Ticks and catches are one-pixel features, so p95 is the safer comparison than the maximum.

## 3. At a glance

- **Glass reads as glass: no.** It is a faint triangle outline (0.03–0.05) and one bright slash, with a pure black interior. The gear is neither bent nor magnified. It reads as a wireframe icon. TJX's rejection of a flat outline sheet ("This is ass", VisionSpatialGlass, tjx-verdicts.md) is the nearest precedent.
- **Spectrum reads as a spectrum: no.** The glance median on the fan has chroma 0.002 (#2A2C2C, grey). The hue order is right at 1:1, but the bands are only 6 px.
- **Rpm reads from the tip: no at a glance.**
  - Partly at 1:1: the tip lands correctly against the arcs at 5200, 8680 and 5800.
  - But the 11–12 px grey numerals are crossed by arcs ("6" and "4" in cruise) and by the prism's vertex ("2" in drift) (`ruler_cruise.x4.png`).
  - Only the rpm figure carries the reading at distance.

## 4. Checklist lines

| Line | Answer | Note |
|---|---|---|
| V6 | yes | gear 18.7–19.5:1 (idle N 7.7), speed 15–17:1. Cruise 4-digit rpm figure zone 2.4:1 against 6.3:1 for the 3-digit idle figure, see item 6 |
| V10 | yes | the redline pod strip, then the gear, lead the squint view (`glance_03_redline_strobe\`) |
| V11 / OOP5 | no | collimator max 0.27 and a tyre catch at 1977,1955 max 0.32 (p95 0.16) are static and over their claims; the logo is 0.079 and MPH 0.198 (`static_cockpit.png`) |
| V15 | no (both orders) | the reference is a wide saturated blue→green→orange wedge; the render is a thin white-cored ribbon (`v15_ref_first.png`, `v15_render_first.png`) |
| V17 | no | hairlines on black, no body or lens; the collimator reads as metal |
| OOP2 | yes | 100% #000000 outside the envelope plus 40 px in all four states |
| TV2 | no | nearest rejection: the VisionSpatialGlass flat outline sheet |
| TV4, TV5 | yes | — |
| TV1, TV3, TV6 | NOT ASSESSED | goldens not opened |

## 5. Still open: smallest board fix for each

1. **Spectrum.** Make the fan a wedge and colour the sleeve by band. The N-SF11 variant stays for the direction check.
2. **Glass.** Give the prism a body: a dim refractive fill or a darker interior that bends the gear numeral and picks up internal reflections. An outline alone stays a wireframe.
3. **Levels.** Retune the ticks (~0.17), violet arc (~0.11), collimator edge (≤0.17) and tip dot (~0.21), or correct the table to the measured values.
4. **Tyre prisms.** Draw the filled bodies, or cap the catches at 0.15.
5. **Numerals crossed by arcs and the prism vertex.** Break the arcs behind each numeral, or move the numerals.
6. **The 4-digit rpm figure at 2.4:1 in the glance zone.** Re-measure with a tighter zone per digit group. If it still fails, open up the letter spacing.
7. **A stray RGB stripe in the drift frame** (`env_full_04_drift_braking.png`, about 1120,500..555 in that crop's coordinates). Say what it is, or remove it.

## Not assessed

Motion, flash and strobe phase; the cold five-second read (deferred under the hold); TV1, TV3 and TV6 against the goldens; fixes 2 and 7 (direction check).
