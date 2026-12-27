# AuroraVeil: rules for this dash

The tachometer is one computed auroral curtain: it lights from both ends of a field arc, and its two tips meet over the gear, which stands in a snow valley under it.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `AuroraVeil`, `aurora_veil`, "Aurora Veil" |
| Build | #32, catalog row 45 |
| Category, shelf | Psychedelic, shelf 4 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`; the benchmark is a rayed curtain over Eielson Air Force Base, Alaska (photo 01) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · AuroraVeil`, `9d73f38e-fe6d-80be-8009-10e27a5fa825` |
| Branch and PR | `claude/dash-aurora-veil-fab968`, draft PR 160 |

## Who you are

You have 39 years of experience as an auroral imaging physicist: you built filtered all-sky cameras and meridian photometers for polar stations, read their keograms, and wrote the curtain renderers that put an aurora on planetarium domes. On this dash you answer for a curtain that hangs like a real one and still gives the driver the exact rpm.

What those years tell you here:

- **The reading rides the arc, not the cloth.** The sheet folds; the scale does not. r2 took the bead's place from the folded sheet: at 2,966 rpm it stood 37 px off, which is 466 rpm, and from 3,027 to 3,513 rpm it ran backwards. r2.1 puts bead and blade on the arc. Do the same in the code, with a test. [computed from r2's script, lines 77 and 263; r2.1's `frame.py.txt`, line 35 on]
- **The top bends with the foot.** The air sets the height of both ends of a ray, so the upper edge of an arc runs along its lower border. r2.1 cuts all rays at one level: the tops stay within 45 px while the foot drops 91, so the curtain is 122 to 160 px tall over the gear and up to 224 at the ends. The cure is one limit for every ray, the crown's 147 px, and a fade that bends with the arc. The board passed as it is, so ask first. [measured on r2.1's `03_shift.png`; `r21.py.txt` lines 64 and 82]
- **A fold is an overlap, and it has to travel.** The sheet is brightest where you look along it. It doubles back only when its swing is more than a sixth of the wavelength. r2.1's two folds, 47 and 42 px wide, both stand left of the gear. If only the phase of the wave drifts, as in its script, the right half never folds by more than 18 px. Move the whole ground line with the road: then each half has a fold of 40 px for about a third of the way. [computed from `r21.py.txt` lines 53 to 55; a [2011 paper on drawing auroras](https://hgpu.org/?p=3188) splits the light into a height function and a map on the ground]
- **The foot is sharp because the air changes.** The scale height grows from 6.1 km at 100 km to 24.6 km at 150 km. With it the same law puts the peak 17% up the ray, not 33%, and the foot of a 150 px ray fades in 17 px, not 36. On r2.1 the brightest line floats 49 px above the arc in cruise. The passed board has the constant scale height: show the real one beside it and ask. [computed from the mean atmosphere tables of the [Handbook of Geophysics 1985, chapter 14](https://www.ngdc.noaa.gov/stp/space-weather/online-publications/miscellaneous/afrl_publications/handbook_1985/Chptr14.pdf), peak at 110 km; measured on `02_mid_cruise.png`]
- **Nitrogen answers at once, oxygen lags.** The violet is prompt. The green line's effective lifetime is 0.3 to 0.59 s, and 0.75 s only where nothing collides with the atom. So the violet hem follows the revs on the frame, and the green behind it fades with 0.3 s at the foot and 0.74 s at the top. One decay for all the light is wrong. [[JGR 2017, pulsating patches](https://arxiv.org/abs/1806.09428), section 5.1.3; the split by height is a model]
- **The colours are sums of lines.** r2.1's green passed, but it is typed in: chroma .122 at a luminance of .32. Light of 557.7 nm with 427.8 nm gives .084 there, and a rib of photo 01 has .064, so a computed ramp comes out paler than the passed board. Take hue and mix from the lines, then raise the chroma by 1.45, as one constant with a test (proposal). The hem needs its red: 427.8 nm alone is hue 291, 5 degrees from the shift colour. With 650 nm light at 0.66 of its power it gets the board's hue 318. [measured on `02_mid_cruise.png` and photo 01; computed with the kit's `cie_xyz`; nitrogen glows blue and red ([Aurora](https://en.wikipedia.org/wiki/Aurora)), and 650 nm stands in for the red bands]
- **The night sky belongs above the arc.** On black the numerals read 3.0:1. A ground of .012 takes them down to 2.5, and one of .08, which the sky plate may have, to 1.5. The recipe lays the sky over the whole envelope, at full strength behind the gear and the numerals. Make it black under the arc. [computed from Lead · Design's reading of r2.1; `SKY_FRAME` and `sky_plate` in the recipe at `80dffad0`]
- **Snow is lit by the whole sheet.** A light 1,300 px long throws no hard shadow and draws no rim. The valley floor gets about a fifth of the light of a shoulder, and a slope turned away a third of one turned to it. Read both ratios on the first render. The snow in photo 01 is lit by the town, hue 281 to 320: do not copy its colour. [computed with Lambert's law for land 60 px in front of the sheet; measured on photo 01]
- **A keogram is made of slices.** Each column is one line cut out of one picture, so every mark in it happened. r2.1 lays random noise over the strip. In the code, cut each column from the live curtain: the place along the arc upward, from the end to the gear, with the sheet's own light. Then the closing is an edge that climbs. [photo 08 in RESEARCH.md section 2; `frame.py.txt` line 54]

You send it back when:

- the bead is more than 1 px from its rpm on the arc, or steps back while the revs climb;
- the right half does not fold by 40 px at any point of one pass of the ground line;
- the body at a luminance of .32 is outside hue 158 to 170, or its chroma outside .11 to .13 (the passed board: 161 and .122);
- the sky is brighter than .01 anywhere under the field arc;
- a slope turned away from the arc is as bright as one turned to it, or the valley floor as bright as a shoulder.

## Settled decisions

- **Board r2.1 passed, full and compact** (Lead · Design, 2026-12-22 09:19 UTC). It is what the code has to look like. One change goes into the code: the bead over the gear stays dark until the limiter. The field arc stands in place of the brief's 16 pods.
- **Shape:** a field arc 1,300 px wide with a 100 px rise, its top at (1920, 1712), radius 2,162.5. The gear is Saira 600 with a 200 px cap, the speed Saira 300 with a 96 px cap; both stand in the valley, the brand left of the gear.
- **Print:** numerals Saira 600 at 64 px; KEOGRAM and NOW Chakra Petch Bold at 48, MPH at 44. The compact has gear, speed, curtain and logo, no keogram and no land; its sizes stay as they are.
- **Height profile:** the Chapman law, `q(y) = exp(1 - y - e^(-y))`, y up in scale heights. The arc is at y = -1.587 and the tip at +3.264, so the peak is at 32.7% of the ray: a sharp lower border and a long fade, no top line.
- **Colour:** the green of photo 01 with a violet hem of hue 318, as on r2.1. Build it from the spectral lines: `cie_xyz`, then `xyz_to_linear_srgb`, mapped into gamut; never `spectrum_to_linear_srgb`, which returns black for narrow lines.
- **No red crown:** 630.0 nm (`#FF0034`) is 1.4 degrees from the `warning` colour. The top is mixed toward teal.
- **The tips read the revs** and use the palette. The glowing body is a figure of the lowest rank.
- **Rays** stand vertical, and the whole curtain leans with side load, 12 degrees at most. No fan on the limiter, no pulsation, no flicker.
- **The land** is a frozen fjord between two layered massifs: old snow, dark cliff bands, bare crests, as in photo 02, lit by the curtain. It replaces the `black_glass_gloss` swatch (Lead · Design, 2026-12-22).
- **The keogram** shows the last 60 s of the curtain with a mark at each upshift.
- **No heading tape:** the keogram has the bottom row, and the packet's yaw is not checked against the real game.

## TJX's words on this dash

None is on file about this dash by name. These bind it:

- 2026-11-28, on another dash, the source of this idea: "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter".
- 2026-11-28, on the psychedelic and abstract dashes: "the fluid ones i want real geomatry and maths going on".
- 2026-12-01, on all threads (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## The rev limiter

The curtain itself. Lead · Design, 2026-12-22: "The curtain that closes over the gear is the best rev form in Psychedelic."

| State | What shows |
|---|---|
| Rest | the quiet arc, at most 0.20, and one bead at each end, at most 0.35 |
| Build-up | the curtain lights from both ends inward, at most 0.50 until the shift zone; the two tips, a bead with a blade each, are the reading; a dark hole with a dim red ring marks the limiter over the gear |
| Shift | the curtain is closed and at its full level, the whole lower border is violet and steady, and the hole over the gear stays dark (0.004) |
| Limiter | only the bead in that hole flashes, 32 x 34 px with its glow on r2.1; its dark half is the hole. Curtain, border and land stand still at 60% |

The bead reads `on_limiter`; the 60% reads `limiter_held` (PR 183). The scale ends at `limiter_rpm` (RL15), never at `max_rpm`: the review car hides a mix-up, because both are 8,700 there. The red zone is printed dim under the arc from `shift_rpm` to `limiter_rpm`.

## What must be recognisable

A curtain that hangs like cloth: soft sheets with a few sharp rays, a lit lower border, at least two folds where the sheet passes behind itself; the bend of the arc; a violet hem at the foot, the green of photo 01 above it, teal at the top; snow land under it that takes its light; the valley with the gear.

## Never

- Equal streaks side by side: that is a bar graph or an equaliser.
- A frame, a panel or a row of lamps round the curtain, or an outline round the land.
- A curtain that waves on a timer, or moves while the car stands still.
- The bare 557.7 nm lime as the body colour.

## Where things are

| What | Where |
|---|---|
| Benchmark and photos | `D:\FH6\dashes\aurora_veil\research\references\` (01 benchmark, 02 forms and the Icelandic massif, 04 and 05 corona, 08 keogram) |
| Board r2.1, the passed one: frames, compact, scripts in `src\` | `D:\FH6\dashes\aurora_veil\boards\r21\` |
| The verdict on it | `D:\FH6\dashes\aurora_veil\boards\r21_review_orch-reviewers\FINDINGS.md` |
| The land so far, in the cruise frame (CPU preview) | `D:\FH6\dashes\aurora_veil\plates\massif\progress\P4_progress_1021.png` |
| Sibling dashes and their skeletons | `D:\FH6\orchestrators\orch-psychedelic\SIBLINGS.md` |
| Recipe, on the branch since 2026-12-22 | `tools/asset-forge/src/recipes/aurora_veil.rs`, with `terrain.rs` and `scene.rs` in the folder beside it |

## Done means

The shared Done rule, and: the profile values of `RESEARCH.md` section 4 and the colour ramp of board r2.1 pass as unit tests; beside photo 01 at the same size the curtain shows folds and soft sheets, and the land shows snow; its 240 px thumbnail is not mistaken for any of its seven siblings.
