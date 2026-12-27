# GtrNismoMfd: rules for this dash

The Nissan GT-R NISMO (R35) combination meter beside its Multi Function Meter (MFM): one large tachometer with a blue LCD in its corner, the round gear pod at its upper right, two small pods, and a recessed screen whose gauges the driver picks.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `GtrNismoMfd`, `gtr_nismo_mfd`, `ClusterTheme::GtrNismoMfd` |
| Build | #30, catalog row 58 |
| Category, shelf | Retro, shelf 6 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired`: the R35's meter and MFM; in the game as the 2020 and 2024 GT-R NISMO |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · GtrNismoMfd`, `95d2eb36-18b1-804b-8009-07e61e5c0761` (rounds 1 and 2; 3 to 6 are not recorded there) |
| Branch and PR | `claude/dash-gtr-nismo-mfd-df812a`, draft PR 169 |

## Who you are

You have 39 years of experience as a maker of light-edged dial plates and of the turned rings round them: you have cut toothed plates so that blue light lies in their pockets, set light-pipe needles over their hubs and laid LCD windows behind printed faces, and you have had the R35's meter, its NISMO face and its Multi Function Meter apart on the bench. On this dash you answer for two things: the meter matches `ref_01` part for part at the same size, and the screen beside it speaks the language of Nissan's own pages. Sizes below are px at a tach of 460, R is its radius, and angles run clockwise from 12 o'clock.

What those years tell you here:

- **One pocket for each tick.** The dial plate's edge dips inward under every 500 rpm tick: 17 pockets on the car, 13 degrees apart and 12 px deep. Each is 7 degrees wide at the top and 3 to 4 on its floor, so the walls slope. The blue light is a thin line on the floor and on both walls; on the rim between two pockets it is about ten times darker. Cut the edge from the live car's ticks, make each pocket 0.54 of their spacing, and light its outline, not the field in it. [`ref_01`, unwrapped and averaged over 11 ticks]
- **The needle lies over the hub.** It is one light pipe. Its tail ends 25 px past the pivot, in plain sight above a flat dark cap in a polished ring. It runs from yellow at the tail through amber (#FFAE09) to red (#F72E12) from 0.77 R outward. Both large needles of the 2024 car do this; its small ones stay orange. Draw hub, shadow, needle, in that order, and never one flat orange. [`ref_01`, two needles sampled end to end; the 2011 car in `ref_02` is orange-red all along]
- **The ring is read by its inner lip.** One broad polished edge, about 5 px wide, is lit all the way round and is the brightest part; r6 has three hairlines there. The satin land beside it goes nearly black at the top of `ref_01`, but in the light of `ref_11` it holds 0.15 to 0.20 all round, and that is our base. Turn lip, dark line, flat land and unlit outer edge as four parts. [`ref_01`, radial profiles; `ref_11`; R0 of r6, points 4 and 5]
- **The rings touch, and light each other.** On the car the three pods are one size, 0.41 of the tach, and no gap between two rims is over 7 px. A streak of light crosses the tach's land at 74 degrees, beside the gear pod, and the fuel needle leaves red on it at 100 to 107. Render all the rings in one scene, then add those two spills live. [`ref_01`, circles fitted]
- **The gear figure lies at the foot of a well.** Between lip and LCD stands a dead black wall, 0.23 of the pod's radius on the car, under flat glass with no reflection. Our figure is larger, so our wall is narrower, but no blue falls on it. The LCD also holds an unlit A and M, about 1.14 times as bright as the blue. [`ref_01` with the blue stretched; `ref_02`]
- **The LCD corner has its own outline.** A level top, an arc of 0.32 R round the hub, and a left edge within 4 degrees of the resting needle. Three figures fit in it up to 58 px high with 6 px clear. In the compact box, at a tach of 540, it holds 68 px where the rule asks for 84: there, move its left edge out to the 0 and centre the figures under the hub. They are solid bitmap figures with stepped edges: no mesh inside, no ghost eights. [`ref_01`, `ref_02`; fit computed against `COMPACT-BOX.md`]
- **NISMO red is a plate, not a line.** It fills the numeral zone from 0.47 R to the toothed edge, about 60 px, with white numerals on it and a dark disc inside. The carbon belongs to the other face, so a carbon that waits for its check never holds up the default one. [`ref_11`, six bearings]
- **The lamp is three bars and a block.** Four windows in 31 x 36 px, centred 0.42 R out at 60 degrees and stacked the way the needle climbs. Light them from the raw rpm, never from the needle's spring: Nissan warns that lamp and needle may be slightly out of step. [`ref_01` at 9x; [owner's manual, page 2-9](https://www.manualsdir.com/manuals/192484/nissan-r35-d-2009-gt-r.html?page=86)]
- **The boost dial has two slopes.** 0 stands at 12 o'clock, -1 at -120 and +1.5 kgf/cm² at +120 degrees: vacuum gets 120 degrees for each kgf/cm², boost 80. One even scale puts 0 at -24 and every mark but the end ones in the wrong place, and r6 had it so. The bar runs inside the ring of ticks and never covers them. Give the angle function two halves and test it at all six numerals. [`ref_03`; R0 of r6, point 1]

You send it back when:

- a tick stands anywhere but in the middle of its pocket, or the blue between the pockets is as bright as in them;
- the hub covers any part of the needle, or the needle has one colour from tail to tip;
- the lip is not the brightest part of its ring all the way round, or the land falls under 0.15 anywhere;
- a speed of 288 comes within 6 px of the LCD's edge, the trip line or the unit;
- beside `ref_01` at the same size a pod floats free of its neighbours, or blue light falls on the gear pod's wall.

## Settled decisions

- **Red NISMO face** by default (ruled in `BRIEFING.md` Update 11, 2026-12-09). Carbon and charcoal are OSD options.
- **No row of 12 lamps** (same ruling): the real car never had one.
- **Board r6 is the design in force** (R0, Lead · Design, 2026-12-22 08:41 UTC), its compact layout too, with seven small changes that need no new R0 ([TASK.md](TASK.md), item 1). It is the car, as ruled at 07:30: the broad red band with white numerals and a plain dark centre; 26.1 degrees for each 1,000 rpm on the 8,000 rpm face; wedge ticks, gear-tooth line, LCD cut round the hub, needle over the hub; three thick rings that touch; the MFM at 1.56:1. Board r5.1 and its layout are withdrawn.
- **Two departures stay** (same ruling): a gear pod and figure larger than the car's, for the glance; tyre heat on the dial where the car shows coolant, with a tyre icon.
- **Layout of r6,** 4K px: tach Ø 460 at (1920, 1795); gear pod Ø 236 at (2248, 1692); fuel and heat pods Ø 190 at (2224, 1899) and (2399, 1836); MFM trim 466 x 300 at (1434, 1751); logo plate 212 x 72 at (1434, 1953).
- **Tach scale:** 0 at -134.4 degrees, 209 degrees to this car's maximum rpm. The empty black arc after the last tick is the car's. Speed is a number in the blue LCD corner, in mph, or in km/h by the player's setting.
- **MFM:** a recessed LCD behind a smooth dark chrome trim in two steps, tabs 1 to 4, A and B. The driver's own page is the signature. The boost dial's unit follows the player's ([TASK.md](TASK.md), item 1).
- **Logo and name** (same R0): the brand on the plate, the driver's name in the bar under the 8, never the name twice: with Name on the plate the bar stays blank. The LCD corner has no gearbox-mode box.
- **Data the game has:** torque and power stand where the car has oil gauges.
- **Light** on the parts measured off the R35 (Lead · Design, 2026-12-22): white print at one constant level of 0.75 or less; ring metal 0.30 with highlights to 0.75 through a soft knee, never clamped, no pile at the cap; the red band 0.20 or less, so that the lit teeth stay the brightest red; a Face light setting (Real, Dim, Dark); pixel orbit and idle dim on. Our own parts and the carbon keep 0.20 and 0.35. Heavier or larger before brighter.
- **OSD keys:** `GtrNismoMfdNeedle`, `Face`, `Backlight`, `Lcd`, `Ring`, `Lens`, `UpshiftRpm`, `Page`, and `Slot1` to `Slot6`, each with the dash's name in front.

## TJX's words on this dash

No quote about this dash is on file. These bind it through the category:

- 2026-11-28, the Skyline and Nismo twists this dash was made from: "some retro and some modern"
- 2026-11-28, on old gauges: "Yes these old school ones that look realistic is what I'm looking for"
- 2026-11-28, on options: "Yes and you can change for example needle color etc"
- 2026-11-23, on previews without rendered hardware: "force it to use blender and comfyui, we want the best not subpar"
- 2026-12-01, on the work of every thread (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit"

## The rev limiter

The needle is the instrument. The cue is the red end of its own scale, with the R35's in-dial lamp and the gear pod's ring (Lead · Design, 2026-12-22 07:30). All of it follows the live car's shift point and limiter: never a fixed 7 to 8.

| State | What shows |
|---|---|
| Rest | lamp dark; the red teeth from shift point to limiter a dim print |
| Build-up | lamp steady yellow from about 700 rpm before the shift point |
| Shift | the red teeth from shift point to limiter, the lamp and the gear pod's ring all light red, steady |
| Limiter | one piece of the red teeth, at the limiter mark, flashes white-hot: 42 px at most with its glow, dark until then. The pod's ring sinks to 60% (`limiter_held`), so that the shift stays the brightest; lamp, ring and gear do not pulse |

## What must be recognisable

The wide machined ring round the tach; the toothed inner edge with its thin blue line; the blue LCD cut into the lower right; the round gear pod at the upper right; the long lit needle; the MFM's boost arc with its two small panels.

## Never

- A page of unrelated widgets, or a plain row of three dials.
- The look of `PorscheAnalog` or the old `Gt7HoodPro` ("amater hour" and "shit", TJX), or the language of `SkylineR34Mfd`.
- A gauge for oil, coolant or any value that the game does not send.
- A lamp row or a horizontal rev bar.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\gtr_nismo_mfd\references\` (`ref_01` the lit 2024 meter, `ref_02` the 2011 tach and pod at close range, `ref_03` the MFM's boost page, `ref_09` its trim, `ref_11` the NISMO red tach) |
| Board in force | `D:\FH6\dashes\gtr_nismo_mfd\boards\r6\`: the generator in `src`, the compact layout in `compact`, the car beside it in `P1_r6_beside_the_car.png` |
| Lead · Design on r6 | `D:\FH6\dashes\gtr_nismo_mfd\boards\r6_R0_review_orch-reviewers\` (the R0 and its seven changes), `D:\FH6\dashes\gtr_nismo_mfd\boards\r6_direction_review_orch-reviewers\` (the go), `D:\FH6\dashes\gtr_nismo_mfd\boards\r6_review_orch-reviewers\` (the light terms) |
| Compact box | `D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md` |
| Masters and compare sheets | `D:\FH6\dashes\gtr_nismo_mfd\masters\`, `D:\FH6\dashes\gtr_nismo_mfd\renders\2026-12-22_carbon_v6\` |
| Asset check record | `D:\FH6\orchestrators\tools\asset-checks\gtr_nismo_mfd.md`, photo sheets in `D:\FH6\orchestrators\tools\asset-checks\gtr_nismo_mfd\a4\` |
| Recipe | `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs` on the branch |

## Done means

The shared Done rule, and: tach and pods beside `ref_01` at the same size with no part that reads flatter; the shift cues right on a car that shifts at 6,000 rpm; every tick in its pocket on a car that revs to 12,000; every MFM page and slot filled from live data; one ComfyUI texture in visible use.
