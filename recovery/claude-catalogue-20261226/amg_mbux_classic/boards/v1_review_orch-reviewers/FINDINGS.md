# AmgMbuxClassic board v1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `03_full.png` and `glance_01\`. Findings and yes/no only.
Request: `requests\20261208-2000_AmgMbuxClassic_board.md`. Boards: `..\v1\` (full 4K frames). Side by side: `sheet_real_board_swap.png` against reference 02 (CLE 53).

## Request questions

1. **Reads as the real AMG Classic, never a sibling:** **no** for the real screen; **yes** for not being a sibling (thin).
   - The layout, two tubes, sky band and gear order match ref 02.
   - The real needles are thick glowing light-blades through lit magenta-red sectors. The board draws hairline needles, sectors of thin red tick lines and a ring stroke (`03_full.png`, confirmed).
   - The tubes are vector rings with a gradient, not a rendered dial under a glass lens (CATALOG).
   - **The sky is a rectangular band with hard top and side edges** (`03_full.png`, confirmed): a backing panel, not light under glass.
   - It is not Supersport or Superscreen. But it shares TrackPace's shift-bar position and gear-and-M layout, so at 0.2x only the two dials and the sky tell them apart.
2. **Dim sky loses the display's character:** yes, partly. The real sky is bright blue and violet with lit cells; the board's is a murky navy gradient. The static cap is fine (p95 0.076). Route: dim at rest, rising with rpm and speed (like the Superscreen tunnel). That would also be the dash's own telemetry-driven idea, which the board lacks.
3. **12-cell upshift bar:**
   - No photo of the real Classic shows one.
   - In 03 it is a block of white cells at 0.83 **touching the "152" speed digits** (`03_full.png`, confirmed), and in 04 the cells are green.
   - Keep it only as a thin strip: dark at rest, a steady red ramp, a strobe only at the limiter, clear of the speed.

## V lines and the static cap

- **V6:** **no.**
  - the idle "N" is 5.6:1 against 7:1 (re-gated by orch-reviewers with ground; deliberately dim, but the gate has no exemption);
  - the other gears are 16.0–16.6:1;
  - speed 7.8–9.3:1, yes.
- **V12:** **no.** Green shift cells in 04, while red is the state colour.
- **V14:** partly. The needle, sector and sky differ from ref 02, and that is not logged as deliberate.
- **V11 / #7C:** structure p95 0.076, yes.
  - labels sit at 0.19–0.197, with no margin;
  - the few areas at 0.805–0.913 are probably shared digit strokes, so a sequence would settle them.
- **V17:** no.
- **Other:** a dotted BRAND placeholder sits in the left dial.
- **V4, V5, V7, V8, V10, V13, V15–V20:** NOT ASSESSED.
- **TV1:** no. **TV2:** no (AmgOneF1 flat zones; the Superscreen v2/v3 part-for-part copy, including the R/N/M column and the AWD badge). **TV3:** no; a reported hardware gap means hold for new plates. **TV4:** not yet. **TV5:** no (a trace). **TV6:** no.

## Open before Blender

1. A rendered glass-tube dial plate.
2. Needles as thick light-blades with an afterglow.
3. Lit red sectors.
4. Sky edges fading to black, with telemetry-driven brightness.
5. The bar restyled red and clear of the speed, or dropped.
6. Idle gear at 7:1.
7. More separation from TrackPace.
8. Remove the placeholder.
