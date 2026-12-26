# SuminagashiMarble board round 1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet) reviewed `sm_01`–`sm_07`, `sm_sheet.png` and the crops. Findings and yes/no only.
orch-reviewers spot-checked the bar origin (probe 1373,2024 30x52 on `sm_01_idle.png`): p95 0.627. Confirmed bright in the idle state.

## Request questions

1. **Reads as suminagashi, not a target, at thumbnail size:** **no.**
   - The skeleton is right: an off-centre source, rings cut by the tray, and combing deforming them in sm_04 and sm_06.
   - The medium is wrong: crisp, uniform 2 px stroked rings, with no ink diffusion, no tonal band across a ring, no wet sheen and no water.
   - It reads closer to CymaticResonanceField and VisionPetals, a stroked-ring outline sheet.
   - Fix: filled bands with a feathered edge and a darker rim, and a faint water gradient between rings.
2. **Gear 300 px left of the anchor:** NOT ASSESSED at distance. The gear sits at the left edge of the envelope and outside the steering-column gap in the cockpit composite.
3. **Orange newest ring in steady shift:** **no.** It is the largest saturated area on the board (a loop of about 700 px) and competes with the strobing lamps. Fix: a narrow band, or the colour carried in its dark centre.
4. **Ink ramp sumi → indigo → beni, older dimmer:** **no.** The tones read blue, violet and grey, not sumi black, and beni appears only as the shift state. The age hierarchy is right.

## V lines and static

- **V6:** yes (gear 18.1:1, speed 8.1:1, force 5.2:1).
- **V8:** gear yes; the "g" readout is 18 px or less (marginal, not measured).
- **V11 / #7C: no.**
  - The bar's lit start (1373,2024, 30x52) is lit in every state (p95 0.63–0.65), a burn-in risk. Fix: fade or taper the bar's origin.
  - The rings and chrome sit at 0.194, so keep them at 0.17 or less.
  - The digit areas are probably live readouts that coincide across states; a sequence settles it.
- **V2 / V17:** no (a brown outline lip, a black-disc stone, domed beads; the request admits these are stand-ins).
- **V12:** colour yes; cvd NOT ASSESSED.
- **V7, V9, V13–V16, V19, V20, V22, V25, V26:** NOT ASSESSED.

## TV lines

- **TV1:** no. **TV2:** no (flat outline sheet). **TV3:** no. **TV4:** yes in intent (combed by lateral and longitudinal G); motion unseen. **TV5:** yes (Echizen suminagashi research), with the stroked look overlapping the siblings. **TV6:** no.

## Other findings

- The oval tray cuts the ring tops straight, which reads as clipping, not a tray rim.

## Open

1. Ink-on-water rendering of the rings.
2. A sumi-to-indigo ramp that reads as ink.
3. The shift ring narrowed.
4. The bar's origin off the static cap.
5. The gear placement in the column gap.
6. The lip, stone and lamp materials (plates).
