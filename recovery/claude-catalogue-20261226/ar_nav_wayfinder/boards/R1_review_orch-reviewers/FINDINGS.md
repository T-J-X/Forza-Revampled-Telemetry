# ArNavWayfinder board R1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3D, Sonnet). The seat pasted the boards onto 4K canvases. orch-reviewers spot-checked the horizon band (`R1_A_cruise_charted.png` 193,220 766x33): max 0.287. Findings and yes/no only.
Request: `requests\20261201-1745_ArNavWayfinder_board.md`. Files: `..\R1\`, `..\R1_hood\` (hood B–D were not measured).

## Request questions

1. **Gates read at a glance:** **no.**
   - In B the 48 m gate is a 100x30 px hairline arch with 1 px strokes.
   - In A and C the gates are 1–3 px orange sticks that carry no information.
   - Fix: a minimum on-screen size (for example an arch at least 60 px tall with strokes of 3 px or more) instead of the physical 2.4x1.0 m.
   - The ghost "3" in B reads (6.1:1).
2. **Gear leads:** yes. 19.2:1 (C lilac 7.4:1), cap about 150 against the speed's 112. In B the red "+0.18" delta is 3.4:1 against 4.5: **no**.
3. **Apart from WindshieldHud and TeslaAdas:** TeslaAdas NOT ASSESSED. Against WindshieldHud the family line overlaps (a road ribbon with braking colours). What sets this dash apart is the remembered-lap gates and the target-gear ghost, and neither is convincing on the board.

## Data source (97% rule)

- The boards state no data source. "CHARTED" draws a curving road, and D's caption says only "a_lat / v²".
- World position (bytes 244..255) and yaw are unverified, and the brief itself says the driving-line byte has no documented meaning.
- The spec's dashed-then-solid gate rule has no key on the board.
- What settles it: a real-game capture checked against the offsets, and a source line on the board.

## V lines and the static cap

- **V6:** **no.**
  - gear and speed pass;
  - the B delta is 3.4:1;
  - the chevron strip is 1.6–2.8:1 against 3:1 (the unlit chevrons are acceptable dark until alert; the lit ones need checking).
- **V8:** yes.
- **V11 / #7C:** **no.**
  - horizon hairline and GATE/mph band p95 0.287 (orch-reviewers' probe: max 0.287);
  - lane rails p95 0.258.
  - The rails are lit about 0.26 and never go dark. They are the tach by design, so state an idle level of 0.20 or less.
- **V12:** CVD NOT ASSESSED.
- **V17:** no. Flat vector strokes with 1 px road outlines. One plane only; D's parallax is a caption, and Apple Vision requires content at two depths proven by parallax.
- **Other:**
  - the hood's bright-scene board adds black glyph outlines with no rule for when they appear;
  - "CAR LOGO" dashed boxes and D's 11 px design note sit on the boards;
  - the hood gate is 60x25 px.
- **TV1:** no. **TV2:** closest to the flat outline sheet ("ass"). **TV3:** no (procedural only, "straight factory"). **TV4:** no as drawn (the ghost is a small amber "3" in B only). **TV5:** the idea is its own, the boards are not. **TV6:** no (phone-navigation widget).

## Open before Blender

1. Gates at a minimum readable size.
2. State the data source (97% rule) and key the gates.
3. Delta and chevrons to their gates.
4. Static band and rails at 0.20 or less, with a stated idle level.
5. Two real depths, proven by parallax.
6. A ghost-gear signature that reads.
7. A bright-scene outline rule.
8. Remove the placeholders.
