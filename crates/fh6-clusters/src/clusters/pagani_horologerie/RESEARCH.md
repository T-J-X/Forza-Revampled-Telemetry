# PaganiHorologerie: research note

> **Read "Measured on real cars (build thread, 2026-12-22)" near the end first: it wins over everything above it.** The section "Step 1 completed ahead" comes second (dial sides, the gear drum in place of a date window, the console gauges); its angles and scales are superseded. Both replace the older text in sections 1 to 9.

Build #34, catalog row 8, category Hypercar, Target `recreation`, family Classic Analog, view cockpit only. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

**Labels.** **Cited** means the fact was read on the named page on 2026-11-28 (the link is given). **Photo** means it was seen in a named reference photo (section 2) opened in the PC browser on 2026-11-28; the crops were small (a main dial is about 180 px wide in photo 1), so every Photo point says what step 1 must confirm at full size. **Computed** means it was worked out with `python3`, inputs and numbers shown. **Our reading** is a conclusion or idea for this dash, open to the direction check. "Unconfirmed" says what no source settled. The leads file `hypercar-clusters.json` was written from memory and was used only as a list of things to check: its claim that Hagerty reports a black anodised cluster is **not on the Hagerty page** (read today), so the brief's black anodised case rests on nothing.

**Which Pagani.** The category note asks step 1 to name the car. **Our reading: the Utopia (2022) cluster is the target.** It is the only Pagani whose maker says every dial "subtly reveals part of its mechanism as if it were revealing the skeleton movement" ([Pagani, Utopia page](https://www.pagani.com/pagani-utopia/)), which is the brief's idea. The game has no Utopia but has the 2009 Zonda Cinque, 2010 Zonda R, 2016 Huayra and 2021 Huayra R (`assets/car_brands/car_brands.json`). The Zonda and Huayra share the Utopia's grammar (two large round dials, rpm and speed, around a small central display), so a Zonda or Huayra driver still recognises the family (section 1.3).

## 1. The real display

### 1.1 Feature inventory (Utopia)

| # | Feature | Label and source |
|---|---|---|
| R1 | **All instruments analogue, each showing part of its mechanism**: "each of the easy-to-read dials subtly reveals part of its mechanism as if it were revealing the skeleton movement". "No screens apart from the minimal display in front of the driver." | Cited: [Pagani, Utopia page](https://www.pagani.com/pagani-utopia/); [Pagani press contents PDF](https://pagani.com/app/uploads/2022/09/Pagani-Utopia_Contents_ENG.pdf) |
| R2 | **The mechanism shows through small portholes**: "The analogue instruments feature small portholes through which you can view their inner workings, as you would the back of a fine Swiss watch." | Cited: [evo, R. Meaden, 2025](https://www.evo.co.uk/pagani/utopia/207610/pagani-utopia-2025-review-ps22m-huayra-successor-nails-the-hypercar-formula). Photo 1: one round porthole low in each main dial, near 6 o'clock, with a toothed wheel inside. Confirm what moves in it |
| R3 | **Binnacle: a floating crescent of machined aluminium** that moves with the steering column. "Floating crescent-shaped instrument binnacle" (evo); "brings the instrument binnacle along for the ride" (Top Gear). | Cited: evo; [Top Gear interior, O. Marriage, 2024](https://www.topgear.com/car-reviews/pagani/utopia/interior). Photo 1: the bezels and the crescent carry fine linear fluting (fly-cut ribs) in bright aluminium, with a brow over the screen |
| R4 | **Two main dials at the edges, the screen between.** "That screen ... has elbowed the rev counter and speedo to the edges"; "a single screen, elbowing its way to prominence between the two glorious main dials"; "a digital display between the analog speedometer and tachometer". | Cited: Top Gear interior; [Top Gear big read, 2024](https://www.topgear.com/car-news/big-reads/driving-a-baroque-theatre-testing-v12-manual-pagani-utopia); [CarExpert](https://www.carexpert.com.au/car-news/pagani-utopia-revealed) |
| R5 | **Rev counter on the LEFT, speedometer on the RIGHT** (the brief has them the other way). Left dial numerals run 1 to 8 with a red sector from about 7; right dial numerals rise in 20 km/h steps (60, 80, 100 at the top, 260 to 320 down the right). | Photo 1 (Utopia Roadster press photo). Unconfirmed on the coupe and on left-hand versus right-hand drive: step 1 checks photo 2 at full size |
| R6 | **Dial face**: a dark outer chapter ring carrying white numerals and ticks; inside it a large recessed centre in brushed or spun silver metal falling to a polished domed hub; a small PAGANI plaque on the upper centre; the porthole below. | Photo 1; Our reading of a small crop, confirm finish (spun, sunray or bead-blasted) at full size |
| R7 | **Needles**: slim, silver-white, long, from the domed polished hub; both rest near 7 o'clock at zero. | Photo 1. Tail length, counterweight and tip colour unconfirmed |
| R8 | **Rev counter geometry** (Our reading from photo 1): 0 near 7 o'clock, 3 at about 10, 5 just past 12, 7 near 3 o'clock, so about 30° per 1,000 rpm and about 240° for 0 to 8,000. | Computed from that reading: 6,700 rpm sits at +51° from 12; unconfirmed |
| R9 | **The screen** (portrait-ish TFT, colour): photo 1 shows date and time, tyre temperature and pressure for each corner round a car outline ("26 °C 2.25 bar"), a small bar scale "70° 100° 130°", a gear or speed figure; photo 2 shows "COMFORT", trip and consumption. Motor1: it carries navigation, tyre pressure and temperature, powertrain information and audio; Top Gear: dynamic info, mood lighting and CarPlay, run by a clickwheel. | Photo 1, 2; Cited: [Motor1 interior, A. Carmone, 2024](https://www.motor1.com/news/735286/pagani-utopia-interior-technology-analysis/); Top Gear interior |
| R10 | **Typography**: "bespoke typefaces" throughout. The dial numerals look like an upright regular-weight sans with open forms. | Cited: [Motor1 first drive, K. Kinard, 2024](https://www.motor1.com/reviews/729242/pagani-utopia-review-first-drive/). The closest font match is unconfirmed; step 1 measures stroke and width from photo 1 |
| R11 | **Night lighting**: instruments lit cool white with a lavender-blue cast; a glowing light line outlines the console pod; lit rings round the tunnel controls. Pagani: "a luminous aura that creates a pleasant and relaxing environment"; CarExpert: "illumination surrounding all the main control pods". | Photo 3, 4; Cited: Pagani PDF; CarExpert. Colour temperature is Our reading |
| R12 | **Binnacle details**: a PAGANI wordmark under the screen and a round button marked LIFTER (the nose lift) under the left dial. | Photo 1 |
| R13 | **Four more round gauges** in a row on the centre stack above a row of toggles with a red centre switch, then three climate rotaries labelled DIRECTION, TEMPERATURE and FAN SPEED. GENROQ: "the tachometer, oil temperature gauge and other meters are analogue". Which four quantities they read is unconfirmed beyond oil temperature. | Photo 2; Cited: [Motor-Fan / GENROQ, 2024](https://motor-fan.jp/article/98786/) |
| R14 | **Materials round the dials**: "Almost everything you look at is machined aluminium", 777 machined parts; parts "anodised or polished ... more akin to jewellery". | Cited: Top Gear interior |
| R15 | **Exposed gear linkage** and a red START button at the base of the stack. | Cited: Pagani page ("the gear lever mechanism is still exposed"); Motor1 first drive; Photo 4, 5 |
| R16 | **Engine facts the scale needs**: 6.0 l twin-turbo V12, 635 kW (864 PS) at 6,000 rpm, 1,100 Nm from 2,800 to 5,900 rpm, limiter 6,700 rpm, 7-speed Xtrac manual or automated manual, rear drive, top speed 217 mph. | Cited: Pagani PDF; Motor1 first drive; evo |
| R17 | **Drive modes** Comfort, Sport, Race, Wet, plus Supersoft for the dampers. | Cited: evo |

### 1.2 What no source settles (step 1 checks the photos and a video)
- Speedometer end value (20 km/h steps suggest 360 or 400 km/h; **Computed** 217 mph = 349.2 km/h) and the rev counter's red-sector start.
- What turns inside the portholes, and whether it moves with the needle (a geared train) or is decorative.
- Needle tail, counterweight and tip; whether the numerals are printed, applied or backlit; the face colour of other cars (photo 2's coupe dial faces read darker and bluer than photo 1's).
- Start-up behaviour: settled by the start-up film (section "The start-up film").

### 1.3 Lineage (Zonda and Huayra, both in the game)
- **Zonda C12 S and Cinque**: "a simple oval binnacle", large analogue road and engine speed dials, a fuel gauge to the left, water temperature to the right, warning lights at the right, and "a digital screen" at the base of the binnacle; natural aluminium on the C12 S, gloss black on the Cinque. Cited: [Supercar Nostalgia, C12 S](https://supercarnostalgia.com/blog/pagani-zonda-c12-s); [Cinque](https://supercarnostalgia.com/blog/pagani-zonda-cinque).
- **Huayra**: "a round tachometer and speedometer dial set on either side of a small, flat multi-function display", "other smaller dials set below", "Everything is brightly polished metal", day contrast "rather lousy", at night "a rainbow's choice of colors". Cited: [Autoblog 2014 review as reposted on ClubLexus](https://www.clublexus.com/forums/car-chat/758268-review-2014-pagani-huayra.html).
- **Our reading:** the constant Pagani grammar for 25 years is two big round dials round a small screen, satellites for fuel and temperature, everything in bright machined metal. The Utopia adds the portholes and the crescent. Building the Utopia keeps every in-game Pagani recognisable.

## 2. Reference photos

All are Pagani press images. Photos 1 to 5 were viewed; 6 to 10 are listed for the PC and step 1 (content unknown).

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Roadster driver's view: crescent binnacle, rev counter left, speedometer right, TFT with tyre data, LIFTER button, portholes | https://cdn.motor1.com/images/mgl/JOBe2K/s1/pagani-utopia-roadster-020300-volante.jpg | [Motor1 735286](https://www.motor1.com/news/735286/pagani-utopia-interior-technology-analysis/) |
| 2 | Coupe dashboard by day: screen in COMFORT, four console gauges, toggles, three climate dials | https://www.netcarshow.com/Pagani-Utopia-2023-1600-0f.jpg | [NetCarShow Utopia](https://www.netcarshow.com/pagani/2023-utopia/) |
| 3 | Coupe cabin at night: cool white dials, lit outline round the console pod | https://www.netcarshow.com/Pagani-Utopia-2023-1600-0e.jpg | same |
| 4 | Gear linkage under light, lit control rings, red START | https://www.netcarshow.com/Pagani-Utopia-2023-1600-10.jpg | same |
| 5 | Gear lever and open gate from above | https://www.netcarshow.com/Pagani-Utopia-2023-1600-11.jpg | same |
| 6 to 10 | Motor1 gallery, unviewed | https://cdn.motor1.com/images/mgl/W88O91/s1/pagani_utopia_01.jpg, .../AkkeK2/s1/pagani_utopia_04.jpg, .../g44LAg/s1/pagani_utopia_10.jpg, .../y22Mml/s1/pagani_utopia_11.jpg, .../JOOv36/s1/pagani_utopia_13.jpg | Motor1 735286 |

Video to find at step 1: Pagani's C10 film (https://www.pagani.com/app/uploads/2022/09/C10_sito_auto.mp4, not watched) and owner start-up and night videos on YouTube.

Drive `references` folder: https://drive.google.com/drive/folders/1RAwEJtOsIX4bxEe6NpNDbqlTMQFsSSHs (holds `SOURCES.md` with every URL; no image bytes saved, the PC fetches them).

## 3. How the real thing behaves

| State | What the sources say | Label |
|---|---|---|
| Start-up | The red START button. The lamps light and both needles sweep to the end and back, one second each way. | Cited (Motor1 first drive; [film](https://www.youtube.com/watch?v=cdRl8yJBVQY)) |
| Idle | Physical needles hold; the screen shows mode, trip and tyre data. | Photo 2; Our reading |
| Cruise | "Your peripheral vision flutters and dances with whirring dials"; "seeing needles and dials and levers flick about". Nothing animates on its own beyond the needles and whatever moves in the portholes. | Cited (Top Gear big read) |
| Pull to the limiter | V12 to the 6,700 rpm limiter; the rev needle enters the red sector. No shift lights exist. | Cited (Pagani PDF; evo); Photo 1 for the red |
| Gear change | Manual: the driver moves the exposed linkage; the rev needle drops and the screen's gear figure changes. Automated manual: single clutch, so a short torque interruption. | Cited (Top Gear, evo); display behaviour Our reading |
| Braking | Speed needle falls; nothing else reported. | Our reading |
| Drift, lateral G | The car slides progressively in Race mode with ESC on; no G display is reported. | Cited (evo; Motor1 first drive) |
| Reverse, neutral | A very wide-angle rear camera exists (Top Gear); where it shows and how the cluster marks R and N is unreported. | Cited camera; rest unconfirmed |
| Night | Cool white dials, a glowing outline round the control pods. | Photo 3; Cited (CarExpert) |
| Shut-down | A violin exit tune composed by the designer plays when the car is switched off. Needle return unreported. | Cited (Top Gear interior; GENROQ) |

**Motion notes (Our reading).** Real stepper-driven needles: quick, stop clean, no visible bounce. Keep the family `needle` spring (T 0.07, ζ 0.75, feed-forward) but no overshoot past a scale end. Whatever turns in the porthole should turn only when the needle moves, so idle is still.

## 4. The maths

No row in "Real geometry and maths". The modelled figures are the scale, the date discs and the torque fallback.

- **Torque fallback, Computed:** τ = P × 60 ÷ (2π n). With Pagani's figures, 635 kW at 6,000 rpm gives 1,010.6 Nm and at 5,900 rpm 1,027.8 Nm; 1,100 Nm at 5,900 rpm would need 679.6 kW. So the published plateau and peak power do not quite agree; a test may assert the formula, not the 1,100 Nm plateau.
- **Rev scale (Our reading of photo 1, to confirm):** angle = −150° + 30° × rpm/1,000 from 12 o'clock; 6,700 rpm sits at +51°, 8,000 at +90°. The dash scales to the driven car: end value = next whole thousand above `max_rpm`, red from the car's redline (fallback `max_rpm` × 0.97, family rule).
- **Grande-date discs (brief):** a ten-position units disc steps 36° per digit; the tens disc shows blank or 1. R and N are extra positions; a test asserts gear 10 shows "1" and "0".
- **Brief's bezel ratchet, Computed:** 24 detents in 600 ms is 15° and 25 ms per detent (40 detents a second). It is motion, not flashing, so the flash audit does not apply.
- **Wheel radius, Computed** (for any wheel-driven porthole idea): front 265/35 R21 r = 0.3594 m, rear 325/30 R22 r = 0.3769 m; the rear wheel turns 73.7 rad/s (11.73 rps) at 100 km/h.

## 5. Telemetry mapping

Keys are the Inputs table of `docs/TELEMETRY_USAGE_MATRIX.md`. "Verified" = long-verified against the golden packets; "Decoded" = decoded, offset confirmed at check C.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Rev needle (left dial) | `rpm`, `idle_rpm`, `max_rpm` | Verified | section 4 scale; needle spring with feed-forward |
| Red sector, shift cue | `max_rpm`, car profile | Verified | redline from the car profile, fallback limiter × 0.97 |
| Speed needle (right dial) | `speed` | Verified | km/h or mph; 20 km/h (or 10 mph) numerals; scale end per car |
| Gear (centre window) | `gear` | Verified | R in warning, N at 72% ink, 1 to 10+ |
| Speed digits | `speed` | Verified | tabular, user units |
| Porthole wheel | `rpm` or `wheel_speed` with `drivetrain` | Verified / Decoded | turns only as its needle turns (geared to the needle angle), or with the driven wheels; fallback `speed` ÷ r |
| Four small console-style dials (if the board keeps them, 5 below) | `fuel`, `tyre_temp`, `boost`, `torque` | Decoded / Verified (boost) | 0 to 1 reserve; axle-mean °C; psi or bar; torque fallback section 4 |
| Tyre corner figures (screen echo) | `tyre_temp` | Decoded | four corners, °C |
| Light over the metal, parallax | `g_lat`, `g_long` | Verified | light azimuth; window 0, dials 2, case 4 px (brief) |
| Shift strip | `rpm` + thresholds | Verified | limiter strobe, section 7 |
| Pedal fans (brief) | `throttle`, `brake` | Verified | go and warning roles |
| Bezel turn on car change (brief) | `car_ordinal` | Verified (host) | only on a new car |
| Gear-change edge | `gear`, `clutch` | Verified / Decoded | edge on gear; clutch confirms |

**What the game cannot send, and its replacement** (one recommended in each):
1. **Navigation, CarPlay, audio and mood-lighting menus on the screen.** **Bold idea (recommended): the screen's portrait aperture becomes the brief's twin-disc date window holding the gear**, framed like the TFT so the layout still reads as Utopia. Second: a small "movement" view in that aperture, a balance wheel whose beat rate follows rpm, so the centre is mechanical like the rest.
2. **Tyre pressures.** Temperatures are decoded, pressures are not. **Recommended: keep the four corners round a car outline with temperatures only**, the one screen page the game can drive truthfully. Second: per-wheel combined slip (`tyre_combined_slip`, decoded) as four small arcs.
3. **Oil and water temperatures** (the console gauges, the Zonda's satellites). **Recommended: four small dials in the console's row style reading fuel, boost, tyre temperature and torque**; for a non-turbo car the boost dial reads lateral G. Second: two satellites only (fuel left, tyre temperature right), as the Zonda lays them out.
4. **Drive mode (COMFORT, SPORT, RACE, WET).** **Recommended: a small mode word chosen by what the car is doing, labelled MODEL** (calm cruise reads COMFORT, sustained high throttle and lateral G read RACE). Second: drop it.
5. **Date, time and trip.** Dropped; the date window takes the space (the date complication is the brief's nod to it). Distance travelled (`race_progress`, decoded) can fill a trip line if the board wants one.
6. **Warning lights.** Dropped; nothing to show truthfully.

## 6. Edge cases
- **Max rpm 0 or tiny:** needle at rest, scale 0 to 8, strip off until `max_rpm` > 1,500. **Idle near max:** shift rpm at least idle + 10% of the range.
- **12,000+ rpm:** numerals in thousands to 13 or more; with 30° per 1,000 the sweep would pass 360°, so the scale compresses to the 240° arc (step 1 fixes the real arc first). **Diesels (≈4,500):** 0 to 5 with half-thousand ticks.
- **EVs:** no idle, one gear; the needle tracks motor rpm on its own scale; the date window shows the single gear and does not jump; the porthole wheel follows the road.
- **Reverse:** R in warning; the porthole wheel runs backwards if it follows the wheels. **Neutral:** N at 72% ink. **Gear above 10:** the tens disc carries it (brief).
- **Units:** km/h numerals in 20s, mph in 10s or 20s; hp or kW for the torque or power dial per user setting.
- **Limiter bounce (≈50 rpm a frame):** needle on its spring, strip thresholds with 150 rpm hysteresis; no rpm digits.
- **Crashes and huge G:** clamp light swing and parallax. **Airborne:** wheel-driven parts overspeed; cap their drawn rate below the aliasing limit (Bugatti note, section 4).
- **Stale or paused stream:** the app hides the dash. **Random palettes:** needles, lume and the shift fill stay on roles; red only for the red sector and warning.
- **Font swap:** gear and speed digits follow the user's font; dial numerals use the `dial` role on MSDF.
- **Reduced-flash mode:** the strip breathes at 2 Hz. **Colour-vision:** needle position, strip length and the window digits carry every cue.
- **Cockpit only;** no hood variant.

## 7. Signature moments

**Limiter (only the shift strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode).** The real car has no shift lights, so the strip is the one house addition.
- A (recommended): **a fluted aluminium rail along the binnacle brow** (R3), its lamps set in the ribs; it strobes at the limiter while the rev needle's tip and the red sector stay steady.
- B: the brief's 12 lume cartouches in a straight bridge rail joining the dial crowns.

**Gear change.**
- A (recommended): **the grande-date jump** from the brief, in the screen's aperture: the units disc jumps like a big date at midnight, the old numeral leaves upward, the new one rises from 1.12 on the fast spring. It is the date complication standing in for the dropped screen, so it is both house idea and Utopia layout. Drop the 1-frame 60% rim flash if the flash audit counts it.
- B: **the porthole wheel takes one visible step** on each shift, so the movement answers the linkage the driver just moved (R15).
- C: the bezel ratchet on a car change only (brief), kept separate from the gear change.

## 8. What it needs from the 4K library

Kit `pagani_horologerie` (PR #18 branch, `tools/asset-forge/src/prebuild/kits.rs`; `assets/clusters/pagani_horologerie/prebuild/manifest.json`):
- Swatch `clous_de_paris_p12` (Blender tile, 4096²): the brief's dial guilloché. The photos show no clous de Paris on Utopia dials (Our reading), so keep it as an optional face finish only.
- Swatch `rose_guilloche_p24` (Blender disc): secondary guilloché; same caveat.
- Swatch `black_anodised_alu` (Blender tile): the brief's case chamfer. The real binnacle is bright machined aluminium (R3, R14), so this suits a dark variant, not the default.
- Sprite `polished_steel_matcap` (1012 px, three G keys): the needles and the polished domed hubs (R6, R7). Fits the real car directly.

Shared parts it can reuse: `spun_aluminium_chapter` (T50Floodlit) for the spun silver dial centres (R6); `brushed_steel_linear` (BugattiTourbillon) for linear brushing; `chrome_matcap` (KineticLiquidMetal) as a brighter hub option.

LIBRARY GAP: fluted machined aluminium (fly-cut parallel ribs, about 6 to 8 px pitch at 1:1, with anisotropic highlight) swatch, 4096² seamless with normal and roughness, for the crescent binnacle, the bezels and the recommended shift rail (R3); Blender, asset-forge swatch.
LIBRARY GAP: porthole movement vignette: a jewelled toothed wheel with a bridge and screws seen through a Ø120 px aperture, sprite at 1:1 with rest and two G-swing keys plus a separate wheel layer that can rotate, for R2; Blender (or the parametric watch-wheel recipe the Bugatti note asked for).
LIBRARY GAP: spun or sunray conical dial-centre normal map (a recessed cone falling to the hub), 2048² disc with mips, so the silver centre reads as a recess under the moving light (R6); computed (exact analytic cone) in asset-forge.

## 9. Departures and open questions for the board
1. **Dial sides.** The brief puts speed left and tach right; photo 1 shows the tach left and the speedometer right. For a recreation the car wins: swap them, after step 1 confirms on the coupe.
2. **Case.** The brief's tonneau case drawn as a 1 px chamfer around black vs the real crescent of fluted bright aluminium. Keep the house rule (no plate, no opaque fill) but draw the crescent's outline and fluting as light-raked edges, not a black tonneau.
3. **Dial faces.** The brief's clous-de-Paris faces vs the real dark chapter ring, recessed silver centre and porthole. Recommended: the real face; guilloché is Bugatti's listed finish and would blur the two dashes.
4. **Hands.** The brief's openworked primary-colour hands vs slim silver-white needles on domed polished hubs. Recommended: real needles, colour user-changeable (below).
5. **Centre.** The brief's date window replaces the real TFT (whose content the game cannot drive); keep it, framed in the TFT's portrait proportions.
6. **Retrograde pedal fans and the rotating bezel** are inventions with no counterpart. Recommended: keep the pedal fans small or replace them with the four console-style dials (5, item 3); keep the bezel ratchet only on a car change, or print the scale per car without turning it.
7. **Crest.** Brief: crest under the tach's 6. Real: PAGANI plaque in the dial centre and wordmark under the screen. The logo zone shows the driven car's logo there instead.
8. **Typeface.** Real "bespoke typefaces"; the brief's Saira Condensed and Barlow Semi Condensed are defaults to compare with photo 1.
9. **Lighting.** Default backlight cool white with a slight lavender cast (R11), not the family orange lume.
10. **Distinct from siblings.** `BugattiTourbillon` is three dials, skeletonised bridges, jewels and concentric hands; `KoenigseggGyro` a rotating ring; `RattrapanteSector` a split-hand fan; `AmgMbuxClassic` two tube dials on a screen. This dash is two bright-metal dials in a crescent, a central date window and portholes.

**Customisable without losing the realism** (TJS, 10:55: "you can change for example needle color etc"):

| Part | Maps to | Period-correct default |
|---|---|---|
| Needle colour | palette `primary` (needle role) | silver-white |
| Chapter ring and numeral colour | palette `ink` / face roles | dark ring, white numerals |
| Backlight colour and brightness | palette `secondary` plus `AppConfig` brightness | cool white, slight lavender |
| Numeral font | font role `dial` (and `display` for gear and speed) | upright regular sans |
| Bezel finish | `config.extra` finish: fluted bright, black anodised, polished | fluted bright aluminium |
| Dial-centre finish | `config.extra`: spun silver, clous de Paris, rose guilloché | spun silver |
| Porthole on or off | `config.extra` | on |
| Speed units, power units | `AppConfig` | user setting |

## 10. Sources

**Pagani**
- https://www.pagani.com/pagani-utopia/
- https://pagani.com/app/uploads/2022/09/Pagani-Utopia_Contents_ENG.pdf
- https://www.pagani.com/press/pagani-utopia-unveiled-at-the-national-science-technology-museum-in-milan-surrounded-by-original-drawings-by-leonardo-da-vinci/

**Reviews and press**
- https://www.topgear.com/car-reviews/pagani/utopia/interior (O. Marriage, 2024)
- https://www.topgear.com/car-news/big-reads/driving-a-baroque-theatre-testing-v12-manual-pagani-utopia (O. Marriage, 2024)
- https://www.evo.co.uk/pagani/utopia/207610/pagani-utopia-2025-review-ps22m-huayra-successor-nails-the-hypercar-formula (R. Meaden, 2025)
- https://www.motor1.com/news/735286/pagani-utopia-interior-technology-analysis/ (A. Carmone, 2024)
- https://www.motor1.com/reviews/729242/pagani-utopia-review-first-drive/ (K. Kinard, 2024)
- https://www.carexpert.com.au/car-news/pagani-utopia-revealed (D. Fung, 2022)
- https://www.hagerty.com/media/news/paganis-v-12-utopia-a-steampunk-dream-with-a-gated-manual/ (G. Jarvis, 2022)
- https://motor-fan.jp/article/98786/ (GENROQ, 2024)
- https://www.guideautoweb.com/en/articles/71581/we-went-inside-the-pagani-utopia-at-monterey-car-week/ (2023)

**Lineage**
- https://supercarnostalgia.com/blog/pagani-zonda-c12-s
- https://supercarnostalgia.com/blog/pagani-zonda-cinque
- https://www.clublexus.com/forums/car-chat/758268-review-2014-pagani-huayra.html (Autoblog review repost)
- https://www.gearpatrol.com/cars/a424228/15-greatest-automotive-instrument-clusters-of-all-time/

**Photos**: section 2 (Motor1 CDN and NetCarShow, Pagani press images).

**Repo**: `program/phases/07-cluster-factory/CATALOG.md` (brief, category, flash rules); `docs/design/families/classic-analog.md`; `docs/TELEMETRY_USAGE_MATRIX.md`; `docs/design/RESEARCH.md` §4; `crates/fh6-clusters/src/clusters/bugatti_tourbillon/RESEARCH.md`; PR #18 branch `origin/claude/project-thread-ib67x9` (`PREBUILD.md`, `kits.rs`, the kit manifest); `assets/car_brands/car_brands.json`.

## Step 1 completed ahead (orch-hypercar, 2026-12-01)

Done by the Hypercar coordinator's helper before the dash thread starts. Labels as above: **Cited** (photo file or URL), **Our reading**. No cargo, Penpot or GPU was used.

### Photos viewed
All ten press photos of SOURCES.md were already fetched (FETCHED.md, sha256 listed). They were copied unchanged to `D:\FH6\dashes\pagani_horologerie\references\` with SOURCES.md and FETCHED.md. Each was opened at full size, and the cluster areas of photos 1, 2 and 3 were cropped and enlarged 3 to 5 times.

| File | What it gives the dash |
|---|---|
| `ref_01_utopia_roadster_driver_view.jpg` | The main reference: both dials, the screen, the binnacle, the porthole. Warm studio light |
| `ref_02_utopia_coupe_dashboard_day.jpg` | The most frontal view: proportions, the coupe's navy dial faces, the screen pages, the four console gauges |
| `ref_03_utopia_coupe_cabin_night.jpg` | Night lighting: white-lavender dial rim glow, blue screen |
| `ref_04_exposed_manual_gear_linkage.jpg`, `ref_05_gear_lever_open_gate.jpg` | Linkage, gate, red START/STOP. Material cues only |
| `ref_06` to `ref_10` | Exterior studio shots (side, front, rear three-quarter, doors open). Nothing for the cluster; the car's grey-beige paint only |

No photo was missing, so nothing was fetched again.

### Answers to the open questions
1. **Dial sides (section 9.1, R5).** Rev counter LEFT, speedometer RIGHT on both the roadster and the coupe. Cited: ref_01, ref_02. The brief's sides are wrong; swap them.
2. **Rev scale (R8, section 4).** Numerals 0 to 7 in thousands; 0 sits near 7 o'clock, 4 at 12, 6 at 3, a red 7 near 4:30 with red ticks after it. About 40° per 1,000 rpm, 0 at about −150° from 12. No 8 is visible: the porthole fills 6 o'clock where an 8 would fall. Cited: ref_01, ref_02 (coupe shows 1 to 5 on the same spacing). The 40° figure is Our reading from oblique photos (±5°). This replaces the note's 30° per 1,000 and "1 to 8".
3. **Speed scale (section 1.2).** Not 20 km/h steps. The roadster dial reads 140, 170, 200, 230, 260, 290, 320, 350, 380: 30 km/h steps with 200 at 12 o'clock. The coupe shows 0 and then 20, 50, 80, 110 low on the left, so the scale is 0, 20, then every 30 km/h to 380. Cited: ref_01, ref_02. About 0.75° per km/h, 0 near −150°, 380 near +135°: Our reading. Both dials therefore sweep about 285°, from about 7 o'clock to about 4:30, and leave the bottom for the porthole.
4. **Dial face (R6).** Two finishes are seen. Roadster: a black chapter ring, cream-white numerals and short white dash ticks. Coupe: a dark navy chapter ring with white numerals and a thin lit white rim at the outer edge. Both: a recessed, satin-silver conical centre (about 0.65 of the chapter ring's diameter), an oval PAGANI plaque above the hub, small screws round the hub. Cited: ref_01, ref_02. The finish of the cone looks bead-blasted or fine-spun, not sunray (Our reading; JPEG detail is too soft to be sure).
5. **Needles (R7).** Slim, straight, tapered rods, very pale icy blue-white, which look lit (they glow against the silver cone in ref_01). No visible tail or counterweight. They rise from a large polished dark domed hub, about 0.17 of the chapter ring's diameter. Both rest at 0 near 7 o'clock. Cited: ref_01. "Lit" is Our reading.
6. **Porthole (R2).** One round window at 6 o'clock in each dial, about 0.30 of the chapter ring's diameter, cutting into the lower chapter ring. Inside: a polished, toothed crown-type wheel with a bright jewel-like centre. Cited: ref_01. Whether it turns, and with what, is not shown by a still photo and no text says. Still open.
7. **Binnacle finish (section 9.2).** The pre-research said no source supports black anodising. One does: "finished in black anodized aluminum" (Cited: justluxe.com/?p=13274). The roadster photo shows a dark gunmetal binnacle with fine straight parallel fluting running diagonally across it, LIFTER engraved under the left dial (ref_01). The coupe photo shows a lighter grey-silver binnacle (ref_02). So the finish is a per-car option; the default for this dash is the dark fluted gunmetal of ref_01 (Our reading: it suits OLED black better). Correct R3: the crescent is fluted, but not necessarily bright.
8. **Screen (R9).** Close to square, about 1.1 wide to 1 tall, and its top sits above the dials' tops; the dials flank its lower half. Coupe page (ref_02): a top band with a coolant bar (40 to 130 °C) on the left, a large digital speed with km/h in the middle and a fuel bar (0 to 4/4) on the right; below it, time and outside temperature, odometer and consumption on the left, the date and four tyre corners (°C and bar) round a car outline on the right, and in the middle a **vertical gear drum in a lit blue capsule: R above, N bright in the centre, 1 below**, under a COMFORT tab. Roadster page (ref_01): the same layout in yellow-green on navy with the gear "1" in the blue capsule. Cited: ref_01, ref_02.
9. **Gear display.** The real car shows the gear as that vertical drum in the screen's centre, with the next and previous gears dimmed above and below. Cited: ref_02. Our reading: for a recreation this beats the brief's horizontal grande-date. Recommended: keep the house idea as motion only (the drum rolls one step like a date disc at midnight), framed as the real capsule.
10. **Four console gauges (R13).** Labelled in Italian script: Pressione Turbo (−1 to 2 bar), Pressione Olio (1 to 7 bar, red low), Temp. Olio (40 to 140 °C, red high) and Temp. Acqua (40 to 120 °C, red 130). Navy faces, white numerals, white needles. Cited: ref_02 (crop). Only boost has telemetry; they sit on the centre stack, not in the binnacle, so the dash need not draw them.
11. **Other binnacle details.** Two dark recessed rounded slots sit in the crescent's shoulders above the dials, either side of the screen; unlit in every photo (Our reading: telltale windows). Oval PAGANI wordmark under the screen. Cited: ref_01, ref_02.
12. **Typeface (R10, section 9.8).** Dial numerals are upright, narrow, with squarish rounded forms; the speed figures' zeros are rounded rectangles. Our reading: Saira Semi Condensed or Saira Condensed is closer than Barlow Semi Condensed; check on the board. The Italian gauge labels are a script face (not needed here).
13. **Night (R11).** Dial rims glow white with a lavender cast, centres stay dark, the screen glows blue. Cited: ref_03. Colour temperature is Our reading.
14. **Start-up sweep, shut-down needle return.** The sweep is settled by the start-up film (section "The start-up film"). The return at shut-down is still open.

### Corrections to the note above
- R3 and section 9.2: "fluted bright aluminium" becomes "fluted aluminium, dark gunmetal on ref_01, lighter on ref_02"; black anodising is cited.
- R5: speed numerals are 30 km/h steps from 20 to 380, not 20 km/h steps with 60, 80, 100 at the top.
- R8 and section 4: about 40° per 1,000 rpm with numerals 0 to 7, not 30° and 1 to 8. The section 4 formula becomes angle ≈ −150° + 40° × rpm/1,000 for the Utopia (6,700 rpm at +118°); for other cars the arc stays about 285° and the scale compresses.
- R13: the four console gauges are turbo pressure, oil pressure, oil temperature and water temperature.
- Section 5, item 1: the screen already holds the gear (a vertical drum), so the centre is the real screen layout with the drum, not a date window.

### 5-golden benchmark inspection
- **LiquidGlass:** take its true-black separation and clean hierarchy with the gear brightest; avoid any glass pill or frosted look on the dials.
- **PorscheAnalog:** take the rendered hardware depth of bezels and hub; avoid its look (grey knurled rings, orange needle, gear in a dial cap), which TJX rejected as amateur, and keep two equal dials, not a five-dial row.
- **BoschDdu:** take the strict grid inside the screen (aligned labels, tabular figures); avoid its race-tile boxes and LED visor.
- **RetroCyber:** take the idea of a real hardware cavity round an emitting display; avoid scanlines, segment digits and neon.
- **Gt7HoodPro:** take the dark-until-alert shift strip and keylined legibility; avoid the frameless flat bar look, since this dash is all machined metal.

### Reuse gate (yes/no findings)
Rewritten at the R1 gate (2026-12-16) so it matches the code. The list of 2026-12-01 planned more reuse than the build kept; every part not reused has its reason here.

Reused:
- `fh6-kit` animation and signals: `Spring` and `SpringSpec` (both needles on the tokens' `needle` period; the drum's roll), `Smoothed` (the porthole wheel's speed), `Strobe` and `StrobeClock` (the limiter tip at 10 Hz, the 2 Hz breath when calm), `tokens::RevStages` (`stage2` and the hysteresis), `Signals` (`rpm`, `shift_rpm`, `on_limiter` for every stage), `StackStr` (the screen figures, no allocation) and the kit's MSDF text.
- `common::label::logo_zone` with `LogoVariant::Dial`: the oval plaque under the screen shows the driven car's logo, else its brand name, else the custom name. `common::VirtualLight`: the light angle that cross-fades the three keys of every sprite.
- The hero library, in the recipe `tools/asset-forge/src/recipes/pagani_horologerie.rs`: `hero::{frame, geom, mat, part, Scene}`; the parts `bezel`, `ring`, `face`, `lathe`, `dome`, `extrude`, `jewel` and `mesh` (the crown wheel); the finishes `spun`, `polished`, `knurled`, `guilloche` (clous), `anodised`, `brushed`, `jewel` and `lume`.

Not reused, with the reason:
- `common/needle_dial.rs` (`NeedleDial`, `DialScale`): no. Its symmetric face is the same 270° sweep from 7:30, but nothing else fits:
  - Its scale ends at the limiter rounded up to the next 1,000 (a 7,000 rpm limiter ends the face at 7,000), with numerals every 1,000 or 2,000 and a cap of 20,000. `scale.rs` needs RL15 and RL16: the end one whole step above the live limiter (7,000 gives 8,000, so the red zone stays on the face), steps of 1,000, 2,000, 5,000 or 10,000, at most 11 numerals, up to 50,000.
  - Its red sector starts at 92% of the limiter, snapped down to 250 rpm. RL15 runs the red zone from the live shift rpm to the live limiter.
  - It is a rev counter only (`update` reads `Signals.rpm`). The speedometer needs the same face on a fixed km/h or mph scale (0 to 360 every 40, 0 to 240 every 30).
  - It keeps the 6 o'clock dead zone for the logo zone. Here that space is the porthole, and the logo zone is the oval plaque under the screen.
  - It draws its own vector lance needle, lume core, drop shadow, hub and domed cavity. Here the needle blade and the hub dome are Blender sprites (Asset check PASS) cross-faded over three light keys, and the hub is a separate sprite drawn unturned, so its highlight stays with the key light (R1 gate, OOP3).
  - Its needle runs on the tokens' spring at ζ 0.75, which overshot the data on the R1 gate (DGM4). `needles.rs` holds ζ at 1 or more and never shows a value past the data.
  - Its stage cues are a hub ring that turns `warning` and a steady red face wash. Here the stages are the chapter ring, the drum lip and the hub lamp (`stages.rs`).
- `common/hero_gear.rs` (`HeroGear`): no. It draws one glyph that enters from 1.12 scale with a 24 px slide on the `fast` spring, a 1-frame 60% rim flash and an optional 2 Hz limiter pulse. The Utopia's gear is a vertical drum: the previous and next gears sit dim above and below at a 102 px pitch (whole glyphs; board v3.4), clipped to the window, and the drum rolls one place on its own critically damped spring (`drum.rs`). The rim flash would be a second flashing part beside the limiter tip, and the pulse is left out by the RL13 (c) ruling (the RL20 row below).
- `common/bezel.rs` (`Bezel`, `lit_rim`, `chamfer_level`): no. Its variants are procedural rings (titanium, chamfer, carbon, frameless). The collars, polished rims and crescent here are in the rendered plate (plate v5.1), lit by the same three keys, so no procedural ring is drawn. Every translucent part lands on opaque plate, so `over_clear` and `level_alpha` are not needed (R1 gate, OOP11).
- `common/speed.rs` (`TabularSpeed`): no. The one-speed ruling of the v2 review (`D:\FH6\dashes\pagani_horologerie\boards\v2_review_orch-reviewers\FINDINGS.md`) keeps the speed needle as the one speed readout, so the dash has no digital speed.
- `common/shift.rs` (pods, strips, `LimiterCue`): no. The Utopia has no shift lights, and TJX's golden rule (2026-12-09) forbids adding them. The stages are the dash's own ring, lip and hub lamp (`stages.rs`), and the tip strobes from its first limiter frame, so no `LimiterCue` ramp is needed.
- `common/type_sets.rs`: no. The faces are board v3.4's (Saira Condensed 700 for the gear, Saira Semi Condensed 700 for the numerals, Saira Condensed 600 for the values, Titillium Web 700 for the labels and units), found by name with the font roles as the fallback; the gear and figures follow the user's display font.
- `fh6-kit` `optics` (`OpticalGlass`): no. The dash has no glass: no crystal over the dials or the porthole (R1 gate: OOP4 and V19 NOT ASSESSED).
- Prebuild `polished_steel_matcap` (three sprites): no. The needle, hub and crown wheel are this dash's own Blender renders. The three sprites stay in `assets/clusters/pagani_horologerie/prebuild/sprites/` because this thread deletes no assets; reported for the coordinator (KPR7).
- Prebuild swatches `clous_de_paris_p12`, `rose_guilloche_p24` and `black_anodised_alu` (masters only, no runtime file in git): no. Plate v6's chapter rings are the hero `spun` finish in satin black and its binnacle the hero `guilloche` finish with the new `flute` pattern, both in the recipe.
- Shared prebuilds `spun_aluminium_chapter` (T50Floodlit), `jewel_lens_30` and `brushed_steel_linear` (BugattiTourbillon), `chrome_matcap` (KineticLiquidMetal): no. The cones, the jewel and the rims are rendered in the plate and the bridge (hero `spun`, `jewel`, `polished`).
- **LIBRARY GAP lines.** The fluted finish is now in the hero library: `guilloche` pattern `flute` (diagonal flutes, an anisotropic lobe along them, pitch locked to the pixel lattice), added for plate v6. The porthole movement is this dash's own crown wheel and bridge in its recipe, not a shared watch-wheel recipe. The spun cone is the hero `spun` finish on a lathe cone, as Step 1 said.

### What the build thread can skip
- Fetching and viewing the photos again; deciding which Pagani (the Utopia); the dial sides; the scales' numerals and spacing; the four console gauges; whether black anodising has a source.
- Weighing the guilloché, retrograde pedal fans and rotating bezel: none is on the real car.

### What is still open
- What turns in the porthole, and whether it moves with the needle. Needs a video; until then it turns only with its needle (section 3).
- Start-up sweep: settled by the start-up film (section "The start-up film"). Shut-down needle return: no source.
- The exact typeface (bespoke); the board compares Saira faces.
- Whether the needles are truly lit or just reflect the studio light.
- The two dark slots in the crescent: telltales or trim.

Sources added: https://www.justluxe.com/?p=13274 (black anodised finish).

### Board v2 and its departures (orch-hypercar, 2026-12-08)
Board v2 answers a pre-review of v1: a research check, a check against orch-reviewers' findings on the sibling BugattiTourbillon, and an adversarial verify, each a fresh reader. The kept findings and the reasons for the dropped ones are in `D:\FH6\dashes\pagani_horologerie\boards\v2\precheck_orch-hypercar.txt`; renders and source in the same folder.

| Departure from the real binnacle | Why |
|---|---|
| Dial size D = 340 px with centres 2.7 D apart (the design input's D = 420 is about 1,554 px wide and does not fit) | The cockpit envelope is 1,440 × 560 from (1200, 1515) (`CLUSTER_PROMPT.md` step 2) |
| Dark cones, collars, rims and plaques, with the silver only in a spun highlight toward the key light and thin chamfer lines (real: satin silver cones, polished rims) | OLED static rule: unchanged pixels at or under 0.20 relative luminance; Blender renders the real metal at build within it |
| Plaques left blank (real: the maker's wordmark). Superseded by board v3 and v3.1 (`gen41.mjs`): the cone plaques now carry the unit labels, not a wordmark (see the row "Unit labels left off the cones" below) | The logo zone follows the driven car (TJX, 2026-11-29); the oval under the screen is the one logo zone, 52 px tall |
| Nine smoked stones in the brow rail as the shift lights, dark until lit, thresholds from `Signals.shift_rpm` (6,500 here = 0.97 × the 6,700 limiter) with 150 rpm hysteresis; only they strobe at the limiter | The car has no shift lights; the category needs a shift cue |
| A steady red wash over the red ticks from 92% of the limiter | The Classic Analog family rule (as on BugattiTourbillon v2.1) |
| Screen top band: BOOST bar 0–2.0 in place of the coolant bar; left column POWER, TORQUE, TRIP in place of time, odometer and consumption | The game sends no coolant temperature, clock or consumption (section 5); TRIP stands in for the odometer |
| Tyre temperatures with their unit (TYRE °C) and status tints on the corner blocks; the figures stay white | Colour is never the only cue |
| The gear capsule lit from its centre at low luminance; the gear at about 1.7 times the screen speed's cap height | The gear leads the glance |
| Unit labels left off the cones (`x1000/min`, `km/h`). Reversed by board v3 and v3.1 (`gen41.mjs` lines 44 and 55): the build prints `×1000 rpm` and `km/h` or `mph` on the cone plaques, and is moving them to sit centred inside the plaque (R1 gate, AHP12) | v2's reason: not on the real faces (photos 01, 02) |
| Porthole: a fine 30-tooth crown wheel with curved spokes under a bridge with two blued screws and a jewel, each wheel turned by its own needle | The category rule (a mechanism seen working); what turns in the real porthole is still open |
| Quarter-thousand rev ticks | Our reading: no photo resolves the tick spacing |

Still open after v2: the rib direction on the collars (radial on the board, from photo 01 at low resolution), the slots' purpose, the exact typeface. (What turns in the porthole and the start-up sweep: "The start-up film".)

### Board v3 and v3.1 and the build's departures (build thread, 2026-12-15)
Board v3 (orch-hypercar, R0 PASS by Lead · Design on 2026-12-15) and v3.1 (orch-hypercar, 2026-12-15, answering the build thread) are in `D:\FH6\dashes\pagani_horologerie\boards\v3\` and `v3.1\`. The code ports `gen41.mjs` (`geom.rs`). Board v3.2 (2026-12-15, Penpot page `07 · PaganiHorologerie`, `D:\FH6\dashes\pagani_horologerie\boards\v3.2\`) holds the RL13 (c) limiter. The rows after RL17 log the R1 gate's fixes and the recreation differences it found unlogged (`D:\FH6\dashes\pagani_horologerie\review\r1_gate_182a5b4d\GATE-R1-R12.md`, 2026-12-16).

| Departure | Why |
|---|---|
| Both dials sweep 270° from −135° (7:30) to +135° (4:30), not the Utopia's about 285° from −150° | Board v3: the 6 o'clock porthole stays clear of every numeral (v2 review item 4) |
| The rev scale is set per car: its end is the next whole step above the live limiter (6,700 rpm gives 0 to 7, 38.6° per 1,000), numerals every 1,000 up to 10,000 rpm, every 2,000 up to 20,000, then 5,000 and 10,000, at most 11 numerals | Rev-limiter spec RL15 and RL16 (accepted by orch-hypercar, 2026-12-15). This replaces the AGENTS.md test angles (−150° + 30° per 1,000): the unit tests assert the board's 270° geometry instead |
| The scale's red end starts at the live shift rpm, never at the printed 7; it is red print to the end, as on the car | RL15; Lead · Design, 2026-12-22 |
| No shift lights. The tach's chapter ring carries the build-up (cream, from 0.85 × the live shift rpm) and the shift (warm, full, steady). On the limiter the ring sector, the drum lip and the hub lamp hold steady red (the hub lamp is warm at the shift; red on the limiter since gate round 2, RL12, so a still limiter frame reads one steady red cue), and only an 11° white-hot tip at the sector's limiter end strobes (#FFE8EC lit, red-dark #3A1612 off, behind a 1.5° black seam; a 31 px chord, under RL13's 42 px), at 10 Hz and lit on its first frame (the 2 Hz breath in gentle mode). The drum lip echoes the shift (warm) and the limiter (red), both steady. A lume hub lamp warms at the shift and never strobes | TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The Utopia has no shift lights, so its own ring carries the stages. Lead · Design's RL13 ruling of 2026-12-15 16:23, option (c) (`D:\FH6\orchestrators\mail\PaganiHorologerie.md`), drawn first on board v3.2 (Penpot page `07 · PaganiHorologerie`, `D:\FH6\dashes\pagani_horologerie\boards\v3.2\`) and coded at `fdf982dd`; Lead · Design confirmed the code matches the ruling (22:31). The hub lamp is Lead · Design's R0 item |
| RL20: on the limiter the gear has neither the HeroGear 2 Hz pulse nor a strobe beside it. The drum lip round the gear holds steady red, and the one strobe is the tach's tip | Approved by the same Lead · Design ruling (mail row of 2026-12-15 16:23, `D:\FH6\orchestrators\mail\PaganiHorologerie.md`), which sets the lip steady; logged at the R1 gate's request (2026-12-16) |
| Speed scale 0 to 360 km/h, numerals every 40 (0 to 240 mph every 30), not 0, 20, then every 30 to 380 | Board v3: a clean 270° face; faster cars hold the needle at the end |
| The gear drum is 150 px wide with a gear cap of about 118 px, under the brief's Risk line (window ≥ 220, cap ≥ 150) | Board v3 inside the Utopia screen's proportions; R0 passed it |
| Screen left column BOOST, TORQUE, POWER; right FUEL, TYRES, TRIP; no drive-mode label | The game sends no oil temperature, coolant, clock or drive mode (board v3.1). TORQUE = kW × 9549 ÷ rpm, 0 at or below 300 rpm |
| The porthole wheels turn with their needles at 28:30 (tach) and 48:30 (speed) | The category rule (a mechanism seen working); what turns in the real porthole is still open |
| RL17 (no shift cue in top gear or on an EV): NOT ASSESSED until 2026-12-22; now yes | `Signals::no_shift_cue` is on `main`: in the car's top gear nothing builds up and nothing asks for a shift, only the limiter shows (`stages.rs`) |
| The needles are critically damped (ζ 1.0 on the tokens' period T 0.07 s, feed-forward kept), not the family's ζ 0.75, and the value shown only moves toward the data, never past it (R1 fix, 2026-12-16) | R1 gate DGM4 and V21: the ζ 0.75 spring overshot the data by +10° on the climb and −15° after the upshift drop (`needles.rs`) |
| The gear drum rolls on its own spring (T 0.08 s, ζ 1.0), starting 0.35 of a place out, not on the tokens' `fast` spring (R1 fix, 2026-12-16) | R1 gate DGM5 and V23: the new gear must read on its first frame and settle within 6 frames; the `fast` spring showed a shrunken old gear and a half-cut new one on the first frame and rolled for about 10 frames (`drum.rs`) |
| The porthole crown wheel blurs round its axis (copies across up to two tooth pitches) from its speed smoothed over τ 0.1 s, instead of fading to a flat grey disc (R1 fix, 2026-12-16) | R1 gate V24 and V18: the needle's uneven step per frame flicked the wheel between crisp teeth and a flat disc for single frames, and the flat disc read as a procedural tell (`porthole.rs`) |
| The start-up sweep (0.47 s each way) runs only on a `race_on` rising edge seen after launch, so a dash built mid-race (a rebuild, the OSD, a review still) does not sweep | RetroCyber's boot and PorscheAnalog's panel finding 1 (`d63b679b`); a real first race start still sweeps, as the family spec asks (`needles.rs`). The family's 350 ms and 300 ms are faster than a gauge motor turns (600 degrees a second, `AGENTS.md`) |
| The screen's Tyres row shows only when the game sends the temperatures, and the Trip row (the app's own trip, `Signals::trip`, since 2026-12-22) once the car has moved; until then those slots show Lateral and Accel from the verified acceleration (R1 fix, 2026-12-16) | R1 gate AHP9 and OOP10: a raw 0 showed a dead `0 °F` and `0.0 mi` in every state, static at about Y 0.68. Tyre temperature and distance are decoded but unverified offsets (root AGENTS.md rule 1); acceleration is verified against the golden packets (`readout.rs`) |
| **Fixed in board v3.5 and plate v6 (Lead · Design R3 ruling 1, 2026-12-16: "clous makes it a different watch").** Was: clous-de-Paris chapter faces, not the Utopia's plain dark chapter ring. Now a satin-black spun chapter ring round a polished domed silver centre | Tools · Asset check Check 1 asked for "a true clous de Paris" after plate v3's faces read as stripes (`D:\FH6\orchestrators\tools\asset-checks\pagani_horologerie.md`). Lead · Design passed them at board v3 R0 (`D:\FH6\dashes\pagani_horologerie\boards\v3_review_orch-reviewers\FINDINGS.md`) and at the plate v4.2 stage-4 look (`D:\FH6\dashes\pagani_horologerie\plates_v42_stage4_review_orch-reviewers\FINDINGS.md`: "clous yes"). Section 9.3 recommended the real plain face. Sibling check: guilloché is BugattiTourbillon's finish; clous here is a pyramid field, not a rose guilloché. The R1 gate sent the conflict to Lead · Design |
| **Fixed in board v3.5 and plate v6 (R3 ruling 2).** Was: a plain satin crescent. Now fine diagonal flutes, 3.54 px (one period per 5 px of x + y, so no beat), shallow, with an anisotropic highlight along them that moves with the key | Plate v3's 6 px grooves were BACK at Asset check Check 1 (A11, the "corduroy" tell), which asked for no all-over diagonal flutes and a fine satin finish. Lead · Design's stage-4 look: "The flutes are gone and the crescent is smooth satin" |
| **Fixed in board v3.5 and code (R3 ruling 3).** Was: no lit outer rim. Now a live 3 px light ring at r 171, white at 12 o'clock to lavender at 6, at 0.19 (under the static cap; the dash has no lit night state) | Boards v3 to v3.2 and the plate do not carry it; the R1 gate found it unlogged (AHP2). A rim lit every frame is a static part over the 0.20 cap, so adding it means live light, board first |
| **Fixed in board v3.5 and plate v6 (R3 ruling 1).** Was: a hub dome about 0.12 of the ring. Now 72 px across (radius 36, an 80 px sprite), 0.17 of the dial's 420 px outer ring; the engraved plaque rises from 43 to 62 px above the pivot to clear it | Board v3's size, carried into the plate and the hub sprite; the R1 gate measured it (AHP3) |
| The centres are polished domed silver (plate v6, R3 ruling 1), but held under the static cap: highlights rolled off under 0.2, so they read darker than ref_01's bright silver (Step 1, item 4). With the dark gunmetal plate, the render's brightest masses are the gear and the screen figures, where ref_01's are the silver centres and the crescent (V15) | OLED static rule: static parts at or under 0.20 relative luminance (family spec; board v2 row "Dark cones"). Bright silver masses held every frame break the cap, so the live data leads the glance instead |
| The dial numerals are Saira Semi Condensed 700 at a cap of 0.22 R (tach) and 0.15 R (speed), heavier and larger than ref_01's slim print (board v3.3, gate round 2 AHP5) | The 960x540 blur gate (4.5:1 for data labels, V6): the slim weights fell under it on the dark ring (DGM2) |
| Each needle carries a lit cream-white core (#F6F0E2, 7.2 px at the root to 3.2 px at the tip, to 144.5 px) drawn by the kit over the Blender blade (board v3.5) | Gate round 2 DGM1, OOP5 and V10: the 3.5 to 4 px blade (peak Y 0.47) faded at the blur gate before the screen figures and was out-lit by the static print (Y 0.74); the core (Y 0.86) leads both. The Utopia's pointers are white |
| The binnacle grows a filleted lobe below the left dial that carries the LIFTER button, engraved "LIFTER" (plate v6, R3 ruling 4) | ref_01: the button sits on the binnacle; on plate v5.1 its boss hung over the outline onto black (AHP12, 02_lifter_3x.png) |
| The base-hue budget is not met: the tokens' `colorRoles.budget.baseHueMinPctOfLit` asks for 80%; the product page shows 0% in every state (V12) | The recreation's lit ink is the Utopia's own: white or cream dial print and cyan and yellow screen figures (ref_01, ref_02). Red is used only for the red zone and the limiter; the colour-vision views read the stages by the lip's and tip's position |

## Measured on real cars (build thread, 2026-12-22)

This section wins over every older text above it. The film-bar order of 2026-12-22 sent the thread back to the car. The older readings came straight off slanted photos, where an angle can be 15° out; here each dial was fitted in perspective.

### Photos

Opened in the PC browser and measured there. Crops stay on the FH6 drive (`D:\FH6\dashes\pagani_horologerie\references\views_2026-12-22\`, links in `references\SOURCES.md`), never in git.

| Views | Car | What it settles | Source |
|---|---|---|---|
| A1 to A10 | Roadster, driver's view, daylight, light aluminium | the whole binnacle nearly head-on: outline, brow, warning windows, lines, dials, both buttons | [photo](https://www.thedrive.com/wp-content/uploads/2026/08/pagani-utopia-roadster-test-jerry-perez-36.jpeg), [The Drive, J. Perez, 2026](https://www.thedrive.com/car-reviews/pagani-utopia-roadster-review) |
| B1, B2 | the same car from the passenger's side | how far the collars, the screen and the windows stand up or sink | photo 34 of the same review |
| C1 to C4 | Coupe, door open, 3,840 px | the porthole's plate and wheel, the hand's loop, two lit warning lights | [photo](https://images.evo.co.uk/evo/2025/03%20March/Pagani%20Utopia%20drive%20final-8.jpg), [evo, 2025](https://www.evo.co.uk/pagani/utopia/207610/pagani-utopia-2025-review-ps22m-huayra-successor-nails-the-hypercar-formula) |
| D1, D2 | Coupe on the road in SPORT | the live screen: figures, bars, the gear between two light lines | photo 4 of the same review |
| F1 | a customer's coupe | the dark binnacle finish | [duPont Registry](https://news.dupontregistry.com/blogs/reviews/first-drive-review-the-2024-pagani-utopia) |
| G1 to G3 | Coupe, chassis 12, at night | the sharpest dial: ticks, numerals, pins, hand | [RM Sotheby's, 2025](https://rmsothebys.com/auctions/id25/lots/r0036-2024-pagani-utopia) |

### The dials

A plane-to-picture fit (8 parameters) on the inner ends of the ticks, or on the numerals' middles where no tick is sharp. The two pins on the print are the level line.

| Dial | Photo | Points | Residual (rms) | Result |
|---|---|---|---|---|
| Speedometer | G (close-up) | 21 ticks | 1.24 px of 1,920 | 0 to 370 km/h = 270.4°, zero at −135.2° from 12, pins at ±90.4° |
| Speedometer | A3 | numerals | 2.6 px at 4.5x | 273° through the numerals (the end ones stand outside their ticks); pins at −90.2° and +91.2° |
| Rev counter | RM interior photo | 16 ticks, 3.5 to 7.0 | 0.18 px | 38.57° per 1,000 rpm = 270° for 0 to 7,000 |
| Rev counter | G, out of focus behind the screen | 16 ticks, 0 to 3.75 | 1.4 px | agrees with 270° |

| Part | On the car | On the dash |
|---|---|---|
| Sweep | 270°, half past seven to half past four, both dials | the same |
| Km/h print | 0, 20, 50, 80, 110, 140, 170, 200, 230, 260, 290, 320, 350, 370; a tick every 10 | the same |
| Rev print | 0 to 7, a tick every 250; the 7 and the last ticks red | per car (RL15, RL16): one step above the live limiter; red from the live shift rpm once the shift is due |
| Ticks | one inner end for all; the numbered ones reach further out | inner 140.4 px, outer 150.2 and 154 px |
| Numerals | a slim upright stencil face, cap 23 to 26 px at our size, stroke 0.09 of the cap; between the ticks and the silver centre | the same forms drawn as strokes; cap 29 px (revs) and 25 px (speed), stroke 0.115 |
| Numerals beside a pin | 50, 80, 290 and 320 stand 11.4° to 12.1° off the pins, their ticks 8.5° to 13.4° | within 14° of a pin a numeral stands 11.8° off it |
| End numerals | the 7 about 5° inside its tick, clear of the porthole's plate; the 370 about 3° outside | the same |
| Pins | one at 9 and one at 3 o'clock on the print, dark hexagon sockets | r 116.4 px, 6.5 px |
| Hand | two bars with an open slot, a slim neck, a white baton 6 px wide on the print, a looped counterweight | the same: slot from the hub to r 73, neck at r 85 to 101, the baton 8 px wide from r 101 to 148 |
| Silver centre | flat spun plate, a turned step, a polished bevel, two socket screws; 0.51 of the lip. Its light is a fan that depends on the angle only, no rings: 5th percentile, median and 95th percentile of the linear light 0.11, 0.30, 0.64 (A8) and 0.10, 0.26, 0.50 (A9) | the same, no dome; the turning marks are kept shallow, so the fan stays inside those levels; smooth, without grain (A8, A9, G1) |
| Hub | 0.155 of the lip, spun, with a bevel; cooler than the silver round it (linear RGB, A9: 0.234, 0.268, 0.326 on 0.273, 0.281, 0.280; A8: 0.623, 0.645, 0.636 on 0.348, 0.325, 0.289): 0.95 to 1.9 times as light as the silver | the same, in a light, cool satin metal |
| Porthole | 0.275 of the lip, 0.295 below the pivot, in a bell-shaped plate held by two small screws; an open toothed wheel with **four** spokes, one polished domed cap on its axis (0.27 of the wheel), nothing over the rim, a gilt part behind it (C2, C3, D1, G1; found by orch-hypercar, 2026-12-22 11:16). The plate is satin metal, darker than the silver and much lighter than the print (C2, C3, D2); its hole has a plain edge that catches the light on one side | the same: cover 52 px, hole 37, wheel 32, cap 9; the plate finely blasted |
| Collar | 1.07 of the lip. From the print out (A3): the dark ring, a soft dark bevel, a satin slope, one slim bright lip, a satin slope outside; no black gap between it and the body, only a thin dip | the same, the lip 4.6 px wide; how light it is comes from the film (below) |
| Body | vertical machined lines, 6.0 to 6.2 px apart at our size: reference 01 shows 3.05 to 3.12 of its own px to a line, and each line has its own depth (A10). The wider bands on A2 to A4 and B2 are moiré of the camera; they gave the 0.02 of the lip (8 px) of board v4.0. The coupe of C2 is bead-blasted, without lines. **How light and dark they are** (A4 and A10, scaled to our size and folded over one line): the dark stripe falls to 0.75 to 0.85 of the mean, the light one rises to 1.16 to 1.22, and each takes about half the pitch; one by one, a dark line falls to 0.61 to 0.91 of the mean (middle 0.73 to 0.82) and the rib beside it rises to 1.10 to 1.37; along one line the light varies by 5 to 10 %; beside LIFTER and SOFT the lines just run out, and the metal there is 0.92 to 1.22 times as light as the lines | lines every 6 px, each a dull cut of its own width in a satin rib, the same screws |
| Brow | a hollow carbon visor that stands far out over the face, so the metal under it lies in a soft shade that ends about 40 px further down (A4, A7); rounded over at both ends, dropping beside the screws; a smooth dark rim 5 to 6 px wide with a thin light, a very fine twill inside, its ribs about 3.1 px apart (A1, A4, B1) | the same: it stands 84 px out |
| Screen | 1.15 lips wide, a machined crossbar a quarter of the way down, about 15 px high at our size (A1: 9.7 of 287 px; A7: 30 to 34 of 894). It is a round bar with one soft highlight along it (D2), or two in a low sun (A7) | the same, polished softer than the lips |
| The screen's type and colours | a wide geometric sans; labels in mixed case, yellow-green; figures and scales warm cream; the unit small, close behind its figure; the neighbouring gears smaller, yellow-green, on a faint olive glow; the two lines fade out at both ends, red in SPORT and pale in COMFORT (D2, A7, E1) | Outfit, the closest of the repo's fonts; print cream `#E8DEC8`, the live figures and bars a step brighter (`#F3E9D3`, so that small ones keep 4.5:1 at the glance and the hands still lead), yellow-green `#A2B24C`; lines white at rest, warm at the shift, red on the limiter |
| The almond | a blank-edged pointed plate, about 93 x 17 px, its middle 45 px above the hub's, with the maker's name on it (A8, A9, C3) | the same plate without the name |
| Buttons | LIFTER low left, a second one low right (its word is half hidden: "SOF", our reading SOFT). A10: the turned face is 0.78 of the button, then a fine dark groove and a broad shoulder that rolls over into a narrow gap; the hole's edge shines on one side only, no bright ring | the same, each word on a smooth satin pad (A5, A10); the button is 0.71 of the car's size, like its lobe |

### Answers to open questions
- **The two dark slots** (Step 1, item 11) are warning-light windows: C1 and C4 show a red P and an amber engine light in them. They stay black here, because the game sends no warning light.
- **Counterweight and tail:** an open loop behind the hub. **Hands:** white batons on slotted metal bars.
- **Typeface:** the dials' own stencil numerals; no font on the PC has them, so the dash draws them.
- **Second finish:** the light aluminium (A, B, D) is the default by Lead · Design's R0 (2026-12-22); the dark binnacle (F1, photo 1) is a customer's choice.
- **Still open:** an mph face. (What turns the porthole's wheel, and the start-up sweep: "The start-up film".) Two US cars were found on 2026-12-22, but no numeral on their dials can be read (`references\SOURCES.md`), so the mph face stays ours.

### Superseded
- Step 1, items 2 and 3: "about 285° from −150°", "0.75° per km/h", "380". Item 4: "conical centre". Item 5: "no visible tail or counterweight", hub "0.17". Item 12: Saira for the numerals.
- Rows of the table above: the sweep as a departure (the car sweeps 270° too), "Speed scale 0 to 360", critically damped needles (now the instrument-motion rules, `needles.rs`), diagonal flutes, the polished dome, the hub's 0.17, Saira Semi Condensed numerals, the needle's lit core, the unit plaques.
- The rows on the shift lights, RL20 and RL21 above, in their parts only: the chapter ring is now a band on the tach's bevel, the drum's lip is the gear's two bowed lines, and the red end of the scale is dark print at rest (0.17) that lights up at the shift (Lead · Design, 2026-12-22 12:35). The stages and the one strobing tip are the same. `docs/design/families/classic-analog.md` says it the same way.
- Reuse gate: the speedometer's scale is the car's. The speed figure uses the kit's `Painter::number` and `common`'s `SpeedReadout` (the 0.6 hold), as `common/speed.rs` does; that component centres its three cells, and the car's figure stands right-aligned before its unit.

### Departures of boards v4.0 to v4.5
Lead · Design's R0 of v4.0: PASS (2026-12-22, `boards\v4.0_review_orch-reviewers\FINDINGS.md`).

| Departure | Why |
|---|---|
| The body is 2.57 times as wide as high, the car's 1.72 | The cockpit envelope (1,440 × 560). The arc, the brow and the button lobes are flattened; everything else keeps its proportion |
| The mph face: 0, 20, then every 30 to 230, a tick every 5 | The dash defaults to mph (TJX, 2026-12-16: "we do mph") and no photo shows a real mph face. It follows the car's own rule, and 230 mph is 370 km/h, so the hand stands at one angle for one speed |
| Numerals 25 and 29 px high with a stroke of 0.115, the car's 24 and 0.09 | The blur gate for print (2.5:1) at 960 × 540 |
| The pointed almond plates on both silver centres are blank, 1 px proud with a fine line round the edge | The car's carry its maker's name (A8, C3), and no maker is baked into the plate (Lead · Design, 2026-12-22 12:35). The car's oval at the screen's foot became the logo zone: the driven car's logo |
| The two buttons are 0.71 of the car's size, like the lobes of the body they stand on | The flattened body has no more room for them inside the envelope. Turned face, groove and shoulder keep the car's proportions (A5, A10) |
| The gear is about three times the car's | Rank 1 of every dash |
| The speed also stands in figures over the crossbar, white and larger than the car's | On the car too (D2); the glance gate |
| Boost where the car shows coolant; Torque, Power, Tyres and Trip where it shows clock, date, consumption and range | The game sends none of those |
| The gear's two light lines warm at the shift and hold red on the limiter; the tach's band and its strobing 33 px tip | The car draws the lines red in SPORT (D2). RL1 to RL3: the cue sits in the car's own parts |
| Warning windows stay black, no drive mode is named | Nothing true to show |
| The metal is darker than on the daylight photos: at the dash's size its lit part has a median near 0.03, the car's face on A2 0.4 | TJX's own film renders are the bar for light, exposure and depth: "it looks insane realistic compared to what you did" (2026-12-21) and "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners" (2026-12-22). The photos still decide shape, parts, colours, finish and which part is lighter than its neighbour |
| The hand's white end has a ridge and two sides, 0.92 and 0.42 | The car's is off-white with light metal edges (A2, A3). One flat white looked like paper beside metal in that light (Lead · Design, 2026-12-22 22:59) |
| The milled body can be switched off; the dials then stand alone and the screen gets a rolled edge | TJX, 2026-12-22, for every dash: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option" |
| TJX's own pearl logo stands in the logo zone of every picture | TJX, 2026-12-22, for every dash: "For all dashes instead of using Porsche use my logo in the film color the white pearlescent version but to fit like a normal car logo brand or name" |

## Housing in the wheel delete (draft by the build thread, 2026-12-22, for Orchestrator · Scrim & dash fit)

- **What it is.** This dash brings its own case: the Utopia's binnacle. With no wheel in the car, the crescent stands free on the column's end under its carbon brow, and what covers the factory dials behind it is the scrim's plate, not a second frame round the crescent.
- **Hardware.** The binnacle keeps its own finish (light aluminium, vertical lines). It needs a foot: on the car the cut-out at the crescent's bottom arches over the steering column's dark boot, with a bolt at each end (D1). So the plate behind should show the end of that boot in the cut-out and the binnacle's own soft shadow, nothing more.
- **Keep clear.** Everything between the button lobes and over the brow is outline against black: no panel edge may run within 12 px of it.
- **Sources.** A1, B1 and D1 for the case and its foot. How it would sit in another car's binnacle is our own design.
- **Open.** The compact layout for tight binnacles (`COMPACT-BOX.md`) has no board yet; no dash waits for it.

## The start-up film (2026-12-23, measured by the build thread)

A Utopia started by its driver, seen from the driver's seat, both dials in view: [https://www.youtube.com/watch?v=cdRl8yJBVQY](https://www.youtube.com/watch?v=cdRl8yJBVQY), 52.8 to 55.4 s. Read frame by frame; script and values in `D:\FH6\dashes\pagani_horologerie\review\film_start_up\`.

| What | Measured | In the code on 2026-12-23 |
|---|---|---|
| The sweep | Both hands leave 0 on the frame on which the warning lamps light (52.93), stand at the end of the scale (7 and 370) one second later and turn back at once; at rest again at 54.9. An even 270 degrees a second, no wait at the top | 0.47 s each way |
| The wheel in the rev counter's porthole | It turns **with its hand, degree for degree, the other way round**: 270 degrees against the clock while the hand goes 270 degrees with it, and back again. One wheel in mesh with an equal one on the hand's arbor explains it | the same way round, 28/30 |
| The wheel in the speedometer | Not measured yet: a reflection lies over it in this film | the same way round, 48/30 |
| The light | Figures, ticks and a ring at the rim light up in blue about 0.15 s after the lamps. Photo 03 has them white: the colour is the driver's choice | cream, as on boards v3 to v4.5 |
| The screen | Dark through the sweep; the maker's name comes up in its top band after it (55.4) | drawn from the first frame |
| The engine starts | The rev hand and its wheel rise together from 55.07 | - |
