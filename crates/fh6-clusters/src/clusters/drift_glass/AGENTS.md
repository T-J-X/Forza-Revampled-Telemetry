# DriftGlass: rules for this dash

A drift dash with no housing: your own car seen from above, sliding over the road that it lights itself, the angle as one large figure, and how close it is to a kerb. The name is older than the design; the glass visor is gone.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md). `RESEARCH.md` and `BOARD.md` are only on the branch.

| Field | Value |
|---|---|
| Names | `DriftGlass`, `drift_glass`, "Drift Glass" |
| Build | #13, catalog row 5 |
| Category, shelf | Motorsport, shelf 5 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `concept`; benchmark the Racelogic DriftBox and Formula Drift's 2026 judging view |
| Views | chase first, then cockpit (TJX, 2026-12-09); boards v7 and v8 also draw the hood. The catalog still says cockpit only |
| Anchors | cockpit (1920, 1835), hood (1920, 1760); chase at 0.8, by default at (1920, 1900), on v8 at (3080, 1800), beside the game car |
| Design hat | 3B |
| Penpot page | `07 · DriftGlass`, `0642f537-df59-8061-8008-fdd49305139b` |
| Branch and PR | `claude/project-thread-jqvmgb`, PR 24 |

## Who you are

You have 39 years of experience as a side-slip measurement engineer for drift judging: optical slip sensors on the skid pad, then the GPS and yaw-rate box in the drift car, then the replay from above that the judges score from. On this dash you answer for one thing: the car, the angle, its path on the road and the kerb gap are one measurement, drawn to one scale.

What those years tell you here:
- **A kerb is measured from the tyre, a wall from the bumper.** The rules fill a zone with the body only where something solid borders it, else with the tyres. Up to v8.4 the gap started at the end of the rear wing (1.02 x 2.3 m), which passes over a kerb. At 38 degrees that point is 0.66 m nearer the kerb than the rear tyre, more than the kerb is wide (0.55 m), so the figure read zero too early. Board v8.5 and `kerb.rs` (`4befe8dd`) start at the tyre nearest to the kerb: the outer rear one on an outside kerb, the front one on an inside kerb. Then 0.0 always means the first touch (Lead · Design, 2026-12-22, nos. 96 and 279). [[Formula Drift judging rules 2026](https://formulad.com/rulebook/2026%20Formula%20Drift%20Judging%20Regulations%20V1.3.pdf), 3.1 and glossary; computed from `kerb.rs`]
- **A parking sensor's metres come too late.** v7 and v8 colour at 1.0, 0.7 and 0.4 m, the steps of a parking sensor. At 74 mph and 10 degrees to the kerb the last metre lasts 0.17 s. Colour by the time left, gap over closing speed, and keep the metres as text. v8.5 shows amber within 1.0 m, orange within 0.5 m and red at the touch only; in the code amber and orange also come early, at 1.0 s and 0.5 s to the kerb. [RESEARCH.md 16.1; computed]
- **The line scores as much as the angle.** Each gives 40 of 100 points. v8 shows where the car points and no longer where it has been: v7's drift lines are gone. The judges' replay draws four tyre lines, the rear pair thick and the front pair thin. Ours do not come back, as ruled (item 1 of [TASK.md](TASK.md)): the smoke and the drift path tell the slide. [the same rules; reference 26 at 4x]
- **Real runs are wider and calmer than our study.** Two judged runs peak at 55 and 76 degrees, average 36 and 49, and change sides at 67 to 92 degrees per second. RESEARCH.md 6.7 took 45 degrees and 190 per second. In code the over-rotation lamp (55 degrees) would light for 1 s of a run without a spin, and the fastest real swing earns half its marks (180). Change both. [references 28 and 29, curves measured; `drift.rs`]
- **One degree of hysteresis is not enough.** On those two runs the whole degree then changes 15 to 17 times a second, with 2 degrees 8 to 9 times. The DriftBox itself is good to 1 degree. Use 2 while sliding. [simulated at 60 Hz; RESEARCH.md 2, B8]
- **The pivot is not the centre.** The sculpt turns about its roof, 26 px (0.33 m) behind the body's centre, so that the gear stands still. At 38 degrees a gap that turns about the centre is 0.20 m off, all the tolerance the judges allow. So `kerb.rs` turns the tyres about the roof too: one pivot. [`car.rs`, `PIVOT`; `kerb.rs`, `PIVOT_M`; RESEARCH.md 15.2, R2]
- **The front wheels show who is in control.** At zero for one second they count as a lost drift. v8 steers them to the path, but the tyre that stands out of the arch is `#262626` on a road of `#383837`, 1.3:1. It is only 10 px at 38 degrees, so give the sidewall a light edge. [the same rules, 5.3; board v8, pass 1, measured; `car.rs`]
- **Red light on red paint says nothing.** The colour for a touch is red, and every second block of the kerb is red. So that light lies on the dark road beside the kerb, not over the paint. [board v8.5, the touch]
- **What rolls with the road is a strobe.** One red and one white block, 1.3 m together, pass a point 25 times a second at 74 mph, and more than 3 times from 3.9 m/s on. v3's scrolling dashes flickered at 30 Hz, and v8.3 still had sharp blocks at 78 mph. Show sharp blocks up to 3.9 m/s only, a soft change up to 8.9 m/s, and then one smooth streak above it, as on v8.5. [computed; `D:\FH6\dashes\drift_glass\review\flash.txt`; `instrument-motion` section 5]

You send it back when:
- the gap figure does not reach zero on the frame the wheel's flag comes on;
- the chase view has no gap in metres;
- the nose cannot be told from the tail at 960x540 with the figures masked;
- the gap's line does not start at the tyre nearest to the kerb, within 2 px, at 0, 38 and 60 degrees, on an outside and on an inside kerb;
- the arc or the figure goes out during a change of side.

## Settled decisions

- **The car is the dash** (TJX, 2026-12-09): no slab, no tiles, no window, no LED housing, no trace panel.
- **Board v8.5 (2026-12-22, evening) is the newest layout. Lead · Design passed it (R0) at 21:18 UTC; Orchestrator · Motorsport's answer is out.** It keeps what passed in v8.3 (Lead · Design 10:13 UTC, Orchestrator · Motorsport 10:40) and the ring of v8.4 (Lead · Design 11:19), and draws their points. The car stands in the middle, 80 car px to the metre times the view's scale (96 px in the cockpit), turned by the slip angle, the angle with its right edge at x 690 and the speed with its left edge at x -690 from the anchor. The logo is lower left and the gap beside the kerb.
- **Rank:** the car and the angle lead, by TJX's words. The gear is the largest numeral after the angle and stands as a race number on the roof (size 140 on v7). It stays larger than the speed in every view.
- **The kerb** is live contact plus a learned map (TJX's choice, 2026-12-09). The packet has no distance to a kerb: the dash remembers where wheels touched rumble strips and measures from there. A kerb never touched does not show. It measures from the tyre nearest to the kerb. The steps are the chat's own and are put to R0: metres in ink up to 2.0 m while sliding, amber within 1.0 m, orange within 0.5 m, red at the touch only (up to v8.4: 1.0, 0.7 and 0.4 m).
- **Slip angle** is atan2(sideways speed, forward speed): 45 degrees when both are equal. The arc and the lit figure come from 8 degrees on, above 5 m/s, and stay through a change of side; at rest v8 shows the figure in grey. From 80 degrees arc and figure are red with SPIN under them; in a spin the word takes the figure's place.
- **The angle's colour** is the brand's, unless it would read as the kerb or the shift: within 25 degrees of hue of red, orange or amber, or within 30 of the violet, it is the default cyan (Orchestrator · Motorsport and Lead · Design, 2026-12-22). 14 of 37 brands keep their own, each lifted along its hue until it is as light as the cyan (RESEARCH.md 17.6). The shift's violet never comes from the brand (rule F).
- **Hood:** 0.72 of the cockpit's size (v7), on a soft black oval over a light bonnet (v8). **Chase:** beside the game car on the same oval (v8), with a thin black outline on figures of 40 px or more (v7).
- Carried over from v3: the slide maths and its tests in `drift.rs`. Everything `mod.rs` draws there is the rejected v3.

## TJX's words on this dash

- 2026-11-29, on the visor (v2): "no do reesarch this design is too ai"
- 2026-12-09, on v3 in the game: "okay so this kinda sucks, for the drift dash, i want to see angle, how close to a kerb etc dope as fuck epecially in chase cam etc but it should be implemented so much better."
- 2026-12-09, on v3: "remmeber this giant slab, if you can make it not a slab and incorperate the drifiting car cheffs kisss"
- 2026-12-09, on v4, a half-circle angle gauge: "okay no this is some bs"
- 2026-12-09, when asked how much to keep: "All of it, start over"
- 2026-12-09, on the v6 work: "im switching you to fable because you are so close"
- 2026-12-22, when asked how to go on with v8: "Carry on now"
- 2026-12-22, about 21:26 UTC, in the chat of Lead · TJX desk, whose question had named the look of board v8.5: "All yes"

The desk passed that on as the yes to the look (v8.5).

## The rev limiter

On v8 the light under the car is the rev light: a ring on the road round the sills, so it lands on the car and its gear.

| State | What shows on v8.5 |
|---|---|
| Rest | no light under the car |
| Build-up | the ring fills in seven stages from the nose to the exhaust, all in the shift's violet, `#978DFC`, dimmer than the shift, with no white core and a dark cabin; the last one shows over the smoke at the tail |
| Shift | the whole ring in the shift colour, steady, and the cabin glass in the same light |
| Limiter | the ring holds a dim white, steady, at half the shift's level; only the two exhaust pops strobe, at 10 Hz, each at most 42 px along its own axis with its glow, 46 local px in the compact layout (RL13; Lead · Design, 2026-12-22 11:19 UTC) |

v7 had the same stages in the two edges of the drift lines and strobed them whole, about 300 px each. RL13 no longer allows that (Lead · Design, 2026-12-16). Red never means revs here: it means a touched kerb or the brake lamps.

## What must be recognisable

- One car from above that turns against its own path, as in the judging view of reference 26.
- How it slides: the smoke and the drift path, with no tyre marks (item 1 of [TASK.md](TASK.md)).
- The angle with its side and its peak, as a DriftBox shows it.
- A painted kerb on the ground with the gap as a dimension line.

## Never

- A slab, a framed window, tiles, a bar of LEDs, a half-circle gauge, a visor or a hexagon.
- Cyan with lime neon, or a gear smaller than the speed.
- A gap figure for a kerb the dash has not touched.
- The road ahead with traffic (`TeslaAdas`), light trails (`Lightpainter`), a rev strip in a housing (`RackFocus`, `BoschDdu`).

## Where things are

| What | Where |
|---|---|
| Newest board, v8.5 | `D:\FH6\dashes\drift_glass\boards\v8\v8.5\v8_86_chase_sheet.png`; the sheets of the other views beside it |
| The last boards with an R0 pass, v8.3 and v8.4 | `D:\FH6\dashes\drift_glass\boards\v8\v8_chase_sheet.png` and `v8_84_cockpit_sheet.png` |
| The board before it, v7, also with an R0 pass | `D:\FH6\dashes\drift_glass\boards\v7_views_sheet.png`; record in `D:\FH6\orchestrators\orch-motorsport\reviews\drift_glass.md` |
| Board text (v8.5), research (the restart is section 16), slide maths, learned kerb, logic for revs, smoke and motion | branch: `BOARD.md`, `RESEARCH.md`, `drift.rs`, `kerb.rs`, `rev.rs`, `smoke.rs`, `motion.rs` in this folder; the last four are not wired in |
| Sculpt, studio and road light | branch: `drift_glass.rs` and `drift_glass\` (`car.rs`, `look.rs`, `glow.rs`) in `tools\asset-forge\src\recipes\` |
| References | `D:\FH6\dashes\drift_glass\research\references\`: 26 and 27 the judges' replay, 28 and 29 their angle graphs, 13 the live overlay, 22 the DriftBox screen |
| Findings on v3 (lessons only) | `D:\FH6\orchestrators\orch-motorsport\drift_glass_findings_2026-12-01.md` |

## Done means

The shared Done rule, and: chase, cockpit and hood all pass; the car reads as a painted car at 1:1, not a flat shape; and the kerb gap is marked as a model until the rumble flags and the world position are checked in the real game.
