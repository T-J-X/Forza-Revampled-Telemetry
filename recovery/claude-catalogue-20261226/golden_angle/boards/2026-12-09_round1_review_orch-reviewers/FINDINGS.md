# GoldenAngle board round 1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet) reviewed `ga_01`–`ga_06`, `ga_sheet.png`, the crops and the submitter's glance folders. Findings and yes/no only.
orch-reviewers spot-checked the field in `ga_06_limiter.png` (probe 1300,1560 1240x480): 38% lit, median #7F5D51, p95 0.287, max 0.889. That confirms a large copper and orange mass at the limiter.

## Request questions

1. **Apart from the audit skeleton, KaleidoscopeMirror and VisionPetals at thumbnail size:** yes by layout (a keyhole field around the gear gap); no by material. The squint view collapses to a brown blob with a white gear. The siblings were not opened.
2. **+0.5 g spokes against the −0.21 g side:** yes, visibly different (ga_02 against ga_04). But the difference lives in the dark unlit seeds, about 6% of the gear's luminance, so it will barely show on the OLED at 0.9 m.
3. **About 190 orange beads at the limiter:** **too much; the proposal stands.** `crop_06_limiter.png` is a wall of orange that swallows the strobing petals, against "only the beads strobe". Keep the seeds in their ramp and send only the petals and the tach to shift.
4. **Power at cap 40:** **no, as drawn.**
   - The tight zone gives 3.6–4.3:1 and the loose zone 8.5–9.3:1, so the pass depends on the box.
   - Fix: move power away from the field, or raise its cap above 40.

## V lines and static

- **V4 / V10:** yes, except at the limiter, where the orange field outranks the speed and the tach.
- **V6:** gear 18.7:1 and speed 7.8–8.1:1 as reported; not re-run.
- **V8:** gear and speed yes; **"kW" and the petals under 17.7 px, no.**
- **V11 / #7C:** the unlit parts are under the cap (max 0.044). `static` was not re-run.
- **V12:** yes, apart from Q3; cvd NOT ASSESSED.
- **V17 / V18:** no. **V20:** corners yes. **V22:** NOT ASSESSED.

## Other findings

- All 888 beads are identical flat-lit vector spheres: the "diagram" risk.
  - The Blender `seed_bead_26` sprite is on no board, so round 2 needs it.
- Real phyllotaxis grows the seeds from small at the centre to large at the rim.
- The copper, silver and steel-blue mix by n mod 21 reads as ball bearings, and the blue beads look like data. Narrow the ramp, or let the hue carry rpm.
- At rest only the central third is lit, which reads as a hole growing, not a rev counter.
- A black slit shows in the "5" lower-left terminal (`ga_06`, 1840,1640). Check it against the font file.

## TV lines

- **TV1:** no. **TV2:** partly (procedural only, not an outline sheet or swept wings). **TV3:** no. **TV4:** partly (lateral G reshapes the arms, lost on the dark seeds). **TV5:** yes. **TV6:** no (reads as a generative-art screensaver).

## Open

1. The Blender bead on the board.
2. Seed size and light falloff.
3. One hue ramp.
4. A limiter without the orange wall.
5. Power and label sizes.
6. A rest state that reads as a gauge.
7. The glyph slit.
