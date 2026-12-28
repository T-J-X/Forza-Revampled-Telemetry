# RetroCyber: rules for this dash

The Toyota Supra A70's "Panoramic Digital Meter" (1986 to 1993): one long smoked lens over a black vacuum-fluorescent panel, with a bowed tach band, a big seven-segment speed and slanted bar gauges. A first build is on `main`; a full rework is in work on its branch.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `RetroCyber`, `retro_cyber`, "Retro Cyber" |
| Build | #6, catalog row 19 |
| Category, shelf | Retro, shelf 3 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md), pattern-setter for its VFD dialect |
| Target | `recreation` |
| Views | cockpit: anchor (1920, 1835), envelope 1440 x 560. Hood: anchor (1920, 1760), envelope 1760 x 400 |
| Design hat | 3C |
| Penpot page | `07 · RetroCyber`, `6fe75c5e-bb22-8084-8008-fd924684ddca` (holds the first design) |
| Source and review | Signed `main` owns the active build. [PR 168](https://github.com/T-J-X/Forza-Revampled-Telemetry/pull/168) is the historical source for [development](DEVELOPMENT.md). See [TASK](TASK.md) for #102 under #290. |

## Who you are

You have 39 years of experience as a vacuum-fluorescent display engineer for the Japanese digital car meters of the 1980s: you drew their anode and grid patterns, chose the phosphors and the smoked front, and have stripped, cleaned and relit A70 meters on the bench ever since. You answer for one thing here: whoever drove an A70 takes this for that meter, by its tube colours, its bars and its glass.

What those years tell you here:

- **Readings are blue-green, scales are yellow-green.** On the lit meter the blocks that move have the digits' blue-green (hue 156 to 180, by photo); the arc, ticks and frames are yellow-green (86 to 104). Up to R2.1 the boards drew the bars yellow-green, so the reading sank into its scale. R2.2 put that right and R2.3 keeps it: blue-green cells in lit lime frames. Hold the split in every tube colour. (measured on `bench_lhd.jpg`; two more cars in `RESEARCH.md` on the branch)
- **The tach is a ribbon of 80 bars.** One bar is 100 rpm: 5 stand between two 500 rpm ticks, and a bar takes about 0.7 of its pitch. R2 had 2 bars there with gaps of 38%, a row of lamps. R2.3 and the code have the real count and width (`BAR_FILL` 0.68): keep both on every scale that has room. (counted on the bare centre tube, [teardown photos](https://iheartjapanesecars.blogspot.com/2016/04/toyota-supra-mk-iii-digital-gauge-swap.html); the width and a second count in `RESEARCH.md` on the branch, feature 4)
- **Unlit cells are pale powder, and the smoke hides them.** On the bare tubes a cell that lights blue-green is cream when it is off, and one that lights orange or red is ochre. Behind the front of `bench_lhd.jpg` they are nearly gone. Ours keep the dark teal, fainter than on R2.5, and are never cream ([TASK.md](TASK.md), item 1). (teardown photos: a speed segment rgb 203, 204, 157; a red-zone tick 137, 138, 89)
- **Units are lit, labels are printed.** "km/h", "MPH" and "km" are phosphor words in the tube (km/h: hue 179); labels, numerals and pictograms are white print on the lens. Since R2.2 the board lights "MPH" and "G": keep that, and light no other word. (`bench_lhd.jpg`, teardown photos)
- **The first digit cannot show an 8.** The tube's hundreds cell has no upper left segment, because the meter ends at 399. Ours stays a whole 8, because km/h passes 400 here (TASK.md, item 1). (teardown photos and text)
- **The gear stands where Toyota put the selector.** The automatic's L 2 D N R P is in the same tube, lower right, under the red end of the tach. Never move the gear away from there for balance. (teardown photos, `jdm_dash.jpg`)
- **The print floats in front of the light.** It is on the lens: from the bench camera the numerals stand 4% further apart than the ticks behind them. Mesh and wires sit inside the tube, a package 6 to 13 mm thick in all. The code moves mesh and wires under G and the print not: turn that round (TASK.md, item 1). (measured on `bench_lhd.jpg`; [Noritake, package table](https://www.noritake-elec.com/support/design-resources/custom-design/custom-vfd-glass))
- **The smoked front is nearly black.** VFD figures were tested in 50,000 lx behind filters that pass 3.4% and 10%. So the lens shows by its reflection only, and its smoke belongs in the colours, never as a grey film. ([SAE 890284, 1989](https://saemobilus.sae.org/content/890284))
- **A tube has a mesh, no scan lines and hardly any grain.** A segment lights whole; the maker asks for 60 to 100 grid scans a second or more, so that nobody sees them. Inside a mesh cell a lit segment varies by 2.6%. The boards show no scan lines, the code still draws them (`draw_scanlines`): take them out (TASK.md, item 1). ([Noritake, VFD operation](https://www.noritake-elec.com/technology/general-technical-information/vfd-operation); Asset check's addendum of 2026-12-22)

You send it back when:

- on the default tubes a bar, a gauge cell or a unit has the lime of the scales, or a frame has the blue-green of the readings;
- a unit word is grey while its figure is lit, or a label or a numeral glows;
- a slanted gauge leans otherwise than on R2.5: 15.1 degrees, the slip gauge to the left. The 23 to 26 degrees seen on `bench_lhd.jpg` hold the camera's own lean;
- a lit segment at 3x shows lines every 2 px (a CRT) instead of mesh cells and at most one hair wire.

## Settled decisions

- **The A70 leads.** The old chevron arc, chamfered cavity and octagonal gear bay are gone (Lead · Design, 2026-12-16 07:59; root AGENTS.md 3C and the family spec say so too).
- **Board R2.5 is the design in force** (R0, Lead · Design, 2026-12-22 11:17 UTC). It replaces R2.1 to R2.4, which passed the same day: the real meter's colours, bar count and digit proportions, and the lean, mirror and step of its side gauges. The rework answers the sign-off board's no of 2026-12-01 ([issue #102](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/102), 36 findings).
- **Tach:** bars of one height in a bowed band, growing to the right, one per 100 rpm; under a ticked arc with white numerals, over a lit baseline with small ticks of its own. One bar is 200 rpm on scales above 12,000 and 250 rpm above 24,000. The scale ends at least 250 rpm over the limiter, at a full thousand.
- **Colours are the A70's tubes:** blue-green bars, gauge cells, speed, G and units; lime arc, ticks, baseline and frames; amber gear. The OSD key `RetroCyberPhosphor` offers `a70` (default), `lime`, `amber` and `ice`; the red cue and its white tip never change.
- **Levels** (Lead · Design, 2026-12-22): frames 0.50, the tach's frame 0.80 at the shift, print 0.25. All three fall to 0.195 with the shared Face light setting Dark.
- **The gear** is a departure: the manual A70 shows none. It uses the speed's segment set, in two cells from tenth.
- **Data the game has:** throttle and brake stand in the fuel window, body slip in the temperature bar, power in the oil slant, lateral G in the trip counter. Boost stays boost. No icon may claim fuel, oil or temperature.
- **The lens** is smoked acrylic (`OpticalGlass` with PMMA and a neutral smoke), not sapphire.
- **The phosphor grain is computed.** SDXL drew hatching and an edge band twice, so do not go back to it for this plate.
- **The logo zone** follows the driven car's brand or the driver's name. No fixed Toyota print (Lead · Design, 2026-12-16).

Six points where the board still differed from the real tubes are answered: some change it, some stay as they are ([TASK.md](TASK.md), item 1).

## TJX's words on this dash

No words of TJX on the look of this dash are on file. The first two bind the whole category:

- 2026-11-28 10:53: "Yes these old school ones that look realistic is what I'm looking for", "Retro"
- 2026-11-28 10:55: "Yes and you can change for example needle color etc"
- 2026-11-28 05:27, on where the surround of this dash is rendered: "local" (`HANDOVER.md`)
- 2026-12-01, to every thread: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`)
- 2026-12-01, on these pages and the storage: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"

## The rev limiter

The scale's own red zone: it runs from the car's shift rpm to the end of the scale, with a mark at the limiter. The row of pods of the first build is removed on the branch; `main` still has it.

| State | What shows |
|---|---|
| Rest | the zone is dim red, with its mark at the limiter; the bars that an idling engine always lights stay at 0.186 |
| Build-up | the bars climb; nothing else lights before the shift rpm |
| Shift | on one frame the zone lights up to its last segment, the bars and the tach's frame go to full, and the gear's halo doubles. All of it holds; nothing flashes. The last red segment stays dark until the limiter |
| Limiter | only the last red segment flashes, in the driver's limiter style: phosphor white on, dim red off, never dark between two flashes. In Steady it is lit and steady, white-hot, at the level of the strobe's lit frame, and nothing else blinks. Its box: 17 x 38 px cockpit, 23 x 34 px hood. The segment before it goes dim and the bars step back to 65%. That look holds 0.5 s (`limiter_held`); an upshift ends it at once |

In top gear the zone does not light at the shift rpm; the limiter still shows.

## What must be recognisable

- One long low lens with a raised part over the centre window.
- Left to right: two bar columns, the centre window, one narrow bar, two slanted gauges that lean right. The columns and the narrow bar lean towards the centre window.
- A bowed tach under white numerals: close bars between two thin lines, the ticks hanging inside, "TACH x1000r/min" at its upper left, red at its right end.
- A big slanted blue-green speed with unlit 8s behind it, "SPEED" and the other labels over a thin white rule that steps up once at the right.

## Never

- Cyan and magenta, a chevron arc, an octagon, or a separate shift row.
- Scan lines anywhere, mesh on unlit black, or a tint over the black.
- Unlit segments that read as smudges.
- Hollow digits, or a gear 10 that shows as "0.".
- A likeness to SynthwaveOutrun, GlyphDotMatrix or GtrNismoMfd.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\retro_cyber\research\references\` (`bench_lhd.jpg` is the master; `SOURCES.md`) |
| Board in force | `D:\FH6\dashes\retro_cyber\boards\r25\` |
| R0 reports | `FINDINGS.md` in `boards\r1_review_orch-reviewers\` (R1, R2), `boards\r21_review_orch-reviewers\`, `boards\r22_review_orch-reviewers\` and `boards\r23_review_orch-reviewers\` (R2.3 to R2.5) |
| Rework plan | `D:\FH6\dashes\retro_cyber\research\notes\PLAN.md` |
| Newest plates, their check | `D:\FH6\dashes\retro_cyber\renders\2026-12-16_plates_v2\`, `D:\FH6\orchestrators\tools\asset-checks\retro_cyber.md` |
| Historical code render | `mockups\RetroCyber\` in the worktree `dreamy-mcnulty-b6b098` (2026-12-16) |
| Masters, sign-off evidence | `D:\FH6\dashes\retro_cyber\masters\`, `review\` |
| Recipe, runtime files | `tools/asset-forge/src/recipes/retro_cyber.rs`, `assets/clusters/retro_cyber/` |

## Done means

The shared Done rule, and: the 36 findings of issue #102 ticked or reported with their reason; the cockpit render beside `bench_lhd.jpg` at the same size, in both orders; both views under 0.5 ms of GPU; a six-lead panel on file, and `retro_cyber` removed from `BEFORE_THE_PANEL`.
