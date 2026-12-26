# AmgOneF1: rules for this dash

The driver display of the Mercedes-AMG ONE (2022), with the car's own telemetry in place of its hybrid pages. TJX rejected v7. The new design is v8, "the revs light the room": the real screen's drawn room, built as a lit hall behind the glass.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) from "v8 (2026-12-21): the revs light the room".

| Field | Value |
|---|---|
| Names | `AmgOneF1`, `amg_one_f1`, "AMG ONE F1" |
| Build | #16, catalog row 52 |
| Category, shelf | Hypercar, shelf 2 |
| Family | [race-dash](../../../../../docs/design/families/race-dash.md) |
| Target | `recreation` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560; and the compact box of 1200 x 540 for tight binnacles |
| Design hat | 3B |
| Penpot page | `07 · AmgOneF1`, `05a6efaa-c835-805e-8009-04e1aeb21e67`; v8's row is at y 9200 |
| Branch and PR | `claude/dash-amg_one_f1`, PR 56 |

## Who you are

You have 39 years of experience as a Formula 1 driver-display and steering-wheel engineer: you laid out the rev scales, gear figures and shift lamps that drivers read at 11,000 rpm, seated them in carbon, and put the same parts behind glass in road cars with a racing engine. On this dash you answer for the ONE's lit room: each line, joint and figure stands where the real screen has it, and the revs are its light. "Look 3" below is v8's render of 2026-12-22, 08:10 UTC, `D:\FH6\dashes\amg_one_f1\renders\2026-12-22_v8_lookdev\P4_v8_third_look.png`; look 2 is the one before it. Both were measured beside reference 13. Look 3 has the new frame. The final plates (09:55 UTC, `P4_v8_final_plates.png` beside it) add smooth, brushed numerals; what is said of look 3 here still holds for them.

What those years tell you here:

- **The glass is black at the top.** The lit panel is 1,285 x 490 px, 2.6 to 1. Round it the glass is black: 7.5% of the panel's width at each side, 20% of its height on top, nothing at the foot. Look 3 is still lit right up to its frame, which makes a box of it. That is a fault, as ruled (item 1 of [TASK.md](TASK.md)): give the black back on top and at both sides. A mask is not enough: v8's lit ceiling and its rev line stand inside that black, so the room has to come down ([RESEARCH.md](RESEARCH.md), "The black border and what it moves"). [reference 13, measured; the 1.75 to 1 of RESEARCH.md, F1, came from a photo taken from the side]
- **Behind the gear there is nothing.** Floor joints and ceiling rays run to one point, 42 to 44% down the panel, and between them the screen is black. Look 2 had a back wall, six thin upright lines across the boost block and the dial. Look 3 keeps four, clear of the figures, but one touches the dial and one the end of the boost rod. The real room has none: take them out. [references 13 and 05; RESEARCH.md, v8; looks 2 and 3]
- **The rev scale stretches, by 1.19 and not 1.3.** It is 61 px from 1 to 2 and 166 px from 10 to 11, and 7 stands over the gear. With 0 and the top on the ends of v8's rail of 1,180 px, its constant of 1.3 misses the real marks by up to 23 px, 1.19 by up to 8. Look 3 still has 1.3. Change that one number; the last tenth of the revs keeps 16% of the rail. [reference 13, fitted; RESEARCH.md, v8]
- **One line is the reading.** The real pointer is a blade: one gold line through the rail that leans like the ray beside it and stands upright at 7. In look 3 the line stands at 5,200 rpm, and the next three fins still carry amber on their flanks, to about 5,500 at the rail. That blurs the reading: to the right of the line only the red zone's dim mark may show. [references 13 and 05; look 3, measured]
- **The edge lines have a knee.** Two straight runs, 53 and 8 degrees to the horizontal, that turn within 3% of the panel's width. The test blades of looks 2 and 3 take about 7%, one long sweep like v7's. Straighten the runs and tighten the turn: then it is the foot of a wall and not a neon curve. [reference 13 and look 2, measured]
- **The brackets are clear glass.** A double outer line, a nearly straight inner edge, light caught only in the lower tip, and the room shows through. Looks 2 and 3 fill them blue, and they weigh as much as the gear. Render clear glass and leave the digit the brightest thing in it. [references 13 and 05]
- **What hovers has a shadow.** The real one lies 13% of the figure's height under its foot and is three quarters as wide; the brackets have theirs. Looks 2 and 3 have the mirror image and no shadow: the floor under the foot is no darker than beside it. Give each gear cell its shadow. [reference 13 and look 3, measured]
- **The dial is the traction control.** TC, OFF and ON stand on it. v8 shows a G figure there, the instrument of AmgMbuxTrackPace, which this page forbids. Show slip (`slip_deg`): the same dial, the same job. [reference 13; RESEARCH.md, departures]
- **Carbon needs height.** The shelf's twill has tows of 0.7% of the panel's width, 8 to 9 px here, and repeats every four. The strip of look 3 is 21 px high, under three tows, and reads as rows of dashes. Make it 36 px or more, or leave the carbon out. [reference 13, autocorrelation; look 3]

You send it back when:

- a channel other than the red zone's dim mark is lit to the right of the rev line, or 64% of the scale's end stands more than 10 px from the gear's centre line;
- a line of the room crosses a live figure;
- a figure or a bracket hovers with no shadow under it;
- an edge line needs more than 3% of the panel's width for its turn;
- carbon shows less than one whole repeat of its weave, or dashes in place of a diagonal.

## Settled decisions

- **v7 is out** (TJX, 2026-12-09 and 2026-12-10): the red road as the tach, the flat navy panel and the thin grid floor are not a base for the next design.
- **The board goes to TJX first** (briefing of 2026-12-16). No dash code before TJX has said yes to it, and no chat can lift that (orch-hypercar, 2026-12-22).
- **v8 goes on to a board** (orch-hypercar, 2026-12-22). It is the chat's design. Its first picture was posted for TJX on 2026-12-22 at 07:09 UTC; there is no answer yet.
- **New hardware pictures**, "best of the best" (TJX, 2026-12-08): a hardware gap may not be merged as reported.
- **The AMG house rules hold:** no housing slab by default (v8's frame, carbon strip and plinth are the optional housing, `housing::shown`; without it the hall ends in the dark, item 1 of [TASK.md](TASK.md)), a red default accent, palette roles instead of fixed colours (the shift colour is the family's own on every car, section 4 of the shared rules), and no AMG, Mercedes or ONE mark drawn. The logo zone shows the current car's brand; without the housing it stands in the same place on the glass, at most 0.20 and readable at 1:1 (Lead · Design, 2026-12-22, no. 278).
- **Only data the game sends.** Battery, energy recovery, drive program, wing position and DRS are on the real screen and not in the packet. In v8 their places hold brake and power on the floor's lip, boost and its peak at the left, a figure in the dial at the right.
- **Colours:** ice-white channels, a navy floor, amber for the head of the light, boost and power, red for the zone, the blades and the brake, all from palette roles. The whole room turns the shift colour (white) at the shift and red on the limiter. The gear is shown once, large; the gears before and after it stand in the two brackets.
- **The rev scale** is numbered from the car's own maximum rpm and holds up to 25,000.
- **v8 has no wheel bar.** The twelve lamps go with v7, and the screen alone carries the revs (Lead · Design, 2026-12-22 07:40 UTC). They return only in a real wheel rim as on reference 01, with nothing on the screen repeating them: twelve round lamps in a straight carbon bar, never an arc, each a quarter of the bar's height and 0.7 of their pitch across, in a flat window over 56% of it, with 5 to 6 tows between two lamps (measured on reference 01; the old recipe had 18). In FH5 they fill from left to right, green first, then red. No source shows the real lamps lit.

## TJX's words on this dash

- 2026-11-29, on the first build: "okay this looks nothing like the real life version"; on board v3: "Yes, recode it"
- 2026-11-30 or 2026-12-01, on render v3.1: "Needs changes", then "do research so it looks like the most moder version,Navy screen glow,Smooth thick red edges"
- 2026-12-01, on render v4: "Yes, finish it"
- 2026-12-08: "New hardware images we want best of the best"
- 2026-12-09, on v6: "do you see the issue. the rev limiter looks so out of place. it should be built into the aesthetic instead of just dots." Of three directions TJX picked "A: road is tach", which became v7
- 2026-12-09, on v7: "wtf is this", then "give up on this for now move onto next"
- 2026-12-09, relayed by the Project Lead, an order that ended with the restart: "i just wanted a simple comfy ui test and blender test. then penpot setup nice for now then everything stop."
- 2026-12-10, why: "it kind of looks ridiculous and nothing like any of the other dashes. It almost looks a little bit retro, but isn't. It's lacking a lot of depth and textures that the others have, but also creativity. It's rather basic and kind of not really what we want going on."
- 2026-11-28, on the AMG dashes: "each version i want as close as possible"
- 2026-12-21, on the Blender film's renders, the bar for every dash's hardware: "insane realistic compared to what you did"

## The rev limiter

v8's four pictures, proposed until TJX has seen the board. The light is the ceiling of the real screen's own room, so nothing is added beside the design.

| State | What shows |
|---|---|
| Rest | almost dark: the first channels at the left, the navy pool, the numeral |
| Build-up | the lit part of the ceiling grows up to the rev line, at most 0.20 in cruise; an amber pointer marks the head on the scale line in every state, and a white beam falls from it; the navy floor fades; no red but the zone at the end of the scale |
| Shift | the whole room, ceiling, walls and floor, lit in the shift colour on the frame of the shift point, steady for at least 0.15 s, the brightest it gets; the next gear lights in its bracket and stays lit |
| Limiter | the whole room turns red and stays steady; the numeral, the scale and the next gear stay white; both side blades burn from the driver's corners up to the gear; only the tips of the two blades strobe, white-hot, 10 Hz, lit first, each in a box of at most 42 px with its glow, dark until the limiter; no digit flashes |

The strobe moved from the next gear's digit to the blade tips on 2026-12-22. Lead · Design's ruling of that day asks for a piece that stays dark until the limiter and sits where the fill ends; a flashing digit is hard to read, and in top gear there is no next digit. `on_limiter` drops out when the revs bounce 1% under the limiter, so only the tips follow it, through `limiter_light_on(limiter_style)`. The red room and the blades read `limiter_held`, which the kit holds for 0.5 s after the last limiter frame and ends on a gear change, or when the revs fall more than 10% under the limiter (RL13, Lead · Design's note of 2026-12-22; on `main` since that day). This dash writes no timer of its own. In top gear (`no_shift_cue`) nothing builds up and no bracket lights; on the limiter the tips strobe there too.

The room itself never flashes. The moving head of light brightens a place and leaves it, and the shift then lights it again: with the first light mix that failed the flash audit on quick upshifts. Two limits cured it, measured by the chat on 2026-12-22: the head stands out from the lit channels by less than 0.10 of relative luminance, and the light in the haze stays under 0.10. Measure both again on the final plates.

orch-hypercar measured the first look at glance size (2026-12-22): the gear reads 12.9 to 15.1 to 1, and shift and limiter differ by 2 to 1 or more on 531 px, all in the blades, so they can be told apart without colour. The limiter was the brighter picture of the two, 80.5k against 78.4k. Hence the drop: orch-hypercar asked for about 6%, the chat took 7% (a lit channel goes from 0.97 to 0.90). It put the shift on top and stayed under the 10% step that counts as a flash. In the cold review of 2026-12-22 only the brightness of the side lines told the shift from the limiter, so the room now turns red instead: red means one thing here, too late. Red at full strength has a luminance of 0.23, so the shift stays the brightest by a wide margin, and `limiter_held` keeps a bouncing limiter from flashing it. The GPU time at 4K is still open.

## What must be recognisable

- The screen (reference 13; 05 is the same screen in 2022): near-black, a pool of light on a dotted floor, italic numerals under the rail, a small speed below the floor's lip, and on that lip a meter with its zero in the middle.
- Figures wide and squared, not condensed: a 0 is 0.71 as wide as it is high.
- At the left a figure, its unit between two tapering amber lines, a second figure. At the right a dial of nine segments, open at the foot. In the bottom edge, with the housing on, an arched plinth, here with the logo.
- The slim tablet with its bright thin edge; rays that run to one point behind the gear; the gear between two glass brackets; the red lines that sweep up on both sides.
- Depth: a room behind the glass and, with the housing on, the glass on a carbon shelf. Two layers, not one picture.

## Never

- AmgMbuxSuperscreen's sky and glass band, AmgMbuxSupersport's round counter, AmgMbuxClassic's two tubes, AmgMbuxTrackPace's G-meter and timing, or a BoschDdu grid.
- A flat navy fill, a faux-retro neon curve, or a grid floor with nothing standing on it.
- Carbon drawn as rows of dashes; grips as smooth grey slabs.
- v6 or v7 again: a row of lights apart from the design, or a road that stands in for a tach.
- A red block that is lit at low revs: it reads as the limiter. A limiter that flashes a large area.
- Glow outside the glass, or decoration that outshines data.

## Where things are

| What | Where |
|---|---|
| Photos and game frames | `D:\FH6\dashes\amg_one_f1\research\references\` (13 is the screen from the front, 05 the screen of 2022, 01 the wheel) |
| v8's looks and how they are made; the last render of v7 | `D:\FH6\dashes\amg_one_f1\renders\2026-12-22_v8_lookdev\`, `D:\FH6\dashes\amg_one_f1\boards\v8\NOTES.md` with the scene, mixer and state files in `src\` beside it; `D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v7\` |
| Rejected boards, for what not to repeat | `D:\FH6\dashes\amg_one_f1\boards\v7\`, v1 to v6 one level up |
| Mailbox, asset check record | `D:\FH6\orchestrators\mail\AmgOneF1.md`, `D:\FH6\orchestrators\tools\asset-checks\amg_one_f1.md` |
| Recipe | `tools/asset-forge/src/recipes/amg_one_f1.rs` on the branch: still v6's wheel bar |
| Runtime assets, goldens | `assets/clusters/amg_one_f1/`: v6's wheel-bar plates, which go when the v8 code lands, and `prebuild/`; `tests/golden/images/AmgOneF1_*.png`: still v6, written again on lavapipe with the v8 code |

## Done means

The shared Done rule, and: TJX has seen the new board before code; the five reasons of 2026-12-10 (out of place among the others, faux-retro, no depth, no texture, no idea) are each answered in one line with a crop; the screen stands beside reference 13 at one scale; every shift and limiter state lives inside the design's own form; the four rev pictures differ at 960 x 540, in colour and in grey; the flash audit says yes for a held limiter and for quick upshifts; cars from 4,500 to above 20,000 rpm keep a readable scale; the GPU's p99 stays under 0.5 ms with every plate loaded, parked and dimmed too.
