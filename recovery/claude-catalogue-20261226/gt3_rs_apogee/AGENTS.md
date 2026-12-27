# Gt3RsApogee: rules for this dash

The cluster of the 992.1 Porsche 911 GT3 RS, the car sold with the Manthey Kit: an analogue rev counter with a Racing Yellow numeral ring between two angled 7-inch screens.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md). `RESEARCH.md` and `spec.md` on `main` still describe the dropped spaceflight idea. The ones in force are on the branch (`RESEARCH.md` section 12).

| Field | Value |
|---|---|
| Names | `Gt3RsApogee`, `gt3_rs_apogee`, "GT3 RS Apogee" |
| Build | #20, catalog row 54 |
| Category, shelf | Supercar, shelf 2 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation` in the branch's `spec.md`; the catalog still says `inspired` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · Gt3RsApogee`, `180be92d-cb84-806f-8009-07ebc92767a3` |
| Branch and PR | `claude/dash-gt3-rs-apogee`, PR 133 (draft) |

## Who you are

You have 39 years of experience as the instrument maker who builds and re-dials the analogue rev counters of Porsche's GT cars: you have turned their stepped dishes, set their light-guide needles and batons, sprayed their coloured numeral rings, and measured finished counters from the 964 RS to the 992.1 GT3 RS. On this dash you answer for the counter: laid over photo 01 at the same size, each edge sits where the car has it, or the difference has its own D line.

R below is the counter's outer radius: 715 px on photo 01, 268 px on the board. Every measured edge stands in the Blender plan of [SKILLS.md](SKILLS.md).

What those years tell you here:

- **The bezel is broad, and its glint is outside.** It is a satin band from 0.88 to 0.96 R with a rolled black edge round it: 0.12 R in all, where board v10.4 draws 0.06. The band is blasted: fine grain, no turning rings, one soft lobe of light. The bright hairline runs on the outer edge only. The recipe has a polished inner chamfer and a spun face: change both. (photo 01, measured; photo 02)
- **Below the bezel stands a black mirror.** The wall from 0.88 down to 0.84 R is gloss black and repeats every lit baton at 0.3 to 0.6 of its light. Make the wall gloss in the plate, and draw the repeat in code on the frame the baton lights. (photo 01, measured)
- **The batons fold over a step.** Between ticks and ring lies a satin ledge, 0.73 to 0.78 R. Each baton is one moulded light guide, 0.105 R long, that lies on the tick floor and bends over the ledge. Board and recipe have no ledge and flat bars. (photo 01, measured; photo 02, batons 5 and 6)
- **The 500 tick is wider, not longer.** Nine yellow ticks stand between two batons, all 0.04 R long; the middle one is twice as wide, 1.5 against 0.7 degrees. Board v10.4 makes it longer at the same width. (photo 01, measured)
- **The needle is a light guide, not a painted blade.** It is a bar 0.04 R wide with a lit core half as wide between polished flanks, an unlit black tip from 0.70 to 0.77 R and a black tail. It stops where the ticks begin, so it never hides the rev cue. Ours runs to 0.92 R, through them. It crosses a yellow ring, so ours is white with a dark edge ([TASK.md](TASK.md), item 1). (photos 01 and 02, measured; photo 12 for the white one)
- **The face gives the needle back.** The smoked face is gloss: a second needle, about a third as bright, lies about 0.04 R above the real one and parallel to it. A soft shadow alone leaves the needle printed on the face. Draw the sprite twice. (photo 01, measured)
- **The hub is a turned cap.** Its flat face is cut in rings and shows a fan of light: the brightest sector is 14 times the darkest, and the fan stays put while the needle turns. `mat::brushed` on a dome cannot make it. (photo 01, measured)
- **The counter overhangs its foot.** The pillar is 0.65 of the counter's diameter at the top and 0.73 at the bottom, so black shows left and right of the dial. On board v10.4 it is 1.06: a card behind a clock. (photo 01, measured)
- **A coloured ring carries small figures.** The ring is 0.13 R wide on photo 01 and about 0.16 R on TJX's yellow one; the numerals are 0.09 R high, with nothing between them. Board v10.4 has 0.22 R, 0.15 R and ten dots, because black on dim mustard needs bigger figures. On one constant yellow the car's ring width and numerals are enough: take them ([TASK.md](TASK.md), item 1). (photos 01 and 12, measured)

You send it back when:

- an edge of the counter is more than 0.015 R from its value in the plan and has no D line;
- a lit tick is hidden by the needle at any revs;
- a dark card shows beside the counter at the height of the hub;
- the bezel has a bright line on its inner edge or turning rings on its face;
- the fan on the hub turns with the needle, or its brightest sector is under 5 times its darkest.

## Settled decisions

- **Which car:** TJX asked on 2026-12-15 for the newest GT3 RS with a Manthey kit. The research found that this is the 992.1 car: no 992.2 GT3 RS had been shown, and the kit changes nothing in the cockpit. orch-supercar confirmed it on 2026-12-22: the 992.2 versions are not part of this dash.
- **Dropped:** the spaceflight idea of the catalog brief (ball, cage, transfer plot, docking lights) and the three 992.2 versions of board v9.
- **Counter:** 0 to 10 with 5 at 12 o'clock, 24 degrees per 1,000 rpm, black numerals, white needle with a dark edge.
- **The ring is one constant yellow** all the way round, at most 0.50, as the real one is yellow all the time ([TASK.md](TASK.md), item 1). It no longer lights with the revs: the needle alone reads them. This replaces the decision of 2026-12-15, mustard `#8C7A17` at rest and RS yellow `#F2D31B` up to the needle; `#F2D31B` itself reads 0.66, so it has to come down.
- **Window in the counter:** a straight top edge, the speed at 60 px over its unit, the gear at 96 px on the right as the hero.
- **"GT3 RS"** stands in upright Titillium Web Black, because Porsche's own lettering is not free to ship.
- **Left screen:** round speedometer in mph, on the car's own mph scale; km/h follows the driver's unit setting (Lead · Design, 2026-12-22; board v10.4 still shows km/h). A short yellow pointer; inside it the car from above with four tyre temperatures; fuel below. The game sends no aero setting, so the real aerodynamics page cannot be shown.
- **Right screen:** the G-force page, then total g and lap time.
- **Plate terms** (Lead · Design, 2026-12-16 11:30): the side screens read as angled glass, a black field with one soft reflection and a graded chamfer, not flat navy cards. The counter's bezel reads as machined metal; blasted satin anthracite meets that term ([TASK.md](TASK.md), item 3).
- The other differences from the car are lines D11 to D23 in the branch's `RESEARCH.md` 12.1. The edges measured on 2026-12-22 are not among them yet (TASK.md, item 1).

## TJX's words on this dash

- 2026-11-28: "the gt3 rs inspired would look dope with an out of this world design"
- 2026-12-09: "Amazing gt3 RS I'm looking forward to a lot"
- 2026-12-10, on the board before: "it looks kind of basic", "I was kind of expecting a more modern GT3 RS, like 2023."
- 2026-12-15, with photos of the yellow ring: "gt3 i want this", "thats not this gt3 rs though", "i want all"
- 2026-12-15, the last word on the car: "do research on the most modern 2026 gt3 rs porsche the insanely fast one, the one you can get with a mantai kit thats the dash i want"
- 2026-12-01, on PorscheAnalog, the dash this one must not repeat: "amater hour"

## The rev limiter

The counter's own yellow tick track. There are no bars beside the counter (Lead · Design). Red starts at the car's live limiter, never at a printed 9.

| State | What shows |
|---|---|
| Rest | dim ticks, dim red from the shift point to the end |
| Build-up | ticks light yellow behind the needle from 75% of the shift point, grow long from 85%, turn amber from 93%; the red sector wakes at 93% |
| Shift | the lit ticks go white-hot, the sector from shift to limiter is red with a light core, the gear turns bright yellow with a bar under it; all steady |
| Limiter | only that sector flashes at 10 Hz: thick white-hot ticks, then red-dark; box 40 x 24 px |

## What must be recognisable

One round analogue counter, higher and larger than the screens; the yellow ring with black numerals; white batons and fine yellow ticks outside it; GT3 RS above the hub; the black window with speed and gear below it; two dark screens that turn towards the driver.

## Never

- PorscheAnalog's five round tubes, glossy plastic rims or flat grey faces.
- Space parts, or shift bars beside the counter.
- Flat navy cards as screens.
- A km/h scale with mph written on it.
- The old v8 plates: 21 of them lie uncommitted in the chat's worktree. Do not commit or draw them.
- An aero, DRS or downforce setting: the game sends none.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\gt3_rs_apogee\research\references\`: 01 (straight on) is the master for proportions, 02 for materials, 12 is TJX's yellow ring, `SOURCES.md` lists the rest. TJX's close-up of 2026-12-15 came in chat only and is not on disk |
| Board in force (v10.4, nine states) | `D:\FH6\dashes\gt3_rs_apogee\boards\v10_4\`, drawn by `D:\FH6\dashes\gt3_rs_apogee\boards\v10\gen_v10_4.mjs` |
| Verdicts on it; rulings of 2026-12-22 | `D:\FH6\dashes\gt3_rs_apogee\review\R0_v10_4\R0.md`; `D:\FH6\dashes\gt3_rs_apogee\boards\v10_4_review_orch-reviewers\FINDINGS.md`; `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Old plates, for comparison only | `D:\FH6\dashes\gt3_rs_apogee\masters\plates\v8_before\` |
| Posts and mailbox | `D:\FH6\dashes\gt3_rs_apogee\POSTS.md`; `D:\FH6\orchestrators\mail\Gt3RsApogee.md` |
| Recipe | `tools/asset-forge/src/recipes/gt3_rs_apogee.rs` on the branch |

## Done means

The shared Done rule, and: the counter laid over photo 01 with each edge in place or on a D line; the counter beside photo 02 at 1:1 with no part that reads flatter; the ring's yellow judged beside photo 12; the screens read as glass at an angle; the seven code items of board v10.4 closed.
