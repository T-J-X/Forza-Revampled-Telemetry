# WindshieldHud board R1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3D, Sonnet). The seat pasted the boards onto 4K canvases. Findings and yes/no only.
Request: `requests\20261201-1720_WindshieldHud_board.md`. Files: `..\R1\` (cockpit, 1 Dec), `..\R1_hood\` (hood, 8 Dec).

## Request questions

- **Q1, one HUD, apart from TeslaAdas:** partly no.
  - Gear and speed read as one near band (hood 18:1 and 16:1).
  - The ribbon is a thin 2 px line cluster, about 260x240 px on the hood and about 170x120 px in the cockpit (1.3:1 at glance). It reads as a spark under the digits, not a road map.
  - It is apart from TeslaAdas: no cars, no ego model.
  - Against ArNavWayfinder and Lightpainter it was NOT ASSESSED by this seat. orch-reviewers has their R1 findings: all three share thin vector road or trail lines, so each needs its own body to separate.
- **Q2, 2027 future or too sparse:** too sparse and flat, the flat-outline-sheet class.
  - The ribbon is thin outlines, the numerals are flat white, the crown is small dashes.
  - The brake zone in B is a 1990s-style ruled-line stripe fill.
  - The collimated depth (projection plane, defocus, parallax) is described in the notes, not drawn.
- **Q3, hood: gear and speed read across the ribbon's width:** yes. Gear 18.1:1, speed 15.1–16.6:1. About 800 px apart, but each reads on its own.

## Data source (97% rule)

- No source is stated on the boards.
- World position (bytes 244..255) and yaw are unverified.
- The packet has no route or brake-zone data, so "64 m" and the stop bar must be labelled as predicted (from speed and deceleration), per the family's honesty rule.
- What settles it: a real-game packet check.

## V lines and the static cap

- **V6:** **no.**
  - the crown is 2.7–2.9:1 against 3:1 (1.2:1 in B);
  - the ribbon is 1.3–2.2:1 (it passes only in B's amber/red zone, 4.8:1).
- **V7, V10:** **no.** The crown and ribbon vanish in squint before the labels (MPH 0.41 is brighter than the crown).
- **V8:** yes.
- **V20:** yes (hood stretch: no haze, no rectangle).
- **V11 / #7C:** **no.** The MPH label is static at 0.410; dim it to 0.20 or less. The other areas are a four-still stroke artefact.
- **V12:** yes in principle; cvd NOT ASSESSED.
- **V4, V5, V13–V19, V21–V26:** NOT ASSESSED.
- **Envelope (settled 2026-12-09 by the PM ruling; TJX's words win if he rules otherwise):** AGENTS.md 3B ("raised 240 px on the sightline") governs WindshieldHud's cockpit view, so its envelope is y 1275..1835. The out-of-envelope finding on the crown and gear is withdrawn. One note remains: the boards' measured span, y 1240..1840, still passes the approximate raised line by up to 35 px at the top and 5 px at the bottom. Check that at 1:1 against the exact raised envelope when it is written down. The hood view keeps the normal hood envelope.
- **R1H_D:** the ribbon's left rail runs through the footnote text.
- **TV1:** no. **TV2:** no (flat outline sheet; first Liquid Glass render). **TV3:** no; a combiner glass or projection plane could carry real optics. **TV4:** partly (the brake-zone trail with its stop bar, and the crown closing to violet). **TV5:** yes as an idea; it overlaps TeslaAdas's road in function. **TV6:** no.

## Open before Blender

1. Crown staves lit at 8 px or more, and the ribbon 5–6 px with bloom from a lit source, both clearing 3:1.
2. A real depth cue: a combiner or projection plane rendered in Blender or optics; drop the ruled-line fill.
3. Label the ribbon "predicted", with its source.
4. MPH label at 0.20 or less.
5. ~~Settle the envelope question~~ settled: the cockpit envelope is raised 240 px (PM ruling, 2026-12-09).
