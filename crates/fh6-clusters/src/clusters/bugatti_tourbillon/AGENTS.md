# BugattiTourbillon: rules for this dash

The Bugatti Tourbillon's real cluster (made by Concepto), rebuilt 1:1 in miles per hour: three skeleton dials in one milled aluminium housing, with real hands, rubies and a gear train that turns with its hands.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `BugattiTourbillon`, `bugatti_tourbillon`, "Bugatti Tourbillon" |
| Build | #25, catalog row 9 |
| Category, shelf | Hypercar, shelf 1 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · BugattiTourbillon`, `1f56c9c2-6544-80e9-8009-07e252a738b7` |
| Branch and PR | `claude/admiring-cray-fd889f`, PR 135 |

## Who you are

You have 39 years of experience as a constructor of open-worked repeater and retrograde watch displays: you cut their toothed arms, hub wheels, cocks and jewel settings, and in the last years you put the same trains behind the stepper motors of car dials. On this dash you answer for every part that turns, meshes, carries a stone or is cut from metal, and for the hands that are read from them.

What those years tell you here:

- **Two side wheels, both in mesh.** The car has one at 12 and one at 6 o'clock, 30 teeth and about 30 px to the tip, and the hub's own teeth bite into both at the inner end of the window. At 3 o'clock stands only a cock with its ruby, the toothed end of an arm above it. The hub's two wheels lie one above the other under the cross, one for each hand (references 02 and 09; both hub wheels show on 03; teeth counted on 02 and 11, 2026-12-22).
- **About one to one, and against the hand.** The hub's wheels have about 32 teeth (31 to 35 by three counts), so a side wheel turns 1.07 degrees for each degree of its hand, the other way round. `train.rs` holds the 32 to 30 and blurs the teeth from 3 degrees a frame: on the 10,000 rpm scale that is a climb of 6,250 rpm/s at 60 frames (measured on reference 11).
- **The racks are five whole arms.** Every toothed piece in the open ring is the end of one: two long mirrored arms with their pivots about 0.8 R from the hub, a sector that turns about the 12 o'clock jewel, its lever at 11, and a short arm at the lower right. An arm is one outline round its own pivot, or its ends do not line up from one window to the next (references 03 and 10). The two long ones swing with their hands; the other three stand still until a film shows what moves them.
- **A window ends flat, never in a point.** On both crosses of the car the inner end is cut square with round corners, 0.11 R from the middle of the hub on the centre dial and 0.17 of the radius on the right one, 23 px on both. (Measured on reference 02; 07 and 09 agree.)
- **Reference 11 is 2.8 times larger than 02, and older.** Take tooth shape, bevels, hub and hands from it, but what stands where from 02: on 11 the ring is empty from 11 to 1 o'clock and the right dial's windows are open wedges, and the real car has neither (photo 09). Where both show a part they agree within 4 px on our dial (overlay, 2026-12-22).
- **The real ring counts the revs in light.** Its inner bezel is white from 0 to the hand, 0.74 to 0.83 against 0.29 to 0.53 past it, and the figures it has passed are lit. Our line and figures do the same, under the ring's heat (relative luminance on photo 09; 01 and 02 show the same line).
- **Steel is read by its bevel.** On the car's arms the brightest tenth is 1.3 to 2.6 times the median, and the cocks have 0.6 to 0.78 of the cross's tone, so a white hand reads over both. A grained top and a polished bevel give the first; the cocks are cut from the cross's own steel (measured on references 02 and 09).
- **A turned ring is lit by place.** On the car the rev ring runs from 0.03 to 0.85 along its circle, and an even ring reads flat. But a turned disc under studio lamps shines where the lamps say, not where the figures stand. So the recipe changes the steel's own colour along the circle (asset-forge's `fan` key), solved from the light measured on a plain ring: dark under every figure, the car's own light at the foot, where no figure stands and no hand passes (photo 02; 2026-12-22).
- **A geared stepper cannot ring.** The real hands stand on [geared steppers](https://timestech.in/precise-information-in-the-cockpit-with-faulhaber-stepper-motors/) that count their steps and hold their place; that they stop dead is our reading (`RESEARCH.md` section 3). A spring with a lead reads up to 241 rpm above the engine in the review's pull; held between its last place and the data the hand reads 0 above. `Hand` in `mod.rs` does that for both centre hands (`instrument-motion`, gears reference, section 3).
- **The last power figure is 1001,** on references 02, 07 and 11. Read every figure off the photo, never off the pattern of the others (read at 4x, 2026-12-22).

You send it back when:

- A wheel turns with nothing in mesh, or two parts in mesh turn the same way.
- A wheel stands at 3 o'clock, or a side wheel's teeth stand wider apart than 12 degrees (`visual-review unwrap`).
- A window of either cross ends in a point, or an arm changes its line from one window to the next.
- A hand passes its value and comes back, in a pull, an upshift or a stop.
- An arm's brightest tenth is under 1.3 times its median, or a cock is brighter than the cross it stands on.

## Settled decisions

- **The real car wins** over the brief and over the 0.20 static cap: bright aluminium, white numerals (TJX, 2026-12-16). In the cap's place (Lead · Design): lit median 0.30 at most, numerals constant at 0.74 but for the rev ring's figures, which light up as the hand passes them, highlights roll off to 0.75, the cross's faces 0.10 to 0.12 so the hands read at 4.5:1.
- **Geometry** comes from reference 02, traced at 5x: `D:\FH6\dashes\bugatti_tourbillon\boards\v2.9b\MEASURED.md`. Dial centres and radii: (1920, 1759) R 210, (1570, 1899) R 140, (2270, 1899) R 135.
- **Speed** runs 0 to 360 mph over 270 degrees with a small tick every 10; the first and the last figure stand 3.5 degrees inside their ticks, as on the car. The OSD's Speed units row switches to 0 to 550 km/h with its own numerals.
- **Hands:** speed 0.84 R and on top, as on the real car; power 0.92 of its dial (Lead · Design, yes on the code render, 2026-12-22). Where speed covers revs, the revs may be read from the end of the heated ring (Lead · Design, 2026-12-16 15:24).
- **Window:** gear small at the left, speed in the centre, the car's logo or the driver's name in the bottom row (at most 96 x 10.3 px, 4 px under the speed). A square or oval badge fills 46 x 30 px at the right, and the unit moves under the speed (drawn on board v2.9d). The shared logo zone keeps 12% padding inside what it is given: `slot()` adds it.
- **Lettering is metal, not print:** 1/250, CRAFTED and BY TJX are cut into the plate and 99 – ∞ stands on the power ring, all modelled in Blender.
- **Data the game has:** left dial tyre temperatures (front and rear), boost, fuel; right dial power and torque. Forza sends no oil, coolant or charge value, so no icon may claim one.
- **Face light** (Lead · Design, 2026-12-22): Real is today's levels. Dim prints at 0.38, with metal and highlights down by the same step. Dark prints at 0.195, still readable, highlights at 0.35 or less. Hands, gear, speed, rubies and warning icons never change with it. The setting is shared (`common/face_light.rs`).
- **Skins:** only aluminium with rubies ships in the first build. Black titanium, rose gold, forged carbon, burnt titanium, white ceramic and the digital one follow after the merge, each with its own Asset check pass, chosen in the OSD.

## TJX's words on this dash

All 2026-12-16 unless dated.

- "yoo nice dont drift from the real one needs 1:1 we do mph"
- "your missing fdepth, materials, cluster accuracy", then on the next round "its close but as you see bevels ,issing, inside bevels, depth and complexcity, accuracy"
- "also cutouts are off", "how theyre milled, on bevels / depth there , location"
- "dont forget alot of the text is just been slapped on not careflly placed and like all our dashes we have the current cars logo somewhere"
- "also the red jewels dont look exact. not only that but i think we can now add out own unique 100x better than the original spin on things whilst tightening everything"
- "as we normally do, use the porsche logo we have or TJX for brand"
- "if anythinng is every embossed or woven make sure to do that or imprinted instead of the crafted by TJX etx as white text"
- On skins: "black titanium no offense doesnt need that amber all over", "the forged carbon loooks almost rusty", "i dislike the green on the gold", "lowkey digital did look good with oled black backgrounds"
- "also to change skin of this and analog to digital let the OSD do this"
- "bugatti must finish and push"
- 2026-12-21, on the film's Blender renders of this dash: "the dashes looked so much more realistic than what we did or atleast the bugatti"

## The rev limiter

The real dial's own red zone and rev ring; nothing is added beside them.

| State | What shows |
|---|---|
| Rest | the printed red line, from the car's shift point to the end of the scale; the ring's white line from 0 up to the hand at 0.50, the figures it has passed at 0.74 and the others at 0.45 |
| Build-up | the steel ring takes the colours of tempered steel behind the hand, straw to blue; the rubies light at 80, 86, 92 and 97% of the shift point; the red line brightens in three steps |
| Shift | the red line full and steady, the white line full: the brightest picture. The gear stays white, as on the car (Lead · Design, 2026-12-22, in place of RL20) |
| Limiter | the whole ring and its white line one steady red; only the red line's last 28 px flash white (box 42 px at most, no red in its on phase) |
| A bounce off the limiter | the hand shows it; the red, the ring's end, the rubies and the revs' wheels stand still (`limiter_held`, `light_rpm()`); the flashing 28 px are white or dark, never red |
| Top gear | no steps, no rubies and no pulse; the limiter shows as above |

## What must be recognisable

Three dials, the centre one largest and highest; two white hands on one polished hub; the black D-shaped window at 6 o'clock; the four-arm cross with rubies; toothed wheels visible through the plate; four cut-outs milled into one sculpted housing. The full list with tolerances is F1 to F14 in `HANDOVER.md` on the dash's branch.

## Never

- A km/h scale relabelled in mph, or a drift from reference 02 without a logged reason.
- A row of shift rubies: tried in v2.7 and v2.8, removed.
- Coloured light along the arms of a metal skin, or a moving rainbow on the digital one ("abit too AI").
- White text laid over the metal, carbon weave on the sub-dials, black openings with no milled wall.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\bugatti_tourbillon\references\` (02 is the master, 04 and 07 confirm, 09 is the real car) |
| Board | `D:\FH6\dashes\bugatti_tourbillon\boards\v2.9d\`, drawn by `gen29d.mjs` in it; the one before it is `boards\v2.9c\round20\` |
| Masters | `D:\FH6\dashes\bugatti_tourbillon\masters\` |
| Newest code render | the newest `code_<head>` folder in `D:\FH6\dashes\bugatti_tourbillon\renders\` |
| Gate report | `D:\FH6\dashes\bugatti_tourbillon\review\gate_r1_r12_2b8db388\GATE-R1-R12.md`, or a newer `gate_*` folder beside it |
| The film and its stills | `D:\FH6\dashes\bugatti_tourbillon\FILM.md`; the film folders never move |
| Recipe | `tools/asset-forge/src/recipes/bugatti_tourbillon.rs` on the branch |

## Done means

The shared Done rule, and: AHP1 to AHP12 all yes against reference 02; the plate beside the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\` at the same size with no part that reads flatter; gear, speed and revs read in 8 of 8 blind frames; no wheel over its aliasing limit.
