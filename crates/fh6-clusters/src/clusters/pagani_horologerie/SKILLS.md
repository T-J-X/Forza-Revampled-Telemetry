# PaganiHorologerie: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). Sizes are px on our board, hub radius 29. A1 to F1 are the photos in `references\views_2026-12-22\`, E1 is reference 01.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Needle, porthole, compact board | `penpot` MCP on one writer, `automotive-hardware-parity`, `driver-glance-and-motion-audit` | Beside A2, C2 and E1 at one size, in mph. `visual-review glance` on the needles and the screen figures, over the light silver |
| Milling texture | `comfyui-hero-textures` | One macro for the crescent, 4096 px, seamless: `MILLING` in the recipe, seed 40221: sandblasted aluminium, a fine even grain without grooves, so it serves the upright lines; it varies their depth by 20% at most. The first one (seed 34216) carried the damage of the old seam repaint. The lines stay procedural, because SDXL cannot hold an exact pitch |
| Plate v8 and its sprites | `film-grade-hardware`, `blender-hero-assets` | One job in the light of TJX's film, built from `shape.rs` (every form at its measured size) and `sculpt.rs`. Look tests first with `asset-forge hero-scene`, each laid beside the film with `D:\FH6\orchestrators\reviewers\film-bar\beside_film.py` |
| Code | `rust-best-practices`, `instrument-motion` | What the gate and the panel's seats find |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Squint measure of the needles, `held_sequence` for the flash audit |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar after the hardware gate |

## Blender plan

Plate v8 has the forms of v7.13, which follow boards v4.0 to v4.4 and stand in `recipes/pagani_horologerie/shape.rs`, in the light of TJX's film: real metal colours, exposure -3 stops, no lift afterwards, highlights that roll off from 0.08 to a cap of 0.35. The master is 3 stops darker still, as room for the glints: without it they were cut off at white before the grade could roll them off, and 4,400 px piled up at one level. The hand and the wheel's bearing are nearly all edge, so theirs roll off from 0.05 under 0.24; the porthole's wheel is lit evenly all round and lifted 1.4 stops, so that it is lighter than the plate over it, as on C2 and C3. A new grade needs no card: `asset-forge build` takes finished masters from its cache. Three things make the light travel. The binnacle leans to the driver's eye as a very shallow dome (`seen`), because a flat face under a parallel camera mirrors one spot of the room. Its body falls off to the outline (`shouldered`). And no lamp but the key is strong: a small overhead sky, a rim strip, a lap light and a south strip from the left, a dim right wall. The looks stand in `renders\2026-12-22_look-v8*`; plate v7.13, which was lifted 9.6 times to R0's daylight levels, is kept in `masters\v7.13_2026-12-22\`. Turned faces are fine tool marks in a plain polished metal, because `mat::spun` turned its light a quarter off the real one until the library got `across` (2026-12-22). The marks are all alike and 0.18 px apart: wider ones, or ones that differ, beat against the render's pixels and show as rings (v7.9). Their steepness sets the fan: 0.40 keeps the silver inside the levels of A8 and A9, steeper marks pile its light up at the knee. The parts stand from the back to the front; the status column says what the plate has since v7.13. Put every still part in one `Scene` at its true height. Three light keys are blended by lateral G. Every key and every sprite: p95 0.20 at most, 0.35 at its brightest (`asset-forge gate`).

| Part | Material and finish | Light and edge | Status | Check at 1:1 |
|---|---|---|---|---|
| Crescent: side wall and face | `Part::extrude` in the colour of real aluminium; upright machined lines 6 px apart: satin ribs, almost flat and streaked by the macro, and between them thin cuts of 1.1 to 2.5 px, each with its own width, whose floor is the same metal left dull and dark by the cutter (A4, A5, A10) | edge rolled over 6 px, a visible side wall; the light runs across the lines and moves with the key | ribs crowned by 0.5 px read as bright lines on grey (v7.9); clean narrow cuts throw their light back out and vanish (v7.10); so the cut has its own dull finish | a thick plate, not a ribbed sheet; 2.3 to 3.5 times from its darkest to its lightest twentieth, falling off to the outline |
| Carbon brow, two screws | `mat::carbon` under a clear coat; both ends round over and drop down beside the screw (A1, A4) | one strip of light that fades before the ends | it stands 84 px out and shades the metal under it, ribs 3.1 px apart, a lacquered rim | the weave reads, darker than the face; no square end |
| Screen and window openings, crossbar | the recipe's `opening`: a 2 px polished chamfer at 40 to 43 degrees, a steep wall and a ledge in dark satin without brushed lines, a second 1 px chamfer on the screen, black wall; bar `mat::polished`, softer than the lips | shines on one side and in a corner, dark on the others (A4, A7) | as planned; the bar is round, 15 px high (A1, A7, D2) | the lip's brightest 10 degrees 7 times its darkest in every light (FG7); no even line all round, no dots along it at 3x |
| Button lobes, LIFTER and SOFT | turned caps: a face of 0.78, a dark groove, a broad rolled shoulder (A10); letters cut into a smooth satin pad on the collar's curve | light in the cut's far wall | as planned; the machined lines keep their full depth and stop at the pad (A5, A10), because a run-out ends in a bright dot | letters read, lobe round at 3x |
| Dial collar and lip | `Part::bezel` with `BezelSpec::ring`: light satin aluminium that falls away to the face, thin polished lip, dark only on the inner bevel down to the ring (A2, A3, B1) | lip, ledge and wall, bright toward the light | one slim lip with crisp edges between two satin slopes (A3) | the lip's brightest 10 degrees 7 times its darkest (FG7) |
| Chapter ring | `Part::lathe`, black `mat::spun` of roughness 0.42, in two bands: ticks outside, numerals inside, a fine step between them, just inside the ticks' r 142 (C2, E1) | fine even rings | two bands | both bands seen, no moiré |
| Silver centre | `Part::lathe`: a flat raised disc in the colour of silver, polished bevel, a step at r 82, screws at 3 and 9 o'clock. It is turned, not a mirror: on A8 the angle alone explains 85% of the light in its lower part. So the polished dome of v6.2, roughness 0.04, goes | a fan of light that turns with the key, no rings; out of the two sky lights | flat and turned, its marks 0.40 steep, smooth (roughness 0.28); any grain reads as leather at 2x | its median a step above the crescent's, a fan that moves with the key, no wedge at the porthole |
| Almond plate, one on each dial, cut blank | `Part::extrude`, 1 px proud, pointed ends, 93 x 17 px, 45 px over the centre, brushed along its length | its rim catches the key; a fine line runs round its edge | as planned | seen on both dials, no name on it |
| Screen without the outside frame | the screen's own lip and crossbar with a rolled edge of collar metal round them, 9 px wide (`screen_alone`) | a line of light along the roll, on the key's side | a small render of its own in the same light, 488 x 472 px | finished all round, no cut edge; the same screen as in the plate |
| Porthole wheel | the recipe's `toothed_rim`: 30 square-cut teeth, radius 32, with four spokes, spun steel over a `mat::matte` floor | `ring_rig`, even from all round, so the light stays still as it turns | as planned | count 30 teeth and 4 spokes; depth beside `07-gear-train-wheels.png` |
| Cap on the wheel's axis | `Part::dome`, `mat::polished`, radius 9; its own sprite, never turned. It stands about one wheel radius over the wheel (our reading of C2) | panes of light in the ball, its shadow on the wheel | as planned | a polished ball with a light you can name (FG9) |
| Porthole cover | `Part::extrude`, finely blasted, lighter than the print: outer radius 52, hole 37, its sides run down to two slotted screws (C2, D2) | a plain edge at the hole that catches the light on one side | as planned | a band 15 px wide, both screws seen |
| Needle fork and counterweight | two polished steel rails, 8 to 12 px apart at the hub, that close to the blade's width at r 110; behind the hub an open loop 25 px across and 29 px long (A8, C2, C3) | eight light renders, one every 45 degrees, so that the glint stays on the light's side | as planned | the silver shows between the rails |
| Hub | `Part::lathe`, a turned light metal, cooler and more satin than the silver round it (A8, A9), with a polished bevel; its own sprite, never turned | a fan toward the key | as planned | turned metal, no plastic |

The white end of the needle is lacquer with a ridge, and the kit draws it, because its light has to follow the turning hand: from r 101 to 148, 7.2 px wide on the sprite's baton of 8, 0.92 on the side that faces the key, 0.86 along the ridge, 0.42 on the other side. Together that is 0.68: over the print beside it, and under the 0.70 that RL18 allows a painted hand.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev and speed needles | rpm with its rate; speed | token `needle`, 0.070 s, ζ 0.75; what a hand shows stays between its last place and the data, so it never rings past it (`needles.rs`, DGM4). Feed-forward for rpm only, and none for 0.15 s after a gear change | fork sprite, live blade and live shadow on one angle | built |
| Rev needle on the limiter | the bouncing rpm, `limiter_held`, the throttle | stands still on the highest point while the limiter look holds and the throttle is over half, however deep the bounce; elsewhere at the top it holds a drop under 200 rpm for 0.1 s, then sinks at 400 rpm/s. A lift, a gear change and the end of the hold let go on their own frame, and the porthole wheel goes with it (`Rest`, `RevHand`; Lead · Design, 2026-12-22 20:12) | as above | built |
| Porthole wheels | the needle's angle x 28/30 (revs) and x 48/30 (speed). On the car the rev counter's wheel turns degree for degree against its hand (RESEARCH.md, "The start-up film"): x -1 | 30 teeth; teeth fade from 3 to 6 degrees a frame into a soft toothed ring, never a flat disc. The cap and the cover stand still | sprite, 6 copies over 2 pitches | built |
| Gear drum | gear | 0.080 s, critically damped, starts 0.35 of a place out; readable on its first frame | kit | built |
| Speed figure over the crossbar | speed | `Hysteresis` 0.6 on the raw value; the new digit whole on its frame. The 0.25 s refresh would make it late. Right-aligned 14 px before its unit, a third of its height (0.38 on D2), so that the gap holds with three digits | `common`'s `SpeedReadout`, drawn with `Painter::number` | built |
| Other screen figures | packet values | refresh every 0.25 s, whole digits; a figure waits until its value has moved by its band: 1% for torque and power, 0.6 °C, 0.02 g | kit | built |
| Boost and fuel bars | boost, fuel | `Smoothed` 0.10 s for boost; fuel raw, hidden at 0 and from 0.995 | kit | built |
| Face light: Real, Dim, Dark | the driver's setting | `common::face_light`; this dash is on its `supported` list. Real is the level of R0, Dark 0.195 or less with the print still on, Dim the square root of Real x Dark (`D:\FH6\orchestrators\mail\coordinator.md`, 07:16) | the print alone: plate v8 lies under the night level as rendered (p95 0.182, highlights 0.342), so the metal is the same in all three | built |
| Light on the metal | lateral G | keys at -135, -160 and -110 degrees | three plates blended | built |
| Start-up | the first race start the dash has seen | 600 degrees a second, the top speed of an X27 gauge motor (link in [AGENTS.md](AGENTS.md)): 0.47 s up and 0.47 s back over 270 degrees, 0.94 s in all. The car takes 1.0 s each way (RESEARCH.md, "The start-up film") | sprite | built, its pace to be changed |
| Chapter ring, lines round the gear, hub lamp | the four rev stages | steady; the tip follows the driver's limiter style (10 Hz strobe, breath, steady) | kit | built, on `limiter_held` |

## From the board to the code

The board is an SVG, so its opacities mix encoded values; the kit mixes light. The same number in both looks right for solid parts only, and makes glows and quiet print two to eight times too bright (found on the first test render, 2026-12-22).

- Colour on black: a board opacity `a` is about `a^2.2` of light. 0.62 becomes 0.35, 0.5 becomes 0.22, 0.18 becomes 0.05 on the dark ring.
- Black ink and shadows go the other way: 0.55 becomes 0.79, 0.75 becomes 0.94.
- `the_lights_give_the_boards_picture` (`draw.rs`) holds every level to the board's picture within 10%. Change a level on the board first, then the constant and its line in that test.

## Reuse

- `common::HeroGear` is left out on purpose, because the gear rolls on a drum; the reasons are in [RESEARCH.md](RESEARCH.md).
- `assets/clusters/pagani_horologerie/prebuild/`: black anodised aluminium and the polished-steel matcap. The two guilloché maps stay unused.
- BugattiTourbillon is to take this dash's even wheel light (`ring_rig`) and tooth blur (`porthole.rs`): change them with that in mind.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters pagani_horologerie
cargo test -p asset-forge pagani_horologerie
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie
cargo run --release -p preview-export -- --cluster PaganiHorologerie --out D:\FH6\dashes\pagani_horologerie\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\PaganiHorologerie\held_sequence --frames 45-71
```

## Gaps

- No tool times a dimmed frame, so the dimmed GPU cost stays NOT ASSESSED (gate round 2, item 7).
- Not in the golden packets: fuel, tyre temperature and the handbrake. They need a check in the real game. After it the two dark windows could carry a handbrake and a low-fuel lamp, as on C4.
- No source for the typeface, nor for the speedometer's wheel (the start-up film shows the rev counter's).
- `visual-review unwrap` takes a true circle only. A photo taken from the side has to be rectified first, by hand.
