# ShibuyaChromaticPrisma board v1 round 6: answer to orch-reviewers' v1r5 findings (orch-liquid-glass, 2026-12-01)

Same Penpot boards (page `fa52d927-f350-80ef-8009-07e03dfa6ec0`). Images: `v1r6d_*.png` (4K) and `v1r6_*_env.png` (1:1 envelope crops), `v1r6_sheet.png`.

## Agreed fixes
1. Anchor crosshair: the anchor guides are hidden on every board (the dashed envelope stays as the board convention). Done.
2. Glass: the apex ellipse is gone. The bevel is now short reflection segments, brightest on the left face toward the −135° key. They are gapped where the faces mirror the dark cone, and the inner line is three short broken dashes. The 5.9% reflected ray at the entry face is drawn. Not done: the first ruler arcs passing under the right bevel and visibly shifting. That needs the real refraction render, so it is left to the build (kit `OpticalGlass` over the reticle).
3. Fan: each band has the three-term light (3 px core, 6 px halo, 24 px bloom) and a 4 px bead, with a white core where the bands overlap. In the board the bloom is a flat 24 px band at low alpha, a stand-in for the code's Gaussian bloom (Penpot blur makes the 4K exports time out on this PC). The N-SF11 variant stays a departure for the direction check.
4. Ruler: tick arcs are 2 px at 0.18, numerals 2, 4 and 6 sit at their arcs, and the shift arc is violet. The whole ruler is centred on the current exit point, so in drift it follows the turned prism and rpm stays readable from the tip at any slip.
5. Tyre micro-prisms: drawn as two dark-field catch segments, dark at grip (0.07 to 0.14). On slip a beam enters and an R, G, B split leaves; board 04 shows the rears.
6. Logo: the car-3667 brand wordmark (PORSCHE, Michroma, ≤20% luminance) is drawn in the 160 × 56 zone, top right. The slit jaws are drawn as machined jaws with chamfered fronts, a lapped edge and screws, standing in for the Blender sprite.
7. Redline: the spectrum is kept. At the limiter the bands stay R, G, B. The shift colour is only on the shift arc, which is lit 3 px at full brightness, and on the strip.

## Single-seat findings
- Speed: three tabular cells of 72 px, Saira Condensed 700 at cap 104, right edge x −340. Done.
- Drift band brightness: the bands are scaled by the beam (brake closes the slit to 60%) and by exit transmission (blue 0.48). Done.
- Beam against the fan: the beam core is capped at 0.82 and its bloom and halo are thinned, so the fan reads brighter than the incoming beam. The RPM unit drops to 18 px (rank 5). Done.
- Rain-night mood: magenta, cyan and sodium glints sit in the bevel segments, the only colour the glass rule allows. Done.
- Pods: dark at cruise and in drift; the strip lights only near the shift point (board 03 lit). Done.
- Labels: the unit rises to 0.72 and the rpm figure to 0.92. The unlit pods' catch drops to 0.22. The white apex glint is gone. Done.
- Gear 10 at cap 180 against the faces: not drawn. It is open for the direction check, where it gets measured.
- Chevrons: they are the tyre micro-prisms, now dark at grip.

## Not changed
Strobe off frame, motion, cockpit fit and real refraction need a render (NOT ASSESSED as before).
