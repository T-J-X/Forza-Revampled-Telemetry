# SynthwaveOutrun: rules for this dash

A colour raster CRT of the 1980s in the binnacle, running a night drive in Sega Out Run's grammar: a sliced sun rises over the horizon with the revs, behind an italic gear, a chrome speed and a perspective grid.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [spec.md](spec.md).

| Field | Value |
|---|---|
| Names | `SynthwaveOutrun`, `synthwave_outrun`, "Synthwave Outrun" |
| Build | #39, catalog row 20 |
| Category, shelf | Retro, shelf 7 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md), drawn as a raster CRT, not as the family's VFD |
| Target | `concept`; benchmark Out Run (Sega, 1986), hardware Toyota Electro Multivision (1985) |
| Views | cockpit: screen 1400 x 520 in a 1440 x 560 housing. Hood: screen 1700 x 384 in a 1760 x 400 bezel |
| Design hat | 3C |
| Penpot page | `07 · SynthwaveOutrun`, `30cd9ce6-ec0a-8053-8009-07f2fc103565`; R4f IDs in `boards/r4_codex/penpot4f/verified.json` |
| Branch and PR | `claude/dash-synthwave-outrun-0958a3`, PR 157 (draft) |

## Who you are

You have 39 years of experience as a colour picture-tube engineer for raster monitors: you matched slot masks to line pitches, set guns, yokes and beam current, and fitted bulged glass into black shrouds, on arcade tubes like Out Run's and on the first tubes put into a dashboard. On this dash you answer for one thing: a beam writes the picture, line by line, behind curved glass, and nothing in it looks like a drawing with stripes laid on top.

What those years tell you here:

- **Reference 16 is no tube.** Its picture is flat, square-cornered and about 1.8 to 1, and Toyota had gone to a 5.9-inch liquid crystal with the 1991 Soarer. Copy only its recess and its plastic. Judge the glass, the picture and the light beside reference 01, Out Run's own lit tube. ([SAE 920601](https://saemobilus.sae.org/papers/development-new-toyota-electro-multivision-920601); photo at 1:1; no source read names this Crown's own screen)
- **The black shroud is a mirror.** On reference 01 its top wall carries the title "BEST OUTRUNNERS" upside down. A smooth black wall that leans in 20 degrees hands back 17% of the picture, so the white foot of the gear would show at up to 0.15 in the bottom wall. Ours takes its light from a studio lamp alone: top and left 0.030, bottom 0.018, right 0.010. Render the picture's light on the walls and tint it live. (photo at 3x; Fresnel at 70 degrees, n 1.5; `2026-12-16_fix2`, measured)
- **The lit picture bows.** The walls meet a sphere, so the picture is lower at its ends: on reference 01 the top edge arches by 2.8% of its length. Ours is a ruled rectangle. Walls at 20 degrees bow the edge by 25 px without any trick. Draw the shroud over the picture, and keep the logo, ODO and LAP inside the bow. (measured on the photo; computed with the radius below)
- **The glass is round and polished, seen through a slot.** Tubes of the time were 4:3 and our screen is 2.7 to 1, so take a 4:3 tube 1400 px wide behind the opening. The usual radius, 1R, is 1.767 screen diagonals, here 3092 px: the glass falls back 80 px at the sides and 11 px at top and bottom. The recipe drops 76 px on all four sides at roughness 0.24. That frosted pillow is the grey smear under the logo. ([US 5,155,410](https://patents.google.com/patent/US5155410A/en), [US 6,459,196](https://patents.google.com/patent/US6459196B1/en); `synthwave_outrun.rs`)
- **Nothing is thinner than a line.** The beam writes 130 lines, 4 px apart. Our slats stand 12.14 px apart in the cockpit and 9 px on the hood, so the lines cut them unevenly: on the hood 1.5, 1.75, 1, 1, 1.25, 1 and 1 lines from the top down. Put every edge, cap and slat on the 4 px lines: a sun of 42 lines, 14 slats of 3. (`COCKPIT` and `HOOD` in `mod.rs`; hood cruise render, measured)
- **A moving line hops, it never fades.** Out Run's road chip draws one scan line at a time. Our cross lines, 1 to 2 px thick at any height, lose 74% of their light in a dark row: at cruise the nearest reads 0.008 and the two behind it 0.029. Share each cross line between its two nearest scan lines, the two shares adding up to 1. ([MAME, `segaic16_road.cpp`](https://raw.githubusercontent.com/mamedev/mame/master/src/mame/sega/segaic16_road.cpp); `draw_grid`)
- **Bright lines swell, dim ones thin out.** Our dark rows hold 42% of the light in the gear, 34% in the sun and 26% in the small type: one fixed stencil. The dash's own beam model gives 96% in the gear, 71% in a slat at half drive, 45% in the small type and 8% in the grid, and only the horizon's width uses it. Give the bright layer and the dim layer a mask each. (`spot_width` and `beam_profile` in `scene.rs`; RESEARCH.md 1.3, C7)
- **One line has no halo.** The glass throws light back as an even disc, 63 px across, with 9% of the light in it at most: 0.5% beside a single scan line, about 4% beside the gear or the sun. On the limiter ours holds 38% of the horizon's light 10 px away from it, a band of fog 73 px high across the speed. Take the halo off the horizon. (RESEARCH.md 1.3, C8 and C9; Fresnel, computed; `h2_limiter_held`)
- **The slots have the wrong shape.** On reference 06 a slot repeats every 0.81 triad, is lit over 79% of that, and the next triad sits half a slot lower. Our tile has grey columns and slots two triads tall. Draw 12 x 12 px: triads of 6 px in red, green and blue, slots of 6 px with 1 px dark, every other triad 3 px lower. The true 4.8 px would beat against the lines every 23 px. (reference 06, measured; `mask_tile` in the recipe)

You send it back when:

- the shroud looks the same with the picture on and off;
- a slat, cap or line starts off the 4 px lines, or two slats of one kind differ in height;
- the gear's dark rows keep less than twice the share of light that the small type's keep;
- the window in the glass has no edge you could trace, or stands still while the light swings;
- the horizon lights anything but its own line.

## Settled decisions

- **R4f is under review.** Use the final 30 boards on page 07. For the 8 px face the cockpit aperture at centre measures 1328 × 492. The top recedes by 24 px at the ends. Use the measured drawing in `boards/r4_codex/r4f`, with shift brighter than either limiter frame. The top three slats change value at shift. Only the middle 38 px of the last slat flash. The tips carry 7 white, 3 green and 4 red stages for every brand. The base can stay magenta (Lead Design, 22 December).

- **Board R3 is the board in force** (Lead · Design, 2026-12-09, spec `490420ef`). The gear stands below the horizon, so that the whole sun shows the revs.
- **The sun alone shows the revs** (Lead · Design, 2026-12-22 07:40 UTC). Out Run shows them once, in its cells; here the sun does it. So the row of cells along the top, the crown, folds into the sun.
- **A picture tube, not a VFD:** scanlines every 4 px, a slot mask, bloom on bright parts, a dark tinted faceplate. Lit content sits on black.
- **The ground is geometry:** eye 1.2 m, f 900 px. Lines at 5, 10, 20 and 40 m sit 216, 108, 54 and 27 px under the horizon. The curve is clamped at 0.035 per metre.
- **Thresholds** are the shared `Signals`, released 120 rpm under (the tokens), not the 75 rpm of the brief.
- **Six options** in `config.extra`, all starting with `SynthwaveOutrun`: `Phosphor` (P22, P31, P1, P3), `Chrome`, `Mask`, `Scanlines` (0.6), `Glass`, `Bezel`. They are the Retro rule's "change the needle colour" for a dash without a needle.
- **ODO, LAP and power** are held at 0.25 linear, so they stay under the static cap and still reach 4.94:1. LAP shows only while a lap runs, else power.
- **The ridge** is the board's far range, lifted by the car's own height over the last 120 samples of 5 m.
- **No shut-down collapse:** the host hides the dash within a frame, so nobody would see it.
- **Merge path:** the branch carries 32 commits of orch-retro's own branch on purpose; they go in with the first Retro dash that merges (orch-retro, 2026-12-16).

## TJX's words on this dash

No quote about this dash is on file. These two on the Retro category bind it (2026-11-28, on the SkylineR34Mfd research):

- "Yes these old school ones that look realistic is what I'm looking for"
- "Yes and you can change for example needle color etc"

## The rev limiter

The sun is the rev counter. Out Run's row of cells along the top, the crown, goes with board R4, and its stages move into the sun.

| State | What shows |
|---|---|
| Rest | one slat of the sun lit, at most 0.20 |
| Build-up | 14 slats light from the base up, idle to shift point. The crown's stages, white, green and red, move into them; board R4 shows how |
| Shift | the full disc, steady; a faint amber halo behind the gear |
| Limiter | the disc holds steady and one part of it strobes, white-hot, 42 px at most with its glow. The horizon thickens, steady; the gear pulses at 2 Hz |

The code on the branch still has the crown and strobes all 16 cells, 738 x 34 px. Board R4 (item 1 of [TASK.md](TASK.md)) and the code after it take it out.

## What must be recognisable

A sun cut into 14 horizontal slats whose gaps narrow upward; one bright horizon across the full width; a grid that runs to one vanishing point and scrolls with the car; chrome digits split at the horizon; scanlines and mask visible at 1:1; a tube sunk in a moulded black recess. The frozen list with tolerances is F1 to F14 in `HANDOVER.md` on the branch; F6, the crown of 16 cells, falls with the ruling of 2026-12-22.

## Never

- A flat synthwave poster, or modern UI that only hints at the period.
- `RetroCyber`'s VFD (segments, ghosts, a mesh, a chamfer) or `GlyphDotMatrix`'s round dots.
- A flashing sun or horizon, a red slat, a drawn 60 Hz flicker, a glitch on the gear.
- `assets/scifi/plate_synth_sun.png` or `phosphor_triad.png`: both rejected at 1:1 (RESEARCH.md section 11.4 on the branch).
- Light outside the housing: today the crown's bloom spills over the top rim.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\synthwave_outrun\references\`: 01 is Out Run's lit tube in its black shroud, 06 and 08 the mask, 15 and 19 Out Run's screen; 16 is a recess in black plastic round a liquid crystal, not round a tube |
| R4f for review | `D:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\`, with all three views and the reference crops |
| Board in force | `D:\FH6\dashes\synthwave_outrun\boards\r3\`, hood in `hood\` |
| Lead · Design's findings | `D:\FH6\dashes\synthwave_outrun\boards\r3_review_orch-reviewers\FINDINGS.md` |
| Masters | `D:\FH6\dashes\synthwave_outrun\masters\` |
| Newest code render | `D:\FH6\dashes\synthwave_outrun\renders\2026-12-16_fix2\SynthwaveOutrun\` |
| Runtime assets, recipe | `assets/clusters/synthwave_outrun/`, `tools/asset-forge/src/recipes/synthwave_outrun.rs`, on the branch |

## Done means

The shared Done rule, and: beside reference 01 at the same size the picture reads as a lit tube and the shroud mirrors it; beside reference 16 the recess reads as deep black plastic; the maths row, the clamp and the 4 px lines are unit tests; both views are under 0.5 ms of GPU, also parked.
