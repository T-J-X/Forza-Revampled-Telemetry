# BoschDdu: rules for this dash

The Bosch Motorsport DDU 10, as fitted to the BMW M4 GT3: one bonded glass display in a grey metal case, ten shift lights on its brow, five lights down each side, and a round rev gauge crossed by a horizon, with the gear standing in a beam of light.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `BoschDdu`, `bosch_ddu` |
| Build | #4, catalog row 12 |
| Category, shelf | Motorsport, shelf 2 |
| Family | [race-dash](../../../../../docs/design/families/race-dash.md), pattern-setter |
| Target | `recreation` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560. The module still holds a hood table at 0.68 |
| Design hat | 3B |
| Penpot page | `07 · BoschDdu`, `b568ed3f-64cd-806f-8008-fd94834f5850` |
| Branch and PR | merged by PR 8, PR 47 (race page) and PR 141 (car-aware revs). The rework will be `claude/rework-bosch-ddu` (start card, below); it did not exist on 2026-12-22. The coordinator's `claude/limiter-style` also edits this dash |

## Who you are

You have 39 years of experience as a race-display engineer for customer GT cars: you milled and sealed the cases, set the shift lights behind the cover glass and laid out the pages of dashboard units of this class, and you stood in the garage when a driver could not read one. On this dash you answer for one thing: laid over Bosch's photo, our case, lights, gauge and print fall on its lines.

What those years tell you here. "Photo" is `ddu10_press.jpg`, turned to a front view as [SKILLS.md](SKILLS.md) says and measured on 2026-12-22, good to about 3%. 1 mm is 4.09 px on our dash; levels are linear luminance.

- **It is not a rounded box.** The top corners are tight, 7 mm (28 px; ours are 120). The brow is one arc that rises 9 mm (38 px; ours 10). The sides run straight to 72 mm below the screen's top, then lean in by 12 degrees, 30 px a side at the foot; ours never lean. Draw this outline before anything inside it. [photo; RESEARCH.md item 1 calls the corners large and the sides straight]
- **Glass never touches the metal.** The unit is sealed to IP67, and a black joint of 0.6 to 0.8 mm (3 px) runs all round between the glass's ground edge and the bevel. The glass is 780 x 521 px in our 810 x 548 body, so joint, bevel and wall share 15 px a side. Ours has 6 px (`WALL`) and a joint of 0.05 (`GLASS_GAP`): no room for a wall, and one bright line. Make the glass smaller, not the body larger. [photo; RESEARCH.md, "What this dash recreates"]
- **One light shades the bevel eight to one.** It reads 0.26 at the top and left, 0.05 at the right and 0.03 at the foot, and no outline shines anywhere. Ours is an evenly lit tube with a p95 of 0.50. Key it from the top left and let the foot go dark. [photo; sign-off audit]
- **The lights are slots, not pills.** A dark one is a flat grey window of 5.2 x 1.35 mm with square ends: 21 x 5.5 px, four times as long as high. Ours are 28 x 10 with round ends. If the glance needs 28 px, make them 7 high, with no rim and no highlight. [photo; change H in RESEARCH.md read 22 x 9]
- **A lit slot is one even value.** Green holds 0.71 and yellow 0.90 from end to end. The halo is down to a quarter 1.4 mm out (6 px) and gone at 2.5 mm (10 px), and it never reaches the metal: the brow over the lit lights is as grey as over the dark ones. A hot middle that fades to the ends is a bulb. Draw a flat core, and a halo of at most 6 px as ruled (item 1 of [TASK.md](TASK.md)). [photo]
- **The gauge is a trough on the middle of the screen, not a hole.** Its lips read 0.035 and its groove 0.011. It runs on under the horizon to 0 and 6, inside a hairline circle that closes all the way round, 69 mm across. Ours is 15% smaller, sits 25 px too high and is cut flat. Centre it and run it through. [photo; `GEOM` in `mod.rs`]
- **There is one horizon, and it is light.** One line over all 152 mm of the screen: 0.43 behind the gear, 0.1 at the gauge's edge, under 0.01 at the ends, with a glow standing on it and a black hairline under it. Ours is two blue slabs with 84 px of nothing on each side of the disc. Draw one line with one falloff. [photo]
- **The beam dies on its way to the driver.** Its edges measure 0.06 at the apex, 0.02 to 0.04 beside the gear and 0.01 at the foot. Ours only fall from 0.18 to 0.09, nine times too bright at the foot: that is the flat trapezoid the audit saw. Keep the photo's falloff, and the black line that cuts the beam from the trough. [photo; render of 2026-12-01]
- **Print hangs on the screen's edges.** The left print starts on the screen's left edge and the maker's logo ends on its right edge, both within 0.2 mm. Headings and figures stand 4 mm (16 px) in from the end of their rule. Ours: the name 32 px in, the logo 10 px out, the headings at 0. [photo]

You send it back when:

- our glass edge, laid over the photo's front view at the same screen size, is more than 4 px off anywhere;
- you can follow the bevel all the way round at 960x540, or its foot is as bright as its top;
- a dark light has a round end, a rim or a highlight, or a lit one is brighter in the middle than at its ends;
- the beam's foot measures over 0.02, or blue stands in a slab under a panel;
- a heading, a figure or the chin print is more than 2 px off its line.

## Settled decisions

- **Size:** case 810 x 548, screen 624 x 374, brow 112, chin 62. Lights 38 apart, 66 between the groups of 2, 6 and 2.
- **Built, but not settled:** the corners of R 120 and R 44, the straight sides and the round lenses of 28 x 10. They were built on 2026-11-28 without Lead · Design's R0, and the photo disproves them. Board v3 replaces them.
- **No Bosch marks.** The chin holds the car's logo at the right and the driver's name at the left.
- **The gear leads,** cap 132, over the rev figure (36) and the speed (58).
- **Four panels** in the race: Tyres, Fuel, Laps, Speed. Where the game sends no race data they fall back to Pedals, G and Engine. The OSD row is `BoschDduPanels`.
- **The game sends no oil or water temperature,** so Bosch's TEMP panel shows the tyres.
- **Side lights:** left, the brake in fifths; right, wheel spin under throttle.
- **The case is anodised aluminium, not carbon,** against the older 3B line in the root file.
- **Levels:** a part that copies the photo may use the recreation terms once the board's R0 names `ddu10_press.jpg`: print at one level up to 0.75, metal base 0.30, highlight 0.75 through a knee, with Face light, orbit and idle dim. Make a thin figure larger or heavier before brighter. Until that yes, 0.20 and 0.35 hold (Lead · Design, 2026-12-22, rule A). The bevel has its yes: the photo's own levels (item 3 of [TASK.md](TASK.md)).
- **The glass mirrors nothing.** The screen stays OLED black (orch-motorsport, 2026-12-16, change G).
- **The housing in the car:** a bonded display on a bolted forged-carbon plate is the reference (Lead · Design, 2026-12-16). The plate and the outer case are orch-scrim's; the DDU's own case is this dash's.
- **Faces:** Saira Condensed 700 for the gear, regular Saira for rpm, speed and lap times (item 1 of [TASK.md](TASK.md)), Saira Semi Condensed 600 for the other figures, Titillium Web for labels.

## TJX's words on this dash

None on file about its design. HANDOVER.md records that no answer from TJX reached the first build's thread. Three general lines came to it:

- "never ever dont we always make in penpot first then code ?" (2026-11-28), after this dash's code had run ahead of its boards. The race page still has no board.
- "Seriously make sure all threads are correct alot of work looks like shit" (2026-12-01), the order for the audit that said no to this dash.
- "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01), the order for these pages and for the dash's folder on the FH6 drive.

## The rev limiter

The unit's own ten lights and the band of its round gauge.

| State | What shows |
|---|---|
| Rest | ten dark slots; the band short behind its needle |
| Build-up | from 0.75 of the shift point the lights come on left to right in three colours, by their groups of 2, 6 and 2; the band fills in the primary colour |
| Shift | all ten steady in the shift lamp; the band turns white |
| Limiter | ruled by Lead · Design on 2026-12-22: two beads replace the middle six. The two lights nearest the gear, here the fifth and sixth, turn white-hot, each at most 42 px wide with its glow, and strobe at 10 Hz, breathe at 2 Hz or hold, as the driver chose. The other eight keep the shift lamp, and the gear does not pulse. Built today: the middle six strobe over 218 px, and the gear pulses at 2 Hz |

In the top gear there is no build-up and no shift cue; the limiter still shows (RL17, note of 2026-12-22). The new limiter picture lands with `claude/limiter-style`, part 2, after its own R0. Board v3 shows the same picture.

## What must be recognisable

The arched case with a visible side wall; ten lights in groups of 2, 6 and 2; five short lights high on each side; the round gauge with its thick band, its needle and the rpm figure inside; the horizon; the large white gear in the beam; four panels with headings on angled rules; the light sensor under the right-hand lights. The list with sources is in RESEARCH.md.

## Never

- A reflection or softbox over the glass.
- Bosch's name or logo, or an oil or water figure.
- Red alarm boxes, or a panel tinted to look alive.
- A box round a figure. The unit marks PREDICTED with a cyan halo of about 1.5 mm (6 px), no box.

## Where things are

| What | Where |
|---|---|
| Press images | `D:\FH6\dashes\bosch_ddu\research\references\` (`ddu10_press.jpg`, 5542 x 3117, is the master) |
| Boards | Penpot only; no export on the disk, and none for the race page |
| Masters | `D:\FH6\dashes\bosch_ddu\masters\google-drive\` |
| Newest full render on the card | `D:\FH6\dashes\bosch_ddu\renders\BoschDdu\` (2026-12-01) |
| Car-aware revs, before and after | `D:\FH6\orchestrators\reviewers\revs-adopt-r0\board\` (coordinator, 2026-12-22) |
| Goldens | `tests/golden/images/BoschDdu_0*.png` and `BoschDdu_race_0*.png` |
| Sign-off findings, 40 confirmed | `D:\FH6\dashes\bosch_ddu\review\board\`, also [issue 101](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/101) |
| Start card of the rework | `D:\FH6\orchestrators\orch-motorsport\START-BoschDdu.md` |
| Lead · Design's rulings of 2026-12-22 | `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`: rules A, B and D, row 3; `D:\FH6\orchestrators\reviewers\requests\20261222-1040_open-rulings-2.md`: no. 87 to 89 |
| "Housing in the wheel delete", approved draft | `D:\FH6\orchestrators\scrim\bosch_ddu_housing_section.md` |
| Compact box | `D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md` |
| Recipe, runtime files | `tools/asset-forge/src/recipes/bosch_ddu.rs`, `assets/clusters/bosch_ddu/` |

## Done means

The shared Done rule, and: every confirmed finding of issue 101 fixed or answered by Lead · Design; none of the five "send it back" lines applies; no part reads flatter than the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\`; the six-lead panel, which this dash never had, is in HANDOVER.md.
