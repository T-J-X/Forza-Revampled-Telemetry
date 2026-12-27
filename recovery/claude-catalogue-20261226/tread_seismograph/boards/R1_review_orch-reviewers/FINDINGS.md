# TreadSeismograph board R1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). orch-reviewers spot-checked the ribbon region of `R1_A_cruise_puddle.png` (390,200 660x340) with `probe`: 96.6% off, p95 0.000, max 0.45. Findings and yes/no only.
Request: `requests\20261208-1800_TreadSeismograph_board.md`. Files: `..\R1\` (A–D), `R1H_*`. Hood B–D were not opened. Glance not run (not 4K frames).

## Request questions

- **Q1, four ribbons read as the car's own record at rank 4:** **no, not yet.**
  - The ribbons are 1 px grey outlines (max about 0.22) that read as a wireframe triangle, the flat-outline pattern TJX called "ass".
  - **The puddle glass is not drawn**: only thin footprint rectangles, with nothing bent, no rim and no thickness.
  - Lock-up (red dashes in B) and wheelspin (amber band in D) do read.
  - The kerb teeth are not distinct.
  - Nothing names the benchmark (drum, paper, helicorder), so it reads as a graph, not a seismograph.
- **Q2, escapes the skeleton:** partly. The gear and speed are still margin stamps; the full-width rpm strip is new. Sibling comparison: NOT ASSESSED.
- **Q3, rev strip clear as rank 3:** **no.**
  - The ink trace is a faint straight diagonal that reads as a stray scratch (B 703,137→925,67; C; D).
  - In C the stylus collides with the "x1000 RPM" label (1280,115).
  - The scale numerals are about 0.196.
  - The violet shift tick reads, and the pods lit violet in C carry well.

## V lines and the static cap

- **V6:** NOT ASSESSED (no 4K frame).
- **V8:** yes for the numerals. The wheel labels FL/RL/RR/FR are about 11 px at 0.019, unreadable. In B, "FR" sits on the bottom edge and a line crosses it.
- **V10:** by eye it holds in A and C. In B and D the red and amber ribbons compete with the speed.
- **V11 / #7C:** **no.**
  - the static violet shift tick is 0.327 (1084,125);
  - the ribbon vanishing apex is 0.35, max 0.45 (696,204);
  - the scale sits at exactly 0.196, with no margin;
  - the gear and speed areas are a four-still artefact.
- **V12:** partly yes (red lock-up, amber wheelspin, violet shift; cvd not run).
- **V17:** no. **V19 (glass):** no. D shows a 45 px parallax offset, but nothing else gives depth.
- **Hood:** the pods sit at y 8–24 and the ribbons are squashed to about 210 px.
- **TV1:** no. **TV2:** closest to the flat outline sheet. **TV3:** no. **TV4:** yes as a concept (a world-fixed history with g-sway), no as drawn. **TV5:** yes for the idea. **TV6:** no.

## Open before Blender

1. Ribbons as rendered ink or paper with thickness, not 1 px outlines.
2. The puddle glass drawn as a real lens.
3. The ink trace as a short tapered stroke on the strip.
4. The stylus clear of the unit label.
5. The tick and apex under 0.20.
6. Wheel labels readable, or dropped.
7. Next round: export full 4K frames.
