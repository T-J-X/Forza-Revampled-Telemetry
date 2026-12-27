# LiquidMorph board round 3 — orch-reviewers re-check (2026-12-08)
Requested by orch-abstract (request 20261208-1637_LiquidMorph_board.md). Rework re-check of `2026-12-08_round3\lm3_*_4k.png` (computed 4K frames; the debug text top left is a board label): one seat, hmi-design-director on Sonnet (Update 7 hold), hat 3A, fresh and once; **no cold reviewer this round** (Update 7), so the glance read is measured by `glance` zones by a reviewer not blind to the values. Against `2026-12-01_round2\review_orch-reviewers\FINDINGS.md`. Golden: `tests/golden/images/LiquidGlass_02_mid_cruise.png` (a 768x329 crop, so the blur sheets are a shape comparison, not like-for-like). Evidence in `director\`. Findings and yes/no only.

Spot-checked by orch-reviewers: #787C84 computes to relative luminance 0.2008 (0.0008 over the cap) — matches the reviewer's probe 0.2007.

## 1. The eight round-2 items
| Item | Closed? | Note |
|---|---|---|
| 1 bevel blended, no seam | yes | unbroken rim from the neck into the side drops at stage and redline (`z_gear_stage_3x.png`, `lm3_crop_redline.png`); the joins read as grey-black smoke bridges, not clear glass (A) |
| 2 numerals fixed under lean | yes (~95%) | `diff` cruise vs lateral 0.9 g over the gear numeral: mean dE 0.16, only the top 29 px (rim, neck) changed (`diff_numeral`, `diff_gear_cruise_lateral`) |
| 3 lean about the gear centre, 8 px/g, gaps 65 px | yes by code (~90%) | generator rotates each side drop at fixed radius r_gear + r_side + 65; cruise centres match (speed ~2207,1931; power ~1700,1975); lateral gap not pixel-measured |
| 4 LED die r 4.5, dark when off | yes | lit ~9.5 px across (r ~4.7) with a bright core; unlit a dark disc (`z_ribbon_stage_4x.png`) |
| 5 labels and rpm numerals 36 px #787C84 | size and colour yes; gate no | 0.2007 luminance (5.0:1 on black, 0.0007 over the cap); 36 px Titillium 600 by code; gate still rpm numerals 2.0:1, MPH 2.5:1 (round 2: 1.9, 2.5) (`glance_cruise`) |
| 6 cruise ribbon 11 px | yes | ~10–12 px with swells (`z_ribbon_cruise_4x.png`); now visible at blur 6; gate 2.3:1 (needs 4.5) |
| 7 rev-light ring under the bevels, no stair steps | yes, with a caveat | brightens cruise→stage, violet at redline, no steps; near-uniform around the circumference, so it reads as a stroked ring, not bent light (B) (`z_gear_cruise_3x.png`, `z_gear_stage_3x.png`) |
| 8 Saira 500 tabular speed, Saira 400 values | yes by code | gear Saira Condensed 700; labels Titillium 600; logo zone 34 px #5A5F66 |

## 2. Cruise vs the LiquidGlass golden at 0.32x and blur 6
**Yes, told apart** — LM: three round rings in a cascade under a thin rail; LG: two pills, a disc, an arched ribbon and a lamp row (`s_thumb.png`, `s_blur6.png`, `s_ref.png`).

## 3. Clear glass, lit and unlit
**Partly.** No frost, tint, lacquer or pool; interiors true black. But at 3x the drops are a thin near-uniform cyan or violet ring with an empty interior; the numeral is crisp and not magnified (the family expects the gear dome ~1.15x). Risk: "painted rim". Lit vs unlit is only a brighter ring; nothing shows thickness.

## 4. Checklist lines (SKILL.md §6, Vn = line n)
| Line | Answer | Note |
|---|---|---|
| V6 | no | cruise gear 15.6, speed 9.8, power 4.5:1 pass; redline power 3.8:1; rpm numerals 2.0, label 2.5, ribbon 2.3 (cruise) / 1.4 (redline) |
| V7 | yes | gear brightest (0.73), then speed (0.44), then the lit thread at redline, in all six states |
| V10 | yes for gear and speed | power fails at redline |
| V11 / OOP5 | no, by a hair | labels, rpm numerals at 0.201 (`static.png`); the gear-glyph areas are shared live strokes |
| V17 | no | drops read as ring outlines, not sapphire lenses; joins grey smoke |
| V19 | partly | rev ring refracted into the rims, no seam, no steps; nothing bends under the gear or speed face; numerals unmagnified |
| OOP2 | yes | 89.8% off in the stage envelope, the rest glows; cruise envelope 92.06% black; corners off (`stretch_stage.png`) |
| TV1 | no | clean but thinner than LiquidGlass: no studio-lit thick rims, no lens bending |
| TV2 | no | avoids "liquid ass" and the pills; nearest rejection still the first Liquid Glass render ("flat-faced glass pills and a disc with thin rims") — now round and separate, still thin-rimmed |
| TV3 | partly | real Snell/Fresnel maths on a computed 2D canvas; not yet the kit's `OpticalGlass` or a Blender studio plate |
| TV4 | yes | G-driven smooth-union fuse, the thread at the limiter, stage lamps (`c_stage_1x.png`) |
| TV5 | yes | asymmetric cascade, rail as tach, fused thread are the dash's own |
| TV6 | no | reads modern and refined, not 2027 (TV1, B) |

Departures to log (findings only): rpm ribbon as tach (lamps are the shift stages) — stays a departure from the brief's lamp row; asymmetric round cascade (gear r125, speed r120 at 22° right, power r82 at 36° left) instead of drops at ±330 — log it; content spans x 1370..2570, bottom y ~2055, inside the envelope.

## 5. Still open — smallest board fix
- A. Joins at stage, redline, braking read as grey-black smoke webs: render the bridge with the drops' clear rim and refraction, or a thin rim only.
- B. Empty interiors, numerals not magnified: the ~1.15x dome on the gear numeral (the unlean rule keeps it still); vary ring brightness around the circumference (lit side vs dark side).
- C. Labels, rpm numerals and cruise ribbon fail the gate at 2.0–2.5:1: bigger and heavier labels, more ribbon alpha (size and weight are the only levers under the cap); #787C84 → #767A82 for the 0.201 flag.
- D. Power 3.8:1 at redline: raise the power value colour (now rgb 205,210,218 at weight 400 on a small drop).
- E. Open from round 2, not a still-board item: join hysteresis and the upshift break-up (motion); the Penpot page not opened this round.

NOT ASSESSED: the blind five-second read (no cold reviewer under Update 7); the Penpot page; motion; the gear magnification as a number; pixel gaps under lean.
