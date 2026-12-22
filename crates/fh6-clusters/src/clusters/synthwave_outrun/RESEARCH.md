# SynthwaveOutrun: research note

Build #39, catalog row 20, category Retro, Target `concept`, family Sci-Fi, views cockpit and hood. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on 2026-11-28 from the source linked in section 10. **Computed** means worked out here with Python 3 from cited or brief values, inputs and numbers shown. **Our reading** is a conclusion or proposal for this dash, open to the direction check. "Unconfirmed" marks a lead step 1 must still check. Pages were read through the PC's built-in browser (Wikipedia, Wikimedia Commons, Jalopnik, Hagerty UK, Toyota's newsroom, PixelatedArcade, the CRT Database, a GitHub gist), three web fetches (Margolin's XY monitor article, the Jankowiak phosphor tables, a halo patent) and the open-source Cannonball engine on GitHub, which reimplements Out Run's original 68000 code routine by routine. Segaretro sits behind a bot check and was not read.

**Staying distinct in the Retro shelf.** `RetroCyber` recreates the Toyota Supra A70 vacuum-fluorescent meter: bare segments on black, a hex control-grid mesh, filament wires, a smoked filter lens. `GlyphDotMatrix` is the LED dot matrix: round dots in dark wells under a red contrast filter. SynthwaveOutrun takes the third display technology of the decade, the **colour raster CRT**: horizontal scanlines whose width grows with brightness, a slot-mask phosphor screen, a thick curved and tinted faceplate with its halo, and a picture that is a scene (horizon, sun, grid) rather than segments or dots. No VFD mesh, no filament lines, no round wells.

## 1. The real display or benchmark

### 1.1 The one benchmark: Sega's Out Run (1986) on its colour raster arcade monitor

The review measures this dash against **the Out Run arcade machine's screen: a colour raster CRT showing the game's low-camera road to a horizon, with its rev bar and speed readout**. The brief's name and its "1980s arcade racing cabinets' horizon framing" point there, and the synthwave subgenre takes its name from the game.

| # | Feature | Label and source |
|---|---|---|
| B1 | Sega, September 1986, designed by Yu Suzuki; a pseudo-3D racer seen from behind a Ferrari Testarossa convertible with "the camera placed near the ground", so road crests hide what lies beyond. | **Cited**, Wikipedia, Out Run |
| B2 | Out Run "provid[ed] the name for a subgenre of synthwave". | **Cited**, Wikipedia, Out Run |
| B3 | Every cabinet has a steering wheel, a stick shift and pedals; four cabinet designs, two upright and two sit-down motion cabinets. | **Cited**, Wikipedia, Out Run |
| B4 | Arcade monitor: horizontal, raster, colour, 320 x 224 at 60.054389 Hz. | **Cited**, PixelatedArcade, OutRun technical specs |
| B5 | The rev counter is 20 steps drawn in 10 text tiles: each tile is off, half lit or fully lit, so the bar advances in half-tile steps. Steps 0 to 9 use the palette the source calls WHITE, 10 to 13 GREEN, 14 to 19 RED; unlit tiles show a blank tile. During the start countdown the revs are boosted by a quarter "so the bar goes further into the red". After a crash the bar shows a separate post-stop value. | **Cited**, Cannonball `ohud.cpp`, `draw_rev_counter` (original routine at 0x6B08) |
| B6 | Colour by tile: 5 white tiles, 2 green, 3 red (the last write to each tile is the odd step). | **Computed** from B5 |
| B7 | Speed is three digit tiles drawn two tile rows tall, with leading zeros blanked. | **Cited**, Cannonball `ohud.cpp`, `blit_speed` (0xBB72) |
| B8 | The gearbox is two-speed (LOW and HIGH): a gear change runs 4 logic ticks, the revs relax by 1/16 per tick, and a hard change can raise wheel smoke. | **Cited**, Cannonball `oferrari.cpp`, `tick_gear_change` |
| B9 | The HUD sits in a fixed text layer above the road; the rev counter is on the bottom text row (address 0x110DB4 lies in row 27 of 28). | **Computed** from B5 (0xDB4 = 3508 bytes, 128 bytes a row); the exact screen position is unconfirmed, step 1 checks a screenshot |

**What makes it recognisable (Our reading, step 1 confirms against a screen photo):** a horizon low in the frame, a road and scenery that scale toward it, a stepped white-green-red rev bar and three chunky speed digits in a corner, and above all the raster CRT itself: visible scanlines, colour from a phosphor mask, bright areas that bloom and soft edges.

### 1.2 The period hardware it is faithful to

The concept is a colour CRT used as a car's meter. That existed:

| # | Real hardware | Label and source |
|---|---|---|
| H1 | **Toyota Electro Multivision** (announced 7 January 1985, Soarer 3.0 GT-Limited automatic): "a full-color CRT display (Type 6 cathode ray tube) that functions as a visual meter", "the first time in the world" in a mass-production car. It shows engine revolutions, shift position, TEMS and ECT patterns, a fuel-efficiency history (average for every 30 s of the past 5 minutes), a maintenance guide, warnings in the upper right corner, and TV or video when parked. | **Cited**, Toyota global newsroom, 1985 release |
| H2 | **Aston Martin Lagonda Series 3**: three dedicated CRTs in the instrument binnacle, driven by a Z80 computer with a custom character set and animated graphical gauges; very unreliable and soon dropped. Earlier Lagondas used gas plasma and solid-state displays, later VFD. | **Cited**, Jalopnik (2014); Hagerty UK |
| H3 | **Buick Riviera Graphic Control Center** (1986): a CRT "with a green and black screen", the first production touchscreen. | **Cited**, Hagerty UK |
| H4 | Other digital dashes of the decade for mood, not technology: Corvette C4 (three LCDs as standard), Nissan 300ZX Z31 (speed as digits and a colourful bar chart), Renault 11 TXE Electronic (a horizontal rev counter), Subaru XT Turbo (a car pictogram flanked by "pavements" lit by boost and tachometer, "like a cross between Tron" and a toy racer). | **Cited**, Hagerty UK |

**Our reading.** The XT Turbo's road pictogram and the Out Run screen are the same idea the brief draws (a road running to a horizon, lit by the engine), and Toyota's Electro Multivision proves a colour CRT could be the meter. The dash is therefore **an Electro Multivision-class colour CRT in the binnacle, running a night-drive horizon in Out Run's grammar**. Better real target: none found. Toyota's own image downloads (section 2) are the closest automotive photo; the Lagonda Series 3 screens have too few readable photos to be the benchmark.

### 1.3 The CRT physics the dash must show

| # | Property | Label and source |
|---|---|---|
| C1 | Colour CRTs use three phosphors behind a shadow mask that lets each beam reach only its own colour. A delta gun lights dot triads; an in-line gun lights stripes through slots. Vertical slots tolerate the Earth's field better. | **Cited**, Margolin, "The Secret Life of XY Monitors" |
| C2 | TV-class tubes of the kind used in arcade monitors are slot-mask with dark-tinted glass, 90 degree deflection (example: a 19 inch Toshiba tube with "Mask: Slot, Tint: Dark", listed as an arcade monitor tube donor). A Commons photo compares a TV's slot array with a PC's dot array at one magnification. | **Cited**, CRT Database; Wikimedia Commons, "CRT pixel array.jpg" (the example tube is from 1998, so the period mask of Out Run's monitor stays unconfirmed) |
| C3 | P22 colour phosphors: red Y2O2S:Eu at 611 nm, green (Zn,Cd)S:Cu,Al at 530 nm, blue ZnS:Ag at about 450 nm, all "short" persistence; ZnS:Ag blue afterglow about 200 ns. | **Cited**, Wikipedia, Phosphor (standard types table) |
| C4 | Monochrome options of the period: P1 green willemite, 525 nm, 1 to 100 ms (Jankowiak gives 20 ms); P31 yellowish green ZnS:Cu, 0.01 to 1 ms (oscilloscopes, monochrome monitors); P3 amber, 602 nm, 13 ms. | **Cited**, Wikipedia, Phosphor; Jankowiak, CRT phosphors |
| C5 | Persistence classes: medium-short is 10 us to 1 ms, medium 1 to 100 ms (to 10%). P22 and P31 are medium-short. | **Cited**, Margolin |
| C6 | A 60 Hz field lasts 16.7 ms (8.3 ms at 120 Hz), so P22 and P31 fade completely inside one rendered frame: a colour CRT leaves no visible trail at frame rate; only P1 (20 ms) leaves about one frame of afterglow. | **Computed** from C3 to C5 |
| C7 | The beam spot grows with intensity: a good model is a separable raised-cosine spot whose width rises with the square root of brightness between a minimum and a maximum, scanned along the line; bright scanlines fatten and close the dark gap, dim ones thin out. Real spots are very bright at the beam and fall off fast; CRTs are "fast rise, slow fall". | **Cited**, Duffey, "Scanline simulation math" (gist) and the Blur Busters comment on it |
| C8 | Halo (halation): light trapped in the faceplate by total internal reflection lands back on the phosphor and draws "a nearly uniformly illuminated area with a clearly defined outer edge" round a bright spot; its diameter is "typically 3.5 times the thickness of the glass" (critical angle about 41 degrees at n = 1.52). | **Cited**, US 4,310,784 |
| C9 | Check: asin(1 / 1.52) = 41.14 degrees; a ray at that angle returns at 2t tan(41.14) = 1.747 t from the spot, so the halo is 3.49 t across. | **Computed** |
| C10 | Curved faceplates (needed against the vacuum) and wide deflection cause pincushion distortion, corrected by yoke magnets on monochrome tubes and by dynamic correction on colour tubes. A thin aluminium layer over the phosphor reflects light forward. Stationary images burn the phosphor; the Amplifone spot killer blanks a stopped beam. | **Cited**, Margolin; Wikipedia, Phosphor |
| C11 | Colour CRT beam spots are about 0.2 mm, monochrome about 0.6 mm. | **Cited**, Wikipedia, Phosphor |
| C12 | Vector monitors draw lines, not raster, and are brighter where the beam moves slowly. Battlezone (1980) shows a flat plane with a mountainous horizon, an erupting volcano and a crescent moon on a black and white vector monitor whose overlay tints the bottom four fifths green and the top fifth red; Atari's colour version is the shadow-mask "Color QuadraScan" (Tempest, Star Wars). | **Cited**, Wikipedia, Vector monitor and Battlezone |
| C13 | The arcade triad pitch of a 1986 19 inch monitor, the faceplate thickness and the tint transmission. | Unconfirmed: no source read gives them; step 1 looks for a Nanao, Hantarex or Wells-Gardner K-series data sheet |

**Our reading of C12.** The rank-5 wireframe ridge is Battlezone's horizon, but a vector tube cannot draw the filled sun, the chrome speed or the gear pad, so the dash keeps one technology, raster, and draws the ridge as a raster line, as Out Run's horizon is.

### 1.4 What the user can change, and the period default

TJS: "Yes and you can change for example needle color etc". The dash has no needle; its parts change like a real CRT's set-up.

| Part | Maps to | Period-correct default |
|---|---|---|
| Phosphor set | `config.extra` `SynthwaveOutrunPhosphor`: `p22`, `p31`, `p1`, `p3` | `p22` colour (Electro Multivision, C3); `p31` is the Riviera's green and black (H3), `p3` amber |
| Sun slat colours | palette `accent` (base) to `secondary` (crown), mapped into the P22 gamut | the brief's ramp; magenta to orange as on the synthwave posters (see open question 2) |
| Grid and ridge colour | palette `primary` at 20% luminance or less | P22 green-cyan |
| Gear glyph | palette `primary_text` on its pad; font role (the user's font) | ink white, Saira Condensed 800 (ExtraBold is in `assets/fonts/saira-condensed`) |
| Speed chrome | `config.extra` `SynthwaveOutrunChrome`: `chrome`, `gold`, `flat` | `chrome` (the brief's band LUT) |
| Shift strip | palette `shift` | the brief's crown strip colour |
| Mask | `config.extra` `SynthwaveOutrunMask`: `slot`, `aperture`, `delta`, `none` | `slot` (C1, C2) |
| Scanline strength | `config.extra` `SynthwaveOutrunScanlines`: 0 to 1 | 0.6 (gap visible on dim content, closed on bright, C7) |
| Glass tint and curvature reflection | `config.extra` `SynthwaveOutrunGlass`: `dark`, `clear`, `none`; palette `glass_tint` | `dark` (C2) |
| Bezel | `config.extra` `SynthwaveOutrunBezel`: `dash` (moulded black plastic hood) or `cabinet` (flat black arcade bezel) | `dash` |
| Brightness and night level | host brightness and `reduced_flash` | full; reduced flash per section 7 |

Random and custom palettes stay allowed. Our reading: map every palette colour into the P22 primaries' triangle (desaturate along the line to white) so a random palette still looks like it came out of a period tube.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page | Saved |
|---|---|---|---|---|
| 1 | Out Run upright cabinet, monitor and bezel in the cabinet | https://upload.wikimedia.org/wikipedia/commons/1/1e/Outrun.jpg | https://commons.wikimedia.org/wiki/File:Outrun.jpg | `D:\FH6\dashes\synthwave_outrun\references\ref_01_out_run_upright_cabinet.jpg` |
| 2 | Out Run sit-down deluxe cabinet | https://upload.wikimedia.org/wikipedia/commons/c/cf/Outrun-sit-down-cabinet.jpg | https://commons.wikimedia.org/wiki/Category:Out_Run_(arcade_racing_game) | `D:\FH6\dashes\synthwave_outrun\references\ref_02_out_run_sit_down.jpg` |
| 3 | Out Run image (555 x 496; step 1 checks whether it is the screen) | https://upload.wikimedia.org/wikipedia/commons/d/d6/Out_Run.jpg | same category | `D:\FH6\dashes\synthwave_outrun\references\ref_03_out_run_image_555.jpg` |
| 4 | Toyota Electro Multivision, Soarer 3000 GT-Limited | https://global.toyota/en/download/8200182 | https://global.toyota/en/detail/7790394 | `D:\FH6\dashes\synthwave_outrun\references\ref_04_electro_multivision_cockpit_1985.jpg` |
| 5 | The Electro Multivision system sheet | https://global.toyota/en/download/8200186 | same release | `D:\FH6\dashes\synthwave_outrun\references\ref_05_electro_multivision_system_sheet.jpg` |
| 6 | Slot array (TV) against dot array (PC) at one magnification | https://upload.wikimedia.org/wikipedia/commons/0/04/CRT_pixel_array.jpg | https://commons.wikimedia.org/wiki/File:CRT_pixel_array.jpg | `D:\FH6\dashes\synthwave_outrun\references\ref_06_tv_slot_array_against.jpg` |
| 7 | Shadow-mask close-up with a cursor | https://upload.wikimedia.org/wikipedia/commons/8/8d/Shadow_mask_closeup_cursor.jpg | https://commons.wikimedia.org/wiki/File:Shadow_mask_closeup_cursor.jpg | `D:\FH6\dashes\synthwave_outrun\references\ref_07_shadow_mask_close_up.jpg` |
| 8 | CRT phosphor close-up | https://upload.wikimedia.org/wikipedia/commons/9/9f/CRT_screen._closeup.jpg | https://commons.wikimedia.org/wiki/File:CRT_screen._closeup.jpg | `D:\FH6\dashes\synthwave_outrun\references\ref_08_crt_phosphor_close_up.jpg` |
| 9 | Spectra of P22 red, green and blue (figure on the page) | https://upload.wikimedia.org/wikipedia/commons/2/29/CRT_phosphors.png | https://en.wikipedia.org/wiki/Phosphor | `D:\FH6\dashes\synthwave_outrun\references\ref_09_spectra_p22_red_green.png` |
| 10 | Battlezone cabinet, small | https://upload.wikimedia.org/wikipedia/commons/b/bb/Atari-bz-arcade.jpg | https://commons.wikimedia.org/wiki/Category:Battlezone | `D:\FH6\dashes\synthwave_outrun\references\ref_10_battlezone_cabinet_small.jpg` |
| 11 | Battlezone at the Musee Mecanique | https://upload.wikimedia.org/wikipedia/commons/4/48/Mus%C3%A9e_M%C3%A9canique_205.JPG | same category | `D:\FH6\dashes\synthwave_outrun\references\ref_11_battlezone_musee_mecanique.jpg` |
| 12 | 1987 Corvette C4 LCD dashboard | https://upload.wikimedia.org/wikipedia/commons/6/63/MMWA_1987_Chevrolet_Corvette-Dashboard.jpg | https://commons.wikimedia.org/wiki/File:MMWA_1987_Chevrolet_Corvette-Dashboard.jpg | `D:\FH6\dashes\synthwave_outrun\references\ref_12_1987_corvette_c4_lcd.jpg` |
| 13 | Lagonda interior (binnacle shape; check which series) | https://upload.wikimedia.org/wikipedia/commons/a/a1/AstonMartinLagonda-interior.jpg | https://commons.wikimedia.org/wiki/File:AstonMartinLagonda-interior.jpg | `D:\FH6\dashes\synthwave_outrun\references\ref_13_aston_martin_lagonda_interior.jpg` |
| 14 | Subaru XT Turbo, 300ZX Z31, Renault 11 and Riviera GCC dashes (article photos) | page only | https://www.hagerty.co.uk/articles/12-favourite-retro-digital-dashboards-volume-one/ | not saved (page only, no image URLs) |

Commons URLs are built from the MD5 of the file name (**Computed**); the PC fetches each and drops any that 404. Drive `references` folder: https://drive.google.com/drive/folders/1Mbz05rTg0sT2wxTOWsjwoID9xZdMas1A (with `SOURCES.md`; no image bytes saved from here).

## 3. How the real thing behaves, with motion notes

- **Start-up.** Out Run: during the start countdown the rev bar is boosted a quarter so it reaches further into the red (B5, **Cited**). A CRT: the heater warms the cathode before any picture (Margolin, **Cited** for the indirectly heated cathode); colour sets degauss at power-on (CRT Database, "Automatic on Power-on", **Cited**). Our reading: boot is (1) a dark tube, (2) the degauss: a brief, small hue wobble over the black glass reflection only, (3) the raster fades in from the scanlines' centres outward (the beam current rising), then the brief's grid in 4 sectors and the sun rising to live rpm. Total 1 s or less; gear and speed live from frame 1.
- **Idle.** One slat lit at 20% luminance or less (brief). The scanlines are thin and the gaps clearly visible because the content is dim (C7). The grid is still when parked (distance does not change).
- **Cruise.** Slats light in the same frame as rpm; the grid scrolls with distance; bright parts (gear, speed bands) show fattened scanlines and a faint halo (C7, C8); dim parts show the scanline structure.
- **Pull to the limiter.** The sun rises slat by slat into a full disc at the shift rpm. As more of the tube lights, the beam spots widen: the sun's slats visibly fill their scanline gaps near the crown. Out Run's bar turns green then red in its last half (B6); the dash's crown strip carries that order.
- **Limiter and shift.** Only the crown strip strobes, 10 Hz at 50% duty (2 Hz breath in gentle mode). The horizon line heats to accent and widens from 1 to 3 px as a brighter beam would (steady). Never flash the sun.
- **Gear change.** Out Run's change takes 4 logic ticks while the revs relax by 1/16 a tick (B8, **Cited**): the sun sinks with the real rpm drop, no extra animation needed; the brief's 1-frame horizon pulse at 4000 px/s takes 0.175 s, about 10.5 frames at 60 Hz, to cross 700 px (**Computed**).
- **Braking.** The grid's near edge ramps toward caution (brief), steady.
- **Drift and lateral G.** Felt lateral G slides the chrome bands' highlight azimuth. The grid bends with the path curvature (section 4).
- **Reverse and neutral.** Reverse scrolls the grid toward the horizon (signed longitudinal velocity). Neutral: gear N; sun follows free revs.
- **Crash.** Out Run shows a post-stop rev value after a crash (B5). The family allows an 80 to 120 ms event glitch; on a CRT that is a convergence jolt (R, G, B shift 1 to 2 px apart and settle), never on the gear.
- **Shut-down.** A colour CRT switched off collapses its raster to a line and a dot (Our reading, common CRT behaviour, unconfirmed by a source here). The host hides a stale stream, so this plays only on `race_on` 1 to 0 and only as a small, dim line (no large flash).
- **Persistence.** No trails at frame rate in P22 or P31 (C6); with `p1` a one-frame afterglow at about 40% is honest.
- **Flicker.** The real tube flickers at 60 Hz; the dash never draws it (flash rules).

## 4. The maths

**Row:** "Perspective of a ground-plane grid: a line at depth z sits f H_e / z under the horizon; on a curve it shifts by kappa z^2 / 2. f = 900 px, eye height 1.2 m: lines at 5, 10, 20 and 40 m sit 216, 108, 54 and 27 px under the horizon."

- **Computed:** 900 x 1.2 / z gives 216.0, 108.0, 54.0 and 27.0 px. **The row checks; no correction.**
- **Computed, the band:** the brief clips the grid to the lower 160 px, so the nearest visible line is at z = 900 x 1.2 / 160 = 6.75 m; the 5 m line (216 px) is outside the band. Tests should assert the visible set starts at 6.75 m.
- **Computed, field of view:** with f = 900 px the cockpit half-width 700 px gives a horizontal field of 75.7 degrees, the hood's 850 px gives 86.7 degrees.
- **Lateral shift on screen:** the ground offset kappa z^2 / 2 projects to x = f kappa z / 2. **Computed:** at v = 30 m/s and yaw rate 0.3 rad/s, kappa = 0.01 per metre and the lines at 10, 20 and 40 m move 45, 90 and 180 px. At v = 3 m/s (the brief's floor) and 0.5 rad/s, kappa = 0.167 and the 40 m line moves 3000 px, far off the window. **Recommended clamp:** |kappa| at most 0.035 per metre keeps the 40 m line within 700 px (1400 / (900 x 40) = 0.0389). This is a note for the catalog row, not a wrong value.
- **Fallback for kappa** from verified fields: lateral acceleration a = v^2 kappa, so kappa = g_lat x 9.81 / max(v, 3)^2, same clamp.
- **Grid scroll:** phase = distance mod line spacing in depth; a parked car's grid is still.
- **Scanlines (C7):** spot width sigma(s) = sigma_max ((1 - sigma_min) sqrt(s) + sigma_min), raised-cosine profile, s in linear light. Tests: two full-white neighbouring lines sum to at most 1; width at s = 0.25 is sigma_max (0.5 (1 - sigma_min) + sigma_min).
- **Halo (C8, C9):** diameter 3.49 t. **Computed:** a 19 inch 4:3 tube is 289.6 mm tall; mapped onto the 520 px cockpit window that is 1.80 px per mm, so a 10 mm faceplate gives a 63 px halo, 12 mm gives 75 px (faceplate thickness unconfirmed, C13).

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Sun slats (14) | `rpm`, `idle_rpm`, `max_rpm`, `shift_rpm` | verified | slat k lights at idle + (shift - idle) k / 14; release 75 rpm lower (hysteresis) |
| Crown strip (16 pods) | `rpm`, `shift_rpm` | verified | fill outside-in; strobe only on the limiter |
| Horizon heat | `rpm` at limiter | verified | steady accent, 1 to 3 px width |
| Gear glyph | `gear` | verified | N, R, 1 to 10+ |
| Chrome speed | `speed`, unit | verified | 3 digits, leading zeros blanked as in Out Run (B7) |
| Chrome highlight azimuth | `g_lat` | verified | felt G, clamped, spring |
| Grid scroll | `race_progress` distance_traveled | decoded, offset confirmed at check C | fallback: integrate signed `velocity` z x dt |
| Grid curvature | `yaw_rate` | decoded, offset confirmed at check C | kappa = yaw / max(v, 3), clamp 0.035; fallback from `g_lat` (section 4) |
| Horizon ridge (120 points) | `position` y | decoded, offset confirmed at check C | sample every 5 m of distance, not every frame; labelled "own elevation"; fallback flat ridge |
| Grid near-edge caution | `brake` | verified | steady ramp |
| Beam drive (bloom width) | luminance of the drawn content | derived | C7 model, no telemetry |
| Boot, shut-down | `race_on` | verified | section 3 |
| Ridge reset | `car_ordinal` | verified | clear the buffer on a new car |

**What the game cannot send** (parts of Out Run, the Electro Multivision and the period CRT dashes), each with replacements; the recommended one is marked.

1. **Out Run's TIME countdown to the checkpoint.** No countdown exists. **Recommended: a lap or race clock from current lap and race time (decoded, offset confirmed at check C), shown only when a lap is running.** Second: a 0-100 km/h timer from speed and timestamp.
2. **SCORE.** The game has no score. **Recommended: an odometer of this drive from distance travelled (decoded, check C).** Never a made-up score.
3. **The course map and route fork.** No map. **Recommended: the car's own breadcrumb from world position X and Z (decoded, check C), drawn as a scanline-thin trail in a corner and labelled as the own trail.** Second: the ridge alone carries "where I have been".
4. **The radio station choice.** No media. **Recommended: a P31-green oscilloscope trace of the engine's firing frequency, rpm / 60 x cylinders / 2 (`cylinders` decoded, check C), MODEL for the waveform shape.** Second: leave it to the ridge.
5. **Electro Multivision maintenance guide and EFI warnings.** Not sent. **Recommended: the upper right corner (where Toyota put warnings) shows real events only: tyre temperature above a set mark, wheel lock or spin from slip ratio with brake or throttle (decoded, check C), each labelled as inferred.** Second: the corner stays dark.
6. **Electro Multivision TV and video when parked.** Not sent. **Recommended: an attract mode after 30 s parked: the tube replays the last recorded pull (rpm, sun and grid from a fixed ring buffer), labelled REPLAY, live data back on the first input.** Second: dim the tube to a standby raster to save burn-in.
7. **TEMS and ECT pattern pages.** Not sent as modes. Recommended: four thin bars of suspension travel (decoded, check C). Second: none.
8. **Fuel-efficiency history.** Fuel is decoded (check C): a 10-bar history of fuel used per distance in 30 s bins, as Toyota drew it, is honest, not a gap. Optional.
9. **Coolant, oil and other temperatures and pressures of the Lagonda and Toyota pages.** Not sent. Covered by 5.
10. **Real sky and scenery** of Out Run's stages. Not sent. The sun from rpm and the ridge from elevation replace it (brief).

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** if shift - idle is under 500 rpm, light one slat at idle and fill the rest only from throttle-free rpm rise; never divide by zero; the strip uses `shift_fraction`.
- **12,000+ rpm and 4,500 rpm diesels:** slats scale with the car; hysteresis 75 rpm suits both (about 0.6% and 2%).
- **EVs:** no idle and one gear: slats from 0, gear shows 1 or D as Signals gives it; the firing-frequency trace hides when cylinders is 0.
- **Reverse:** grid scrolls toward the horizon; gear R in ink (the brief keeps red out of the sun).
- **Neutral:** N; sun follows free revs.
- **Gear above 10:** two digits on the same pad, cap held.
- **mph and km/h:** the unit label follows Signals; Out Run's km/h is the default only for the label style.
- **hp and kW:** unused unless a page shows power.
- **Limiter bounce of about 50 rpm a frame:** 75 rpm hysteresis on each slat and on the strip's last pod.
- **Spikes and crashes:** clamp G for the highlight; the convergence jolt is event-only, at most once a second.
- **Airborne:** position y jumps; the ridge samples by distance and clamps steps to 3 m, so a jump does not draw a spire.
- **Stale or paused stream:** the host hides the dash; the attract mode never runs on a stale stream.
- **Palette extremes and random palettes:** map into the P22 triangle (1.4); keep the sun's luminance caps; red never on a slat.
- **Font swap:** chrome bands, horizon cut and the shear apply to any font's MSDF.
- **Cockpit and hood:** hood 1700 x 400 has less height: grid band and sun radius scale with the window height; scanline pitch stays even.
- **Reduced flash:** strip breath at 2 Hz; horizon pulse off; boot degauss wobble off; no convergence jolt.
- **Colour-only cues and colour vision:** the limiter cue is width plus colour (1 to 3 px); sun stages read by count and height, not hue.
- **Burn-in (CRT and OLED alike, C10):** idle sun dim, the grid moves only when driving, and the attract mode or a standby raster takes over when parked.

## 7. Signature moments

**Limiter (only the strip strobes):**
- A. The brief: crown strip strobes at 10 Hz; the horizon line heats to accent, steady.
- B. **Recommended: A plus beam overdrive.** At the limiter the horizon is drawn with a higher beam current: its scanline spreads from 1 to 3 px and its halo ring appears (C7, C8), steady, so the cue is physical and readable without colour.
- C. The sun's last slat closes the disc and its scanline gaps fill completely (bright content fills its gaps, C7), a steady "full sun".

**Gear change:**
- A. The brief: a 1-frame pulse runs outward along the horizon at 4000 px/s while the sun sinks with the real rpm.
- B. **Recommended: A plus a raster repaint of the gear.** The new glyph is drawn at 60% on frame 1 and a brighter scan band sweeps it top to bottom in 33 ms, as a field is painted; the value is never late.
- C. Out Run's own way (B8): no animation, the bar and sun simply relax with the revs. Kept for reduced-flash mode.

## 8. What it needs from the 4K library

The pre-build (PR #18, branch `claude/project-thread-ib67x9`) made **no kit** for this dash: `kits.rs` lists SynthwaveOutrun among "Dashes with nothing layout-independent to make", PREBUILD.md says its "chrome bevel follows its font atlas", and there is no `assets/clusters/synthwave_outrun/prebuild/manifest.json`. That collides with the asset rule (one bespoke ComfyUI and one bespoke Blender asset, no procedural-only cluster) and with the Retro wish.

Already in the library and usable:
- `chrome_matcap` and `chrome_fresnel` (computed, KineticLiquidMetal and FaradayMandala kits): shading the chrome speed bands from real chrome.
- Saira Condensed TTFs including ExtraBold (`assets/fonts/saira-condensed`); the MSDF atlas is still to bake (brief).
- `assets/scifi/scanline_2px.png`, `scanline_3px.png`: flat multiply masks; they cannot widen with brightness (C7), so the dash computes scanlines analytically and these are fallbacks only.
- `assets/scifi/phosphor_triad.png` (36 x 36, 3 px aperture-grille stripes, made for this dash): that is a Trinitron grille, not the slot mask of TV-class tubes (C1, C2); keep it as the `aperture` option.
- `assets/scifi/plate_synth_sun.png` (2048, an SDXL flat graphic): flat and not 4K; the brief draws the sun procedurally, so it is not used.
- The kit's optical glass (`docs/specs/optics.md`) for the faceplate's reflection and rim.

Library check against the Retro list: the library has no CRT parts (slot-mask phosphor screen, phosphor grain, faceplate halo, tube bezel plastic).

LIBRARY GAP: slot-mask phosphor screen tile, 4096 x 4096 seamless, in-line RGB stripes broken into offset slots at a 6 px triad pitch (2 px per stripe) with a black matrix, plus `delta` dot-triad variant; the realistic colour screen under every lit pixel, at low strength so small text keeps its edges; computed (exact geometry) in asset-forge.
LIBRARY GAP: P22 phosphor screen grain, 4096 x 4096 seamless, the fine powder texture of a settled phosphor coat seen through faceplate glass, greyscale, used as a 3 to 5% modulation of lit areas only; distinct from RetroCyber's VFD `phosphor_grain`; ComfyUI.
LIBRARY GAP: faceplate halation kernel, 256 x 1 radial table: flat disc of diameter 3.49 t with a defined edge (US 4,310,784) for t = 10 mm and 12 mm at 1.80 px per mm; computed.
LIBRARY GAP: CRT faceplate material swatch for Blender, a dark-tinted curved glass with an aluminised phosphor backing seen off (dark charcoal grey, faint specular), 4096 x 4096 reference render with three light azimuths, so the tube reads as glass in the cockpit render; Blender.
LIBRARY GAP: moulded black ABS dash-hood swatch, 4096 x 4096 seamless, the fine stipple grain of 1980s Japanese dash plastic, normal and roughness passes, for the `dash` bezel; Blender (ComfyUI for the grain).

Layout-dependent and not gaps: the tube bezel and hood shape (sized by the board), the sun, grid and ridge (procedural by the brief).

## 9. Departures and open questions for the board

1. **Family dialect.** `docs/design/families/sci-fi.md` puts SynthwaveOutrun in the VFD dialect with RetroCyber. This note proposes a raster CRT dialect so the two cannot be mistaken at thumbnail size. The family spec needs a line for it (lead).
2. **Accent role.** The family reserves magenta accent for shift and limiter, but the brief paints the sun's base in accent. Either the sun takes `secondary` to a new sun role, or the family rule names the sun as the one exception.
3. **Scanline pitch.** A true 224-line raster over 520 px is 2.32 px a line (**Computed**), too fine to show the beam profile on 4K and prone to moire on the WRGB subpixels. Proposed: 4 px (130 lines cockpit, 100 hood), with 6 px as the alternative. Even pitch only.
4. **Mask strength and pitch.** A real triad is finer than a scanline; at 4K it cannot be drawn to scale, so the mask is a faint 6 px texture. The board decides how visible it is at 1:1.
5. **Black.** A switched-off CRT face is grey under room light; at night the lit black is black. The dash keeps OLED black outside lit content and shows the tube only through the glass reflection and the bezel.
6. **Geometry.** Real tubes are adjusted to look rectangular (C10); the content stays rectangular, and the curvature shows in the reflection and in a gentle corner fall-off.
7. **Curvature clamp** 0.035 per metre (section 4).
8. **Ridge sampling** by distance (5 m), not by frame.
9. **The real gear.** Out Run is two-speed LOW and HIGH (B8); the dash shows the real gear number. A LOW and HIGH style label is a possible flourish for two-gear cars only.
10. **Benchmark check.** Step 1 needs one clear photo of the Out Run screen in a cabinet to measure the HUD's position and the scanline look, and one Electro Multivision screen photo (Toyota downloads).

## 10. Sources

**Benchmark and period hardware**
- Wikipedia, Out Run: https://en.wikipedia.org/wiki/Out_Run
- PixelatedArcade, OutRun technical specs: https://pixelatedarcade.com/games/outrun/techspecs
- Cannonball (Chris White), `ohud.cpp`: https://raw.githubusercontent.com/djyt/cannonball/master/src/main/engine/ohud.cpp ; `oferrari.cpp`: https://raw.githubusercontent.com/djyt/cannonball/master/src/main/engine/oferrari.cpp
- Toyota, "Toyota introduces Electro Multivision" (7 January 1985): https://global.toyota/en/detail/7790394
- Jalopnik, "Can We Emulate An Aston Martin Lagonda's CRT Dash?" (2014): https://www.jalopnik.com/can-we-emulate-an-aston-martin-lagondas-crt-dash-1627568648/
- Hagerty UK, "12 of our favourite digital dashboards": https://www.hagerty.co.uk/articles/12-favourite-retro-digital-dashboards-volume-one/
- Wikipedia, Battlezone (1980): https://en.wikipedia.org/wiki/Battlezone_(1980_video_game)

**CRT physics**
- Jed Margolin, "The Secret Life of XY Monitors": https://jmargolin.com/xy/xymon.htm
- Wikipedia, Phosphor: https://en.wikipedia.org/wiki/Phosphor
- Patrick Jankowiak, "Cathode Ray Tube Phosphors Of Interest To The Experimenter" (rev. 20090315): https://curtpalme.com/forum_archived/crt_phosphor_research_20090315.pdf
- Wikipedia, Vector monitor: https://en.wikipedia.org/wiki/Vector_monitor
- A. Duffey, "Scanline simulation math" (gist, with the Blur Busters comment): https://gist.github.com/aduffey/d7468b8068d6124641ff0762c2b373e8
- US 4,310,784, CRT face plate construction for suppressing the halo: https://patents.google.com/patent/US4310784A/enExample
- CRT Database, Toshiba CF19H32: https://crtdatabase.com/crts/toshiba/toshiba-cf19h32

**Photos:** the Commons and Toyota links in section 2.

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row, Retro wish), `docs/design/families/sci-fi.md`, `crates/fh6-clusters/src/clusters/retro_cyber/RESEARCH.md`, `crates/fh6-clusters/src/clusters/glyph_dot_matrix/RESEARCH.md`, `assets/ASSETS.md` (scifi rows), PR #18 `tools/asset-forge/src/prebuild/kits.rs` and `PREBUILD.md`, `docs/TELEMETRY_USAGE_MATRIX.md`.

## 11. Research-ahead (orch-retro, 2026-12-01)

Written by the research-ahead pass before the dash thread starts. It checks sections 1 to 10, adds the photos, the 5-golden notes, the reuse gate, the sibling separation and a proposed board layout. Same labels as above (**Cited**, **Computed**, **Our reading**). Findings and yes/no only.

### 11.1 What was checked, and what changed

Re-read on 2026-12-01: the Toyota 1985 release (H1), Cannonball `ohud.cpp` (B5 to B9), the Wikipedia Out Run page (B1 to B3, image list), Jalopnik "Toyota Put A TV In Your Dash Back In 1985", Toyota's three 1985 press images, and Wikimedia Commons (search and file pages). Not re-read today, so they stand as Cited on 2026-11-28 only: Margolin, Jankowiak, Duffey's gist, US 4,310,784, the CRT Database, the Wikipedia Phosphor and Vector monitor pages, PixelatedArcade, Hagerty UK.

Corrections and additions:

1. **Out Run's own picture is daylight, not a night sunset.** The stage-1 capture (ref_15) shows a blue sky with white cumulus, a beach, palms and a grey road (**Cited**, ref_15). The magenta sunset, chrome type and wire grid are the later synthwave poster grammar named in the brief's references, not the 1986 game. **Our reading:** the dash keeps the brief's night horizon as its concept, and takes from Out Run only what is really there: the low horizon, the corner HUD (rev cells and speed digits) and the raster tube. Section 1.1's "night-drive horizon in Out Run's grammar" should be read that way.
2. **B9 confirmed (HUD position).** The speed and rev bar sit in the bottom-left corner, the rev bar on the bottom text row under the speed; TIME, SCORE and LAP run along the top; STAGE sits bottom right (**Cited**, ref_15). The "unconfirmed" in B9 is closed.
3. **B5 and B6 refined.** Re-read: the loop runs i = 0 to 0x13 and advances the tile address only on odd i, so 10 tiles carry 20 cells (**Cited**, `ohud.cpp`). In cells: 10 white (i 0 to 9), 4 green (10 to 13), 6 red (14 to 19) (**Computed**). The screen capture shows the cells as separate small boxes, 10 pale, 4 green, then red (**Cited**, ref_15 and ref_19). B6's "5 white, 2 green, 3 red tiles" is the same thing counted in tiles; the build should count cells.
4. **HUD colours sampled** from ref_15 (a capture downscaled from 320 x 224 to 377 x 263, so edges are blended and every hex is approximate, **Our reading** on accuracy): speed digits red `#FB2808` with a black drop shadow, blocky segment-like shapes; "km/h" orange `#FBBA59`, italic; white cells `#D3E3F3` / `#C3D3E3`; green cells `#92E3B2` / `#A2F3C3`; the first red cell reads pink `#E3B2C3` in the downscale (the hardware RED palette value is unconfirmed).
5. **H1 size.** Toyota's release says "Type 6 cathode ray tube" and gives no size (**Cited**, Toyota). Jalopnik gives a 6-inch (152 mm) CRT, a ¥200,000 option on the automatic 3.0GT-Limited, TV only with the parking brake on and the lever in P or N (**Cited**, Jalopnik).
6. **What the Electro Multivision really drew** (**Cited**, ref_04 and ref_05, Toyota's 1985 system sheet, black-and-white press images): the CRT is the left window of a two-window binnacle; the right window is a separate digital panel with large segment speed digits ("98 km/h"), a 10-step fuel bar and a temperature bar, a twin-trip odometer strip under it and a strip of warning symbols at the foot. CRT page 1: "TACH" with the rpm as a number, a rising staircase bar on a square grid scaled 0 to 8 x1000, a vertical P R N D 2 L column with the selected letter boxed, and TEMS and ECT mode labels on a bottom row. Page 2: a horizontal bar tach 0 to 8 above a 5-minute fuel-use history grid. Page 4: CHECK ENGINE, CHECK ECT and similar boxed warnings. CRT type is a rounded geometric sans in capitals for English labels (**Our reading** from the images). The speed panel's technology (VFD or LCD) is not stated (**open**).
7. **A lit Electro Multivision tube** (ref_16, Toyota Crown JZS155, 1995 to 1999, a later and centre-stack version): a dark-tinted faceplate deep in a black moulded recess, a bright reflection band along the recess's top lip, visible phosphor noise, and a boot screen in **chrome-lettered type with a reflection** (**Cited**, photo). Sampled: recess plastic `#131418`, recess top lip `#546283`, the blue field `#3D5E8A`, the white field `#F3F4F6`, chrome letter mid band `#8097C3`. **Our reading:** chrome lettering on a car's colour CRT is period-true for the 1990s Electro Multivision; no 1985 photo shows it.
8. **The cabinets.** ref_01 is a sit-down cabinet, not an upright as its file name says; ref_03 is the deluxe motion cabinet in play, not a screen capture (closes ref 3's "check whether it is the screen"). Both cabinets carry a physical analogue tach and speedometer pod under the monitor (**Our reading** from the photos). Not to copy: TJX rejected speed shown twice (PorscheAnalog, 2026-12-01).
9. **Lagonda photos.** ref_13 shows the touch-pad interior (**Our reading:** a Series 2, not the Series 3 CRT car; it shows no lit display). ref_18 is a 1984 Lagonda with its binnacle removed. No free photo of a lit Lagonda Series 3 CRT was found. ref_12 (Corvette C4) shows its LCDs switched off. These three stay mood-only (H2, H4).
10. **Maths re-checked** (**Computed**): 900 x 1.2 / z = 216, 108, 54, 27 px; 2 atan(700/900) = 75.7 deg and 2 atan(850/900) = 86.7 deg; clamp 1400 / (900 x 40) = 0.0389; asin(1/1.52) = 41.14 deg, 2 tan(41.14 deg) = 1.747, halo 3.49 t; a 19 inch 4:3 tube is 0.6 x 482.6 = 289.6 mm tall, 520 / 289.6 = 1.80 px per mm, 3.49 x 10 x 1.80 = 63 px. All of sections 4 and 1.3 C9 hold.
11. **Envelope (correction to the brief's numbers, not to its sizes).** The cockpit envelope is 1440 x 560 at local (-720, -320), the hood's 1760 x 400 at (-880, -220) (**Cited**, `data/design_tokens.json` layout). The brief's 1400 x 520 and 1700 x 400 windows fit; the hood window has no room for a bezel taller than 0 px, so the hood bezel must sit inside the 400 px (11.6).
12. **Section 9 item 10** is closed for Out Run (ref_15) and for the Electro Multivision layout (ref_04, ref_05); a lit colour photo of the 1985 meter page is still missing (ref_16 stands in for the tube). **C13** (1986 arcade monitor triad pitch, faceplate thickness, tint) stays open.

### 11.2 Photos on D:

`D:\FH6\dashes\synthwave_outrun\references\` holds 19 images, ref_01 to ref_19, with `SOURCES.md` (file, what it shows, URL, licence, pixels), the Drive's `SOURCES_drive_2026-11-28.md` and `FETCHED.md`. Rows 01 to 13 are copies of the Drive folder. New on 2026-12-01: ref_04 (Electro Multivision cockpit, 1577 x 1027), ref_05 (system sheet, 1615 x 1605), ref_14 (Soarer GT-Limited, 1922 x 1057), ref_15 (Out Run stage 1 capture, 377 x 263, non-free, reference only), ref_16 (lit Crown EMV, 2048 x 2048, CC BY 4.0), ref_17 (Soarer Z30 interior, context only, CC BY 2.0), ref_18 (1984 Lagonda, binnacle out, CC BY-SA 2.0), ref_19 (ref_15's HUD at 8x, derived). Not fetched: the Hagerty article photos (no image URLs), a lit 1985 meter page in colour, a lit Lagonda Series 3 CRT, an arcade monitor data sheet.

### 11.3 5-golden benchmark inspection (DESIGN_BAR section 1)

Viewed: `LiquidGlass_01_idle.png`, `PorscheAnalog_01_idle.png`, `BoschDdu_01_idle.png`, `Gt7HoodPro_hood_01_idle.png`, `RetroCyber_01_idle.png`, `RetroCyber_hood_01_idle.png`.

- **LiquidGlass.** Takes: true black between parts, and light that lives under a real optical surface; here the faceplate glass (`OpticalGlass`) carries one studio reflection over the raster. Avoid: separate floating drops or capsule pills; the tube is one window.
- **PorscheAnalog** (TJX 2026-12-01: "amater hour"). Avoid, point by point: no overlapping parts (sun, gear pad and speed keep clear margins), no plastic-looking bezel (the bezel is moulded ABS with a real stipple and one soft reflection, ref_16), no flat face (the tube has a curved faceplate reflection and a corner fall-off), no lens over the tach (the gear pad is a dimming of the raster, not a lens on the sun), and no speed shown twice (no cabinet gauge pod).
- **BoschDdu.** Takes: tabular discipline in the bottom HUD row (odometer, lap clock) and hardware-ordered shift cells. Avoid: its tile grid and housing.
- **Gt7HoodPro.** Takes for the hood: daylight legibility from black keylines and a compact plinth, and a strip that stays dark until its band. Avoid: a long empty bar.
- **RetroCyber** (the sibling to stay away from). Its golden shows a chamfered housing with a bright rim, a cyan rising segment staircase with numerals, ghost 888 seven-segment speed, a segmented gear on black, bar columns and labels under a rule. Avoid all of it: no seven-segment digits, no ghost segments, no staircase arc, no chamfer, no cyan-on-black VFD look. SynthwaveOutrun's look comes from a raster picture (scanlines, slot mask, a scene with a horizon) inside a moulded tube recess.

### 11.4 Kit and prebuild reuse gate (pre-Penpot)

- `KPR1`: yes. `assets/clusters/synthwave_outrun/` does not exist (no prebuild, no manifest); `PREBUILD.md` says "SynthwaveOutrun's chrome bevel follows its font atlas" and `tools/asset-forge/src/prebuild/kits.rs` lists it with the dashes that have nothing layout-independent to make; the Drive folder holds only `references\`; `tools/asset-forge/src/recipes/synthwave_outrun.rs` is the empty registered stub.
- `KPR2`: yes. Mapping: grid and ridge on `fh6_kit::perspective` (`Camera25`, `RoadCurve`) and `sd_polyline` in `shape.wgsl`; sun slats on `Shape` SDF bars with `anim::Hysteresis` per slat; crown cells on `shape::SegmentedBar` or `common::shift` pods with `anim::Strobe` / `StrobeClock` for the limiter; faceplate on `paint::OpticalGlass` with `Environment`; bloom for the beam spread on `bloom.wgsl`; gear dimming pad on `pool.wgsl` / `glass_plate::dimming_pad`; chrome speed on the shared `chrome_matcap.png` and `chrome_fresnel.png` (`kinetic_liquid_metal/prebuild/computed/`, also copied under `faraday_mandala/prebuild/computed/`); spring for the chrome highlight on `anim::Spring`; brand zone on `logo::CarLogo`. No kit primitive draws a brightness-dependent scanline profile or a slot mask: both are new (`KPR5`).
- `KPR3`: yes. Reuse: `common::hero_gear::HeroGear` (Saira Condensed 800 gear), `common::speed::TabularSpeed` as the layout base for the chrome speed, `common::shift` (`draw_pod`, `LimiterCue`), `common::label` (`micro_label`, `logo_zone`, `metric`), `common::glass_plate::dimming_pad`, `common::race` / `LapTracker` for the lap clock when present on `main`, `housing.rs` (`shown`) for the bezel option, `review.rs` (`STATES`, `sequence_frame`). Do not reuse `common::seg7` (its `Seg7Number` and `draw_scanlines` are RetroCyber's VFD language; `draw_scanlines` is a fixed-width mask, C7 needs width that grows with brightness).
- `KPR4`: NOT ASSESSED (no recipe yet). Plan: the moulded ABS recess and the faceplate swatch through `hero/` (`Mat`, `Part`, `Rig`, `geom`), the phosphor grain through `hero/sdxl.rs`, no hand-rolled bpy.
- `KPR5`: yes, with these justified departures for the build thread to write up: (a) an analytic scanline beam profile (C7, Duffey), because the kit's and `seg7`'s scanlines are fixed-width; (b) a slot-mask tile, computed, because `phosphor_triad.png` is an aperture grille; (c) a faceplate halo kernel (C8, US 4,310,784), to add to `docs/specs/optics.md` with its source first.
- `KPR6`, `KPR7`: NOT ASSESSED (no code yet).
- `KPR8`: yes, vetted at 1:1 on 2026-12-01. `assets/scifi/phosphor_triad.png` (36 x 36): tiles seamlessly in x, but has a dark horizontal row at every tile edge, a 36 px banding that no real aperture grille has (a grille has one or two damper wires across the whole screen); and it is a grille, not the slot mask of ref_06. Reject for the default; usable only for the `aperture` option after the dark row is removed. `assets/scifi/plate_synth_sun.png` (2048 x 2048, SDXL): a neon poster sun with blurred, uneven line edges and soft artefacts at 1:1, not 4K, and flat stylised UI against the Retro wish. Reject. `scanline_2px.png` and `scanline_3px.png`: fixed-width masks; fallback only (section 8). `holo_floor_grid.png`, `grid_*_2k.png`: not used (the grid is analytic).
- `KPR9`: NOT ASSESSED (no SDXL job yet). For the phosphor grain and ABS stipple prompts: raw material only ("settled phosphor powder coating under glass, fine grain", "moulded black ABS plastic, fine stipple texture"); never "screen", "display", "dashboard", "gauge" or digits.
- Findings: `assets/scifi/phosphor_triad.png` has a 36 px dark banding row, smallest fix: compute the mask in asset-forge (section 8 gap 1) and drop the triad from the default path. `assets/scifi/plate_synth_sun.png`: unused, leave it out of the dash.

### 11.5 Sibling separation

PorscheAnalog is five overlapping round needle dials with a gear lens over the tach; SynthwaveOutrun has no dial and no needle, one rectangular raster window. SkylineR34Mfd is a round rendered tach with floating MFD tiles (bar and line graphs on an LCD); here the rpm is a scene (the sun) and there are no tiles. RetroCyber is a VFD: chamfered bezel, cyan segment staircase arc, ghost 888 seven-segment speed, octagonal gear bay; here there are no segments at all: the picture is a raster scene with scanlines and a slot mask, the speed is a chrome glyph, the gear a type glyph on a dimming of the picture. HakosukaS20 is two large mechanical dials with number drums and four small gauges; nothing mechanical here. GlyphDotMatrix builds everything from round LED dots on a pitch; here nothing is a dot, and the screen texture is vertical slots under horizontal scanlines. GtrNismoMfd is a central machined-ring tach with six assignable gauge slots; here there is one picture and no slots. ZNismoSport is a screen tach with the red zone at 12 o'clock and three hooded needle pods above it; here no dial and no pods. SynthwaveOutrun is the only Retro dash whose rpm is a landscape (a sun rising over a horizon) on a colour CRT.

### 11.6 Proposed board layout (Our reading, for the Penpot board)

**Period technology:** one colour raster CRT (Electro Multivision class, H1) seen through a dark-tinted curved faceplate, set deep in a moulded black ABS recess with a lit top lip, as in ref_16. Everything drawn is light from the tube: scanlines (4 px pitch, C7 width model), a faint slot mask (ref_06 geometry, 6 px triad), phosphor grain at 3 to 5% on lit areas, a faint halo round the brightest parts (C8). Black outside lit content stays `#000000` (OLED); the tube shows itself only through the faceplate reflection and the recess.

**Rank order:** 1 gear, 2 speed, 3 the sun (rpm) with the crown cells (shift light), 4 grid, 5 ridge and the HUD row.

**Cockpit** (anchor (1920, 1835); local px, 4K absolute in brackets):

| Zone | Rank | Local rect / point | 4K absolute | Technology and look |
|---|---|---|---|---|
| Recess bezel (moulded ABS) | - | (-720, -320) to (720, 240), 1440 x 560, 20 px wall, corner radius 28 | x 1200-2640, y 1515-2075 | stippled black ABS `#131418` at 20% luminance or less, one soft top-lip reflection (ref_16); `housing::shown` |
| Tube aperture | - | (-700, -300) to (700, 220), 1400 x 520 | x 1220-2620, y 1535-2055 | dark-tinted faceplate, `OpticalGlass` reflection band along the top, corner fall-off |
| Horizon line | 3 | y -40, x -700 to 700, 1 px | y 1795 | one bright scanline; 1 to 3 px beam overdrive at the limiter (section 7 B) |
| Crown cells (shift light) | 1 | 16 cells, (-370, -290) to (370, -254), 36 px tall | x 1550-2290, y 1545-1581 | raster cells, filled left to right in Out Run's order: 8 white, 3 green, 5 red (B5 scaled to 16, **Computed** 10/4/6 x 0.8 = 8/3.2/4.8); strobe 10 Hz on the limiter only |
| Sun (rpm) | 3 | centre (0, -40), r 170, 14 slats, y -210 to -40 | x 1750-2090, y 1625-1795 | lit raster slats bottom-up, gaps 4 px narrowing to the crown; bright slats fatten their scanlines (C7) |
| Gear | 1 | cap 210, centre x 0, cap top -215, baseline -5 | y 1620-1830 | Saira Condensed 800, 10 deg shear, phosphor white on a feathered dimming of the raster (no lens, no box) |
| Speed (chrome) | 2 | cap 104, x +300 to +620, cap top -92, baseline +12 (horizon at mid-cap) | x 2220-2540, y 1743-1847 | chrome-band type with the horizon cut, as the lit EMV boot type (ref_16); unit label "km/h" or "mph" italic below at +40 |
| Grid | 4 | y -40 to +120 (160 px band), full width | y 1795-1955 | hairline raster lines at 20% luminance or less, unglowing; nearest line 6.75 m |
| Ridge | 5 | y -80 to -40, x -700 to -200 and +200 to +700 | y 1755-1795 | one raster line of own elevation, dim |
| HUD row | 5 | y +140 to +200 | y 1975-2035 | Out Run's bottom text row: odometer of this drive left (x -680 to -300), lap clock only when a lap runs, tabular |
| Warnings corner | 5 | (+520, -290) to (+680, -250) | x 2440-2600, y 1545-1585 | EMV's upper-right corner (H1): real inferred events only, dark otherwise |
| Logo zone | 5 | (-680, -290) to (-460, -250) | x 1240-1460, y 1545-1585 | `logo_zone`, brand or driver name, raster-drawn, dim |

**Hood** (anchor (1920, 1760); envelope 1760 x 400; no recess hood, a thin flat black cabinet-style bezel):

| Zone | Rank | Local | 4K absolute | Note |
|---|---|---|---|---|
| Bezel | - | (-880, -220) to (880, 180), 8 px wall, black keyline | x 1040-2800, y 1540-1940 | daylight legibility (Gt7HoodPro lesson) |
| Tube aperture | - | (-850, -212) to (850, 172), 1700 x 384 | x 1070-2770, y 1548-1932 | scale s = 384/520 = 0.74 (**Computed**) |
| Horizon | 3 | y -40 | y 1720 | |
| Crown cells | 1 | 16 cells, (-370, -206) to (370, -178), 28 px | x 1550-2290, y 1554-1582 | |
| Sun | 3 | centre (0, -40), r 126 | x 1794-2046, y 1594-1720 | |
| Gear | 1 | cap 150, cap top -170, baseline -20 | y 1590-1740 | |
| Speed | 2 | cap 80, x +380 to +640, cap top -80, baseline 0 | x 2300-2560, y 1680-1760 | horizon at mid-cap |
| Grid | 4 | y -40 to +78 (118 px) | y 1720-1838 | |
| HUD row | 5 | y +100 to +150 | y 1860-1910 | odometer, lap clock |
| Scanlines | - | 4 px pitch, 96 lines | | even pitch only |

**Default colours** (P22 gamut; Our reading unless marked): gear and labels phosphor white `#F3F4F6` (ref_16 white field); sun ramp base magenta `#E8357F` to crown amber `#FFB347` (open question 2 of section 9 still decides the role); crown cells white `#D3E3F3`, green `#92E3B2`, red `#FB2808` (Out Run's own HUD values, ref_15/ref_19); grid and ridge P22 green-cyan `#2FB8A0` drawn at 20% luminance or less; speed chrome bands from `#8097C3` mid (ref_16) through the chrome matcap, with `#FB2808` as the `flat` option (Out Run's red speed digits); recess plastic `#131418`; faceplate reflection tint `#546283` at low alpha.

**OSD keys** (Retro rule; the dash has no needle, so "needle colour" maps to the lit-object colour, the sun):
- `SynthwaveOutrunPhosphor`: `p22` (default), `p31`, `p1`, `p3` (display colour as a different tube phosphor, C3 C4)
- `SynthwaveOutrunSun`: palette `accent` to `secondary` ramp, default as above (the "needle" equivalent: the rpm object's colour)
- `SynthwaveOutrunChrome`: `chrome` (default), `gold`, `flat`
- `SynthwaveOutrunMask`: `slot` (default), `aperture`, `delta`, `none`
- `SynthwaveOutrunScanlines`: 0 to 1, default 0.6
- `SynthwaveOutrunGlass`: `dark` (default), `clear`, `none` (the "face colour" equivalent: the faceplate tint)
- `SynthwaveOutrunBezel`: `dash` (default, moulded recess), `cabinet` (flat black)

Every choice keeps gear, speed and crown cells above the blur gate; the P22 triangle mapping (1.4) applies to random palettes.

**What the board must get right:** the picture must read as a lit CRT (scanline width varying with brightness, slot mask visible only at 1:1, faceplate reflection), not as neon vector UI; no seven-segment shapes anywhere; gear, sun and speed never overlap each other's glyph bounds; the idle state shows one dim slat and a still grid; the hood version still reads in daylight.

### 11.7 What the build thread can now skip

- Fetching the references: all 19 images and `SOURCES.md` are on D:; copy them to the Drive folder's `references\` when the Drive copy is next written.
- Finding the Out Run HUD position and colours (11.1 items 2 to 4) and the Electro Multivision page layout (item 6).
- Re-checking the maths of sections 1.3 and 4 (item 10).
- The 5-golden inspection (11.3) and the pre-Penpot reuse gate `KPR1` to `KPR3`, `KPR5`, `KPR8` (11.4); it still runs `KPR4`, `KPR6`, `KPR7`, `KPR9` later.
- Vetting `phosphor_triad.png` and `plate_synth_sun.png` (both rejected for the default).
- The sibling-separation paragraph (11.5).

Still open for the thread: the family dialect line in `sci-fi.md` (9.1), the sun's colour role (9.2), the crown cells' fill order (left to right as Out Run, against the family's outside-in; 11.6), the speed panel technology of the 1985 EMV, a lit colour photo of the 1985 meter page, and C13.

## 22 December 2026 · Correction to the reference set and the R4f measurements

Use reference 16, the Crown, for the black plastic recess only. The screen there appears to be a flat liquid crystal. Its exact panel is unconfirmed. The measured bow and the inverted image on the upper wall come from 01, the upright arcade tube. Its 2.8% arch informs the shallower 24 px over 1328 px in the cockpit study. A slice of a sphere of radius 3092 px falls approximately 80 px at 700 px from the centre, and 11 px at 260 px. These are dimensions behind the mask. The opening itself is narrower.

Reference 19 has ten white, four green and six red cells. On fourteen slats the same shares give seven, three and four pairs of tips. These colours stay the same across brands. The lit tips count upward as the disc rises. The top three become bright at shift, then dim on hold. Only the centre of the top slat switches at the limiter. The mask and brightness still need a check in motion. See proof4f/stages19.png and proof4f/recess16.png in boards/r4_codex.

The larger live figures in the corners improved the worst readings. In R4f the compact layout uses a 52 px cap for these figures, with 36 px in the cockpit and 40 px on the hood. The bright bonnet is a simulated test surface. It provides no evidence about actual tinting in the car.
