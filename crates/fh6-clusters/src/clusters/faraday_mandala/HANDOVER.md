# FaradayMandala handover (draft)

Build #73, catalog row 73, Abstract, target `concept`, Fluid / Generative family, cockpit. Branch `claude/project-thread-hqrmcu`, draft PR T-J-X/Forza-Revampled-Telemetry#25.

## Frozen expectations (direction check, written 2026-11-29 before the first render was opened)

**Rank order (all four states):** 1. the gear numeral (left, cap 190) and the shift-lamp row (top, 11 lamps); 2. the speed (right, cap 100); 3. the lit arc of the lamp band round the dish; 4. the liquid metal's contours inside the dish; 5. the chrome lip, the scale numerals, the response label, the unit and the logo.

**Benchmark feature inventory (a laboratory Faraday-wave photograph, RESEARCH.md §1), with tolerances:**

| # | Feature | Expected in the render | Tolerance |
|---|---|---|---|
| B1 | An axisymmetric ring of lamps round the dish, camera on axis | a continuous lit band concentric with the dish, R 222..238 | centre within 2 px of (0, 0) local; radius within 3 px |
| B2 | Reflected light, not height: bright only where the slope mirrors a lamp | the metal is black except thin contours and the key light's glints | lit share of the dish ≤ 20% in every state; 0% at idle |
| B3 | Phase-locked (frozen) pattern | the pattern is still from frame to frame except where rpm, throttle or the limiter drift change it | no frame-to-frame change in the dish at a steady state |
| B4 | A crystal of light: squares, hexagons, quasi-patterns | 02_mid_cruise reads as a hexagonal lattice; 03 and 04 read as a twelve-fold quasi-pattern (03 disordered by the drift) | symmetry recognisable at 1:1 on the dish crop |

**Geometry (Geom table, board):** dish Ø406 at (0,0) with a chrome lip to R 216; band 270° from 7:30 clockwise; numerals 0..8 at R 266; 11 lamps Ø28 pitch 70 at y −306; gear at (−500, −20); speed at (500, −10). Tolerance: 3 px against the board for every zone.

**Waves per state (RESEARCH.md §11.1):** cells across the dish 2.1 (idle, flat), 7.9, 11.3, 9.8; lit share about 0, 6.8%, 13.2%, 7.8% (the board's optics study; ±50% accepted, since the kit's shading differs from the study).

**Key frames:** the limiter is reached at sequence frame 29 or 30; the lamp strobe runs 30–41 and only the lamp row strobes; the gear change is at frame 42 (3rd → 4th): flat-mirror moment within 5 frames of it, then the new pattern regrowing from the rim over about 21 frames.

**TJX's rejection patterns to check against named crops:** (a) nothing like the benchmark (here: a Faraday-wave photograph); (b) faint textures on vector shapes, materials that show only at 2×; (c) one slab with blobs stuck on, or a backing panel; (d) flat modern widgets instead of "2027 future"; (e) murky, tinted or frosted glass (the metal must read as a clear mirror, not a grey disc).
