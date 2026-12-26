# BugattiTourbillon board v2.3: orch-reviewers re-check (2026-12-09)

orch-hypercar requested this re-check (request 20261208-1830_BugattiTourbillon_rework.md; docs at 040ad7d9). It checks v2.3 against the eight smallest fixes in `v2.2\review_orch-reviewers\FINDINGS.md`.

One seat looked once: hmi-design-director, hat 3B, on Sonnet. There was no cold reviewer and no checker. The evidence is in `director\`.

orch-reviewers measured two things itself:
- **Static (fix 1):** `static` over the four frames gives p95 0.160. Fix 1 is closed.
- **Speed and labels with ground in the zone:** the outputs are in `glance_ground_*\`. `glance` compares a zone's p95 with its p5, so a zone cut to the glyphs reads a blurred counter as "dark" and under-reads. The v2.2 speed zone (64x42 on 52 px digits) and the seat's label zones (22–24 px tall) were cut that way. The QUEUE.md cross-dash note on glance zones has the rule.

Answers are findings and yes/no only.

## Fixes

| Fix | Closed? | Evidence |
|---|---|---|
| 1 static ≤ 0.20 | yes | p95 0.160; the areas above it are shared window-digit strokes |
| 2 speed window digits at the gate | **yes** | 41.3% lit at #FFFFFF (v2.2 29.6% at #E5E5E5). With ground, zone 1915,1885 90x62: 8.6:1 (02), 8.0:1 (04); the seat got 7.8–8.6:1 across all four states. The seat's tight-zone 3.0–4.0:1 is the artefact described above. |
| 3 lume gap ≥ 6 px | yes, at the limit | 6.0 px to "100" at 96 km/h; about 8 px to "250" and about 7 px to "0" (`lume_0*_x8.png`, read at 8x). At 96 km/h the lume touches the 100 tick below the numeral. |
| 4 km/h off the window edge | no | the "h" still meets the curved bottom edge, 0–1 px (`kmh_02_x8.png`; the seat is about 90% sure) |
| 5 wash | partly | 1.9:1 against unwashed (v2.2 1.15), so it now reads by luminance too; at 8x the blur is clipped to a box with straight edges (`wash_03_x8.png`), faint at 1:1 |
| 6 stones | yes | Ø14 stone, Ø17 setting (gen23.mjs) as claimed; lit stones carry an unclaimed Ø24 glow |
| 7 spec.md | partly | lines 14 and 20 rewritten. Line 17 (Telemetry: "peripheral carriage", cage, ground-speed ring) and line 19 (assets: "glTF tourbillon cage") still describe the old design |
| 8 labels at the gate | KM/H yes, TOURS no | with ground: KM/H 1928,1924 68x36 gives 4.9:1 (02 and 04); TOURS MINUTE X1000 1838,1842 164x40 gives 2.8:1, a real fail (bright 0.133) |

## Lines

| Line | Answer | Note |
|---|---|---|
| V6 | no (one label) | gear 11.1–13.9:1, speed 8.0–8.6:1 and KM/H 4.9:1 pass with ground; TOURS MINUTE X1000 fails at 2.8:1 |
| V10 | no, unchanged | pink strip and red arc one mass in the squint (`squint_03_x4.png`); the gear and speed window is now the brightest mass |
| V15 | yes, both orders | against ref_11 (`v15_ref_first.png`, `v15_render_first.png`); the inverted light is the logged departure |
| OOP2 | yes | 100% off around the envelope plus 40 px |
| TV1, TV3, TV6 | no | the Blender plate is pending |
| TV2 | no rejected pattern | nearest is the merged PorscheAnalog's flat faces, judged as a board |
| TV4 | NOT ASSESSED | needs the sequence |
| TV5 | yes | — |

## Smallest board fixes for v2.4

1. **TOURS MINUTE X1000 (2.8:1).** Raise it toward 0.20 (it is about 0.13) and to about a 17 px cap. Otherwise engrave it into the dial face as structure and log it as secondary. It is not a reading the driver needs at a glance.
2. **km/h on the window edge.** Move it up 4–5 px, or reduce the window's sag, so the "h" clears the edge. Settle this before the window plate is frozen in Blender.
3. **spec.md lines 17 and 19.** Rewrite them to the retrograde hands and the Blender skeleton set, not the cage, before any asset brief is cut from spec.md.
4. **Wash.** Widen the blur's filter region so its edges are not box-clipped.
5. **Lume at 96 km/h.** Cut a dark gap in the tick ring there, or end the lume at 0.74R for margin.
6. **V10.** The strip and the arc still merge. The orchestrator said this is not changed. Either separate them by a black gap or a luminance step, or log the departure.

Nothing on the board blocks the ComfyUI and Blender step, as long as items 2 and 3 are settled before the window geometry and the asset brief are frozen.

Not assessed: motion, V4, V13, V16, cvd.
