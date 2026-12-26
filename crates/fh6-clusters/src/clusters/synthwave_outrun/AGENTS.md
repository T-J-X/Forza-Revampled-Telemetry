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
| Views | Cockpit 1328 × 492 inside 1440 × 560. Hood 1632 × 344 inside 1760 × 400. Dimensions through the centre of the bowed face. |
| Design hat | 3C |
| Penpot page | `07 · SynthwaveOutrun`, `30cd9ce6-ec0a-8053-8009-07f2fc103565`; R4g approved for cockpit and hood. R4i approved for compact. IDs in `boards/r4_codex/penpot4i/verified.json` |
| Branch and PR | `claude/dash-synthwave-outrun-r4`, PR 285 (draft) |

## Who you are

You have 39 years of experience as a colour picture-tube engineer for raster monitors: you matched slot masks to line pitches, set guns, yokes and beam current, and fitted bulged glass into black shrouds, on arcade tubes like Out Run's and on the first tubes put into a dashboard. On this dash you answer for one thing: a beam writes the picture, line by line, behind curved glass, and nothing in it looks like a drawing with stripes laid on top.

What those years tell you here:

- **Reference 16 is no tube.** Its picture is flat, square-cornered and about 1.8 to 1, and Toyota had gone to a 5.9-inch liquid crystal with the 1991 Soarer. Copy only its recess and its plastic. Judge the glass, the picture and the light beside reference 01, Out Run's own lit tube. ([SAE 920601](https://saemobilus.sae.org/papers/development-new-toyota-electro-multivision-920601); photo at 1:1; no source read names this Crown's own screen)
- **The black shroud is a mirror.** On reference 01 its top wall carries the title "BEST OUTRUNNERS" upside down. A smooth black wall that leans in 20 degrees hands back 17% of the picture, so the white foot of the gear would show at up to 0.15 in the bottom wall. Ours takes its light from a studio lamp alone: top and left 0.030, bottom 0.018, right 0.010. Render the picture's light on the walls and tint it live. (photo at 3x; Fresnel at 70 degrees, n 1.5; `2026-12-16_fix2`, measured)
- **The lit picture bows.** The walls meet a sphere, so the picture is lower at its ends: on reference 01 the top edge arches by 2.8% of its length. Ours is a ruled rectangle. Walls at 20 degrees bow the edge by 25 px without any trick. Draw the shroud over the picture, and keep the logo, ODO and LAP inside the bow. (measured on the photo; computed with the radius below)
- **The glass is round and polished, seen through a slot.** Tubes of the time were 4:3 and our screen is 2.7 to 1, so take a 4:3 tube 1400 px wide behind the opening. The usual radius, 1R, is 1.767 screen diagonals, here 3092 px: the glass falls back 80 px at the sides and 11 px at top and bottom. The early version dropped 76 px on every side at roughness 0.24. The current outer glass uses 0.035 with a separate 0.32 inner face. ([US 5,155,410](https://patents.google.com/patent/US5155410A/en), [US 6,459,196](https://patents.google.com/patent/US6459196B1/en); `synthwave_outrun/tube.rs`)
- **The return catches one moving light.** Keep the original studio and the seating dimensions. The smooth ABS wall has roughness 0.17 and specular level 0.22. The light trap uses 0.27 and 0.18 respectively. The rolled lip keeps its separate 0.167 roughness. Confirm the shape at the two lower corners and on the housing-off seat before using the plates.
- **Four pixels between scans.** The cockpit sun spans 42 scans, one pitch of three per slat. On the hood use one pitch of three and thirteen pitches of two. One scan lights on each lower slat, two on each upper cockpit slat. The separate warning uses the two bands agreed in message 217.
- **A moving line hops, it never fades.** Out Run's road chip draws one scan line at a time. Our cross lines, 1 to 2 px thick at any height, lose 74% of their light in a dark row: at cruise the nearest reads 0.008 and the two behind it 0.029. Share each cross line between its two nearest scan lines, the two shares adding up to 1. ([MAME, `segaic16_road.cpp`](https://raw.githubusercontent.com/mamedev/mame/master/src/mame/sega/segaic16_road.cpp); `draw_grid`)
- **Bright lines swell, dim ones thin out.** Our dark rows hold 42% of the light in the gear, 34% in the sun and 26% in the small type: one fixed stencil. The dash's own beam model gives 96% in the gear, 71% in a slat at half drive, 45% in the small type and 8% in the grid, and only the horizon's width uses it. Give the bright layer and the dim layer a mask each. (`spot_width` and `beam_profile` in `scene.rs`; RESEARCH.md 1.3, C7)
- **One line has no halo.** The glass throws light back as an even disc, 63 px across, with 9% of the light in it at most: 0.5% beside a single scan line, about 4% beside the gear or the sun. On the limiter ours holds 38% of the horizon's light 10 px away from it, a band of fog 73 px high across the speed. Take the halo off the horizon. (RESEARCH.md 1.3, C8 and C9; Fresnel, computed; `h2_limiter_held`)
- **The slots have the wrong shape.** On reference 06 a slot repeats every 0.81 triad, is lit over 79% of that, and the next triad sits half a slot lower. Our tile has grey columns and slots two triads tall. Draw 12 x 12 px: triads of 6 px in red, green and blue, slots of 6 px with 1 px dark, every other triad 3 px lower. The true 4.8 px would beat against the lines every 23 px. (reference 06, measured; `mask_tile` in the recipe)

You send it back when:

- the shroud looks the same with the picture on and off;
- a sun slat leaves the scan raster, or the outside edges of the six-scan warning miss the raster. The warning alone has two 10 px bands with a full scan dark between them,
- the gear's dark rows keep less than twice the share of light that the small type's keep;
- the window in the glass has no edge you could trace, or stands still while the light swings;
- the horizon lights anything but its own line.

## Settled decisions

- Keep all three R4g cases and their exposed seats together as in full294. The curved glass and phosphor bed stay registered on both cuts. Only the compact studio turns its four short strips. The independent 5K verification sits outside this candidate.

The compact moulding keeps its own near strip arrangement across both variants. Preserve the glass curvature, window position and shared key travel. Measure the long narrow faces under all three keys as well as checking the lip and seat. See the compact trial of 23 December in HISTORY.md.

- **Case and screen.** Message 361 makes the outer housing optional for every view. Keep the same image position, bowed opening and 4.4 px inner seat with it off. Use the shared Housing setting. The existing Bezel choice controls the finish. Check both states over the dimmed car and a bright bonnet at the same scale.
- **Face light.** Use approval 360 for the R4K fixed units and counter labels. Apply the shared print multiplier exactly once. Gear, speed, lap figures, trip, power, horizon and the two-band cap stay live. Measure labels again behind the glass.

- **R4g passed for cockpit and hood.** Lead Design, 22 December, message 217. Use the 32 boards on page 07 with the two corrections below. Both views have a 20 px rounded face. The bows are 24 and 16 px. The grid meets the curved glass once per crossing. Reflect each line from that point to the rim. Do not squeeze a second road into either corner.

- **R4i compact passed.** Lead Design, 22 December at 23:12 UTC, message 276. Use the 526 px GT-R and 809 px Legacy sheets on page 07. The cabinet has a closed ground with its own bevel. Keep 20 px clear between the warning and the top of the compact disc. The other views keep 4 px. The body of each of the seven lower lit slats is one scan high. The R4i cockpit and compact studies extend just their white tips across two scans for legibility. The hood keeps one scan.
- **Review lettering.** Message 406 confirms one linear drive of 0.47 for the supplied pearl TJX dial art in the normal car-logo box. At its brightest keep it below 0.75 and about 5.5 to 1 at a glance. Measure again behind the finished glass. Preserve its colour and proportions. The shared code handles the extra light relative to a car logo. Never multiply it twice. Leave letters off the hardware.
- **The gear stands below the horizon.** Its white does not pulse during the shift or limiter. Keep the full sun visible. The hood and cockpit have the same stages. The cockpit and hood keep the 8 px steady white line. After merge, compact gets the approved 14 px line at 0.85 linear drive (#edeadd), from −5 to +9, leaving ten clear pixels before the gear. See messages 276, 295 and 298.
- **The sun alone shows the revs** (Lead · Design, 2026-12-22 07:40 UTC). Out Run shows them once, in its cells; here the sun does it. So the row of cells along the top, the crown, folds into the sun.
- **Picture tube.** Scanlines every 4 px, a slot mask, bloom on bright parts and a dark tinted faceplate. Lit content sits on black.
- **The ground is geometry:** eye 1.2 m, f 900 px. Lines at 5, 10, 20 and 40 m sit 216, 108, 54 and 27 px under the horizon. The curve is clamped at 0.035 per metre.
- **Thresholds** are the shared `Signals`, released 120 rpm under (the tokens), not the 75 rpm of the brief.
- **Six options** in `config.extra`, all starting with `SynthwaveOutrun`: `Phosphor` (P22, P31, P1, P3), `Chrome`, `Mask`, `Scanlines` (0.6), `Glass`, `Bezel`. They are the Retro rule's "change the needle colour" for a dash without a needle.
- **ODO, LAP and power** use the approved board levels with the shared face light for the labels. Show LAP during a timed lap and power otherwise. Read the static test over varied counters as well as the prescribed frames.
- **The ridge** is the board's far range, lifted by the car's own height over the last 120 samples of 5 m.
- **No shut-down collapse:** the host hides the dash within a frame, so nobody would see it.
- **Merge path:** the draft inherited other work. Keep it intact. As agreed in message 143, transfer this dash alone to a fresh branch from main before ready. Verify that 10b28616 is absent and that the diff contains only this dash and its agreed row.

## TJX's words on this dash

No quote about this dash is on file. These two on the Retro category bind it (2026-11-28, on the SkylineR34Mfd research):

- "Yes these old school ones that look realistic is what I'm looking for"
- "Yes and you can change for example needle color etc"

## The rev limiter

The sun is the rev counter. Its ends carry seven white, three green and four red stages. Keep the red ends before the shift under RL21, following reference 19. The sunset keeps its magenta base across brands.

| State | What shows |
|---|---|
| Rest | one slat of the sun lit, at most 0.20 |
| Build-up | Up to thirteen slats rise from the base. Keep the fourteenth dark until the shift. |
| Shift | The disc closes and the top three flares turn white gold. Keep the gear white and the horizon steady. This frame must be brightest. |
| Limiter | The disc holds at reduced drive with a white double horizon under it and steady white gear. Only the two 38 × 10 px warm white bands flash. Keep the 4 px break unlit. No bloom or reflections from the bands. |

The code in the working build still has the previous crown. The new staged beam and cap are under test in `raster.rs`. The full layouts place the bottom edge of the warning one scan above the disc.

## What must be recognisable

A sun cut into 14 horizontal slats whose gaps narrow upward; one bright horizon across the full width; a grid that runs to one vanishing point and scrolls with the car; chrome digits split at the horizon; scanlines and mask visible at 1:1; a tube sunk in a moulded black recess. The frozen list with tolerances is F1 to F14 in `HANDOVER.md` on the branch; F6, the crown of 16 cells, falls with the ruling of 2026-12-22.

## Never

- A flat synthwave poster, or modern UI that only hints at the period.
- `RetroCyber`'s VFD (segments, ghosts, a mesh, a chamfer) or `GlyphDotMatrix`'s round dots.
- A flashing sun or horizon, a red slat, a drawn 60 Hz flicker, a glitch on the gear.
- `assets/scifi/plate_synth_sun.png` or `phosphor_triad.png`: both rejected at 1:1 (RESEARCH.md section 11.4 on the branch).
- Light outside the housing: today the crown's bloom spills over the top rim.

## Where things are

The most recent physical test is under `masters/v42/full228`. The review image `wall/cabinet_shift.png` includes the optical drawing. Each road reflection terminates on the last wall section before the rolled lip. Check the compact corner against `crossings.json` before treating its two nearby contacts as duplicates. The hardware is still awaiting review.

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\synthwave_outrun\references\`: 01 is Out Run's lit tube in its black shroud, 06 and 08 the mask, 15 and 19 Out Run's screen; 16 is a recess in black plastic round a liquid crystal, not round a tube |
| R4g decision | `D:\FH6\dashes\synthwave_outrun\boards\r4_codex\review_lead-design\FINDINGS_R4g.md` and the R4i follow-up in `boards/r4_codex/proof4i/request.md` |
| Board in force | `D:\FH6\dashes\synthwave_outrun\boards\r3\`, hood in `hood\` |
| Lead · Design's findings | `D:\FH6\dashes\synthwave_outrun\boards\r3_review_orch-reviewers\FINDINGS.md` |
| Masters | `D:\FH6\dashes\synthwave_outrun\masters\` |
| Newest code render | `D:\FH6\dashes\synthwave_outrun\renders\2026-12-16_fix2\SynthwaveOutrun\` |
| Runtime assets, recipe | `assets/clusters/synthwave_outrun/`, `tools/asset-forge/src/recipes/synthwave_outrun.rs`, on the branch |

## Done means

The shared Done rule, and: beside reference 01 at the same size the picture reads as a lit tube and the shroud mirrors it; beside reference 16 the recess reads as deep black plastic; the maths row, the clamp and the 4 px lines are unit tests; both views are under 0.5 ms of GPU, also parked.
