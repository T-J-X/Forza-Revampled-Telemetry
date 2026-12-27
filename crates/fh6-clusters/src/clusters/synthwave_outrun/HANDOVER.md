# HANDOVER: Dash · SynthwaveOutrun (catalog row 20)

**Chat / branch:** `claude/dash-synthwave-outrun-0958a3` (cut from `claude/orch-retro-7267b8`)  **Board:** R3 passed (spec 490420ef)  **Result:** in progress

## Current handoff, 23 December 2026

R0 passed for R4g cockpit and hood and R4i compact. R4K holds the pearl and compact warning correction. R4L pairs the housing views without moving the opening. Message 360 kept the approved fixed inks on Face light. Follow TASK.md for the current next action. The first d081cebe study failed beside the film. The 1 to 1 comparisons are in masters/v42/film-d081cebe. The historical R3 build below records the earlier reference and timings. Its crown does not belong on the R4 screen.

R4Q adds a height sample every 5 m travelled with the trip display independent. In road4q the real samples from 30 to 144 Hz are within 3 mm over the 600 m test. The parked and reset paths keep one car's elevations out of the next. In the current picture the Face light choice scales the unit. The three approved labels in R4 use the same curve. Live numbers do not change with the fixed ink.

The R4M through P proofs are in the board folder. Check the 0.47 badge drive once through the project logo helper after PR 281. In the next design request attach type420/weight-1x.png. The team is adding Saira 800 in PR 277. Keep the gear in the approved Condensed face. When merging, use the shared spacing for speed and place its horizon break from the maximum width of the actual digit count. Keep the dark key, the unit and the upshift streak outside each other's bounds. See type420/spacing-1x.json for the tested positions and shift4p/streak.png for timing.

## Frozen expectations (fh6-visual-review step 1, written 2026-12-16 before the first render was opened)

### Rank order
1. The gear (italic, white ink on its dark pad, in front of the sun) and the crown (16 cells across the top of the screen).
2. The speed: chrome italic digits, right, the bands cut at the horizon; its unit under it.
3. The sun's slats and the horizon line.
4. The grid, the ridge, the ODO and the LAP or power readout.
5. The logo zone and the housing.

### Feature inventory (benchmark Out Run 1986 on its raster monitor; hardware Toyota Electro Multivision 1985; board R3), with tolerances
| # | Feature | Expected | Tolerance |
|---|---|---|---|
| F1 | Screen | 1400 × 520 cockpit, 1700 × 384 hood, opaque black, rounded corners | ±2 px |
| F2 | Horizon | y −40, full width, 1 to 3 px, pink-white | ±1 px |
| F3 | Sun | half disc r 170 (126 hood) on the horizon, 14 horizontal slats, magenta base to amber cap, gaps narrowing upward | ±2 px; 14 exactly |
| F4 | Slats at idle | exactly 1 lit, at or under 0.2 relative luminance; the rest a faint ghost | exact count |
| F5 | Slats at the shift point | all 14 lit, a full disc | exact |
| F6 | Crown | 16 cells, 8 white, 3 green, 5 red, left to right, centred, under the screen's top edge | exact count and order |
| F7 | Crown on the limiter | all 16 in the shift lamp, strobing 10 Hz, 3 frames on / 3 off; nothing else flashes | exact |
| F8 | Grid | lane lines converging on the horizon's centre (bending in a curve), cross lines in the 160 px band (118 hood) under the horizon, spacing growing toward the viewer, dim teal; amber under the brake | geometry per the maths row |
| F9 | Ridge | a low wireframe either side of the sun, x ±(200..700), flat in the review states (no elevation data) | ±4 px |
| F10 | Gear | Saira Condensed 800, cap 207 (148 hood), italic 10°, centred at (0, 81.5) | ±3 px |
| F11 | Speed | Saira 800 italic 12°, cap 102 (95 hood), right edge x 620 (640), chrome bands with the break at the horizon | ±3 px |
| F12 | ODO, LAP or power | Saira Condensed 800 at the screen's bottom corners, warm amber and white, dimmed to the static cap | ±4 px |
| F13 | Tube | scanlines every 4 px, slot mask visible at 1:1, bloom on bright parts, a faceplate reflection and dark corners | visible at 1:1, not only at 3× |
| F14 | Housing | the Blender ABS recess round the screen in the cockpit (two light keys); a flat black bezel on the hood | inside the envelope |

### Key frames
Idle 0-9 (one slat, crown dark); pull in 3rd 10-29 (slats and cells fill; the full disc and all cells steady once the shift point is passed); limiter 30-41 (only the crown strobes, the horizon steady and wider with its halo); upshift to 4th at 42 (new gear repainted by a scan band over 2 frames, a pulse runs out along the horizon); pull in 4th 45-59.

### TJX's rejection patterns to check against named crops
(a) a flat synthwave poster or modern UI that only hints at the period (the Retro wish); (b) textures visible only at 2× (scanlines or mask that vanish at 1:1); (c) one slab with blobs stuck on; (d) flat modern widgets instead of the "2027 future" bar; (e) the sun flooding the binnacle or flashing.

### Tolerance changes logged after freezing
None yet.

## What was built
- `mod.rs`: the `Cluster` (board R3, cockpit 1400 × 520 and hood 1700 × 384 screens) and its zone table (`Geo`, `COCKPIT`, `HOOD`). `scene.rs`: the pure maths (the grid's maths row, κ and its clamp, the beam profile, the faceplate halo), `RevStaging` (the sun's slats and the crown cells on the shared `Signals`), `ElevationTrail` (the ridge from the car's own height over distance) and `Options` (the six Retro keys).
- `housing.rs`: `SynthwaveOutrun` defaults to its housing on (the moulded dash recess), so the OSD Housing row turns it off.
- Colours: every scene colour is a palette role (`primary` grid and ridge, `secondary` sun cap and the ODO's warm ink, `accent` sun base and the night's tint, `shift` the limiter and the flat speed finish, `roles.caution` the brake tint, `roles.ink` the gear). Named material constants (the chrome and gold speed bands, the keyline and the ABS housing) are materials, not roles.

## My calls (departures from the brief, the board and the family spec)
1. Release hysteresis is the tokens' `rev_stages.hysteresis_rpm` (120 rpm), not the brief's 75: the rev-limiter law makes the tokens the source.
2. The speed's darkest chrome band is lifted from the board's `#7A4AA8` (3.4:1 over black) to `#9A6AC8` so every band reaches 4.5:1.
3. ODO, LAP and power readouts are dimmed to linear 0.25 so they stay under the 20% static OLED cap (the board shows them at full brightness); they still reach 4.94:1.
4. The `delta` dot-triad mask in the research's library-gap line was dropped: `slot`, `aperture` and `none` cover the dialects, and no `delta` tile was made.
5. No shut-down collapse animation: the host hides the dash within a frame when `IsRaceOn` drops (AGENTS rule 9), so a collapse would never be seen.
6. Curvature is held at 40 m ahead (`CURVE_DEPTH_M`), so the vanishing point slides sideways in a bend instead of the far lines swinging off the screen.
7. The ODO uses `distance_traveled` when the game sends it (> 0), else the distance integrated from speed; a view switch rebuilds the dash, so that fallback trip starts again.
8. No ComfyUI P22 grain or ABS grain plate (TASK step 5): the tube reads at 1:1 from the computed slot mask, the analytic scanlines and the Blender recess.
9. The Blender recess render (1452 × 572) is 6 px larger than the cockpit housing on each side; it is clipped to the housing rect, inside the envelope.

10. The ridge is board R3's far-range silhouette (`RANGE`), lifted by up to half a ridge by the car's own elevation trail (`TRAIL_SHARE`): with no climb the range shows as the board drew it, and the live relief rides on it.
11. Unlit crown cells at 0.22 opacity, not the board's 0.14, so an unlit cell reads as a cell (the cold review, and the 2026-12-01 audit's RetroCyber smudge finding).
12. The faceplate reflection at 0.4 (dark glass) and 0.25 (clear) of the Blender render: at full strength the cold reviewer read it as a smudge.
13. The gear's shift halo at 0.1 and the upshift pulse as a 2 px streak 140 px long: the cold reviewer read the stronger versions as a soft numeral and stray blobs.
14. Lit slats driven at full from the second slat up (`slat_level`, `SLAT_LIT`), not the board's 70%: the board drew 70% on a bare screen, and here the slot mask (median 0.57) and the dark glass sit on top. The idle slat alone keeps the rest level (0.2 cap test). Fix1 and fix2 measured 0.04 to 0.06 on the sun band against the board's 0.23 to 0.27, because every slat under the build-up zone sat at the idle rest level.
15. The bright layer's bloom at 0.3 strength (the tokens' threshold 0.7): at the tokens' 0.8 the white gear wore a halo twice its width, where the board draws a tight glow.
16. A dark body behind the sun (`NIGHT_GROUND`), so the gaps between the slats are black as on the board, not the purple sky.

## Known issues / debt
- The OSD has no per-dash `config.extra` rows, so the six Retro options are set in `config.json` only. A shared OSD change, not made here.
- The review telemetry sends no height change, so the review renders show only the board's far range (`RANGE`); the car's own elevation relief rides on it in the game (unit-tested, not rendered).

## Direction check (first build, 2026-12-16; render `D:\FH6\dashes\synthwave_outrun\renders\2026-12-16_first_build\`)

### Cold description (V2, written before the board, notes or references were opened)
A dark rectangular screen in a grey rounded plastic bezel, low in the column gap. The eye goes first to a large white italic "4" glowing on a dark pad, then to "118" in lilac-to-white chrome italics with an amber "mph", then to the half sun on the horizon, whose orange-to-red horizontal slats are moderately bright. Below a pink horizon line a teal perspective grid recedes. Across the top, a row of 16 unlit outline cells; a grey brand logo top left. "ODO 0000.0 mi" (warm grey) and "PWR 104 hp" (grey) in the bottom corners. A soft white diagonal haze crosses the upper left (the faceplate reflection). Scanlines show on the gear and the speed. Lit objects: the gear, the speed, the horizon, the sun; the grid and the readouts read flat.
Likeliest rejection: (a) the sun and grid read as a synthwave poster behind a frame; (b) the faceplate haze reads as a smudge; the housing reads as plain grey plastic. Against the board R3 crop (same scale): the board's lit slats are brighter, its sky purple (mine maroon), and its ridge silhouette is missing in mine.

### Cold reviewer (V3), packet `mockups/blind/1607/`, run once
Its answers: first the gear "4", second "118 mph", third the striped sun (V4: yes, the gear first). Maker or display: "don't know" (V13: no). Blind read (V5), against `blind_key_1607.txt`: the gear right on 8 of 8 frames, the speed within 1 on 8 of 8, the lights described as each frame shows them, the rpm zone right on 3 of 8 (it read the zone from the crown alone, which by the rev-limiter law starts at the tokens' first stage, about 73% of the limiter; the sun carries the whole range) (V5: no).
Its findings, each fixed or not:
1. Grey smear upper left (the faceplate reflection): fixed, reflection 1.0 → 0.4 (`REFLECTION`).
2. ODO reads 0000.0 in every frame: not fixed. The review telemetry sends no `distance_traveled` and the dash starts fresh, so the integrated trip is under 0.1 mi; in the game the odometer reads the game's distance.
3. ODO and PWR dim: not fixed, deliberate (the 20% static OLED cap, 4.94:1).
4. Limiter cells a washed-out pink: not fixed. It is the shared `Palette::shift_lamp` (the shift colour lifted to 7:1 on black, RL rule); the strobe is the urgency.
5. White, green, red order of the crown is unusual: not fixed, board R3's Out Run cells.
6. Unlit cells almost vanish: fixed, outline 0.14 → 0.22 opacity.
7. No rpm scale: not fixed (concept; the sun is the scale).
8. Limiter glow spills past the screen edge: to check on the next render with `stretch`.
9. Orange halo behind the gear softens it at the shift point: fixed, halo 0.22 → 0.1.
10. Stray pink blobs on the horizon and over the gear: the upshift pulse. Fixed: a 2 px streak 140 px long with a 4 px glow, starting at the centre, never a blob.
11. Stripes inside the gear and speed glyphs: not fixed, the period scanlines (the Retro rule).
12. Speed smaller than the gear, "mph" small: not fixed, board R3 (unit cap 20 px, over ISO 15008's 17.7).
13. Flat scene, generic synthwave wallpaper: partly fixed by matching board R3 (brighter lit slats, the ridge silhouette, the purple night); the rest is for the closing review.
14. The bezel reads as a plain grey frame: reported to orch-retro (the Blender recess asset).
15. Unlike the reference photos (no warning row, bar graphs): not fixed, the concept takes only the period technology from them.

### Measurements on the first build
- `glance` (gear 7:1, speed 4.5:1, over the cockpit composites): gear 11.1, 14.0, 8.6, 13.9:1; speed 10.1, 7.4, 4.6, 10.5:1 in states 01 to 04: yes.
- `flash --frames 30-41`: only the crown flashes, 10 Hz at 3 on / 3 off, worst 10° field 11431 px² of 21526, 36 px tall, no red flash: yes. No digit flashes (V9).
- GPU: 0.73 to 0.79 ms cockpit, 0.65 to 0.69 ms hood (over 0.5 ms). Cause: fragment area, since each shape is one quad over its bounds: an opaque black fill, sky, mask, glass tint, glass reflection and vignette each over the whole screen, the housing renders under the screen, a screen-sized bevel stroke, and long diagonal lane segments off the screen. Fixed in code (the night drawn opaque in place of the black fill, the tint on the mask's pass, the housing, ABS body and vignette as frame strips, the rim as lines, lane segments clipped to the screen); measured on the next render.
- Held sequence (`held_sequence/`, RL5, RL13, RL22): the shift hold, frames 12-41 at 8470/8530 rpm, flashes nowhere (RL5: yes). The limiter hold, frames 45-71 (27 frames): only the crown, 10 Hz at 3 on / 3 off, worst field 11431 px² of 21526, 36 px tall, no red flash, every rate over 3 Hz seen (RL13: yes; the one-second count is NOT ASSESSED, 27 frames). Frames 72-95 (upshift to 5th) show the upshift pulse, the gear's repaint and the speed's digits changing, single events, not a strobe; rechecked with `motion` on the next render.
- RL17: `no_shift_cue` hides the shift state and the 14th slat, and the limiter still shows (the kit's `Signals::no_shift_cue` contract); unit test `no_shift_cue_never_shows_the_shift_state_but_the_limiter_still_shows`.
- RL20: on the limiter the gear carries the shared HeroGear 2 Hz pulse (`draw_with` applies `pulsed`); no strobe sits beside the gear (the crown is at the screen's top). At the shift point the gear has its steady `secondary` halo.

- Merge path (orch-retro, 2026-12-16): the branch keeps orch-retro's 32 commits (its own work, the branch was cut from it on purpose) and merges them into `main` with the dash by rule 16. Whichever Retro dash merges first carries them, the rest merge `main` cleanly (same SHAs), and orch-retro's PR #92 then shows merged. The workspace fmt gate covers `tools/asset-forge/src/recipes/glyph_dot_matrix.rs`; if it is not rustfmt-clean it is formatted on this branch before the merge.
