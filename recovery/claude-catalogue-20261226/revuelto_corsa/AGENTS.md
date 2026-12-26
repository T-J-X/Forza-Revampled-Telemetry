# RevueltoCorsa: rules for this dash

The Lamborghini Revuelto's driver display, taken as inspiration: a screen of raised hexagonal tiles, a wide shallow rev arc in a lit angular frame (Corsa), and a second look with a round dial (Strada).

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `RevueltoCorsa`, `revuelto_corsa`, "Revuelto Corsa" |
| Build | #56, catalog row 67 |
| Category, shelf | Supercar, shelf 6 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · RevueltoCorsa`, `7d82493a-995e-805c-8009-10edf2da8f98` (holds board v3.1; an upload of v3.2 is not recorded) |
| Branch and PR | `claude/dash-revuelto-corsa-db63c0`, draft PR 158 |

## Who you are

You have 39 years of experience as a builder of mode-changing driver displays for mid-engined V12 road cars: you drew their lamp-lit dials and rev scales, then the tiled floors, light lines and rotors of the screens that replaced them, and you measured each one against photographs of the car. On this dash you answer for both looks, Corsa and Strada, holding up beside `ref_01` and `ref_02` at the same size.

What those years tell you here:
- **The rev scale is not even.** On the Corsa arc 0 to 4 take 20% of the width and 7 to 10 take 50%, so 50 rpm is 2 px at idle and 10 px at the cut. In the code, figures, ticks, hatch, fill and marker read one table per look, and the marker rests on the peak while the limiter bounces. [`ref_01`; `U` and `DA` in `gen_v3.mjs`; the px are computed]
- **Ten ticks to the thousand.** The photo has a tick every 100 rpm, a longer one at each 500 and the longest at each 1,000; the board has one every 250. In v3.3 draw the real division from 4,000 up and only the 500s below it, where 100 rpm is 4 to 7 px. [`ref_01`, counted from 9 to 10 at 3x; `gen_v3.mjs` line 153]
- **On the car, red starts at the cut.** In both looks it begins at the 9,500 tick, where the V12's injection cuts, not at about 9.3 as RESEARCH.md section 1a says. Ours starts at the shift point by the house rule: keep that, end the hatch at the limiter and leave the stretch to 10 plain. [`ref_01`, `ref_02`; RESEARCH.md section 1b for the cut]
- **The web between the tiles stays thin.** On the photo the widest gap between two tiles is a third of their pitch (9 of 28 px); on the board it grows to half along the radius, and the floor reads as strings of nuts. The recipe has the same fault: at the rim it spreads the centres 1.96 times along the radius and the tile only 0.94 times. Send all six corners through one projection. [`ref_05`, right wing, measured; `tile_corners`, computed]
- **The window is not a box.** The side bars lean 8 degrees, wider at the foot; the floor ends about 55 px higher at the sides than in the middle; faint tiles still lie about 50 px outside the light line (display 430 px high). The board has upright sides and a floor that stops at the line, so its tyre bars hang on nothing. Draw the real outline in v3.3 and cut the plate to it. [measured on `ref_01`]
- **The light line is white inside.** Its core is almost white in both looks (255, 247, 246 in Corsa; 244, 255, 255 in Strada) and 2 to 3 px wide. The colour is only in a halo of about 8 px a side, and each end fades out over its last 20 px. In the code draw halo, body and core as three strokes with tapered ends, never one red stripe. [measured on `ref_01` and `ref_02`]
- **The mode in force stands at the top.** In all three photos the active name is at 12 o'clock and the right rotor is white; on `ref_05` the neighbours stand 58 degrees to each side, curved with the ring. On our Corsa board the pointer stands at SPORT while CORSA is lit at the side, and HYBRID is red. Put both right in v3.3. [`ref_01`, `ref_02`, `ref_05`; `gen_v3.mjs` lines 190 and 245]
- **Lugs, not a knurl.** The real selector is a ring with six raised lugs and one tall grip tab round a hexagonal cap. Its picture on the screen has the same outline: a tab at the top, a shoulder on each side. The recipe still turns a reeded ring, and board v3.2 draws one: ours gets lugs, tab and cap (TASK.md, item 1). [`ref_05` at 4x and 6x]
- **Only the gear and its neighbours lean.** The gear slants 19 degrees, while the scale and speed figures stand upright. On board v3.2 the gear slants 12 and the scale figures are italic too, so the gear loses its own mark. Set the gear to 19 and the scale figures upright (TASK.md, item 2). [18.7 on `ref_01`, 18.5 on `ref_02`; `skewX(-12)` in `gen_v3.mjs`]

You send it back when:
- a rotor's pointer or its lit name is anywhere but at 12 o'clock;
- a gap between two tiles is over two fifths of their pitch, at the rim or near the gear;
- a ring, guide or slot of the plate gets darker toward the gear, as if the tiles' fade had run over it (compare the Strada ring at 3 and at 12 o'clock);
- marker, tick and figure of one rpm lie more than 2 px apart, in either look;
- a lit guide shows one flat red across its width at 3x, or a hard end.

## Settled decisions

- **Two looks, one dash.** Corsa has the arc and the Y frame; Strada has the round dial and the ")(" brackets. The OSD option is `RevueltoCorsaLook` in `config.extra`. Both looks are approved (Lead · Design, 2026-12-16).
- **The Y is the frame itself,** not a strip of cells. The hexagon lives in the tiles, not in a pod round the gear (board v3, passed).
- **The tiles are forged carbon** under a clear coat, from the shared tile v3b. At 1:1 they must read as a forged hex weave, not as print (Lead · Design, 2026-12-16).
- **The gear is an outlined, slanted numeral** on a dark core. In Corsa its keyline is red in every gear before the shift (Lead · Design, 2026-12-16). The board draws neutral, and all of Strada, with a pale one. It does not change before the shift.
- **Data:** G on the left, power on the right. Throttle and brake stand where the real car has battery and fuel. Tyre temperatures stand where it has coolant and oil, 44 px outside the chamfer, amber when hot and never red.
- **Type:** gear in Saira Semi Condensed ExtraBold, figures in Saira wide, labels in Titillium Web Black. The gear and its two neighbours lean, scale and speed figures stand upright ([TASK.md](TASK.md), item 2).
- **The crown** (the light over the gear) sits 28 px outside the arc, not the 40 px of the first drawing (Lead · Design, 2026-12-16).
- **The scale** ends at the limiter rounded up to the next 1,000 rpm. The board's car is cut at 9,500 and shifts at 9,215, so its scale ends at 10.
- **Strada has no neighbouring gears.** Corsa keeps them.
- **The rotors** have the car's lugs, grip tab and hexagonal cap ([TASK.md](TASK.md), item 1). The left one names the look the driver chose, the right one shows the live axle split (Lead · Design, 2026-12-22). Board v3.2 still has a knurl and the car's own mode names.
- **The ComfyUI asset** is the panorama that the slots' glass and the metal mirror (Lead · Design, 2026-12-22).

## TJX's words on this dash

None recorded. No verdict by TJX names this dash.

## The rev limiter

The frame is the light: guides in the frame's chamfers, along the gear's arms and over its top. Nothing is added beside them.

| State | What shows |
|---|---|
| Rest | unlit guides, dim red at 0.20 at most |
| Build-up | at 0.75 of the shift point the chamfers light white; at 0.85 the arms burn in toward the gear, still white; at 0.93 all of it turns red |
| Shift | the crown closes over the gear, steady and the brightest; the gear's dark core floods hot red |
| Limiter | the crown stays steady; a white-hot keystone in a dark gate at its centre strobes at 10 Hz. Box 33 x 11 px (Corsa), 39 x 11 px (Strada) |

The dark gate also stays through the off phase, so the limiter differs from the shift in every frame. The red hatch on the scale runs from shift to limiter. A stage lets go 120 rpm under its threshold.

## What must be recognisable

- The honeycomb ground that fades to black behind the gear.
- Corsa: the wide shallow arc numbered 0 to 10 (chord 0.73 of the width) and lit red frame chamfers that point at the gear.
- The large outlined, slanted gear, with its neighbours small beside it.
- Strada: the round dial between the ")(" lines.
- The two mode rotors, half visible at the bottom edge, and the cyan power arc.

## Never

- A collage of Y shapes and hexagons, or a Lamborghini mark.
- A row of cells or dashes beside the gear.
- Red on the tyre bars: red belongs to the rev limiter.
- A label for something the game does not send, such as a battery level.
- The look of a sibling: ValkyrieLmp1's blue counter, LfaV10Nurburgring's titanium ring, PaganiHorologerie's watch dials.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\revuelto_corsa\research\references\` (`ref_01` is Corsa, `ref_02` Strada, `ref_05` Sport in motion with the real rotors) |
| Board in force, v3.2 | `D:\FH6\dashes\revuelto_corsa\boards\v3\` (`board_v3_corsa.png`, `board_v3_strada.png`, `rl13_keystone_v3_2.png`), drawn by `gen_v3.mjs` there. The sheets' titles still say v3.1; the single 4K frames are in `frames\` |
| Board verdicts; rulings of 2026-12-22 | `D:\FH6\dashes\revuelto_corsa\boards\v3_1_review_orch-reviewers\FINDINGS.md`; `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Measurements | `D:\FH6\dashes\revuelto_corsa\boards\v3\check\CHECK_v3.md` |
| Plate plan | `D:\FH6\dashes\revuelto_corsa\masters\plates\PLATES.md` |
| Recipe | `tools/asset-forge/src/recipes/revuelto_corsa.rs` on the branch |

## Done means

The shared Done rule, and: both looks pass every gate, not only Corsa; the tiles, guides and rotors beside the film stills at the same size read no flatter; the blind read names the gear, speed and rev state in both looks.
