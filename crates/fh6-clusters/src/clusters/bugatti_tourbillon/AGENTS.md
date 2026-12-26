# BugattiTourbillon: rules for this dash

The Bugatti Tourbillon's real cluster (made by Concepto), rebuilt 1:1 in miles per hour: three skeleton dials in one milled aluminium housing, with real hands, rubies and a gear train that turns with its hands. Its hardware is that of TJX's Blender film of it.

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

- **The film is the master of the hardware.** TJX holds this dash to the Blender film of it, not to the photo of the car (2026-12-21 and 12-22): parts, metal, lamps and exposure come out of the film's own scene. Reference 02 still says where the dials, scales and figures stand. Where the two differ, [RESEARCH.md](RESEARCH.md) section 12 lists it.
- **Metal shines where the lamps are, not where the part stands.** A picture that is turned carries its highlight round with it, and that alone gives a sprite away. So every part that turns was taken under still lamps at many angles, a hand at 48; the code picks the picture by how the part stands to the lamps and turns it back (`Strip::poses`).
- **Realism is dark metal with small bright edges.** The film keeps true reflectances (aluminium 0.84, steel 0.30 to 0.50) and closes the exposure by three stops. Paint the metal dark, lift its blacks or draw a line round it and it turns into a grey sheet, which is what TJX sent back.
- **Five wheels in the middle, four at the right.** The 40-tooth wheel on the centre arbor turns with the rev hand. Under each ruby stands one of 30 teeth: the two at 12 and 6 o'clock are in mesh with it and run 40 to 30 against it, the two at 3 and 9 stand clear of it and turn with the speed hand. On the right dial a hidden wheel of 20 on the power hand drives four of 18 (`train.rs`).
- **Teeth lie about the way they turn.** At half a tooth a frame a wheel seems to stand, past it to run back. So the teeth start to blur at a quarter: on the centre arbor 2.25 degrees a frame, a climb of 5,000 rpm/s on the 10,000 rpm scale at 60 frames.
- **The real ring counts the revs in light.** Its inner bezel is white from 0 to the hand, and the figures it has passed are lit (photos 09, 01 and 02). Ours is the ring's own polished lip, lit from 0 to the hand under the ring's heat.
- **A geared stepper cannot ring.** The real hands stand on [geared steppers](https://timestech.in/precise-information-in-the-cockpit-with-faulhaber-stepper-motors/) that count their steps and hold their place; that they stop dead is our reading (`RESEARCH.md` section 3). A spring with a lead reads up to 241 rpm above the engine in the review's pull; held between its last place and the data the hand reads 0 above. `Hand` in `mod.rs` does that for both centre hands (`instrument-motion`, gears reference, section 3).
- **The last power figure is 1001,** on references 02, 07 and 11. Read every figure off the photo, never off the pattern of the others (read at 4x, 2026-12-22).

You send it back when:

- Beside the film at the same size on the screen, one part looks flatter, greyer or outlined.
- A highlight goes round with its hand or its wheel.
- A picture is lifted, levelled or painted after the render, beyond the knee at the top and the hands' three times.
- Two wheels in mesh turn the same way, or a wheel turns with no hand that drives it.
- A hand passes its value and comes back, in a pull, an upshift or a stop.
- The car's own display reads through the dash.

## Settled decisions

- TJX, 23 December. Preserve the original 5760 × 2240 Blender finish set, including Digital Obsidian. Compare the dash to those renders. The later rim, strip and softbox lighting studies were rejected.

- **The real car wins** over the brief and over the 0.20 static cap for what is printed: white numerals (TJX, 2026-12-16), constant at 0.74 but for the rev ring's figures, which light up as the hand passes them.
- **The metal keeps the film's light:** in every light 95% of it at 0.20 or less and no pixel over 0.35, held by a knee at the top and never by lifting the body (Project Lead, 2026-12-22). The hands stand at three times the film's light, 0.75 at most, so they read at 4.5:1 over the cross. The stones are as dark at rest as the film's.
- **Geometry** comes from reference 02, traced at 5x: `D:\FH6\dashes\bugatti_tourbillon\boards\v2.9b\MEASURED.md`. Dial centres and radii: (1920, 1759) R 210, (1570, 1899) R 140, (2270, 1899) R 135.
- **Speed** runs 0 to 360 mph over 270 degrees with a small tick every 10; the first and the last figure stand 3.5 degrees inside their ticks, as on the car. The OSD's Speed units row switches to 0 to 550 km/h with its own numerals.
- **Hands:** the film's: speed 0.80 R and on top, revs 0.575 R, power 0.80 of its dial. Where speed covers revs, the revs may be read from the end of the heated ring (Lead · Design, 2026-12-16 15:24).
- **Window:** gear small at the left, speed in the centre, both in Barlow Condensed 600 with one figure every 0.64 of its height, the car's logo or the driver's name in the bottom row (at most 96 x 10.3 px, 4 px under the speed). A square or oval badge fills 46 x 30 px at the right, and the unit moves under the speed (drawn on board v2.9d). The shared logo zone keeps 12% padding inside what it is given: `slot()` adds it.
- **The outside frame is the driver's choice** (`housing.rs`, on by default). Off takes the casting away and nothing else: the same size and place, each dial in a rim of the same metal, 9 or 10 px wide (`plate_open`). Both ways must look finished, on the board and in the review.
- **Where the car's display is only dimmed** the dash stands on its own metal: every opening of the casting and the gap round each dial is closed in black, and nothing of the car's display reads through a dial.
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
- 2026-12-21, on the film's Blender renders of this dash: "the dashes looked so much more realistic than what we did or atleast the bugatti", and "it looks insane realistic compared to what you did"
- 2026-12-22, 19:52 UTC, on the dash live on the screen: "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners"
- 2026-12-22, 22:05 UTC, on the outside frame of AmgMbuxClassic, for every dash: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option"

## The rev limiter

The real dial's own red zone and rev ring; nothing is added beside them.

| State | What shows |
|---|---|
| Rest | the printed red line, from the car's shift point to the end of the scale; the ring's own polished lip lit from 0 up to the hand, the figures it has passed at 0.74 and the others at 0.45 |
| Build-up | the steel ring takes the colours of tempered steel behind the hand, straw to blue; the rubies light at 80, 86, 92 and 97% of the shift point; the red line brightens in three steps |
| Shift | the red line full and steady, the lip's light full white and 8 px wide: the brightest picture. The gear stays white, as on the car (Lead · Design, 2026-12-22, in place of RL20) |
| Limiter | the whole ring and its line one steady red, the gear white and steady; only the red line's last 28 px flash white (box 42 px at most, no red in its on phase) |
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
| The film's scene of this dash, and how its picture was taken | `E:\SimDash-r05-Finish\r05F\pipeline\source\edit\hero_bugatti_*.json` (read only); `D:\FH6\dashes\bugatti_tourbillon\look\tjx_2026-12-22\HOW-AL0900-WAS-RENDERED.md`, with the scripts beside it |
| Recipe | `tools/asset-forge/src/recipes/bugatti_tourbillon.rs` on the branch |

## Done means

The shared Done rule, and: AHP1 to AHP12 all yes against reference 02; the running dash beside the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\` at the same size with no part that reads flatter, with the outside frame and without it; gear, speed and revs read in 8 of 8 blind frames; no wheel over its aliasing limit.
