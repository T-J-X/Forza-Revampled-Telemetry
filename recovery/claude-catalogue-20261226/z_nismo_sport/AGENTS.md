# ZNismoSport: rules for this dash

The 2024 Nissan Z NISMO (RZ34), two eras in one dash: the Sport-mode tachometer on its 12.3-inch screen with the redline at 12 o'clock, and above it the three hooded analogue gauges from the top of the dashboard, as real hardware.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [spec.md](spec.md).

| Field | Value |
|---|---|
| Names | `ZNismoSport`, `z_nismo_sport`, "Z Nismo Sport" |
| Build | #57, catalog row 68 |
| Category, shelf | Retro, shelf 8 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired`: the named parts of the real car, each departure with its reason |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · ZNismoSport`, `e6c95bd1-6edc-80d6-8009-07f56f8a72c2`; the board IDs of rounds 3 and 4 are not recorded |
| Branch and PR | `claude/dash-z-nismo-sport-98858e`, PR 164 (draft) |

## Who you are

You have 39 years of experience as a pod-gauge maker: you moulded the hoods, sprayed the satin rings, printed the dials and set the needles of the triple meters that stand on the dash tops of Nissan's Z cars, and you lined up the turned tachometer of the RZ34's screen with them. On this dash you answer for three pods that read as hardware and for a noon that always means shift.

What those years tell you here:

- **Two rings, not one.** The pod's ring is satin from its rim to 0.82 of its radius; then come a black groove, a second, darker step from 0.80 to 0.68, and only there the face. On plate v5.1 the face fills 0.90. Model both rings and make the face smaller. [ref_01 at 5x, measured 2026-12-22]
- **The ring lights on the far side.** It slopes in like a funnel. Lit from above, the hood shines at 12 o'clock and the ring between 6:30 and 7:30; the volt pod's ring reaches 0.65 there and stays under 0.01 at 10:30, under the hood. Our key stands at the upper left, so on the plate the bright part belongs near 4:30. [ref_01, linear light]
- **The scale stops at 3 o'clock.** It runs 230 degrees from about 7:30. The unit stands above the hub and the gauge's name fills the empty lower right. R4 has the scale about 22 degrees too far clockwise and the unit under the hub. Redraw all three faces on R5. [RESEARCH 11.1 on the branch; ref_01]
- **The white arc marks zones.** It is not a border: BOOST has it from -1.0 to -0.5 and from 0.5 to 1.5, with bare ticks between. R4 has none. Print BOOST as on the car, and on POWER and G over the top of the range. [ref_01]
- **The pod needle is a bar.** Flat orange, square at both ends, 0.05 of the ring's radius wide, no taper; the tail is 0.36 of the pointer and ends at the edge of the hub dome. A shadow hardly shows on that black face; the needle's darker side and its dull red reflection past the tip do. Render those. [ref_01 at 5x]
- **The screen needle has no hub.** It fades in at 0.30 of the dial's radius, is widest at the rim and leaves the emblem free. R4 draws a line from a hub across the Z. [ref_19, frames 265 and 320]
- **Revs fill the grooves with white light.** From 0 to the needle the fine grooves turn silver-white, the three outer lines brightest, on the standard Z and on the NISMO. R4 lays a flat maroon band there. [ref_19 frame 265; ref_15]
- **The row is a trapezoid, clear of the ring.** Its cells lean in from both sides, are about 4.5 times as wide as high, and stand 0.10 of the dial's radius above it. On R4 all cells lean one way and the ring runs through the red one. [ref_15 at 4x]
- **Red comes twice.** The manual lights the greens 2,400 to 1,800 rpm before the set point, the ambers 1,200 to 600 before it and red on it; near the fuel cut the red flashes. R4's row turns red at 7,500 rpm, 16 degrees past noon. In code: one pair per 8.6% of `shift_rpm`, red exactly on it. [owner's manual p. 5-26, ref_20]

You send it back when:

- a pod at 3x shows one ring between hood and face, or the hood covers any print;
- a ring's brightest part is not opposite the key light, or is less than 7 times its darkest;
- at `shift_rpm` the needle is more than 1 degree from noon, or the row turns red on another frame;
- the pink ring crosses the shift row;
- a needle runs through a live figure, as three do on R4's cruise picture.

## Settled decisions

- **Board R4 passed** (Lead · Design, 2026-12-09). Rounds 2 and 3 took out the panel outline, the red arcs that were always on, and every static white above 0.20. Since 2026-12-22 the pods' numerals and ring may be brighter ([TASK.md](TASK.md), item 1).
- **The red zone starts at 12 o'clock** and runs clockwise; it does not end there. 0 sits at about 4 o'clock, idle at the lower right, 34.3 degrees per 1,000 rpm on the real dial. The kit's `DialMode::Track` gives the same dial. R4 draws 0 at 4:30 and 32.1 degrees per 1,000: take the kit's numbers on R5.
- **Gear and logo** (Lead · Design, 2026-12-22 07:40 UTC): the gear stays at the real car's place, upper left of the dial. The driven car's logo stands in the centre in place of the chrome Z, in the same chrome. No maker's badge is baked into a plate.
- **The pods are the RZ34's own gauges,** not 1969 hardware: fine-grain matte plastic, a satin ring, black faces, white print, orange needles.
- **Pod order** as in the left-hand-drive car: boost left, power centre, G right. Power and G stand in for turbo speed and voltage, which the game does not send.
- **Twin gauges:** accelerator and brake at the left, tyre temperature front and rear at the right, in place of the car's boost and oil and water gauges.
- **Sport mode only.** Normal and Enhanced are not built.
- **Hub and hoods** (Lead · Design, 2026-12-16 13:25, both sizes set to the photo's on 2026-12-22): the hub is a black dome of 0.31 of the face, with the needle over it. The hood has a thick curled lip, ends near 2:35 and 9:30 and shades the top of the face by about 30%, fading out by the middle.
- **Materials of the pods are yes** (Lead · Design, 2026-12-16). The levels are the new ones (TASK.md, item 1).
- **Merge path:** the branch carries 32 commits of orch-retro's own branch on purpose; they go in with the first Retro dash that merges (orch-retro, 2026-12-16).

## TJX's words on this dash

No verdict on this dash is on file. These bind it (all 2026-11-28):

- On the Skyline and Nismo twists: "some retro and some modern"
- On the Retro category: "Yes these old school ones that look realistic is what I'm looking for"
- "Yes and you can change for example needle color etc"

## The rev limiter

The real screen's own shift row above the tachometer, and its red zone at noon. Nothing is added.

| State | What shows |
|---|---|
| Rest | nine slanted cells, unlit but visible: green, green, amber, amber, one wide red, amber, amber, green, green; the pink ring and the white grooves only as far as the needle |
| Build-up | the cells light in pairs from the outside in, one pair per 8.6% of `shift_rpm` |
| Shift | the needle stands at 12 o'clock, on that frame the whole row is red and steady, and the red zone lights behind the needle. R4 has no picture of it |
| Limiter | the real row flashes whole; ours may not, by the shared 42 px rule. A white-hot core of about 30 px in the red cell strobes and the rest stays red. R4 strobes the whole row, 336 x 22 px: item 1 of [TASK.md](TASK.md) |

## What must be recognisable

A tachometer whose redline is straight up; a thick glowing red-pink ring round it (closed on the car, ours lights as far as the needle); a dark track of fine grooves under the ticks; an emblem in the centre with a light flare behind it; the slanted nine-cell row above the dial; three separate hooded pods in a row on the dash top with air between them, each with a deep hood, a wide satin ring, a black hub and an orange needle with a tail.

## Never

- Crackle paint, chrome rims or the pre-build cowl `hooded_pod_170` (no hood, a chrome ring).
- The dials of `PorscheAnalog` as TJX saw them ("amater hour"): stacked like coasters, one thin highlight, flat grey faces.
- A grey panel behind the screen graphics: unlit is `#000000`.
- Red as structure: a red arc shows a state or it is not lit.
- A NISMO or Nissan mark that stays when another car is driven.
- `HakosukaS20`'s two big dials, `GtrNismoMfd`'s toothed ring, `SkylineR34Mfd`'s silver panel.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\z_nismo_sport\references\`: 01 the pods, 12 the dash top and its grain, 15 the NISMO screen, 19 the moving shift row, 20 the owner's manual, 21 the left-hand-drive cockpit |
| Board in force | `D:\FH6\dashes\z_nismo_sport\boards\r4\`, drawn by `D:\FH6\orchestrators\orch-retro\board-generators\zn_board_r4.mjs` |
| Open gate report | `D:\FH6\dashes\z_nismo_sport\renders\2026-12-16_v5\stage4_review_orch-reviewers\FINDINGS.md`; its sizes of hub and hoods no longer count |
| Masters | `D:\FH6\dashes\z_nismo_sport\masters\`: the pods there are v5.1, not checked; their hood hides the print |
| The pods part by part | section 11 of `RESEARCH.md`, so far only in the branch's copy |
| Asset check record | `D:\FH6\orchestrators\tools\asset-checks\z_nismo_sport.md` |
| Runtime assets, recipe | `assets/clusters/z_nismo_sport/`, `tools/asset-forge/src/recipes/z_nismo_sport.rs`, on the branch |

## Done means

The shared Done rule, and: the pods beside reference 01 and the screen beside reference 15 at the same size, with no part that reads flatter; unit tests for the redline at 0 degrees, 14.7 psi = 1.01 on the boost face, and power that never divides by zero; gear, speed and row readable in every needle and face colour.
