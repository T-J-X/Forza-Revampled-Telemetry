# AmgMbuxSuperscreen research: the W214 E-Class driver display, Sporty style

Step 1 of `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`. Researched on 2026-11-28 from Mercedes-Benz press releases, MBUSA owner's manual supplements, reviews and owner forums (marked as such), and one press-grade photo of the real display studied at full size. Every point names its source. Where no source says something, the gap is listed at the end and not guessed.

## Deliberate changes (read first)

The numbered changes below record the v3 proposal. The v6 table near the end records what shipped. For board v7 use the two photos below, [AGENTS.md](AGENTS.md) and [TASK.md](TASK.md). On `7b2a3ed1` the walls carry revs, the gear sits at bottom right, the logo lies on the road and only the two white cells flash. The PR 242 ruling still applies.

1. **No flashing area outside the shift strip.** The real Sporty display has no shift light at all. The house rule is that nothing large flashes ([TOKENS.md](../../../../../docs/design/TOKENS.md), limiter strobe). The first plan was a thin 14-segment strip along the glass's top edge; it was never shipped. What the dash does instead is change 1 of "As shipped".
2. **Deltas by role, with a sign.** This style shows no lap or speed delta. If an AMG dash shows one (TRACK PACE), faster and slower use the `go` and `warning` roles with a sign and a direction, never colour alone.
3. **No maker's marks.** The logo zone (bottom left) shows the driven car's logo, or the custom name. No AMG, Mercedes or star mark is drawn anywhere, and no asset carries one.
4. **Palette roles, not literal colours.** The red is the dash's own default palette, `paletteModes.familyDefaults.amgMbux` in `data/design_tokens.json`: primary `#E3122E`, secondary `#C3C8CF`, accent and shift `#FFFFFF`. TJX chose "red, like the real display" on 2026-11-28, past the tokens' 5% red budget. It applies while the host palette is factory or family; a custom or random palette replaces it, and the Blender tunnel plate is luminance-only so it recolours with the primary.
5. **A swappable font.** The real numerals are Mercedes's corporate sans, which is not freely licensed. The dash uses Barlow Semi Condensed (SIL OFL, the pack's `dial` face), light and slightly slanted. If the user picks a display font in the OSD, the numerals follow it.
6. **The gear moves into the tunnel.** The real display sets the gear small, in the selector stack at the bottom right ("R N D P"). The house rank order puts the gear first, so the dash draws it large in the tunnel's vanishing disc, where the real display leaves a grey glow. The bottom-right box keeps the real one's place and shows `M` and the gear.
7. **The crescents are the rev counter.** In the photo the two red crescents stand at full length while the car is parked (0 rpm), so they read as decoration around the speed and the rpm digits, not as a fill. The dash makes them fill bottom to top with the rpm, because a rev counter must move and the house rules ask for a fill that reads at a glance. How the real crescents move while driving is unverified (gap 1).
8. **Speed above, rpm below, both smaller than the gear.** The real display sets speed (top, about 12% of the screen height) and the rpm digits (in the floor, larger than the speed) as its biggest figures. Here the speed is rank 2 at cap 60, and the rpm is rank 4 at cap 44 under it.
9. **What the telemetry cannot fill is left out.** The real bottom row holds fuel, the clock, telltales, the outside temperature and the 48 V or high-voltage battery, and the real top row holds assistance icons. Forza sends none of these, so none are drawn. The engine-data widget shows boost (from the packet) where the real one shows oil temperature and pressure in kPa.

## What this dash recreates

**The driver display of the E-Class generation that carries the MBUX Superscreen (W214, 2023 on, and the Mercedes-AMG E 53 HYBRID), in its "Sporty" style.**

- The W214 interior has a 12.3-inch driver display that is "visually detached" from the Superscreen: a 14.4-inch central screen and an optional 12.3-inch passenger screen under one glass (MBUSA, "A bridge between tradition and digitalization: the new E-Class", 25 Apr 2023, whose MBUSA links now return 404; the same release word for word: [automotiveworld.com copy](https://www.automotiveworld.com/news-releases/a-bridge-between-tradition-and-digitalization-the-new-e-class/); [paultan.org, W214 launch](https://paultan.org/2023/04/26/2024-w214-mercedes-benz-e-class-mild-hybrids-phevs-up-to-115-km-ev-range-mbux-superscreen); [ComputerBase, MBUX in the W214](https://www.computerbase.de/2023-04/mercedes-benz-e-klasse-w214-mbux-3/)).
- The driver display has "two display styles (Classic and Sporty) and three modes (Navigation, Assistance, Service)". "The 'Sporty' style is dominated by the color red, with a dynamically designed central tachometer." An optional 3D driver display "allows spatial scene perception with a real depth effect" ([the E-Class release, automotiveworld.com copy](https://www.automotiveworld.com/news-releases/a-bridge-between-tradition-and-digitalization-the-new-e-class/)). The C-Class (W206) release uses the same words: "dominated by the colour red, with the dynamic design of the central rev counter" ([Brand Spur, C-Class release](https://brandspurng.com/2021/02/24/the-new-mercedes-benz-c-class-saloon-and-estate-this-is-how-inspiring-the-comfort-zone-can-be/)).
- The AMG E 53 HYBRID adds "AMG-specific and hybrid-specific displays" in the driver and centre screens ([MBUSA, AMG E 53 HYBRID](https://media.mbusa.com/releases/performance-and-efficiency-in-a-new-combination-the-mercedes-amg-e-53-hybrid); French press kit: [cp-amg-e53-hybrid-fr.pdf](https://media.mercedes-benz.fr/download/768cdcf4-eeee-45b1-9ab0-babc55fbe817/cp-amg-e53-hybrid-fr.pdf)). The CLE 53 supplement lists the AMG menus Classic, Understated, Service, Supersport and TRACK PACE ([MBUSA, MY24 AMG CLE Coupe owner's manual, p. 26](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf)). Sporty is the base-car style that every W214, AMG included, carries.

The 3D driver display is a separate option; owners discuss it in [mbworld, "3D instrument cluster"](https://mbworld.org/forums/e-class-w214/905475-3d-instrument-cluster.html) and [mbworld, "IP choices"](https://mbworld.org/forums/e-class-w214/923372-ip-choices.html) (owner forum). Reviews with photos of the screens: [CarExpert, AMG E 53 HYBRID](https://www.carexpert.com.au/car-reviews/2025-mercedes-amg-e53-hybrid-review); [AutoGuide, the MBUX driver displays of the GLC](https://cdn-fastly.autoguide.com/auto/manufacturers/mercedes-benz/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays-44607835), which carries the same MBUX step; [jesmb.de](https://jesmb.de/15413/).

## What makes it recognisable

The parked [W214 in Sporty mode](https://www.motaauto.com/wp-content/uploads/2024/09/2024-Mercedes-Benz-E-Class-2.jpg) is 1600 × 1066, with km/h above a separate mph box. The [GLC 300 Sport photograph](https://cdn-fastly.autoguide.com/media/2023/10/10/11241/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays.jpg?size=720x845&nocrop=1) in [AutoGuide’s tour](https://www.autoguide.com/auto/manufacturers/mercedes-benz/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays-44607835) is 720 × 405 and shows 1,400 rpm. Both were checked on 2026-12-27 at their published sizes. Keep the images outside Git.

To align the W214 photo, place (792.5, 465.5) at (1920, 1799) in the 4K frame and multiply offsets by 1.0225. At an outer band radius R of 300 px, sample both sides every 2° from 10° above horizontal to 30° below. Locate each edge by the steepest local change in red minus the average of green and blue, after taking the angular median over ±1.25°. The W214 band spans 56.25 px at the median, with the middle 90% from 55.25 to 57.48 px. The same measurement on the `02_mid_cruise` frame from `7b2a3ed1` gives 74 px, down to about 59 px near the floor. Its face has a bright stripe. The median of the 42 radial p95 values is 0.217 in linear luminance, excluding 6 px at the inside edge and 7 px at the outside. Board v7 calls for a 57 px band with a face at or below 0.16.

The resting red front is near 0.39 R on the W214. On the GLC, measured about (358.5, 206.5) with R about 130 photo pixels, the bright front is near 0.54 R. The GLC is seen at an angle. Two different cars cannot establish a motion curve or absolute screen brightness. Keep the front ring and its motion separate from the five fixed ribs.

### Layout
1. **Three zones.** A G-Force widget at the left, an Engine data widget at the right, and the "tunnel" rev counter in the middle, taking about 55% of the width.
2. **Two red bands.** The inner and outer edges are nearly concentric. The light fades above the centre and the floor cuts the band below. The fine diagonal texture stays inside the band.
3. **The tunnel.** Thin rings run down to a smooth grey-white disc. At R = 300 the five board radii are 51, 84, 117, 153 and 195 px. Dots sit on the walls. The coloured stripes on the photographed disc are camera moiré. The sky ends at the horizon, the red crosses it and the floor underneath is black.
4. **The floor.** A dark trapezoid opens from the disc to the bottom edge, its edges drawn as thin lines in perspective. It holds the rpm figure ("0", large, slanted light digits) with "rpm" under it.
5. **Side scales outside the bands.** The W214 sweeps about 48° with torque at left and power at right, a mark at zero and no row of fine ticks. Its negative values allow recuperation. The GLC sweeps about 32° with zero at the bottom. Violet haze above the horizon sets off the numerals. See the shipped table for the difference in our scales.
6. **Speed at the top centre.** It is thin, about 12% of the screen height, with "km/h" under it and a second readout "0 mph" in a small box. A thin horizontal line runs either side of it just below the digits, across the tunnel.
7. **Bottom row.** Fuel bar, clock, telltales, READY, P, outside temperature, battery bar, EL mode and the selector stack "R N D P" with the engaged position large.
8. **Widgets.** G-Force: two red rings with a crosshair and a red dot on a round dark lens, its title above. Engine data: a round gauge with a small scale (20, 140, 150), a pressure in kPa in the middle and an oil-can symbol, its title above.

### Colour, light and type
9. **One saturated red on true black.** Measured from the photo: about #E0102A to #FF2030 in front and #5A0010 in depth. Type is white for live values and grey for labels and scales. Nothing else is coloured apart from the green READY and the blue P and EL telltales.
10. **Light type.** The figures lean roughly 15° (a horizontal offset of 0.28 times cap height). On the GLC the leading 1 in 1400 stands taller than the 400. Keep the thousands prominent for the glance test. The real typeface is unidentified. The signed implementation uses Saira 500 for the figures and 600 for the gear. Board v7 will test weight 450 for the speed, rpm and scales.

### Motion
11. **Not documented.** No source read describes how the crescents, rings or scales move while driving. A start-up animation exists in owner videos but was not opened (gap 1).

## How the dash matches each feature

| # | Feature of the real display | In the dash | Match |
|---|---|---|---|
| 1 | Three zones: G-Force, tunnel, Engine data | G-Force widget at x −566, tunnel at the centre (crescents at r 278), Engine data at x 566 | matched |
| 2 | Two tapered red crescents, about 85–90% of the height | Crescents of r 278 round (0, −36), 40 px at 9 and 3 o'clock with a sine taper to points over ±52°, about 80% of the glass height; unlit body in the primary at 20% | matched; they fill with rpm (change 7) |
| 3 | Rings receding to a grey disc above centre | Six rings from r 245 at (0, −36) to r 97 at (0, −62), dimming with depth; a grey-white radial glow in the disc | matched (Blender plate with the halftone next; procedural fallback today) |
| 4 | Dark floor wedge holding the rpm | A dark trapezoid from y 92 to 196 with red edges, the rpm at cap 44, slanted, with "rpm" under it | matched; the rpm is smaller (change 8) |
| 5 | Torque left and power right, thin arcs, numerals inside, zero low | Arcs of r 360 from 138° to 218° (80°), 21 ticks, numerals inside at r 314, a white live fill outside the line; units follow the user's power unit (Nm with kW, lb-ft with hp) | close: zero is at the bottom, because the telemetry has no recuperation, so the scale has no negative part; the span is 80° to keep the arcs on the lower glass |
| 6 | Thin speed at the top with lines either side | Speed at (0, −230), cap 60, light and slanted, its unit under it; the lines either side are replaced by the shift strip along the top edge | changed (change 1) |
| 7 | Bottom row and selector stack | The car's logo at the bottom left; a box at the bottom right with `M` and the gear | changed (changes 3, 6, 9) |
| 8 | G-Force rings and dot; Engine data gauge | G-Force: rings at 0.75 and 1.5 g, crosshair, the felt-force dot on the gBall spring. Engine data: a 270° boost gauge from −1 to 2 bar, the value in psi (mph) or bar (km/h) | matched; boost replaces oil (change 9) |
| 9 | One red on black, white and grey type | The `amgMbux` palette, static parts at the tokens' 20% luminance cap, live values in ink | matched (change 4) |
| 10 | Light slanted grotesque | Barlow Semi Condensed 300 with a 0.10 synthetic slant for speed and rpm, 400 for the gear, 500 for labels | close (change 5) |

## Shared AMG MBUX notes

For the four later AMG threads (`AmgMbuxSupersport`, `AmgMbuxClassic`, `AmgMbuxTrackPace`, `AmgOneF1`), to read before they search. What is here is sourced above or in the source named.

**Menu structure, by generation.**
- First-generation MBUX (A 35 / A 45, CLA 35 / 45, 2018 to 2019) has AMG styles Classic, Sport and Supersport, plus an AMG Performance menu: Warm-up, SETUP, G-meter, Engine data, and RACETIMER on cars without TRACK PACE ([A 45 / CLA 45 release](https://www.automotiveworld.com/news/the-new-mercedes-amg-a-45-4matic-and-cla-45-4matic-the-super-sportscars-in-the-compact-class-2/)). Sport is "a high-tech turbine look with decidedly sporty black/yellow contrasts" ([CLA Shooting Brake release](https://www.automotiveworld.com/news-releases/the-new-mercedes-benz-cla-shooting-brake-extravagant-and-practical-sports-car-with-load-space/)).
- Second-generation MBUX (2020 S-Class on; C 43 / C 63, SL R232, AMG GT C192, S 63) has the menu bar Understated (press: Discreet), Sport (press: Sporty), Classic, Navigation, Assistance and Service, plus the AMG-only Supersport and Track Pace ([S-Class "My MBUX"](https://media.mercedes-benz.ca/releases/release-97ed16fa779e41ce1c8368df0d064d7f-meet-the-s-class-digital-my-mbux-mercedes-benz-user-experience); [MBUSA, AMG C Sedan MY24 owner's manual](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf)).
- The W214 step (E 53, CLE 53) has the base styles Classic and Sporty. The AMG supplement adds Supersport and TRACK PACE (sources under "What this dash recreates").
- The manual legends:
  - Supersport is current torque, centre content, current power.
  - TRACK PACE is G-meter, centre content, telemetry.
  - Classic is speedometer, tachometer, gear display, battery or coolant, outside temperature, centre content, time and fuel.

**Colour roles.** Sporty is "dominated by the color red". First-generation Sport is black and yellow. Manual mode shows a yellow `M`. Cold temperatures are blue, G-meter maxima red, and TRACK PACE deltas green or red (same sources). In this repo:
- Each AMG dash uses the `amgMbux` family palette as its default: primary red, secondary cool grey, accent and shift white.
- A dash whose real display is red (Sporty, Supersport) keeps red structure, past the 5% budget, on TJX's 2026-11-28 choice.
- A dash whose real display is not red (TRACK PACE, Classic) uses red only where the real one does.
- The `M` tag is drawn in the palette's `primary_text`, not a literal yellow, so it follows the palette.
- Shift is white, so the strip reads apart from the red.

**Type.**
- No source names the cluster's typeface; Mercedes's corporate type is not freely licensed.
- This dash uses Barlow Semi Condensed (OFL): weight 500 with a 0.10 synthetic slant for the speed, rpm and live values, 400 upright for the gear, 500 for labels. Labels are set in mixed case with tracking, as the real "G-Force" and "Engine data" are (v6; v3 set them in capitals).
- Later AMG dashes should reuse the same family, so that the five read as one maker's screens.
- The user's display font replaces the numerals.

**Motion timing.** None is documented by Mercedes. The house timing applies:
- the ribbon spring for fills, with a 60 rpm backlash on the limiter;
- `HeroGear` for gear changes;
- the gBall spring for the G dot;
- the limiter strobe at 10 Hz from a lit start, keeping a fifth of its light in the dark phase;
- a 2 Hz breath in reduced flash.

This dash's upshift moment is a ring running from the disc out to the crescents in 320 ms. A sibling should invent its own moment and not reuse it.

**Geometry.** The W214 driver display is 12.3 inches at about 2.67:1. On the 4K cockpit anchor this dash's glass is 1412 × 522 px in a 14 px bezel (x ±720, y −314 .. 236), inside the cockpit envelope. A sibling that recreates a 12.3-inch screen can take the same `housing` and `screen` rects from `geom.rs`.

## Round v5: weather and the road logo (research, 28 Nov)

TJS, 09:07: "The animated clouds should match the ingame weather so also rain would be cool as fuck or that I can turn on" and "And have the logo on the road".

**What the game sends.** The official FH6 Data Out page (support.forza.net, article 51744149102611, read 09:12) lists no weather, rain or wetness field. The only puddle channel is `WheelInPuddle{FrontLeft,FrontRight,RearLeft,RearRight}` at bytes 132, 136, 140 and 144. It is an S32 that the page defines as 1 in a puddle and 0 out of one, so it is a flag, not a depth (the Motorsport name `WheelInPuddleDepth` does not apply). `SurfaceRumble*` (148 to 160) is a force-feedback value with no stated range. Since main 60c99c9, fh6-core decodes them as `wheel_in_puddle_{fl,fr,rl,rr}` with `wheels_in_puddle()` (0 to 4), matrix input `puddle`. All 20 golden packets carry 0 there, so no recorded rain capture exists yet. The page's own field list adds up to 323 bytes against its stated 324, so check the offsets on a real capture before trusting them.

**What follows for Auto.** A puddle flag fires only while a tyre crosses standing water, so it cannot say "it is raining" frame by frame. Auto therefore keeps a wetness level from 0 to 1:
- each **new** puddle (a rising edge on any wheel's flag) adds 0.15, and contact time adds only `dt / 60 s`, so one long ford counts as about one puddle. A first draft that added `dt / 2 s` of contact tripped rain on a single 6 s ford in simulation (`research/auto_weather_sim.png`, synthetic logs, not real data). With the hit rule, a ford peaks at 0.24 and a splash every two minutes at 0.21, and neither shows rain. Ten minutes of rain (a puddle every 5 to 20 s) shows rain after about 30 s of hits and clears about 2.5 minutes after the last one;
- it decays with a 90 s time constant, so rain stays on between puddles and fades about three minutes after the last one;
- rain shows above 0.35 and clears below 0.15 (hysteresis, so it never flickers);
- the rain layer fades in and out over 4 s.

This needs the real-game check (session C): drive in FH6 rain and in clear weather, log the four flags, and confirm that rain on tarmac gives puddle hits often enough and that dry roads give none (fords, splashes). If dry roads trip it, raise the threshold. If rain gives too few hits, Auto stays off and the manual Rain switch carries the feature. The **setting** is `Weather: Auto | Clear | Rain`, per dash, with Clear as the default until the check passes.

**Rain, as drawn on board v5.**
- Streaks radiate from the vanishing point, and their length and speed scale with `speed_ms`.
- Beads sit on the near ribs below the horizon.
- The sky darkens by about a third, and the road takes a wet sheen. The clouds always stay. TJS, 09:16: "Just don't lose the clouds they look sick and will animate nice". Rain dims and greys them but never replaces them, and they keep drifting with speed in every weather.
- The streaks are thin (1 to 2 px) and grey-white at low alpha, and they change position, not brightness. That keeps them out of the flash audit's scope: they are motion, not flashing.

**Road logo.** The car's logo (from `fh6-kit::logo::draw`, never an AMG or Mercedes mark) is painted flat on the road near y 150 under a vertical squash of about 0.34. It is a faint satin decal that turns glossy when wet. It is static, so `static` must show it under the 20% cap. It replaces the bottom-left logo box.

### Rain from real physics (research, 28 Nov 10:40)

Study chart: `/mnt/project-files/amg_mbux_superscreen/research/rain_physics_study.png` (a chart, not a design).

**Fall speed.** The Foote and du Toit fit to Gunn and Kinzer (1949), as tabled in Bringi, Thurai and Baumgardner (AMT preprint amt-2017-401, Table 1), gives these speeds at sea level: 0.7 mm about 2.6 m/s, 1 mm about 3.9 to 4.0 m/s, 1.5 mm about 5.4 m/s, 2 mm about 6.5 m/s. Big drops top out near 9 m/s (the textbook Gunn and Kinzer ceiling, not read in this round). The dash uses 6.5 m/s for steady rain. A drizzle variant at 4 m/s is noted for later.

**Where the streaks come from.** In the car's frame a drop moves at (−v_x, −v_t, −v_z). So the rain's focus of expansion (the point the streaks fan out from) sits at elevation atan(v_t / v) above the horizon, and sideways at atan(v_x / v_z), which is the car's slip angle. With the tunnel's virtual focal length f = 312 px (the 180 px sky window spans about 30°), the focus sits at these heights:

| speed | source elevation (2 mm drops) | px above the horizon |
|---|---|---|
| parked | 90° | streaks fall straight down |
| 10 mph | 55° | 454 (off the top: near-vertical streaks) |
| 20 mph | 36° | 227 (at the top of the sky window) |
| 40 mph | 20° | 113 |
| 60 mph | 14° | 76 |
| 90 mph | 9° | 50 |
| 130 mph | 6° | 35 |
| 180 mph | 5° | 25 |

This is the dash's own data-driven idea for the rain. When you pull away the rain falls straight down, and as you speed up its source sinks towards the horizon and the streaks fan out into a warp. In a drift the source slides sideways by f·tan(slip) (83 px at 15°, 180 px at 30°), so the rain shows where the car is actually going, not where it points. Streak length follows the drop's speed across the screen over one frame of persistence, so streaks are short at the source and long at the tunnel's edge. Inputs: `speed_ms`, `velocity_x`, `velocity_z` (or `car_slip_angle_rad()`, already in fh6-core).

**Rain motion timing (3D particle simulation, 28 Nov 11:10).** I simulated drops 0.6 to 30 m ahead falling at 6.5 m/s, projected with f = 312 px and counted only inside the tunnel circle (`research/rain_motion_study.png`; script in the thread's scratchpad, synthetic, not game data).

| speed | median life | 90th % life | median streak per frame | 95th % streak |
|---|---|---|---|---|
| 10 mph | 0.52 s | 0.97 s | 2 px | 7 px |
| 40 mph | 0.38 s | 0.83 s | 3 px | 12 px |
| 60 mph | 0.32 s | 0.72 s | 4 px | 22 px |
| 100 mph | 0.23 s | 0.48 s | 7 px | 37 px |
| 130 mph | 0.18 s | 0.37 s | 10 px | 51 px |
| 200 mph | 0.13 s | 0.25 s | 14 px | 84 px |

What follows for the draw plan:
- A one-frame streak is too short to read as rain below about 60 mph. The eye and a camera both integrate over more than one frame, so the dash draws each streak over **3 frames of persistence** (1/20 s). That's 6 to 43 px median, and the 60 px cap only bites on the longest outliers above about 100 mph.
- A drop lives 0.13 to 0.5 s, so to keep about 70 streaks on screen the fixed slot array (72 in this plan; 140 as built, `rain::DROPS`) recycles a slot as soon as its streak leaves the circle. That spawns about 140 per second at 10 mph and about 550 per second at 200 mph. No allocation: it's the same array with a new seed per slot.
- Each slot's phase advances by real projection (z falls by v·dt, the head is at f·(x, y)/z). It is not a fixed screen speed, so near-edge streaks accelerate the way real ones do, and the fan matches the source-elevation table above.

**Wet road: darker, and a mirror near the horizon.**
- Darker: Ångström's measurements, quoted by Lekner and Dorf ("Why some things are darker when wet", Applied Optics 27(7), 1988), put dry sand at 0.182 and wet sand at 0.091 albedo, and black mould at 0.141 dry and 0.084 wet. So the wet road plate is about 0.5 to 0.6 times as bright as the dry one.
- The mirror calculation uses fresh water at 20 °C, refractive index 1.333 at 589 nm in vacuum ([OpenStax, University Physics Volume 3, table 1.1](https://openstax.org/books/university-physics-volume-3/pages/1-1-the-propagation-of-light)). The following unpolarised Fresnel estimates take f = 312 px. This index describes the water film only.

| below the horizon | incidence | reflectance |
|---|---|---|
| 5 px | 89.1° | 0.90 |
| 20 px | 86.3° | 0.67 |
| 40 px | 82.7° | 0.46 |
| 80 px | 75.6° | 0.23 |
| 120 px | 69.0° | 0.12 |
| 208 px (the road's foot) | 56.3° | 0.05 |

So the wet road shows the clouds mirrored in the horizon, strong just under it and fading to almost nothing at your feet. That is the same sky plate drawn flipped and scrolling with it, through a Fresnel ramp. The road logo picks up the same reflection, so it turns glossy. The clouds stay visible twice in rain (TJS: "Just don't lose the clouds").

**FH6's real weather (what the sources say).** Pure Xbox and The Drive (both 17 Mar 2026, quoting Playground) confirm four seasons. Winter asphalt is "generally" clear of snow, off-road routes are snowy, and the Alpine Region has snow all year. None of the sources read documents rain, puddles, storms, wet grip or mid-session weather changes. One seller blog claims "Tokyo downpours" without a source. So rain in FH6 is likely but unconfirmed. The real-game check must confirm it, and also check whether snow sets the puddle flag.

### Real display behaviour, second read (28 Nov 10:50)

- **The styles are fixed.** MBUSA's E-Class interior release says there are "two display styles (Classic and Sporty) and three modes (Navigation, Assistance, Service)". Sporty is "dominated by the color red, with a dynamically designed central tachometer". It says nothing about how the tachometer reacts to revs, so gap 1 (motion) stays open, and the portal is this dash's own answer to it.
- **Depth is part of the real product.** Display Daily (2 May 2023; no link kept, unverified) describes the optional 3D driver display: "spatial scene perception with a real depth effect" by autostereoscopy. An owner on MBWorld (thread 905475, unverified) says the Sporty screen's red circular patterns "have depth". The portal tunnel is the flat-screen version of that depth, which supports the v4 direction.
- **Speed-driven light is a Mercedes idea too.** A Mercedes text was read as saying the "Active Ambient Lighting is animated in accordance with the speed" (no link kept; unverified at the close, when the E-Class release was found to describe the light changing to music instead). That's the cabin strip, not the driver display, but the sky drifting with speed is in the same family.
- **AMG content list.** The owner's manual page for a 2021 MBUX High car (GLC 253.9; no link kept, unverified) lists the AMG content as "Rev counter / date, G-meter, Engine data, Warm-up, Trip computer, Navigation". Warm-up is a real AMG page. FH6 sends tyre temperatures (`TireTemp*`, bytes 268 to 280), and since main 60c99c9 fh6-core decodes them. **Idea for a later round:** the Engine data widget cycles to a tyre warm-up ring (four tyres, blue → white → red as they come up to temperature). It stays out of v5 unless TJS wants it, because v5 is rain, the logo and the housing.

### Rain draw plan and budget (for the coding round)

- **Streaks:** a fixed `[Streak; 72]` in `State`, each with an angle, a radial phase s in 0..1, and speed and length jitter from an index hash (no RNG, no allocation). Each frame s advances by dt × v_rel / depth. A streak's head is at foe + dir × s² × R_far, and its length is (|v_rel| × 1/60 s projected) clamped to 4 to 60 px. It is drawn as `Shape::line` (1 to 2 px) in one paint with alpha by s, clipped to the tunnel circle. Off-screen or past-edge streaks wrap to s = 0.
- **Beads:** 24 fixed positions on the near three ribs below the horizon. Alpha follows wetness, and each bead fades in over 0.6 s. They're drawn as small circles with a 1 px highlight offset towards the sky.
- **Mirror:** the sky image drawn again, flipped about the horizon (`scale_xy(1, −1)` about `horizon_pivot()`), under a vertical gradient mask from the Fresnel table above times wetness. It reuses the sky texture, so there's no new asset. Under the horizon tilt it leans with the sky.
- **Wet road:** the assembly road multiplied by lerp(1, 0.55, wetness), one extra fill over the road polygon.
- **Expected cost:** CPU is 72 lines + 24 beads + 2 fills, about 100 draws. That's likely 30 to 60 µs, inside the 0.3 ms share with the v4 dash at about 0.12 ms on the PC (to measure). On the GPU the streaks cover under 10 kpx, and the mirror is one road-sized image fill (about 0.03 to 0.05 ms per the kit costs in team memory). Clear weather draws none of it: the rain layer is skipped when wetness is 0.
- **Translucent parts over clear pixels:** main 9c2eb1c added `bezel::over_clear(level)` (translucent parts over the overlay's transparent pixels came out about 2.5 times too dim with `on_screen`) and `bezel::level_alpha(level, housing::shown(..))`. This dash floats on black, so in the coding round check every translucent layer (rain streaks, beads, the mirror, the ceiling-faded rings, the halos) against it, and use `level_alpha` for anything on the optional housing.
- **Tests to write first:** the source sits at the vertical limit when parked; it never goes behind the camera in reverse; it lies on the horizon side of the slip; wetness holds while packets stop; hysteresis has no chatter at the thresholds; the Fresnel ramp is monotonic; no streak leaves the tunnel circle.

### Telemetry mapping (all zones, v5 plan)

| zone | input | rule |
|---|---|---|
| portal rings (rev counter) | `rpm / max_rpm`, shift fraction | rings light far to near; the near three pale from the shift point, the alarm red on the limiter |
| sky drift | `speed_ms` | scroll by metres × 0.5, wrapping |
| horizon lean | `g_lat` | 5° per g, capped at 8° |
| sky warmth | shift fraction | warm veil from 72% |
| brake wash | `brake` | red wash on the road, red-tinted horizon |
| lane dashes | `speed_ms` | one dash per 10 m |
| crescents | rpm heat (v5; v6: the throttle, 0.8 to 1.0 of full light) | intensity from 55% to 95% (v5) |
| torque and power bands | `power`, torque from power / ω | held values (no flicker) |
| G-Force widget | `g_lat`, `g_long` | dot |
| Engine data | `boost` | psi arc |
| **rain source** | `speed_ms`, `velocity_x/z` | elevation atan(6.5 / v), side f·tan(slip) |
| **rain density** | wetness (puddle accumulator) or the setting | 0 to 1 over 4 s |
| **wet road** | wetness | plate × 0.55, Fresnel sky mirror |
| **road logo** | car (logo crate), wetness | satin decal, glossy when wet |
| **housing** | `housing::shown` | optional slab; off by default |

### Edge cases (v5)

1. **Parked in rain** (speed under 0.5 m/s): the streaks become vertical falls with no fan, and the beads still sit on the ribs. The source formula needs a guard for v = 0, using the vertical limit and no division.
2. **Reverse:** `velocity_z` goes negative, so the source would flip behind the camera. Clamp to forward travel (use |v_z| and treat reverse as slow forward), and never draw streaks converging.
3. **Airborne:** puddle flags read 0 in the air. The decay is slow (90 s), so a jump never clears the rain.
4. **Fords and splashes on a dry day:** handled by counting separate puddles, not contact time (see Auto above; simulated). The real-game check confirms the hit rate in real rain.
5. **Packets stop** (menu, pause, rewind, replay; the FH6 page says data flows only while driving): hold the wetness frozen and never decay it while no packets arrive. This needs a timestamp check, `timestamp_ms` not advancing.
6. **Car change or a new session:** keep the wetness (the weather didn't change).
7. **Setting changed mid-drive:** Clear forces 0 and Rain forces 1, each fading over 4 s. Auto resumes from the current accumulator.
8. **Reduced flash:** rain has no flashing. Streaks move but never blink, and drop beads fade in over 0.5 s or more, never popping.
9. **OLED:** streaks are thin, grey-white and always moving, so there's no static burn-in. The wet road is darker, which helps. The road logo is static and must stay under the 20% luminance cap.
10. **Budget:** streaks go in one batched draw (about 70 quads), the mirror reuses the sky image (no new texture), and nothing allocates per frame (a fixed array for streak state, refreshed by an index hash).
11. **Snow (winter, Alpine):** out of scope unless TJS asks. If snow sets the puddle flag, Auto would show rain in snow. Note that for the real-game check.
12. **Drizzle versus downpour:** with a flag-only input the intensity can't be measured. Density follows the wetness level only.

**Road logo perspective (28 Nov 11:45).** Chart: `research/road_logo_perspective.png`. The UK Traffic Signs Manual, chapter 5 (2018), section 1.6.4: "Because of the angle at which they are viewed, road markings appear heavily foreshortened. This effect is countered in the case of worded markings by elongating the legend." The US MUTCD 2003 Figure 3B-20 shows "ONLY" painted 2.4 m tall in elongated letters. (TSM section 11.7, with the UK letter heights, was not reached, so no heights are quoted from it.)

On this dash's road (7 m wide, the lane mapping's 70 m of depth, `y = horizon + span·s²`), a logo painted at true proportions looks 0.12 to 0.15 times as tall as it is wide. Under the bezel that's a sliver. Board v5's squash of 0.34 at y 150 equals the logo painted **2.7 times longer along the road**, which is what real road legends do. So the decal is "painted" like a real road marking: elongated so it reads from the driver's eye. The squash eases from about 0.40 near the horizon to 0.33 at the road's foot, so in code it follows `squash(y) × 2.7` and is not a constant. The logo stays put (a painted mark on a moving road would scroll, but a scrolling logo would read as a glitch and break the static-luminance rule), so it's a fixed decal like a projected puddle light.

**Rejected idea, 09:16.** TJS asked for the crescent mesh to change colour as the rev limiter, then withdrew it: "Actually no the portal is fine for that". The portal rings stay the rev counter and limiter.

**Housing.** The OSD thread is adding `housing::shown(config, ClusterTheme::AmgMbuxSuperscreen)`, with MBUX dashes off by default. This dash draws an optional slab only when that returns true.

## Round v6: "MBUX 1:1, but better" (29 Nov)

TJX on the v4/v5 render and boards: "this looks like the temu version", "speak to your orchestrator design review over and over until even beter than mercedes", "the tunnel could be the rev limiter like the road starting to glow etc and justvery clean beating mbux", "just looks so shit mbus 1 to 1 but beter man", "just olock in in penpot".

**Second real reference, engine running.** The GLC 300 Sport frame in AutoGuide’s tour, linked above, shows red halftone walls under the leading ring. They fade toward the top and meet the road below. Gap 1 still needs a continuous pull in the same car.

**Design review round 1** (three fresh reviewers against the W214 and GLC photos, findings only). What read cheap in v4:
- equal white ring strokes ("a slinky");
- flat red crescents with a coarse 11 px dot grid ("a speaker grille");
- grey plastic scale slabs;
- a hard pasted horizon and a flat grey road with a hard bottom edge;
- a G-Force disc and a chrome gauge in two material languages;
- a unit at a fixed x and a small, cornered gear.

**v6 answers, as built in the light prototype** (board v6, Penpot boards "v6 · <state>"):
- **Tunnel walls:** red halftone bands (4.2 px screen) lit far to near with rpm. Each band is brightest at its far lip. The flanks are full, the upper walls at a third (the clouds show through), and the floor is covered by the road. Unlit walls keep a dim wine halftone, as the real display at idle.
- **Ribs:** hairlines lit from the vanishing point. They darken the sky a little, so the tube reads as solid.
- **Sky:** seen through the tube, brightest at the far end (the real display's glowing disc becomes the dusk sky) and dimmer through the near walls.
- **Crescents:** emitters, not a fill. A hot rim on the outer edge, a body falling from bright to crimson inwards, a fine 3.6 px halftone, tips fading over their last 16%, a soft glow into the black.
- **Side scales:** a hairline polished rim, fine ticks and numerals on black, with a faint violet band (the real display's dark band), the live fill along the rim.
- **G-Force:** the real red disc, done as light: dark centre, glowing red rings, a hot dot.
- **Engine data:** a hairline dial with fine ticks and a hot red arc, no chrome.
- **Type:** speed light and slanted at 104 px with its unit under it (as the real display), rpm 50 px quieter, gear 160 px with the selector column.
- **The limiter (TJX's idea):** in the last part of the shift window, light flows down the road from the horizon towards the driver. On the limiter the road and the near rings hold lit (steady). What flashes there is in change 1 of "As shipped".
- **Rain:** streaks from the physical source, the sky mirrored in the wet road by Fresnel, beads on the near ribs.
- **The car's logo:** painted on the road, glossier when wet.

**Cost (GPU probe on the 3070 Ti, sequence p50 0.72 ms for v4):** bloom with the crescent-glow polygons 0.17 ms, sky window 0.13, stage 0.09, rings 0.09, scales and widgets 0.09, assembly ×2 0.08, crescents 0.03. v6 bakes the walls and the crescents' glow into luminance plates. It reveals the lit-wall plate with one circle per rpm instead of 36 ring quads, drops the light-swing copies, and bakes the stage.

## As shipped (v6 final, 30 Nov): the changes and the match table brought up to date

The numbered changes above and the match table describe the v3 build. The shipped v6 (review rounds 5 to 11, TJX's "Keep refining", "Crescent depth pass" and "Go to merge") differs as follows; where this list and an earlier line disagree, this list holds.

- **Change 1 (shift and limiter):** there is no 14-segment strip. The rev counter is TJX's idea (29 Nov): the rings lit far to near, and "the road starting to glow" from the horizon toward the driver near the limiter, steady on it. Since 22 December 2026 the shift and the limiter each have a picture of their own (the board `limiter-style/board/superscreen`, Lead · Design's R0): the near rings, the crescents' inner edges and the strip under the gear are white at the shift point and the alarm red on the limiter, all steady; the gap between the tube and the crescents, black until then, fills with red dots; and only one white cell a side, in that gap at 9 and 3 o'clock, flashes, in the driver's style (10 Hz, a 2 Hz breath, or steady). The horizon line and the gear no longer flash. The rpm figure stays white with a steady red underline. **None of this is on the real display, which has no shift light and no limiter.** The departure follows TJX (9 December 2026): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better."
- **Change 6 (gear):** the gear stays where the real selector is, bottom right, large (cap 112 at (604, 121)) with the upright `M` before it; the tunnel's vanishing disc shows the sky.
- **Change 7 (crescents):** the crescents do not fill. They are glossy red lenses (a halftone body shaded like a rounded section lit from the tunnel, a soft core and a lit 2 px outer rim, `crescent_hot`) whose light follows the throttle from 0.8 to 1.0; the tunnel's 12 rings are the rev counter (TJX, 29 Nov: "the tunnel could be the rev limiter").
- **Change 8 (type):** speed at the top, cap 62; rpm in the road, cap 50, held by 100 with a dim static "00"; both Barlow Semi Condensed 500, slanted; gear cap 112.

| # | Feature of the real display | As shipped | Match |
|---|---|---|---|
| 1 | Three zones | G-Force at x −500, the tube at the centre, Engine data at x 500 | matched |
| 2 | Almost constant-width bands, about 0.19 R | At R = 300 the glossy crescents span 76 px at 9 and 3 o’clock and taper to points over ±60° | Wider and more tapered than the photo. Throttle controls their light. |
| 3 | Luminous red halftone tunnel to a glowing far disc | 12 Blender ribs and halftone wall plates to the near ring r 202, lit far to near with rpm; the far disc is the dusk sky (TJS: "Just don't lose the clouds") | matched, the disc changed |
| 4 | Dark floor holding the rpm | The Blender road in the prebuild's wet asphalt, its fade to black inside the tube, the rpm on a dark pool, the car's logo painted on the road | matched |
| 5 | W214 torque and power scales, about 48°, with violet haze above the horizon | The rim spans 150° to 216°. Its numbered portion covers 84% of 66°, about 55.4°. A row of ticks and no violet haze. | Zero stays at the bottom for the available telemetry. F8 and F9 concern the shorter scale and missing haze. |
| 6 | Thin speed at the top, thin lines either side, a small second-unit box | Speed at the top of the tube on a dark pool, its unit under it; the lines either side are not drawn (they would cross the clouds in the tube), and the second-unit box is left out (one unit, the user's) | changed |
| 7 | Bottom row, selector | The logo on the road; bottom right `M` and the gear | changed (changes 3, 6, 9) |
| 8 | G-Force, Engine data | G-Force dish with rings, crosshair and the felt-force dot (two 60 ms poles, then the gBall spring); Engine data a 270° boost dial −15 to 30 psi | matched; boost replaces oil (change 9) |
| 9 | One red on black | The `amgMbux` palette; static parts at or under 0.20 luminance | matched |
| 10 | Light slanted grotesque | Barlow Semi Condensed 500 slanted for speed and rpm, the gear upright | close (change 5) |

**Five shipped goldens (benchmark notes).** These notes first appeared in the closing review on 2026-11-30 (`9ad7f608`, issue 99 F11). The earlier inspection date is unknown. Mid-cruise controls on `7b2a3ed1` are under `tests/golden/images/` as `Gt7HoodPro_hood_02_mid_cruise.png`, `BoschDdu_02_mid_cruise.png`, `LiquidGlass_02_mid_cruise.png`, `PorscheAnalog_02_mid_cruise.png` and `RetroCyber_02_mid_cruise.png`.

Gt7HoodPro and BoschDdu set the bar for rendered hardware under live data, kept dim so the data leads; LiquidGlass for light living under a material; PorscheAnalog for a physical rim and ticks; RetroCyber for a single accent on black. This dash takes the first: Blender hardware (ribs, road, lens) and CPU light plates under vector data, with the red as light, not paint.

**Reuse inventory (KPR).** Kit: `Painter` shapes and gradients, `ImagePaint` tints, `LayerOptions::bloom`, `HeroGear`, `Hysteresis`, `Spring` (tokens' gBall), `logo::draw`. Shared clusters code: `common::shift::LimiterLamps` (the limiter's hold, clock and white core), `bezel::level_alpha` and `over_clear`, `housing::shown`, `common::gball::felt_force`, `common::race::format_fixed`, `crate::weather::mode`. Prebuild: the wet-asphalt albedo, normal and roughness masters, the water-bead sprites. Bespoke: the SDXL sky, the Blender assembly and lens (bpy as Rust strings in the recipe), seven CPU light plates (`plates.rs`).

**Sibling comparison.** [AmgMbuxSupersport](../amg_mbux_supersport/RESEARCH.md) shares the ring tunnel, road, torque at left, power at right and speed at top centre. Its blue tunnel has mirrored rev scales and fire lines. Superscreen uses broad red bands around the sky, a lit road with the car’s logo and halftone walls that fill from the far end. VisionSpatialGlass shares the rising rev rings and horizon tilt. Its rings show through sapphire and it has no road.

## Gaps (not guessed)

1. **Motion of the Sporty display while driving.** Whether the crescents fill, pulse or stay static is not described by any source read, and no driving video was opened. The shipped dash keeps them at full length, lit by the throttle, and makes the tunnel the rev counter (change 7 as shipped).
2. **The exact red.** It is measured from one photo with unknown white balance; the token is a reasoned value in that range.
3. **The typeface.** It is not documented anywhere opened.
4. **The AMG-specific Sporty content.** The E 53's "AMG-specific displays" are not itemised in the sources read; the dash shows the base Sporty layout.
5. **Halftone dot pitch.** Keep the five measured rings distinct from twelve rev steps. Verify the row spacing against the two photos at the same outer radius during board review.
