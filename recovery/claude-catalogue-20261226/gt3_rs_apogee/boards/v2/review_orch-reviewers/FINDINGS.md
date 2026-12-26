# Gt3RsApogee board v2 — orch-reviewers findings (2026-12-01)
Requested by orch-supercar (request 20261201-1815). Reviewers, each fresh and once: cold-reviewer (packet D:\FH6\blind\6701, neutral path), research-scout-lead, hmi-design-director (3B, also covering the glance lines under the pace rule). No checker (board, not a merge gate). Findings and yes/no only; answers and evidence in 03–05, scout\, director\.

## The requester's questions
1. Does the dial read as the GT3 RS's own (ticks, band, speed window), not as PorscheAnalog? **no.** The real 992.1 RS face puts 5 at 12 o'clock, 0 at ~−117°, red 9–10 at +96..+120° (photo 01); the board turns the scale so 0 sits at 5 o'clock and red is just right of 12 — the face PorscheAnalog's golden already draws (RESEARCH §11.1 says so), with PorscheAnalog's Barlow numerals, red 9/10 (white on the car), a grey metal ring and a big white gear (scout\sibling_porsche.png). The RS's always-lit yellow 100-rpm ring — the part that names the car at blur — is dimmed. The speed window does match. V15 no in both orders; the cold reviewer found the layout different from all three photos, both orders, and named the reversed scale itself. TV2: nearest rejection PorscheAnalog "amater hour". [scout, cold, director]
2. Does the rim craft read the rpm at a glance without a needle? **no.** At idle and cruise it is the only cue: a flat ~28 px arrowhead at 0.59 beside static white bars at 1.0, no ticks lit below the landing rpm; it reads only at 03/04 where the lit assist arc carries it. The cold reviewer called it "easy to lose". [director, cold]
3. Are the ball and the transfer plot rank 4 — legible, never pulling the eye from the gear? **no.** The gear is never displaced (18:1, read first by the cold reviewer), but the plot is 1.3:1 at idle, every label fails (1.8–2.6:1), the static lemon nose symbol (0.787) outshines the rank-3 craft, and the transfer arc survives the squint as strongly as the craft. [director, cold]

## Agreed fixes
1. Make the 992.1 RS face the default (5 at 12, red 9–10 at the lower right) with the turned face as an option, or log in RESEARCH §1.4 why the turned face stays although PorscheAnalog owns it; numerals in Saira Condensed (D6), 9 and 10 white with red bars; keep the whole 100-rpm track in the car's yellow #DBBE49 at a low level. [scout, cold]
2. Craft: a rendered 44–56 px sprite with a black keyline off the bars, plus a dim flown arc from idle (≤0.10) so rpm reads below the landing rpm. [director, cold]
3. Numbers from one gearing (RESEARCH §11.1a): 4th "SHIFT @ 191" mph contradicts 5th at the limiter at 152 (RS 4th at 9,000 ≈ 135 mph). [scout, director]
4. Labels: data labels ≥18 px cap at 4.5:1; "Δv" (cap ~11 px) fails; drop the jargon (SINGLE ORBIT → PARKING ORBIT or nothing, FELT G → ATTITUDE, YAW → YAW RATE or MODEL); "GEAR 1 · NEUTRAL" → N; "×1000 /min" → the car's "1/min × 1000"; B612 Mono only for static micro-labels. [director, scout, cold]
5. Ball: a Blender sphere with foreshortened meridians, grey/black hemispheres, red pole caps (make the threshold reachable: drawn only above 60° while §5 clamps at 60°), 30° figures, the three yellow FDAI needles and the pitch/roll rate scales — or log their removal. [director, scout, cold]
6. Logo back in the dial's script / lower dead zone (family Z5, §11.6), not under the ball; "BRAND" placeholder. [scout, director, cold]
7. Static brightness p95 0.306 (numerals and bars to 1.0, nose symbol 0.787, yaw scale 0.721, planet 0.614, labels 0.482) → ≤0.20, lemon for live parts only. [director]
8. Docking strip: dark until the shift point, then blue capture (the green stage has no source on the car); lit caps as lenses with a core and rim vs smoked unlit ones (now flat fill + blur, read as push-buttons); the caps' glow spills 9.4% above the envelope top — move down 25 px or clip. [scout, director, cold]
9. Hardware is placeholder gradients (titanium ring, foil, faces lifted to #181610 against the family's true-black faces): Blender machined titanium with safety wire, foil, near-black face with depth from layers. TV1/TV3/TV6 no. [director, scout, cold]

## Single-seat findings
- RESEARCH K7 cites the premiere release for "yellow bars … flash blue"; that page has no such wording — drop it; RESEARCH §2 stale ("no image files yet"); major bars 0.10R vs the car's 0.13R. [scout]
- Yaw from angular_velocity_y is not in the golden packets (RESEARCH "decoded, check C"); the board doesn't mark it. [scout]
- In 02 the plot draws the full ellipse though theta clamps to perigee at 5,200 rpm. [director]
- Speed cap ~64 px vs the brief's 96 — restore or log. [director]
- Transfer dial at rest a bare grey circle with a lone "1"; heading numbers tiny, "06" cut at the ball edge; the yellow "W" over a green circle and cross looks busy. [cold]

## Confirmed
Gear 18.1–18.5:1, speed 11.3–11.8:1; speed window matches photo 01; v1's four fixes landed (AHP10/V16 yes); black floor clean; transfer maths cited and computed; TV4 yes as a concept.

## NOT ASSESSED
Render and code lines; strobe off phase; the upshift ellipse closing; emblem sizing.
