# T50Floodlit: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v5 (final since 2026-12-22, patch 42) | `automotive-hardware-parity`, `fh6-hmi-design-rules`, `penpot` MCP on one writer | Any later change is a new patch beside `boards\v5\patch42.py`, with a folder of its own; `runall.sh` there renders every state and runs every check, then it goes to Penpot page 07; `MEASURED.md` holds each part's place and size |
| Suede | `comfyui-hero-textures` | Seamless, 4096 px, nap one way, local lane, seeds recorded. One master serves two places, black and the car's blue: it is neutral grey and the material colours it. Passed on 2026-12-22 (seed 50141); not for a face higher than 380 px |
| Plate | `film-grade-hardware`, `blender-hero-assets` | The table below. Plate v3.7 is one of that skill's two "ours" examples of what still reads flat |
| Motion | `instrument-motion`, `rust-best-practices` | `motion.rs` has the needle, the lamps and the limiter, with tests; the drawing uses it since `ce1d62ad` |
| Code | `rust-skills`, `optical-oled-physics-audit` | The lamp layers with `BlendMode::Add`; the logo zone; the compact box |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | A held limiter, the static map with the new plate, the live bench |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

The recipe (`tools/asset-forge/src/recipes/t50_floodlit.rs` and its folder) holds every size and value; this table says what each part has to look like and where that came from. Each metal keeps its real colour, the scene is exposed 1.6 stops down, and all parts stand at their true heights. Two kinds of pictures come out of it:

- **The housing** (`housing_k0` to `_k2`, rows 1 to 7): one scene under three keys, at rest and with the lights turned 25 degrees either way for lateral G. Its light is no studio rig. Look test 7 rendered eleven lights one by one, and their powers were solved so that the pod's rim is as bright as on photo 08 all the way round. The frame's roughness, colour and curved section were solved with them. For a new view do the same with `mix7.py`, `tilt7.py` and `fit7.py` in `D:\FH6\dashes\t50_floodlit\look\`; `raster.mjs` and `shade8.py` show a shape without the graphics card.
- **The dial as light** (`face`, `wall`, `cap`, `block`; rows 8, 10, 12 and 14): grey pictures of one white lamp with every other light off. The cap and the blocks also have a little of the cockpit's own light, or their metal turns into black holes: the cap a picture of its own under the housing's three keys (`cap_day.png`), the blocks a steel colour. The wall alone is computed (`grade.rs`): on the car it is lit almost evenly, and a rendered cone read as a neon ring. The dash multiplies each with a lamp's live colour and level and adds it. While all six lamps shine in one colour, which is always but for the build-up to the shift, one picture of all six (`*_all.png`) does it instead of six passes. The face's six cells already hold each streak's strength, so nothing weights them again. Their green follows the strength of the light, as on photo 01, and stands at full light's share (0.65 of the blue): the dash draws it 0.65 / 0.42 times the lamp's own green.

Rows run from the back to the front. All of them are in the recipe; the picks and their numbers are in `look\DECISIONS4.md`.

| Part | Shape and finish | Light and edge | Check at 1:1 |
|---|---|---|---|
| 1 Hood underside, vents | black suede that lies back under the leather; the vent's surround and the bar over the screen are one pressed, blasted panel; three thin vanes that end 6 px above the bar, shaded by the hood: dark at the top, brightest two thirds of the way down (`grade::shade_vanes`) | in the leather's shadow; the panel is dark over the opening (.011) and lit under it (.096 falling to .032) | the opening has a depth; the nap shows no blotch and does not repeat |
| 2 Strip under the screens | the car's blue suede of hue 210, folded by 72 degrees at a double seam (photo 02), in a scene of its own at four times its size on screen, because the thread is 1.5 px thick (`strip.rs`); two rows of thin, slanted stitches of two twisted plies, no two alike | above the seam it looks up into the light (.036 to .048), below it down (.005 to .007, seven times darker); both fall by a quarter from the column outwards (photo 08), and the bar shades the upper edge. The windows, the doors, the sky and the floor are rendered apart; how far each reaches round the fold (photo 02), the thread's light and half of the nap's relief are set afterwards, without the card | the thread stands off by 2.7 times above and 2.7 times below; no broad diagonal streaks, no dark dots at the needle holes |
| 3 Screens | black, with a thin chamfer | no reflection over live data | black at rest |
| 4 Brows | smooth navy leather of hue 210 (`grade::navy`), about 45 px thick, rolled; 84 hair-fine folds round the bend that thin out along the straight (photo 02), on each side its own. At the pod it ends in a blunt point, sewn to a shoulder of the same hide drawn tight, which runs on behind the rim (photo 08) | one soft broad highlight along the crest; the shoulder shines at about .16 and falls into the dark below | the folds are fine and close, not scratched; no gap between leather and rim |
| 5 Rail and struts | the same blasted metal with a fine grain (0.05 of its light, `grade::blast`); the strut is rounder than the bar and runs into the rail in a round corner | a lit edge towards the screen (.225), dark after 26 px (.020) | the falloff across the strut |
| 6 Switches | three black knobs a side with straight flutes and a matt dark face that stays under 0.03 on every key on a blasted plate with a bright lip | a glint per flute; a thin white-lit ring at each base | flutes can be counted at 3x |
| 7 Tube and rim | dark blasted tube; the rim from the outside in, as on photo 08 at 6x: a fine machined edge, a blasted band with 160 notches, a dark crest that faces the driver, a polished roll; a smooth key at 12 o'clock; the inner wall nearly black | `grade::gleam` lays the car's light across its section, measured on photo 08 unrolled: at half past nine a warm line on the lip and the roll; towards twelve it crosses to the notched band, which shows the cool sky up to half past one; at half past four one thin line on the lip; dark metal (.013) between. .34 at most; the brightest 10 degrees have 17 times the light of the darkest. At twelve the lines run on up to the key block and the lamp's box, and the roll passes between the two (`at_twelve`). The notches and the grain stay the render's, and the gleam swings with lateral G | notches square, even and dark inside; lip, roll, band and edge each at a level of their own, never one even grey; no light line on the glass edge |
| 8 Lit wall | a cone 23 px wide all round, `grade::wall`: computed after photo 01, not rendered | the foot has 0.45 of the lip; round the ring the darkest place has 0.4 of the light of the brightest; a grain of 0.045 lies still over the light (`wall_grain.png`). On the lip a crisp line of 2 px, a dark gap of 2 px and a thinner line, and beside the lamps a pale band under it: all drawn live (`LINES` and `GLEAM` in `plates.rs`), since a turned picture breaks thin lines into dots | beside photo 01 unrolled: foot .2 to .3, lip about .5, line .5 to .8, second line .25 to .35 (blue, linear) |
| 9 Redline step | a low step 8 px deep on the wall behind the rail (206.4 to 214.4), its outer edge parallel to the rail over the whole range, both ends with a chamfer of 3 px; kit, `step` in `dial.rs` | one red without dark side faces, printed at 0.194, brighter on the limiter; its ends follow the car's shift point and limiter | no peak and no black box; 3.6:1 at the glance |
| 10 Dial face | turned, circular cuts of 0.35 to 0.7 px, shine across the cuts, neutral metal | one straight streak to each lamp and one opposite, each at the strength of photo 01 (.03 to .33) | unrolled: streaks in pairs, 2 to 4 degrees wide |
| 11 Rail, figures | matt white print, two thin rings, rungs each 100 rpm in the first two and last two thousands; Michroma with an open 4 (`open_four` in `scale.rs`); kit | the face runs on through the figures: no shade behind them (photo 01); one level all round, no halo: 0.62, at Dim 0.35, at Dark 0.195 | the 4 beside photo 01 |
| 12 Thousand blocks | steel bars from the wall across the rail | top a dark blue steel (0.03); the inner end is a short dark facet, 4 px deep, that leans to the dial, and a thin bright edge parts it from the top (`RIDGE`; on photo 01, 138 degrees: top .05, facet .09, edge .15 to .35). Light the whole inner half and the block glows like a tube; each upright edge mirrors the lit wall 27 degrees to its own side, so an edge between two lamps still shows a line of light, and a thin glint runs along it (`GLINT`); on both sides a soft shade on the wall, widest at its foot (`BESIDE`) | they stand up from the face; none goes dark |
| 13 Tyre lamp | a domed red glass in a dark turned seat, where the car keeps its oil lamp | a glint when off, red-orange when lit | a dome, not a disc |
| 14 Needle, gear cap | a white blade, sides parallel, tip at 179 px; the red tip as long as it is wide, round at its end, with a shine (photos 01 and 08); cap a grooved disc in a satin edge 6 px wide, which leans so that the driver sees the hidden lamp in it | both flanks glow white (0.93), the one away from the lamps at most 0.15 of the way to their colour; between them a groove in that colour, a quarter of the width and three eighths in from the trailing edge (photo 01). A narrower groove breaks into beads on a slanted needle; a soft shadow right under it, down and to the right (photo 08), before the lamps' own two; the cap's side lit, its top dark (0.02) with a turned sheen | straight edges at 3x; same look at four angles |

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Needle | rpm with its rate | token `needle` (0.070 s, ζ 0.75) through `Spring::update_tracking`, with the three rules of `instrument-motion` section 3 on every frame: it rests on the limiter, drops the feed-forward for 0.15 s after a gear change, and never passes the data. A fourth of our own: while the revs turn round with every new value, its goal is the middle of the last two (`Steady`), so an engine held at one speed does not make it tremble | one sprite, `Painter::rotate_about` | built (`motion.rs`, `Needle`) |
| Two shadows | the needle's angle | place: lamp + (point - lamp) x H / (H - h), H 50 and h 8; depth: that lamp's share of the light there, E = w H / (H² + d²)^1.5, at least 0.35 | three nested blades with a gradient along them, clipped to the face | built (`needle_shadow` in `hardware.rs`) |
| Lamps | rpm against `shift_rpm` | from cool to amber from the top down, starting at 0, 0.12, 0.28, 0.34, 0.60 and 0.72 of the ramp, each over 0.28; level 0.62 at rest and through the whole build-up, 1.45 at the shift, 0.80 on the limiter; at the shift amber pales to gold (`Lamps::gold`) and the wall is 1.12 times brighter; the whole dial is exposed a little lower the more light there is (`exposure` in `motion.rs`), and the ground between the rays stays black. No spring: light has no inertia | the six lamp layers, tinted live | built (`motion.rs`, `Flood`; drawn by `plates.rs`) |
| Streaks | nothing | lamps and driver do not move, so G never swings them | lamp layers | built (`face.png`, one cell a lamp) |
| Gear ring | the same ramp, then `limiter_held` | closes clockwise from 12, shut from the shift point on: gold there and 6 px wide; on the limiter red and 8 px wide, because red has less light and the ring has to stand at 3:1 or more beside the dial at the glance (RL20). It grows inward, up to the cap: TYRE TEMP stands 2 px outside it | kit | built (`RING` in `dial.rs`) |
| Strobe | `on_limiter` only | 10 Hz, lit first, `Strobe::LIMITER`; the window at 12 o'clock, 34 x 9 px at radius 242 to 251, dark until the limiter; 36 x 10 px with its glow | kit | built: the one window, lit in top gear too |
| Red zone | shift point and limiter | moves only when `Signals` gives a new shift point; steady, brighter while `limiter_held` | kit, untinted: the rail's red cells and the step behind them | built (`dial.rs`) |
| Print level | the Face light setting | 0.62, 0.35 or 0.195, constant: it follows neither the revs nor the floodlight | kit | built with `common::face_light`; Dim and Dark looked at on 2026-12-22 |
| Gear | gear | Saira 700 at its normal width, cap height 106, gear 10 at 92 (TJX, 2026-12-22 21:39: "Way better font"; Lead · Design's list `FACES.md`, 2026-12-23): at least 10 px of air to the cap's edge, 6 px for the 10. A new gear stands whole and in its place on its first frame (`HeroGear::snap`), and the light round it falls back on the same frame | text | built |
| Speed | speed | hysteresis 0.6; Jost 600, cap height 42, as one number (`set_figures`: 0.10 em of air between the ink of two digits), so that 118 never reads as 1 1 8. It stands over its unit as a whole, with its leading zeros dim, as on the car's screen, and moves only when another digit than the last changes, by 10 px at most. Power, G and the tyres' figures change in every place at once and keep their fixed cells | text | built |
| G dot | lateral and longitudinal G | straight from `Signals`, which already smooths it: no filter of its own | kit | built |
| G figure | the size of that force | steps of 0.8 tenths, and each value stays for 0.2 s (`Paced`): when the limiter cuts in, the force falls through six values in a tenth of a second | text | built |
| Numerals | the driver's display font (`take_faces`) | the gear, every live figure and the scale's figures change face together; a wide face is set smaller so that it keeps its place, and a figure of the scale stands by its measured box. The printed words keep the car's lettering | text | built |
| Captions | nothing | Jost 800 at the board's own sizes. Never thicken a word with the kit's `weight`: M and A grow spikes and the gaps close | text | built |
| Power and peak | `power_watts` | steps of 3; the peak of a pull holds until the next one (throttle 0.9 or more) | kit | built |
| Tyres, fuel, oil lamp | packet values | cold under 50 C, hot over 100 C; dark when the game sends nothing | kit | built; the unit the game sends is not confirmed |
| Ground | the housing switch | with the housing the dash is a case of its own, on any scrim: black stands behind its slits (`BACKS` in `plates.rs`), so a car's dial that is only dimmed does not shine through (TJX, 2026-12-22). Without it the dial and the two screens stand on the binnacle row's pane of black glass | kit | built |
| Light on the housing | lateral G | `VirtualLight` cross-fades the three studio renders, on rows 1 to 7 only | sprites | built (`housing_k0` to `_k2`; the dial keeps still) |
| Start-up | the first race start | none: no needle sweep is on record for the car (RESEARCH.md section 3); snap when `dt` is 0.09 s or more | nothing | built (`RESUME_DT`) |

The needle's blade is one picture. Its flanks, its groove, the shade of the gear cap on its root and the red tip are drawn live over it, because the lamps change their colour and light the two flanks differently at every angle (`flank_light` in `hardware.rs`); `porsche_analog/hardware.rs` cross-fades eight renders for the same.

## Reuse

- In use: `common::hero_gear::HeroGear`, `common::face_light`, `common::bezel::on_screen`, `common::gball::felt_force`, `common::race::{draw_fixed, abs_condition}` and `fh6_kit::logo`. `common::VirtualLight` for the housing's light. The G ring is the car's climate ring, so the dash draws it itself. `common::needle_dial` cannot start its scale at 4:40, so the dash draws its own.
- `hero::gate` and `hero::ship` in the recipe: knee 0.20, ceiling 0.34, dither, and the gate that refuses a picture over the caps. After a build put the four shared ledgers back (`git checkout -- assets/ASSETS.md assets/assets.json assets/contact-sheet.html assets/forge.lock.json`).
- The recipe runs from its cached renders on the processor alone when only the finishing changed: `t50_rim.sh` in `look\draft_code\` points Blender at nothing, so a scene that is not cached fails instead of using the card without its place in line. It makes the housing from the masters that Asset check passed (`masters_passed_8c0429d7\`), so everything but the changed part stays the same to the byte.
- `porsche_analog/readout.rs`: the tests for a needle that rests on the limiter and lets go at once.
- The slate sunburst in `assets/classic/` has rays from the hub. The real grain is circular, so do not use it for this face.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters t50_floodlit
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit
cargo run --release -p preview-export -- --cluster T50Floodlit --out D:\FH6\dashes\t50_floodlit\renders\<date>_<label>
cargo run --release -p visual-review -- unwrap <lamp layer>.png --center <x,y> --radius <in,out> --ppd 4 --straight
cargo run --release -p visual-review -- flash <render folder>\T50Floodlit\sequence --frames 30-41
```

## Gaps

- The hero library has no rig of hidden rim lamps and no pass per lamp: the recipe builds both.
- The shared dial logo shrinks a wide wordmark to a few pixels in a square zone.
- The plain review states send no tyre temperature and no fuel, so the left pane is half empty in those stills; the race states (`race_<state>`) fill it.
