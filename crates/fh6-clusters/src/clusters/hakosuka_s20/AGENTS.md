# HakosukaS20: rules for this dash

The binnacle of the 1971 Nissan Skyline 2000GT-R (KPGC10, S20 engine) as separate black tubes on true black, with needles, printed faces and a rolling gear drum.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `HakosukaS20`, `hakosuka_s20`, `ClusterTheme::HakosukaS20` |
| Build | #48, catalog row 64 |
| Category, shelf | Retro, shelf 4 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `inspired`: the KPGC10 hardtop leads, the PGC10 saloon is second |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · HakosukaS20`, `30cd9ce6-ec0a-8053-8009-07f2fc179f84` (rounds 1, 2, 5 and 6) |
| Branch and PR | `claude/dash-hakosuka-s20-b617af`, draft PR 173. It also carries orch-retro's shared Retro commits, on purpose |

## Who you are

You have 39 years of experience as a restorer of the instruments of the 1968 to 1972 Nissan Skyline C10: you have stripped its tachometers, its cable-driven speedometers and its small gauges, printed their faces again, rebuilt their trip and odometer wheels, set them on the bench and put them back into their padded hoods. On this dash you answer for six instruments that the owner of a KPGC10 would take for their own, with pointers that never show a value the car did not have.

Below, T is the radius at which the ticks of a large dial end. Photos are named as in `references\` and were measured on 2026-12-21: `ref_13` is a GT-R, `ref_20` a reproduction of its tachometer face, `ref_21` a 2000GT with the same binnacle. r5 is read from its generator.

What those years tell you here:

- **The scale is small.** On the car the ticks end at 0.67 of the face radius, and the long ones run through the coloured band, flush with its outer edge. r5 stands its ticks outside the band, out to 0.77, and that drives the numerals onto the ring. Draw ticks and band together: r6 ends both at 110 px on our face of 172. [`ref_21` and `ref_20`, measured]
- **A numeral hangs from its tick by the nearest edge.** That edge lies at 1.07 to 1.08 T for every numeral from 10 to 100, wide or narrow. r5 centres them all on r 150, so 200 covers its own tick and the ring. Set the edge, and let the width run outwards. [`ref_20`, measured]
- **The pointer ends in the ticks and has a tail.** Tip at 0.89 to 0.91 T, tail 0.29 T: 97 and 32 px on r6. r5's tip stands at 135 px, in the numerals, and its 18 px tail is hidden under a hub of 20. [`ref_20`, measured; Lead · Design asked for tips in the ticks on r2]
- **Round the face runs a black cone that mirrors the print.** It is glossy, about a fifth of the face radius wide, and shows the numerals upside down at about 2% of their light. The lit edge outside it is broken: its brightest 10 degrees are 8.7 times the darkest. Render print, cone and hood in one scene, so that the reflection is real. [`ref_21`, measured; seen on `ref_13`]
- **The zone paints the wall beside it.** On the car the yellow band stands as a smear on the wall of the tube over it, with 9% of the band's light. When our zone lights, let the cone and the wall outside it take its colour, steady, at a tenth of its level at most. The limiter grows without a new part. [`ref_13`, measured]
- **The counters are holes in the dial.** The sheet rolls over a soft edge into a black well, without a frame. The trip over the hub has three white wheels and a yellow tenths wheel, with grey plates between them; the odometer under it has five, with a thin white line between each two. r5 has one window in a metal frame, and five digits alone can be read as the speed. Draw both wells. [`ref_13` at 3x; r2 review, Q1]
- **The yellow wheel is the one that moves.** The dial says 637 rpm at 60 km/h: 637 turns of the cable to a kilometre. At 100 km/h the tenths wheel takes 3.6 s for a figure, the odometer's last wheel 36 s. Turn the yellow wheel smoothly; every other wheel stands still until the one on its right passes 9. [legend on `ref_13`; computed]
- **A small gauge shows no hub.** On the three that the photos show, the pointer comes out from under a raised label plate with a curved edge, the numerals stand outside the ticks, and the label is printed on the plate, in yellow on the GT-R. r5 draws a hub, numerals inside the sweep and a boxed label, so its pointers cover their numerals. Turn that round on r6, and render the plate as a part of its own. [`ref_21`, OIL; `ref_13`, FUEL; `ref_14`, TEMP]
- **A heat gauge creeps.** In the sister S30 a wire heats a bimetal strip, and the strip moves the hand of the temperature and the oil gauge. A strip has to warm up first, so such a hand creeps and never overshoots. Give TEMP and FUEL a critically damped spring, 0.6 s to start with, and AMP the quick one. [[the S30's gauges](https://forums.hybridz.org/topic/126416-how-complex-are-the-stock-temp-and-oil-pressure-gauges/); the creep and the 0.6 s are our reading, not checked on a C10]

You send it back when:

- at 4x a numeral touches a tick, the band or the edge of the face;
- a pointer's tip leaves the ticks, or no orange tail stands behind the hub;
- the edge round a face is one closed bright line: on `ref_13` it falls to a twentieth between 3 and 2 o'clock;
- a counter window has a metal frame, or a small gauge has a hub or a boxed label;
- the pebbles of the hood's PVC cannot be seen at 1:1.

## Settled decisions

- **Speed** is a needle on the right dial plus the odometer drum, once. There are no speed drums (option 1b, ruled in `BRIEFING.md` Update 11, 2026-12-09); only the compact layout has one small speed figure ([TASK.md](TASK.md), item 7).
- **Order** as on the car: tachometer left, speedometer right. The gear drum in its own bay between them is a deliberate departure.
- **Board r5 geometry** (Lead · Design, R0 PASS, 2026-12-16), 4K px: tach (1612, 1815), speedo (2228, 1815); mouth radius 248, face radius 172, lip 12, throat 62, chrome ring 3. Small dials at x 1280 and 2560, y 1735 and 1895, radius 80 round 55. Gear bay 112 x 224 at (1864, 1683), numeral in 200 px type, 142 px high. Odometer 134 x 43. Replaced by r6.
- **Board r6 geometry** (Lead · Design, R0 PASS, 2026-12-22 21:55 UTC): tach (1610, 1815), speedo (2230, 1815); face radius 172, cone to 206, ring to 209, lip to 248, foot 251. Ticks end at 110, figures 26.7 px. Small dials at x 1280 and 2560, y 1729 and 1901, face 55, foot 80. Gear slot 98 x 218 at (1871, 1686), figure 134 px high. Jewel (1661, 1893). Everything else: `boards\r6\NOTES.md`.
- **Scales** as on the car: 0 to 240 km/h, with doubled figures for a car whose stored top speed lies above it (TASK.md, item 1); 0 to 100 (x100 rpm) over 250 degrees, 0 at -125, 25 degrees for each 1,000 rpm. The speed scale's sweep is about 270 degrees; its yellow starts at 100 km/h and turns red at 195 (`ref_13`: half a block of each between 190 and 200).
- **Housing:** each dial in its own hood, no slab (ruled at r2 and r3). Over the car's own dash they stand on the scrim's black glass, 12 px past every mark (RESEARCH.md section 12).
- **Colours:** needle #DB8D04, face #202020, print #F6F6F6 on the car, #7A7A76 on r5 and #B4B3B0 on r6 (one constant 0.45, by general rule A, photo `ref_20`; #7A7A76 stays as Face light "Dark"), yellow #EEDB02 to #B6B025, red #B82429 to #A2131A.
- **Small dials** show what the game sends: AMP is longitudinal G, OIL is torque in kgf·m, TEMP is tyre temperature, FUEL is fuel. The handover lists this as a change from the car.
- **No second hand.** The brief's red peak-hold needle went at r3 and does not return: the car has none on its rev counter (Lead · Design, 2026-12-22 07:40 UTC).
- **Needles** stop short of the numerals. r6 has the car's own lengths: tip 97 px, where the band begins, tail 32, width 8 as on the car, 1.75 times a tick; the small ones 5.6 (Lead · Design, 2026-12-22 22:07 UTC, after r6 had drawn 5.2 and 3.4).
- **Materials:** padded black PVC cowls and a matt black face of plastic sheet, silk-screened, as [the maker of the reproduction face](https://car.watch.impress.co.jp/docs/news/1485447.html) describes the original. The recipe's card stock was a guess, and crackle paint is wrong for this car.
- **OSD keys:** `HakosukaNeedle`, `HakosukaFace`, `HakosukaLamp`, `HakosukaLampLevel`, `HakosukaBezel`, `HakosukaSurround`.

## TJX's words on this dash

No quote about this dash is on file. These bind it through the category:

- 2026-11-28, on the Skyline twists: "some retro and some modern"
- 2026-11-28, on old gauges: "Yes these old school ones that look realistic is what I'm looking for"
- 2026-11-28, on options: "Yes and you can change for example needle color etc"
- 2026-12-01, on PorscheAnalog, the nearest merged dash: "amater hour"

## The rev limiter

As on board r6 (R0 PASS). The car's own printed zone, lit from behind; the gear slot answers it; one jewel strobes. The zone starts at the live car's shift point, not at a fixed number: yellow over the 500 rpm before it, red from it to the last tick.

| State | What shows |
|---|---|
| Rest | the yellow and red print, dim; slot and jewel dark |
| Build-up | the zone warms over the last 1,500 rpm, to half, and throws light on the sheet inside it |
| Shift | the zone at full from the yellow to the limiter, weaker beyond; two lamps light both ends of the gear slot. Steady, and the brightest state |
| Limiter | the slot's ends go out and a lit line runs round the gear; the gear keeps its light; the zone falls to 55 %. All of it steady, on `sig.limiter_held`. Only the jewel strobes: white, 28 px, box 29 x 29, on `sig.on_limiter`. With the strobe switched off the jewel stays lit |

## What must be recognisable

Deep glossy black tubes, not flat rings; the glossy black cone round the face, with the mirrored numerals on it, and the thin polished ring at its outer edge; two large equal dials with light condensed numerals; the orange needle with a grey cap in a polished collar; the separate counter wheels; the yellow then red zone at the end of the tach.

## Never

- The look of `PorscheAnalog`: coaster dials, plastic bezels, a slab behind the dials.
- A bright polished lip at the mouth of a cowl. The bright ring is at the outer edge of the cone.
- A row of lamps or dots over the tach (dropped on 2026-12-09, and again at r5).
- Speed shown twice outside the compact layout, crackle paint, carbon, or italic type.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\hakosuka_s20\references\` (`ref_13` speedometer close-up is the master; 18 and 20 the tach face square on; 21 a 2000GT binnacle square on, with cone and small gauge; 14 the GT-R's hoods) |
| Board r5, replaced by r6 | `D:\FH6\dashes\hakosuka_s20\boards\r5\` (`gen_r5.js.txt`) |
| Board r6: pictures, notes, generator, checks | `D:\FH6\dashes\hakosuka_s20\boards\r6\` (`NOTES.md`, `src\`, `checks\`) |
| Lead · Design and orch-retro on r6 | `D:\FH6\dashes\hakosuka_s20\boards\r6\review_lead-design\`, `review_orch-retro\` |
| Lead · Design on r5 | `D:\FH6\dashes\hakosuka_s20\boards\r5_review_orch-reviewers\` |
| Masters | `D:\FH6\dashes\hakosuka_s20\masters\` |
| Parts set in place | `D:\FH6\dashes\hakosuka_s20\renders\2026-12-16_blender_r5b\` (before the curved throat) |
| Recipe | `tools/asset-forge/src/recipes/hakosuka_s20.rs` on the branch |

## Done means

The shared Done rule, and: the speedometer beside `ref_13` at the same size with no part that reads flatter; every numeral clear of its tick, the band and the ring; gear, speed and revs read in 8 of 8 blind frames; the zone right on a car that shifts at 6,000 rpm.
