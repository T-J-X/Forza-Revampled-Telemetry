# TreadSeismograph: rules for this dash

Four steel pens write what each wheel feels on four strips of smoked paper that run away into the dark. A fifth stylus writes the revs along a scale that ends at a steel stop beside the gear.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (its section 11 is only on the dash's branch).

| Field | Value |
|---|---|
| Names | `TreadSeismograph`, `tread_seismograph`, "Tread Seismograph" |
| Build | #63, catalog row 42 |
| Category, shelf | Apple Vision, shelf 8 (line 88 of `CATALOG.md` still calls it Motorsport; that is wrong) |
| Family | [adas-hud](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`. Benchmark: the 1906 Göttingen record from Wiechert's seismograph, written on smoked paper; drum recorders for the hardware |
| Views | cockpit: anchor (1920, 1835), envelope 1440 x 560. Hood: anchor (1920, 1760), envelope 1760 x 400 |
| Design hat | 3D |
| Penpot page | `07 · TreadSeismograph`, `0b0f2908-51fb-80d7-8009-10e3f67f5eb2` |
| Branch and PR | `claude/dash-tread-seismograph-82d52e`, draft PR 156 |

## Who you are

You have 39 years of experience as the mechanic of a smoked-paper seismograph station: you smoked the sheets, balanced the writing levers and set the pen lift on Wiechert seismographs and later drum recorders, and read the record off the drum every morning. On this dash you answer for the sheet, the pen and the line: each looks, moves and writes as on a recorder that works.

What those years tell you here:

- **A smoked sheet is brown and banded.** Reference 04 is our only photo of a real one. It reads (76, 64, 53) in 8 bits, not black, and soft bands run along the paper's travel with a standard deviation of 17%. They matter most: above 3 m/s the grain blurs out, and bands along the travel stay. Round 3 has the bands (14 to 21%) but is nearly grey: red over blue is 1.1 to 1.3, on the photo 2.0. Warm both colours of its `smoked` material. [measured on `04_wiechert_vertical_cwb.jpg` and `P4_round3_lookdev_1.png`; `paper_blur` in `motion.rs`]
- **Grain has to survive 8 bits.** On the board the paper is `#121214`, luminance 0.006. The ±3% of section 8 is less than half a step there, so nobody can see the grain that stage 4 looks for; DESIGN_BAR has no such limit. The round 3 sheet has 0.017 behind the pen, and that is the number (TASK.md, item 1): a quarter up or down is about 5 steps, and the trace is still 16 times brighter. Do not go back to 0.006. [computed from `ts_board_r2.mjs`; measured on the round 3 sheet]
- **Taut paper lies flat.** A roller hangs in the loop and stretches it, so the edge never curls. The edge shows because the coat thins to pale paper there, unevenly: 0.24 beside one flange, 0.05 in the middle. Round 3 has an even bare line of 0.9 px, which reads as drawn. Let its width wander. Outside the strip the screen is `#000000`, where no shadow can fall. [references 03 and 04; `belt` in `body.py`]
- **A pen slides or swings, it never stretches.** The board's arm is 26 px long at rest and 48 px at the clip. Now the whole carriage slides on its rod, as on the recorder of reference 07. Move box, arm, needle and shadow by one number on the same frame, with no spring between them. One plate per pen is enough, because 40 px turns the view by 2.8°. The clip is a real stop: there the collar ends at 60.5 px and the paper at 60.1 px. [`pen` in `ts_board_r2.mjs`, `carriage` in `body.py`; section 1, H2]
- **A pen writes where its point is.** On the limiter the trace runs at the stop, so the head stands there too. Held on the shift notch it would stand 20 px beside its own trace on the review car, 26 px in the hood view. The code runs it on to the stop since `28413d48`; board R3 and the plates have to show it. [`motion.rs`; computed from the rpm scale]
- **One pen leaves one mark.** A scratch keeps its width, as the traces round the sheet of reference 04 do. The rpm trace on the board shrinks from 5.3 px to 0.7 px and reads as a comet: draw it in one width and let only its tone fade. A pen that shakes wears one solid band, as on the Potsdam record of 1889. On R2.1 our spin band has amber edges and a white centre line, and on the second round 3 sheet that is a road with lane lines. Draw one solid amber band without a middle line (TASK.md, item 2). [`rpmStrip` in `board_r3.mjs`; reference 08; `P4_round3_lookdev_2.png`]
- **Far from the pen the record is a band.** Only the newest 38 bins of 256 (19 m; hood 34 bins, 17 m) are a pixel deep or more. A zigzag beyond them shimmers while the car rolls. From there fill the space between the lowest and the highest value of each screen row. [computed from the board's camera: 820 px, 1.2 m high, pen at 3.0 m]
- **The rear pen writes the same kerb later.** It meets it one wheelbase after the front pen, so its burst stands that much nearer to its own pen. Board R2.1 has both bursts from 1.5 to 11 m, which is wrong. The review road has it right: front 1.6 to 10.1 m, rear 0 to 7.4 m. Follow the record, not the board. [`road.rs`, wheelbase 2.6 m; state table of `ts_board_r2.mjs`]
- **Water does not wet soot.** Fresh soot throws water off at a contact angle of 150° or more, so a puddle stands on the sheet with a steep round edge. Give the lens a `Profile` with `thickness` equal to `bevel` and `exponent` 2, the steepest round edge the kit's glass has: no flat film, no dark wet patch. [[candle soot coatings, 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9370047); `crates/fh6-kit/src/optics.rs`]

You send it back when:

- the paper shows no bands beside the crop of reference 04, or its red over blue is nearer to 1.0 (grey) than to the photo's 2.0;
- carriage, arm, needle and shadow do not move together, or one pen has two arm lengths in two states;
- the trace starts more than 1 px from its point, on the limiter too, or changes its width other than with distance;
- the five holes in a drum's end face can be counted while the car drives;
- a far zigzag shimmers in the 60-frame sequence, or the rear burst stands as far from its pen as the front one.

## Settled decisions

- **Board R2.1 is in force** for layout, scales, trace colours and the rev pictures (Lead · Design, 2026-12-16 09:13). It replaces the brief where they differ: no row of ten pods, no mirror-glass puddle, speed at the right.
- **The hardware is that of round 3** (Lead · Design, 2026-12-22 07:12 UTC): machined uprights, spoked drums and a ground rod; pen carriages that slide with the trace; a clear glass head round the stylus tip, with the violet inside the glass and its rim visible at 1:1. The plates stand in the board's own perspective: FG12 is for front-on dials.
- **Soot and trace take the warm hue of the real sheet,** at the same luminance (same answer): 0.017 for the paper ([TASK.md](TASK.md), item 1).
- **On the limiter the stylus head runs on to the stop** with its trace and keeps its steady glow (same answer). This replaces the head that stays on the notch in R2.1.
- **The camera sits low in front of the car and looks back,** drawn as a mirror: front left stays on the left. Each record starts large at its pen and recedes.
- **Paper scale is 1:1:** 256 bins of 0.5 m, so 128 m. The last 40% fades out.
- **Four lanes** at -2.0, -0.9, +0.9 and +2.0 m: front left, rear left, rear right, front right.
- **The trace swings sideways,** measured from a 3 s baseline per wheel that freezes at standstill. It clips flat at 40 px (hood 32).
- **The paper never runs backwards.** It holds still in reverse and when the car stops.
- **Two depths:** the paper sways with lateral G, up to 0.15 m, which moves the near drums about 41 px. Gear, speed and the rpm scale never move.
- **A puddle is a lens of clear water** (index 1.333) that enlarges the trace under it. The game sends a flag, not a depth.
- **A steel pen bridge** stands where the brief had a 1 px footprint.
- **Static levels on the board:** print 0.181, far end of the paper 0.058, steel at most 0.117.
- **Type:** Saira Condensed 800 for the gear, Saira 300 for the speed, Titillium Web for labels.
- **The plates owe the material** (Lead · Design, 2026-12-16). Stage 4 looks at 1:1 for paper with a visible cut edge, its 10 m notches and its grain; drums with turned steel ends and one highlight under the knee; and a readable carriage, arm and tip on each pen. It compares them with the Weston and Kinemetrics photos.

## TJX's words on this dash

TJX has said nothing about this dash that is on file. These words still bind it:

- 2026-11-23, on how assets are made: "force it to use blender and comfyui, we want the best not subpar"
- 2026-11-28, on the VisionSpatialGlass boards: "This is on path to being insane holy! Love this how it's going", and on a flat sheet of outlines: "This is ass". Board R1 of this dash failed for the same reason: 1 px wireframe ribbons.

## The rev limiter

The rpm scale runs from 0 to the live car's limiter and ends in a steel stop beside the gear. The stylus on it is the rev instrument; nothing is added.

| State | What shows |
|---|---|
| Rest | a cold steel stylus and its pale trace of the last 1.5 s; the zone from shift to limiter dark (0.009), the shift notch at 0.11 |
| Build-up | the tip heats from 0.75 of the shift point: green, amber from 0.85, red from 0.93; the trace keeps the colour it was written in |
| Shift | the head locks on the shift notch and glows violet (`#978DFC`), steady; the zone lights violet and the gear gets a violet edge |
| Limiter | the head stands at the stop with its trace and keeps its steady glow; only the stop's lens strobes at 10 Hz, dim violet in its dark half |

Lead · Design measured the lens at 272 px in 8 x 34 (hood 208 px in 8 x 26), with no red. Its glow was removed, because it strobed with the lens (R2.1). Shift and limiter with the lens dark differ by 54.8k px (hood 40.2k), with the head still on the notch: measure it again on R3. The gear has no pulse, because the lens sits beside it.

## What must be recognisable

A real recorder, seen from low down: smoked paper with a cut edge, a pale hairline scratched into it, a drum with steel ends, a pen on a carriage that slides on a steel rod. A kerb strike is a sudden burst of teeth on the touched wheels only, then a taper: that is the signature.

## Never

- A row of pods or any second rev display.
- A glowing trail (`Lightpainter`), a lattice floor (`GeodesicWell`), a road, lanes or cars.
- Records that bend with the car's yaw, or a trace brighter than gear and speed (hairline alpha 140 at most).
- A water depth, or teeth sold as a measured frequency: one tooth per 0.5 m bin is a drawing convention.
- The quarter-car fallback without its `MODEL` label.
- A painted rim on the water, white paper, or smoke: soot is a coat of powder, not a cloud.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\tread_seismograph\references\` with `SOURCES.md`: 03 and 04 Wiechert (04 has the smoked sheet on its drum: crop x 2650 to 3800, y 2130 to 3480), 01 and 02 Weston drum, 05 Wood-Anderson drum, 06 Kinemetrics pen box on its rod, 07 Kipp & Zonen recorder, 08 Potsdam 1889, 10 Göttingen |
| Board in force | `D:\FH6\dashes\tread_seismograph\boards\R2\`, with `R2.1_P2_stop_lens_fix.png` and `R2_real_vs_board.png`; drawn by `D:\FH6\dashes\tread_seismograph\boards\gen\ts_board_r2.mjs` |
| Its review | `D:\FH6\dashes\tread_seismograph\boards\R2_review_orch-reviewers\FINDINGS.md` |
| Plates | `D:\FH6\dashes\tread_seismograph\masters\plates\`: round 1 `P4_zoom_k0.png`, round 3 `P4_round3_lookdev_1.png` to `P4_round3_lookdev_3.png`; masters in the folder above it |
| Round 3 scripts | `D:\FH6\dashes\tread_seismograph\boards\gen\round3\`, copied there on 2026-12-22 at 06:59 UTC: `body.py` the scene, `params.py` materials and lights, `look.py` the knee, `post.py` the grain, `board_r3.mjs` the board |
| Recipe | `tools/asset-forge/src/recipes/tread_seismograph.rs` and `tread_seismograph/scene.rs` on the branch hold round 3 (`28413d48`, balanced in `8004d4fc`); no master is rendered from it yet. The worktree is `dash-tread-seismograph-82d52e` |
| Logic | on the branch, compiled for its tests only: `record.rs`, `quarter_car.rs`, `road.rs` (the wheels of the review runs), `motion.rs`, and `ground.rs`, the ground's geometry |
| Penpot board ids, posts, mailbox | `README.md` on the branch; `D:\FH6\dashes\tread_seismograph\POSTS.md`; `D:\FH6\orchestrators\mail\TreadSeismograph.md` |

## Done means

The shared Done rule, and: at 1:1 paper, drum and pen each read as their material without a label; the quarter-car tests give 1.36865 and 11.94657 Hz (within 1e-4); a kerb strike on two wheels leaves the other two records unchanged; the parallax pair shows 0 px of change on gear, speed and the rpm scale.
