# AmgOneF1: research note

Build #16, catalog row 52, category Hypercar, Target `recreation`, family Race Dash, view cockpit only. It recreates the Mercedes-AMG ONE's free-standing driver display and the LED shift display on its steering wheel ([CATALOG.md, The five AMG dashes](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-five-amg-dashes)). Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Telemetry updated 2026-11-28 for the 88-field decoder (main 60c99c9).

Labels: **Cited** means read on 2026-11-28 from the linked page. **Computed** means worked out here from cited or repo values, with the inputs given. **Our reading** is this note's own conclusion or idea, open to the direction check. "Unconfirmed" means it was looked for and not found, and says what step 1 must check.

**The headline gap, read first.** No text source opened describes what the ONE's driver display draws, and no picture could be looked at: every image URL returned a server error to the fetch tool and the shared web-fetch budget (100 calls an hour across all agents) ran out mid-session. The display's layout, rev-band form, typeface, colours, the shift-light count, colours and firing order therefore all stay **unconfirmed**. Step 1 must take frame grabs from the videos in section 2 before any layout work, as the brief's Risk line already demands. What this note gives is everything the text sources do confirm, the questions the frames must answer, and the ideas for what the game cannot send.

## Step 1 by the dash thread (2026-11-29): the frames answer the headline gap

The pre-research could not see a picture. The dash thread looked at the press photos the pre-build thread fetched into the Drive (`references\ref_01`, `ref_02`, `ref_05`: official press photos 22C0211_054 and _047, and the Carscoops copy of _047) at 1:1 and up to 6x crops, and took frames of the ONE's cockpit in Forza Horizon 5 from a gameplay video (ref 12, a game channel: not FH6 and not a real car; saved as `mockups/AmgOneF1/refs/frame_game_*`, not committed: third-party video frames). The YouTube embeds refused to play (error 153) and the Nordschleife documentary (ref 14) shows no driver display in the parts looked at. Each point below is **Seen** (read off a picture, with the picture named) unless marked.

| # | Question | Answer | Source |
|---|---|---|---|
| F1 | Screen aspect, housing | About 1.75:1 on ref_02, which was taken from the side; 2.5:1 from the front (1478 x 589 px on ref_13, measured 2026-12-22). It sits inside a thin satin-metal frame with small corner radii; the frame is a few px wide at the photo's scale and the screen face is a dark navy-black. The display stands free on a stalk above the dash wing. | Seen, ref_02 (6x crop), ref_05 |
| F2 | Gear | The screen's centre, white, the largest figure on the screen (P at rest), between two thin bracket arcs `(` `)`. Each arc carries a small neighbour letter at its middle: R on the left arc, D on the right. A small selector row `R N D` sits above the gear. In the game's cockpit the gear reads `3` / `4` the same way. | Seen, ref_02, ref_05; game frames |
| F3 | Rev counter | A straight horizontal scale across the whole top of the screen, numbered 1 to 9 in white under fine ticks, then a boxed red zone with 10 and 11 in red. The fill (game frames) is a thin-to-thick wedge that grows from the left along the scale, yellow-white in the game; at rest (ref_02) the rail is a thin blue-white line with a small yellow pointer at its left end beside `OFF`. | Seen, ref_02; game frames |
| F4 | Speed | Bottom centre, under a shallow blue horizon curve: `0 km/h` (game: `148 km/h`), white, smaller than the gear. | Seen, ref_02; game frames |
| F5 | Hybrid area | Left: a stack of three label-over-value rows on a soft blue panel: "HV battery charge level 100 %", "Engine oil temperature 22 °C", "HV battery temperature 28 °C". Right: a round meter of dotted ticks with a yellow segment and a short readout. | Seen, ref_02 |
| F6 | Drive programs | The steering-wheel rotary shows `R+` on its own round screen (ref_01); the driver display itself showed no program name in the photos. Unconfirmed further. | Seen, ref_01 |
| F7 | DRS / aero | A gold `DRS` button on the wheel; no DRS lamp is visible on the driver display in the photos. A yellow-framed message box "Selected mode only in drive range R and during active braking" appears top-left in ref_01, so the display does show mode messages (R14). | Seen, ref_01 |
| F8 | Typeface, colours | A condensed sans for figures, mixed-case labels. Navy-black ground, white figures, **red perspective lines** that run down from both upper sides and turn inward to the horizon like the edges of a road seen from the cockpit, a blue horizon curve, red for the limiter zone, yellow for the pointer and the right meter. | Seen, ref_02 |
| F9 | Shift lights | **12 round LEDs** in a straight row, set into the flat carbon top bar of the wheel (the bar between the two alcantara grips), centred on the wheel. Unlit they are pale grey domed lenses. In the game's cockpit they fill **left to right, green first, then red** (4 green lit at mid revs). The real lit colours were not seen; the green-then-red order and the 12 count are the game's and the photo's. | Seen, ref_01 (12 counted on two crops), game frames |
| F10 | Pre-heat | Not seen. | — |
| F11 | Game copies the real screen | Yes: the game's ONE cockpit has the same top scale with the red 10–11 zone, the bracketed centre gear, the bottom speed, a round right meter and a left text block (a lap timer there). | Seen, game frames |

**What this changes against the pre-research.**
- 15 LEDs (the F1 benchmark) becomes **12**, the real count. The steps of section 4 are recomputed below.
- The rim is **straight**, the flat top of the yoke, not an arc: the brief's "780 px arc" becomes a straight carbon bar. The brief's word "arc" was a guess; the real display leads.
- The rev band is the real ONE's **straight top scale with a boxed red zone**, numbered from the car's own maximum, and its fill is the game's **tapered wedge**. *(Changed for board v4: a uniform 6 px amber bar along the rail, as the 2024–2026 customer-car frames show it in Race; see "Departures logged after the design sign-off".)*
- The left and right blocks keep the real forms (three label/value rows on the left, a round dotted meter on the right) and get telemetry the game sends (section 5 below).

**Twelve LEDs, recomputed (Computed).** Spread evenly from stage 1 (0.75 of shift rpm) to the shift rpm, LED *k* (1..12) lights at `shift × (0.75 + 0.25 × k / 12)`. On the ONE (shift 10,670): 8,224, 8,447, 8,669, 8,891, 9,113, 9,336, 9,558, 9,780, 10,002, 10,225, 10,447, 10,670 rpm (step 222.3). On the diesel (shift 4,365): step 90.9 rpm, narrower than the 120 rpm off-hysteresis, so a falling pull may hold one LED more than a rising one, which is correct hysteresis (as section 4 already says for 15).

**Groups (our reading, F1 convention plus the game's order).** LEDs 1–4 `go` (green), 5–8 the palette's `warning` (red), 9–12 `shift` (blue: our choice for the last stage, the palette's `shift` role; the cited source R15 names only green and red); at the shift rpm all twelve take `shift`; on the limiter only the row strobes. Colour is never the only cue: the count lit from the left carries the stage.

**The dash's factory palette (my call).** The packet's car decides the host's factory palette (Mercedes-AMG teal for the ONE itself). The AMG rule wants red as this dash's default, so while the OSD colour mode is Factory (`AutoBrand`), and in the previews, the dash draws with its own palette: primary AMG red, secondary cool grey, accent white, shift F1 blue. Custom, Random and a chosen Brand palette replace it role for role. No shared code changes.

### Original ideas for what the game cannot send (the AMG rule), as chosen for the board

| Real slot (F5) | Replaced by (telemetry it reads) | Why it suits the ONE |
|---|---|---|
| HV battery charge / oil temp / HV battery temp (left text stack) | **Torque** (derived: P × 60 ÷ (2π × rpm), from verified power and rpm), **Boost** (verified), **0–100** time of the last run (derived from verified speed and the frame time) | Same three-row form; torque is the number the four EFC modes reshape, boost is the turbo half of the hybrid, 0–100 is the ONE's headline figure (2.9 s) |
| Round hybrid meter (right) | **Power ring**: current power as a share of the highest this car reached this session (learned live, reset on car change), value in kW or hp in the middle | The same dotted round meter; it reads as "how much of the push is in use", the job the hybrid meter does |
| Bottom bars (left `100…0`, right `0…`) | **Brake** (left) and **throttle** (right) bars | Same two bars at the same place; pedal traces are in the brief |
| Red perspective lines and blue horizon | Kept as the **road funnel**: the red lines stay steady and dim (burn-in cap); between them faint rungs stream toward the driver at the car's speed | The real screen's own motif made live, never a fake value |
| Drive-program / DRS | Not drawn (no field). The `FLAT` marker idea (D1) is kept for a later round, not this build | Scope; nothing is invented |

## Five-golden inspection (2026-11-29)

Looked at `LiquidGlass_02_mid_cruise`, `PorscheAnalog_02_mid_cruise`, `BoschDdu_03_redline_strobe`, `Gt7HoodPro_hood_03_redline_strobe` and `RetroCyber_02_mid_cruise`:
- **BoschDdu** (same family): the bar for this dash's discipline. Tabular figures on a strict grid, labels at 25–30% of value height, lamps lens-capped, one housing. What this dash must not copy: its hooded body and the outside LED columns; the ONE has no body around the LEDs, only the wheel bar.
- **Gt7HoodPro**: dark-until-alert strip and the plain, boxless figures; the ONE's top scale should read as cleanly.
- **PorscheAnalog**: hardware depth comes from Blender plates at full strength; the carbon bar with its lens cups must read as an object, not a stroke.
- **LiquidGlass**: true-black separation between floating pieces; this dash's pieces (bar, scale, gear pod, blocks) float the same way.
- **RetroCyber**: a period cavity done as hardware; not relevant to the look, relevant to the rule that a display reads as a device.

## Kit and prebuild reuse gate (pre-Penpot, KPR1–KPR5)

- `KPR1`: yes. `assets/clusters/amg_one_f1/prebuild/manifest.json` lists `carbon_twill_rim` (Blender swatch, 4096, + normal and rmh) and `antiglare_matte_grain` (computed, 4096 master); Drive `amg_one_f1\prebuild\` holds both masters and the sheet; `comfyui\hero_antiglare_matte_grain_seam_00001_.png` is also there. The kit leaves the housing, the bar and the LED caps to this thread.
- `KPR2`: yes. Kit mapping: `common::speed::TabularSpeed` (speed) and `fh6_kit::Hysteresis` (torque, boost, power and timer digits), `StrobeClock` + `Strobe::LIMITER` / `Strobe::breath` (the row only), `Spring` (rev fill, power ring), `Shape::round_rect` / `arc` / `Polyline` in chunks of ≤ 8 segments (funnel lines), `Gradient` (lens optics, wedge), `TextStyle` tabular figures, `logo::CarLogo` through `input.logo`, `Images` for the Blender plates. No glass, fluid, particles or mesh: the Race Dash family has none.
- `KPR3`: yes. Reused: `common::shift::draw_pod` (the unlit lenses of the procedural fallback; a lit lens is the dash's own `draw_led`: a tight glow, a radial fill and the lens glint, with no bloom layer, since the design sign-off), `common::hero_gear::HeroGear` (gear motion), `common::speed::TabularSpeed`, `common::label::logo_zone`, `common::race::format_fixed` (fixed-point figures), `common::bezel::level_alpha` (called with `true`: both rims are inner strokes over the opaque screen or housing body) and `housing::shown` (whether the optional housing is drawn), `review::sequence_frame` through the harness. Not reused: `ShiftLights`' outside-in fill, because the real ONE fills left to right in three colour groups (its own small fill logic over `draw_pod`, as `BoschDdu`'s `TopLeds` does).
- `KPR4`: planned for steps 3–4: the hero library's `Scene` over `Frame::envelope(&frame::COCKPIT)`, `mat::carbon` with the prebuilt `carbon_twill_rim` swatch, `mat::alcantara` with this thread's ComfyUI alcantara tile, `Part::extrude` for the bar, LED cups as recessed `Part::dome` lenses, the housing as a `Part::bezel` in a bead-blasted aluminium (see LIBRARY GAP above).
- `KPR5`: departures: (1) own left-to-right fill over `draw_pod`, as above; (2) the dash's own factory palette under `AutoBrand` (constants in `mod.rs`, documented); (3) one match arm added to the shared `housing::default_for` (`Some(false)`), the documented way a dash gets the OSD housing toggle (DESIGN_BAR §2).

## Deliberate changes (the AMG rule: read first)

These hold whatever the frames show ([CATALOG.md, The five AMG dashes](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-five-amg-dashes); shared notes in `amg_mbux_superscreen/RESEARCH.md`, branch `claude/project-thread-aig4a0`, "Shared AMG MBUX notes").

1. **Only the shift strip strobes.** If the real display turns an area red or flashes at the limiter, the dash keeps that area steady; only the rim row strobes, 10 Hz at 50% duty, a 2 Hz breath in reduced-flash mode ([TOKENS.md](../../../../../docs/design/TOKENS.md), limiter strobe).
2. **Deltas by role, with a sign.** Any lap or timer delta uses `go` and `warning` with a sign and a direction, never colour alone.
3. **No maker's marks.** The logo zone shows the driven car's logo or the custom name; no star, no AMG mark, no "ONE" wordmark drawn by the dash.
4. **Palette roles.** Colours come from the dash's default palette (the `amgMbux` family palette or a palette made for this dash once the frames show the ONE's own colours), never literal hex in `draw()`.
5. **Swappable font.** The real typeface is unconfirmed and almost certainly not freely licensed. The brief's Saira Condensed 600/800 and Titillium Web 600 are in `assets/fonts/`; the shared AMG notes suggest Barlow Semi Condensed so the five AMG dashes read as one maker. Section 9 asks the board to choose.
6. **No hybrid state is invented.** Battery charge, ERS deployment, EFC mode, the drive program, the aero state and DRS are not in the packet; none is drawn as a live value (brief, Telemetry line). The 88-field decoder adds none of them; whether `torque` or `fuel` carry any hybrid share on the ONE is a check C question (section 5). Section 5 replaces each.

## 1. The real display

| # | Feature | Label and source |
|---|---|---|
| R1 | Two free-standing, high-resolution 10-inch displays "with individual Mercedes-AMG ONE graphics": one in front of the driver, the other on the right of the centre console, tilted to the driver. | **Cited**, production press release, reprinted by [CarSifu](https://www.carsifu.my/news/mercedes-amg-one-makes-world-premiere) and [MarketScreener](https://www.marketscreener.com/quote/stock/MERCEDES-BENZ-GROUP-AG-436541/news/The-new-Mercedes-AMG-ONE-Formula-1-technology-for-the-road-40601788/); [MBUSA](https://www.mbusa.com/en/future-vehicles/mercedes-amg-one) |
| R2 | The instrument display "is in a slightly raised position in front of the driver"; "The most important information is displayed on the road in the line of vision above the steering wheel, so that the driver is not distracted." | **Cited**, CarSifu; [Project ONE show-car press kit, MBUSA PDF](https://www.mbusa.com/vcm/MB/DigitalAssets/pdfmb/about_us/Mercedes-AMG-Project-ONE-Showcar-Final.pdf) |
| R3 | The displays "are adapted with high-quality and weight-optimized solid metal components"; they sit on a "slim, wing-like profile of the dashboard" that "appears to be light and free-floating". | **Cited**, Project ONE press kit. This is the real reason the dash may have a machined housing (brief). |
| R4 | "The displays' rectangular basic form is echoed by the ventilation nozzles" and the centre console. | **Cited**, Project ONE press kit. **Our reading:** a plain rectangle with small radii, not a curved or cut-corner slab. |
| R5 | "The user interface is integrated as an autonomous concept." | **Cited**, Project ONE press kit. Its own UI, not MBUX menus: so the Supersport, Classic and TRACK PACE styles of the other four AMG dashes do not apply here. |
| R6 | The 2017 show car's driver screen "shows the car's rev counter and speed". | **Cited**, [CarWale](https://www.carwale.com/news/more-details-on-formula-1engined-amg-one-uncovered/) (show car, not production). |
| R7 | The centre screen is "the touchscreen from an A-Class with all manner of infotainment and lap time functions". | **Cited**, [Top Gear, interior](https://topgear.com/car-reviews/mercedes-benz/amg-one/interior). Lap timing lives on the centre screen, not (as far as sources say) on the driver display. |
| R8 | Steering wheel "flattened at the top and bottom", airbag; "The 'shift light' is displayed at the top of the steering wheel rim, as is usual in racing cars." | **Cited**, CarSifu |
| R9 | Show car: two controllers set "the driving modes and suspension setup, or the LED shift display in the upper steering wheel area". MBUSA: "LED shift display". Top Gear: "a strip of LEDs to warn when to change gear". mercedesblog: "a LED bar above the controls". | **Cited**, Project ONE press kit; MBUSA; Top Gear interior; [mercedesblog](https://mercedesblog.com/how-the-controls-are-organized-on-the-mercedes-amg-one-steering-wheel/). **Our reading:** the controllers can adjust the LED display, so the real light thresholds are probably driver-set; ours come from the car profile. Whether the bar sits in the rim or just under it on the wheel face is for the frames. |
| R10 | Wheel buttons by colour: blue main-beam flash, gold DRS (left), green Neutral, red boost for passing ("Pass"); a rotary at bottom right selects drive modes; a switch for MGU-K recuperation and one for the pit-lane limiter. | **Cited**, mercedesblog; Top Gear interior ("main beam flash, DRS, EPAS boost and selecting Neutral"); [The Drive](https://www.thedrive.com/news/watch-how-complicated-the-mercedes-amg-ones-drive-modes-are) |
| R11 | Drive programs: Race Safe (default), Race, EV, Race Plus, Strat 2, Individual. Aero states Highway, Track, Race DRS. Race+ offers "four electric flow control modes"; in Strat 2 "the car will use all of its battery power in a single lap". | **Cited**, CarSifu; [paultan](https://paultan.org/2022/06/01/mercedes-amg-one-finally-revealed-1063-ps-f1-1-6l-turbo-hybrid-v6-0-100-km-h-in-2-9-secs-352-km-h-top); The Drive |
| R12 | Race DRS: about 20% less downforce at a button press, "automatically deactivated when the driver hits the brakes or lateral acceleration is detected". | **Cited**, [Carscoops](https://www.carscoops.com/2022/06/mercedes-amg-one-debuts-with-1049-hp-f1-derived-hybrid-powertrain/) |
| R13 | 11,000 rpm limit; idle about 1,280 to 1,300 rpm; seven-speed single-clutch automated manual. | **Cited**, Project ONE kit (11,000); [Wikipedia](https://en.wikipedia.org/wiki/Mercedes-AMG_One) (1,280 idle, 7-speed); Top Gear review ("idled calmly at 1300rpm"); [Top Gear, driving](https://www.topgear.com/car-reviews/mercedes-benz/amg-one/driving) ("single clutch sequential"). mercedesblog's "8-speed dual-clutch" is wrong against the press material. |
| R14 | Reviewers saw "a flashing warning on the dashboard" and "a message about aero stuff on the screen" (when the speed limit of the aero state was reached). | **Cited**, [Top Gear NL](https://topgear.nl/autotest/mercedes-amg-one-review-kan-het-echt-een-f1-motor-in-een-straatauto/), Dutch, translated. So the real display does show aero-state messages. |
| R15 | The 2019 Mercedes F1 wheel, the benchmark the brief names: "A family of 15 LEDs form the shift lights". F1 wheels carry "a band of green and red lights to indicate ideal gear-shift timings" above the display. | **Cited**, [Top Gear, 2019 Mercedes F1 wheel](https://www.topgear.com/car-news/formula-one/boggle-your-mind-2019-mercedes-amg-f1-wheel); [Yahoo / F1 wheels explainer](https://uk.sports.yahoo.com/news/formula-1-steering-wheels-victory-at-the-flick-of-222434439.html) |

**Unconfirmed, for the frames** (each a step-1 question): F1 the screen's aspect and the housing's depth and radii; F2 where the gear sits and its size; F3 the rev counter's form (bar, arc, segmented band) and scale numerals; F4 speed position and units; F5 what the hybrid area shows (state of charge, deployment, EFC level) and where; F6 how the screen changes between Race Safe, Race, Race+ and Strat 2 (colour, layout or only a label); F7 the DRS and aero indicators; F8 the typeface and colours; F9 the LED count, colours and firing order, and whether the LEDs strobe at the limiter; F10 what the display shows during the 50 to 90 s pre-heat; F11 whether the game's own ONE cockpit (FH6 gameplay video, ref 15) copies the real screen, which would give step 1 a cheap second source. The brief's "a Formula 1 row of green, red and blue lights" is plausible from R15 but **unconfirmed** for the ONE.

**Better target?** No. The brief's target is right; it only needs the frames.

## 2. Reference photos

(Superseded on 2026-11-29: `ref_01`, `ref_02`, `ref_03`, `ref_05` and `ref_06` were saved later, see step 1 and `FETCHED.md`; the "Saved: no" cells below are the pre-research's.) No image could be saved: every direct URL tried (refs 1, 4, 6, 7) returned a server error, and the shared fetch budget then ran out. All are listed for step 1. Captions are the pages' own; none was seen.

| # | What it shows (caption, not seen) | URL | Saved |
|---|---|---|---|
| 1 | Press photo 22C0211_054, steering wheel with the driver display behind it | https://gtspirit.com/wp-content/uploads/2022/06/22C0211_054.jpg | no |
| 2 | Press photo 22C0211_047, interior: both displays on the wing dash | https://gtspirit.com/wp-content/uploads/2022/06/22C0211_047.jpg | no |
| 3 | Press photo 22C0211_067, the MirrorCam roof screen | https://gtspirit.com/wp-content/uploads/2022/06/22C0211_067.jpg | no |
| 4 | Maker's site cockpit image, 1920x1080 | https://www.mercedes-amg.com/media/images/4bbde280c972d24528fdeef7083da799a31b8e82-1920x1080.jpg | no |
| 5 | Carscoops interior image | https://www.carscoops.com/wp-content/uploads/2022/05/2023-Mercedes-AMG-ONE-60.jpg | no |
| 6 | The Drive, two stills from the owner drive-mode article | https://www.thedrive.com/wp-content/uploads/2022/08/08/Mercedes-AMG-One-1-of-2.jpg | no |
| 7 | Top Gear review gallery (2025), interior among 18 | https://www.topgear.com/sites/default/files/2025/10/DSC03877.jpg | no |
| 8 | evo gallery, "interior" and "steering wheel" | https://www.evo.co.uk/mercedes/204868/production-specific-mercedes-amg-one-reveals-its-secrets-pictures | no |
| 9 | Video: owner on track, modes, Race+ entry, EFC, Pass | https://www.youtube.com/watch?v=YUtXNa2UdOU | no |
| 10 | Videos: start-up and warm-up | https://www.youtube.com/watch?v=C5mBu5W3O7Y, https://www.youtube.com/embed/OO9fCn1r7Hk | no |
| 11 | Video: "The ONE and ONLY POV out of the AMG ONE" | https://www.youtube.com/watch?v=pEn1W2Rn9y0 | no |
| 12 | Video: "2021 Mercedes-AMG One - POV TEST DRIVE" | https://www.youtube.com/watch?v=6mvmEz7yoQc | no |
| 13 | Video: "What It's Really Like To Own An F1-Powered AMG One" | https://www.youtube.com/watch?v=14zsF-Q9hS4 | no |
| 14 | Video: official Nordschleife record onboard | https://www.youtube.com/watch?v=0_VfzIDzM3U | no |
| 15 | Video: "Mercedes-AMG ONE Forza Horizon 6 Gameplay" (the game's cockpit) | https://www.youtube.com/watch?v=6PPlPhRvI5w | no |

Drive `references` folder (holds `SOURCES.md` only): https://drive.google.com/drive/folders/151LAw2Lc-72rpH19F55mdm9YOJ25RG7c. Frames to grab first: a POV at cruise (refs 11, 12), a pull to 11,000 with an upshift (refs 12, 14), the pre-heat start (ref 10), Race+ entry and Strat 2 (ref 9).

## 3. How the real thing behaves, with motion notes

| State | Real behaviour | Dash (Our reading unless marked) |
|---|---|---|
| Start-up | **Cited:** the car always starts silently on the front-axle motors; the engine joins only when the catalysts are hot, 50 to 60 s (Top Gear, Motor1) or 60 to 90 s (Motor1, [shut-down article](https://www.motor1.com/news/727380/amg-one-freezes-if-engine-prematurely-turned-off/)); full warm-up 5 to 8 min parked, 2 to 5 min driving. What the screen shows meanwhile is unconfirmed (F10). | A two-stage greeting: the screen wakes silent and dark-calm first, and the rim row stays dark until the first frame with rpm ≥ idle, when it sweeps once (the engine "joining"). See the boot idea in section 7. |
| Idle | **Cited:** about 1,300 rpm, rough ("sounds quite as broken at idle", Top Gear driving). | Rim dark (unlit LEDs neutral, alpha ≤ 22, TOKENS), rev band low, gear and speed steady. No idle wobble added. |
| Cruise | Unconfirmed. | Rim dark below stage 1; screen data only. |
| Pull to the limiter | **Cited:** "screamed through to 11,000rpm". LED strip warns when to shift (R9). | Rim fills on per-car, per-gear thresholds; attack 0 ms (TOKENS). |
| Limiter | Unconfirmed whether the real LEDs flash. | Only the rim row strobes (10 Hz, 50%); rev band and screen steady. |
| Gear change | **Cited:** single-clutch sequential; upshifts once called slow, now "surprisingly smooth and soft"; downshifts sharper (Top Gear driving). | The digit changes the frame the packet does: no animation that waits for a slow real shift (the Valkyrie note makes the same call for its slow AMT). Brief: row clears in 2 frames, gear enters 1.12 → 1.0. |
| Braking | **Cited:** full regeneration with a smooth hand-over to the discs; DRS cancels on braking (R12). | Idea "harvest" in section 5 uses brake and negative power honestly. |
| Lateral G | **Cited:** DRS also cancels on lateral acceleration (R12). | Section 5 idea D1 mirrors that logic for its own straight-line marker. |
| Reverse, neutral | Green Neutral button on the wheel (R10). | `R` and `N` in the gear slot; rim dark. |
| Shut-down | **Cited:** switching off before the engine is warm risks a lock-out (Motor1). | The app hides the dash when the stream stops (house rule); no shut-down scene. |

Timings: Mercedes documents none. The house timing applies (shared AMG notes): ribbon spring for fills with a 60 rpm backlash at the limiter, `HeroGear` for the gear, 10 Hz strobe, 2 Hz breath.

## 4. The maths

No row in "Real geometry and maths". The numbers the tests can assert are the light thresholds and the band scale. **Computed** with `python3 -I`, using TOKENS' fallback stages (0.75, 0.85, 0.93, 1.00 of shift rpm) and shiftPct 0.97:

| Car | max rpm | shift rpm | stage 1 / 2 / 3 / shift |
|---|---|---|---|
| AMG ONE | 11,000 | 10,670 | 8,002.5 / 9,069.5 / 9,923.1 / 10,670 |
| 6,000 rpm road car | 6,000 | 5,820 | 4,365 / 4,947 / 5,412.6 / 5,820 |
| diesel | 4,500 | 4,365 | 3,273.8 / 3,710.2 / 4,059.5 / 4,365 |
| 12,500 rpm engine | 12,500 | 12,125 | 9,093.8 / 10,306.2 / 11,276.2 / 12,125 |

*(Superseded: step 1 counted 12 LEDs on the real yoke; the built thresholds are in step 1 and in `mod.rs`.)* - **A 15-LED row** (the Mercedes F1 count, R15; the ONE's own count is unconfirmed) spread evenly from stage 1 to shift on the ONE: thresholds 8,002, 8,193, 8,384, 8,574, 8,765, 8,955, 9,146, 9,336, 9,527, 9,717, 9,908, 10,098, 10,289, 10,479, 10,670 rpm, a step of 190.5 rpm. On the diesel the step is 77.9 rpm. The 120 rpm off-hysteresis (TOKENS) is wider than the diesel's step, so a falling pull can hold one LED more than the rising one; that is correct hysteresis, not a bug.
- **Rev band numbering** (brief: "numbered from `EngineMaxRpm` up to 11"): one numeral per 1,000 rpm, 0 to ceil(max ÷ 1000). On a 680 px slab with 24 px margins that is 57.5 px per 1,000 rpm at 11,000; 105.3 px at 6,000; 140.4 px at 4,500; 50.6 px at 12,500; 35.1 px at 18,000. Below about 40 px a numeral at a readable cap collides; the band should switch to every 2,000 rpm above 16,000 (Our reading).
- **The slab's shape.** 680 × 380 is 1.79:1, within 1% of 16:9 (1.78). A 10-inch 16:9 panel is about 221 × 125 mm (Computed). Whether the real panel is 16:9 is F1.
- **Strobe frames.** 10 Hz at 50% is 3 on / 3 off at 60 Hz and 6 / 6 at 120 Hz, but 7.2 at 144 Hz: the strobe must run on the timestamp clock, not a frame count.
- **Torque** (for idea P1): the packet's `torque` is now decoded (offset confirmed at check C; the page states no unit, and Forza Motorsport sends N·m). The derived T = P × 60 ÷ (2π × rpm) is the fallback and the check C cross-check: where both are read, they should agree in N·m. Example: 422 kW at 9,000 rpm is 447.8 N·m.

No catalog maths row to correct.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Rim shift lights | `rpm`, `shift_rpm`, `max_rpm`, gear | verified | per-car, per-gear thresholds (section 4), 120 rpm off-hysteresis, strobe at the limiter |
| Rev band | `rpm`, `idle_rpm`, `max_rpm` | verified | fill on the ribbon spring; numerals from max rpm |
| Gear | `gear` | verified | `R`, `N`, 1 to 10+, `HeroGear` |
| Speed | `speed`, `unit` | verified | tabular, `Hysteresis` on the shown digits |
| Power bar and value | `power` (power_watts) in `power_unit` | verified | kW or hp; bar against the learned peak for this car |
| Pedal traces | `throttle`, `brake` | verified | built as two scaled bars (BRK, THR); the ring-buffer traces of the pre-research were not built |
| Boost readout | `boost` (boost_psi) | verified | the stack's second row; engine speed takes the row until the car has shown boost |
| Acceleration timers | `speed_ms`, frame time | derived | 0–100 only; the timer is private to this dash until `AmgMbuxTrackPace` is built (a shared-code request in the handover) |
| Torque (idea P1) | `torque` | decoded, offset confirmed at check C | N·m once check C confirms the unit (lb·ft when `power_unit` is hp is Our reading); fallback derived from power and rpm (formula above), hidden below idle |
| Straight-line marker (idea D1) | `throttle`, `brake`, `g_lat` | verified inputs, own logic | see below |
| Lap delta line (idea L1) | `race_progress` (current_lap, best_lap, last_lap, lap_number, distance_traveled) | decoded, offset confirmed at check C | live delta against the best lap at the same lap distance, signed, `go` / `warning` (rule 2); fallback the acceleration-timer row |
| Engine "joining" boot sweep and EV calm (section 3) | `cylinders`, `rpm`, `idle_rpm` | `cylinders` decoded, offset confirmed at check C; rpm verified | the ONE's 1.6 l V6 should read 6 (check C confirms); 0 means an EV (section 6) |
| ERS check (section 5 below) | `torque`, `power`, `fuel` | decoded, offset confirmed at check C (power verified) | diagnostic only at check C, nothing drawn from it |

### Decoded now, and whether the ONE's display shows it

These were in "What the game cannot send" before the 88-field decoder (2026-11-28):

*(Superseded: the built dash derives torque as P/ω from verified power and rpm (`torque_nm`); the packet's own torque field is not read.)* - **Torque** (E1 below). The torque wing now shows the packet's own `torque`, not a derived figure; the derived value stays as the fallback and as the check C cross-check (section 4).
- **Lap times and the lap delta** (the real ones live on the centre screen, R7). **L1 (recommended), now real in races:** the brief's lap delta line is live. Keep one array, sized once, of the best lap's elapsed time against distance from the lap start (distance_traveled at the lap line subtracted, binned every 10 m, no per-frame allocation); the delta is current_lap minus the best lap's time at the same distance, shown with a sign and `go` (gaining) or `warning` (losing), never colour alone. At each lap line the row holds last lap minus best lap for 3 s. **L2 (fallback, kept):** in free roam, or until a first full lap exists, the row is the shared acceleration-timer row (0-100, 100-200) as before.
- **Fuel and tyre temperatures.** Decoded, but no source puts either on the ONE's driver display, so neither is drawn unless the frames (F5) show one. If they do, the readout maps to `fuel` or `tyre_temp`, labelled "decoded, offset confirmed at check C", with the edge cases of section 6.

**The ERS check (step 1, at check C).** The packet has no ERS, battery or EFC field, but two decoded fields could carry part of the hybrid on the ONE, and check C must look before anything is labelled: (1) drive the ONE flat out and compare `torque` with power × 60 ÷ (2π × rpm); if they agree, both are total figures and nothing separates the electric motors from the V6; if `torque` is steadily lower than the derived value, the gap is a lead (engine-only torque against total power), still never labelled ERS without a second proof; (2) watch `fuel` through the silent electric start, a hard lap and a long coast; if it rises under braking or behaves like a battery rather than a tank, report it, because that would make S3 below possible. Until both are answered, S1 and E1 stand.

### What the game cannot send

- **Battery state of charge.** **S1 (recommended): the "deploy" gauge becomes a live power gauge.** Where the real display shows the hybrid's energy, the dash shows current power as a fraction of the highest power seen for this car this session (learned live, reset on car change), as the bar the brief already wants, labelled with kW or hp. It is exact data, not a battery. **S2:** a "flat-out budget": the share of the current gear's run spent above 95% throttle, filling and draining like a charge bar, labelled as throttle time. **S3 (only if the ERS check shows `fuel` acting as a battery on the ONE):** that field drawn as the charge bar, labelled as the game's value.
- **ERS deployment and the four EFC modes.** **E1 (recommended): torque wing.** The decoded `torque` (decoded, offset confirmed at check C; derived fallback, section 4) beside power, so the screen shows the real "where the push is" figure the game does send. **E2:** a power-versus-rpm trace that draws this car's curve live as it is driven, the same envelope the EFC modes reshape in the real car; with `torque` decoded it can be a torque curve too.
- **Drive program (Race Safe to Strat 2).** **M1 (recommended): the name plate shows the car's own name** in the slot where the program would sit (brief, rank 5). **M2:** the slot shows the dash's own live state: `PIT` below 5 km/h, `PUSH` above 80% throttle, `COAST` on lift, named as the dash's states, not drive programs.
- **Aero state and DRS.** **D1 (recommended): a straight-line marker** lit while throttle ≥ 0.95, brake = 0 and |g_lat| < 0.15 g for 0.5 s, cancelled at once by brake or lateral g, exactly as the real Race DRS cancels (R12). Labelled `FLAT`, never `DRS`, so no DRS state is invented. **D2:** a downforce-feel bar from speed² (MODEL), labelled as such.
- **Regeneration.** **H1:** when brake > 0 and power is negative (engine braking, a real packet value), the power bar runs left of zero in a neutral role, labelled as engine braking, not harvest.
- *(Lap times moved to "Decoded now" above.)*
- **MirrorCam, media, navigation, warnings, coolant and oil temperatures.** Not in the 88 fields, and not on the driver display as far as sources say; nothing drawn. The aero-limit warning (R14) is not drawable without the aero state. (Fuel and tyre temperatures moved to "Decoded now" above.)

## 6. Edge cases

Read this table as the plan of step 1, not as the build (second review panel, 2026-12-09). Built: the `max_rpm` guard, the numerals' step above 16,000, reverse and neutral, the derived torque. Not built: lifting thresholds that fall below idle, the EV test by `cylinders` (the module never reads it), and the fuel, lap and tyre rows (none is drawn).

| Case | What the dash does |
|---|---|
| `max_rpm` 0 or tiny (< 500) | Rim and rev band hidden; gear and speed still shown. Clamp rpm to [0, max(max_rpm, idle_rpm + 1)] before any division. |
| idle near max | Thresholds below idle are lifted to idle + 1 step so the row never sits lit at idle. |
| 12,000+ rpm | Band numerals every 1,000 until 16,000, then every 2,000 (section 4). |
| diesel 4,500 | Works; LED step 78 rpm; hysteresis keeps it calm. |
| EV (single gear, no idle, odd rpm) | Known by `cylinders` 0 (decoded, offset confirmed at check C), with single gear and idle 0 as the fallback test. Row still follows rpm ÷ shift rpm; the gear slot shows `1` or the packet's gear; no limiter strobe if rpm never reaches shift; no boot sweep, since no engine joins. The ONE itself starts as an EV (R13 context), so an EV calm state suits this car; its own cylinders should read 6, not 0, even during the silent start. |
| Torque 0, negative or disagreeing | Below idle, or when `torque` reads 0 while power is above 0 for 0.5 s, the wing uses the derived value; negative torque on a lift is engine braking and shows left of zero like the power bar (H1); a steady gap to the derived value is reported by the ERS check, not hidden. |
| Fuel 0 or missing | Not drawn on this dash unless F5 shows a fuel readout; then 0 for 2 s with race on counts as not sent and the readout hides, never showing an empty tank. |
| No laps (free roam, `lap_number` and `current_lap` 0, best_lap 0) | The lap delta row is the acceleration-timer row (L2); a best_lap of 0 means no lap yet, never a 0:00.000 record. The first full lap fills the best-lap array; the delta shows from the second lap. |
| Lap reset or rewind | If current_lap or distance_traveled falls (a restart or a rewind, Y on the pad), the live delta hides until the next lap line; the stored best lap is kept. |
| Tyre temperatures before warm-up | Not drawn unless F5 shows them; if drawn, cold tyres take the neutral role, never a warning. |
| Reverse, neutral | `R`, `N`; rim dark; speed shown unsigned. |
| Gear above 10 | Two-digit glyph fits the gear's well (the ONE has 7, so the design must test 10+ anyway). |
| mph and km/h, hp and kW | From `unit` and `power_unit`; the label follows. |
| Limiter bounce (about 50 rpm a frame) | 120 rpm off-hysteresis on lights, `Hysteresis` on digits, strobe on its own clock. |
| Spikes and crashes, airborne | g inputs clamped for D1; power bar clamped to [−20%, 100%] of learned peak; learned peak ignores single-frame spikes (needs two frames). |
| Stale or paused stream | The app hides the dash. |
| Palette extremes, random palettes | Rim lights on `go` / `caution` / `warning` / `shift` roles; the validator keeps shift ≥ 60° from primary. |
| Font swap | All numerals follow the display font; the rim has no text. |
| Cockpit only | No hood variant listed. |
| Reduced flash | Strobe becomes the 2 Hz breath; the boot sweep becomes a fade. |
| Colour-vision | Position along the row and fill order carry the stage; the last LEDs or the full row being lit means shift, whatever the hue (brief Risk line). |

## 7. Signature moments

**Limiter / shift.** Only the rim row strobes, 10 Hz at 50%, 2 Hz breath in gentle mode.
*(Superseded: the row is 12 LEDs, not a 15-LED band (step 1, F9).)* - **L-A (recommended): the F1 fill, then the whole row.** The row fills in the real wheel's order once frames confirm it (F9); until then left to right, as a 15-LED F1 band (R15). At shift rpm every LED takes `shift`; at the limiter the row strobes and the screen holds still. Grounded in R8, R9 and R15.
- **L-B: outside-in, the family default** (TOKENS), kept only if the frames show the ONE fills from both ends.
- **L-C: the rim is ahead of the screen.** The rim arc sits detached above the slab (brief), with ±4 px parallax against the screen's ±2 (family), so at the limiter the strobe is the one thing moving in the driver's eye line.

**Gear change.**
- **G-A (recommended): the brief's clean cut.** On an upshift the row clears in 2 frames and the gear enters 1.12 → 1.0, nothing else moves. It suits the real single-clutch box: one decisive event, no slur.
- **G-B: the ignition sweep reused.** On the very first engine start (the boot) the rim sweeps once left to right in about 250 ms when rpm first reaches idle, the engine "joining" the electric start (section 3). Not used on gear changes, so it stays rare.
- **G-C: downshift tick.** On a downshift (sharper in the real car, Top Gear) the new gear enters from 0.92 → 1.0 instead, so up and down feel different without colour.

## 8. What it needs from the 4K library

From `tools/asset-forge/src/prebuild/kits.rs` and `assets/clusters/amg_one_f1/prebuild/manifest.json` (branch `claude/project-thread-ib67x9`, PR #18):
*(Superseded: there is no 780 px rim arc: the LEDs sit in the yoke's flat top bar, drawn under the screen (step 1). The bar's carbon is re-made in the bar render at a 4 px tow.)* - `carbon_twill_rim`: Blender swatch, 4096 × 4096 with `_normal` and `_rmh`, 2×2 twill at 12 px tows: the surface of the 780 px rim arc.
*(Superseded: not used. The screen face is the overlay's own OLED pixels; a ±4% grain over near-black figures is under one 8-bit step at the labels' level and would add a full-screen textured fill, so it was dropped.)* - `antiglare_matte_grain`: computed, 4096 master: micro-grain over the screen face, luminance ±4% at most.
- Deferred by the kit: the housing, the rim arc and the shift-light caps (need the Penpot layout and the cap pitch).

Shared parts it can reuse: `shift_led_32_off` / `shift_led_32_on` (SimInputTrace and SimPitWall kits, 32 px caps tinted by role), `dark_anodised_carrier` and `black_anodised_alu` swatches for the real displays' "solid metal components" (R3), and the fonts in `assets/fonts/` (saira-condensed, titillium-web, barlow-semi-condensed).

LIBRARY GAP: a 34 px LED lens cap pair (off and on), Blender sprite at the rest key and two G-swing keys, to match the brief's 34 px rim row, unless the board accepts the shared 32 px caps (asset-forge prebuild, Blender lane).
*(Superseded: no Blender housing was made: the housing is an OSD option, off by default (DESIGN_BAR §2), and is drawn procedurally as a thin satin frame.)* LIBRARY GAP: a machined, bead-blasted aluminium swatch tile, 4096 × 4096 with normal and roughness, for the housing's metal edge that the press kit describes (R3); the kit has brushed, spun and anodised finishes but no blasted one (asset-forge prebuild, Blender swatch).

## 9. Departures and open questions for the board

1. **Everything on the screen waits for frames** (F1 to F11). Where frames cannot be found, the handover lists which parts are this thread's own design (brief Risk line).
2. *(Settled by step 1: the LEDs sit in the yoke's flat carbon top bar, 22C0211_054; no rim arc.)* **Rim or wheel face?** R8 says the rim; R9 says "upper steering wheel area" and "above the controls". The brief's detached carbon rim arc stays unless the frames show the LEDs on the face.
3. *(Settled in part by step 1: 12 LEDs. The lit colours stay unconfirmed and are this thread's reading.)* **LED count and colours.** 15 and green-red-blue are the F1 benchmark (R15), unconfirmed for the ONE.
4. **Font.** Saira Condensed (brief) or Barlow Semi Condensed (shared AMG notes). The ONE's UI is its own (R5), which argues for the brief's motorsport face.
5. *(Superseded: no lap delta line was built; row 3 of the stack is the 0–100 timer, or G.)* **The lap delta line** is now kept (updated 2026-11-28): live from the decoded lap fields in races (section 5, L1), the acceleration-timer row in free roam (L2). The real ONE keeps lap timing on the centre screen (R7), so putting it on the driver display remains the brief's own choice.
6. **Drive-program slot** shows the car's name (M1); program states are not shown.
7. **DRS** becomes the `FLAT` marker (D1), never labelled DRS.
8. **No hybrid figures**: power and the decoded torque take the hybrid area (S1, E1). The packet still has no battery, ERS or EFC field; the ERS check at check C (section 5) decides whether S3 is possible.

## 10. Sources

Maker: [Project ONE show-car press kit (MBUSA PDF, 2017)](https://www.mbusa.com/vcm/MB/DigitalAssets/pdfmb/about_us/Mercedes-AMG-Project-ONE-Showcar-Final.pdf); production release reprinted by [CarSifu](https://www.carsifu.my/news/mercedes-amg-one-makes-world-premiere) and [MarketScreener](https://www.marketscreener.com/quote/stock/MERCEDES-BENZ-GROUP-AG-436541/news/The-new-Mercedes-AMG-ONE-Formula-1-technology-for-the-road-40601788/); [MBUSA product page](https://www.mbusa.com/en/future-vehicles/mercedes-amg-one).

Reviews and press: [Top Gear interior](https://topgear.com/car-reviews/mercedes-benz/amg-one/interior); [Top Gear driving](https://www.topgear.com/car-reviews/mercedes-benz/amg-one/driving); [Top Gear review](https://topgear.com/car-reviews/mercedes-benz/amg-one); [Top Gear NL](https://topgear.nl/autotest/mercedes-amg-one-review-kan-het-echt-een-f1-motor-in-een-straatauto/); [The Drive](https://www.thedrive.com/news/watch-how-complicated-the-mercedes-amg-ones-drive-modes-are); [Motor1 technical video](https://www.motor1.com/news/602971/mercedes-amg-one-technical-video/); [Motor1 shut-down](https://www.motor1.com/news/727380/amg-one-freezes-if-engine-prematurely-turned-off/); [mercedesblog](https://mercedesblog.com/how-the-controls-are-organized-on-the-mercedes-amg-one-steering-wheel/); [paultan](https://paultan.org/2022/06/01/mercedes-amg-one-finally-revealed-1063-ps-f1-1-6l-turbo-hybrid-v6-0-100-km-h-in-2-9-secs-352-km-h-top); [Carscoops](https://www.carscoops.com/2022/06/mercedes-amg-one-debuts-with-1049-hp-f1-derived-hybrid-powertrain/); [CarWale (show car)](https://www.carwale.com/news/more-details-on-formula-1engined-amg-one-uncovered/); [GTspirit first impressions](https://gtspirit.com/2022/06/04/first-impressions-mercedes-amg-one-road-legal-f1-car/); [Wikipedia](https://en.wikipedia.org/wiki/Mercedes-AMG_One).

Formula 1 benchmark: [Top Gear, 2019 Mercedes F1 wheel](https://www.topgear.com/car-news/formula-one/boggle-your-mind-2019-mercedes-amg-f1-wheel); [Yahoo / F1 wheels explainer](https://uk.sports.yahoo.com/news/formula-1-steering-wheels-victory-at-the-flick-of-222434439.html).

Videos for frame grabs: section 2, refs 9 to 15. Earlier leads: `/mnt/project-files/dash-research/amg-trackpace-one-superscreen.json`, item "Mercedes-AMG ONE displays".

Repo: `docs/design/TOKENS.md` (rev stages, strobe), `docs/design/families/race-dash.md`, `crates/fh6-kit/src/cluster.rs` (`Signals`), `docs/TELEMETRY_USAGE_MATRIX.md`.

## The most modern screen (research of 2026-12-01, board v4)

TJX on the v3.1 render: "do research so it looks like the most moder version", plus a navy screen glow and smooth thick red edges. A research workflow (four search angles, each finding re-opened by a fact-checker) found:

- **No redesign since 2022.** Customer cars filmed in 2024 (Shmee150 delivery, Race), 2025 (Top Gear owner car) and 2026 (Adrian Portelli, Race on Monaco roads, 12:05) show the 2022 layout. The sharpest recent still is the RM Sotheby's May 2026 lot (a 2024 car, 185 km, Park, car on): `https://cdn.rmsothebys.com/c/7/6/2/5/9/c762590b6074099d7cb6dd7a88c5b9707a87e96f.webp`.
- **Race mode on customer cars:** a thin ice-blue rail with white dots, a glowing amber fill from the left (about #F7BD4F), a red block at the far right (about #EF3A4F), italic scale numerals, a teal floor and the round right meter with a yellow mark.
- **Background:** near-black with a faint blue cast (about #01050E), not a navy slab; the light is in a teal floor pool brightest under the gear (about #17A1A5 to #21B3B4, falling through #12838E to #03293F) with a perspective grid and a fine dot mesh.
- **READY** in green italic replaces **OFF** at the scale's start once the car is ready.
- **Red road edges** show in Race Plus and Strat 2 (and with the manual bar panel), soft-glowing red (about #E02030); no source gives their width.
- Seen, not built: the fine rays that fan up from the rev rail (RM Sotheby's 2026 still; see the departures table). Unconfirmed: whether the edges turn red at speed in Race on newer cars; the typeface (judged a wide italic sans; Saira is the closest OFL face); the lit colours of the wheel LEDs.

What board v4 and the code take from it: the dotted ice rail, the amber fill with its glow, the red block, italic numerals, READY/OFF, the teal floor pool and grid, a faint navy cast over the screen (TJX's "navy screen glow", kept under the OLED static cap), and thick, smoothly curved glowing red edges (TJX's "smooth thick red edges"; Race Plus look).

## Departures logged after the design sign-off (2026-12-08)

The design sign-off board reviewed the render of 2026-12-01 (issue 108, 42 confirmed findings). These are the research and departure lines it asked for.

**Sources for "The most modern screen".** The three videos, with where the screen is legible:
- Shmee150, "My FIRST DRIVE in the AMG ONE!" (2022-08-24, a development car): https://www.youtube.com/watch?v=QeU7zD6fwFU at 7:26 (EV), 8:16 (Race, manual), 10:51 (after Race Plus), 11:56 and 12:30 (Strat 2).
- carwow (2022-08-25): https://www.youtube.com/watch?v=_FIVA-UhmZQ at 90 s and 190 s (Race Safe), 690 s, 860 s and about 1340 s (manual layout with the bar panel).
- Adrian Portelli, "I BOUGHT AN AMG ONE - WORLD TOUR!" (2026-11-28, a customer car): https://www.youtube.com/watch?v=Zm-ZIuxVfBs at 12:05 (Race, on the road) and 22:48 (limp mode, at night).
- The "Shmee150 2024 delivery" and "Top Gear 2025 owner car" frames named above came from the research workflow's verified summary; their URLs were not kept, so treat those two as unsourced.
- **Red road edges "in Race Plus and Strat 2":** seen in the Shmee150 frames at 10:51, 11:56 and 12:30 and in carwow's manual-layout frames (also in P and N with the bar panel). That they are keyed to the drive program is an inference from those frames, not a sourced fact.

**Departures from the real display (each deliberate):**
| Part | Real | Built | Why |
|---|---|---|---|
| Screen aspect | about 1.75:1 (10-inch panel) | 920 × 474, 1.94:1 | The cockpit envelope is 1440 × 560 and must also hold the wheel bar under the screen; a 1.75:1 screen of the same width would be 526 px tall and push the LEDs out of the envelope. |
| Gear size | the largest figure, about a quarter of the screen's height | cap 120 (the brief's starting layout said 220, the family's hero 236) | It keeps the real screen's proportion (gear cap to screen height 0.25 in both); a 220 cap would cover the bracket arcs and the floor. It reads 12:1 at the glance gate. |
| Rev fill | a tapered wedge in the game's cockpit; a glowing bar on customer cars in Race | a uniform 6 px amber bar | The newest-screen research (TJX: "do research so it looks like the most moder version"). |
| Rev rail's right end | the red zone runs to the screen's right end | the rail runs to x 400 and the red block to 430 of a 460 half-width | Matched after the sign-off (it stopped at 333 before). |
| LED lens size | small, flush, about 20% of the bar's height | r 20 (40 px at pitch 54 in a 66 px bar; r 17 before v6): a cap with a frosted lip round a smoked face in a thin seat | Glance size: the row is rank 1, must read at 3:1 in the squint view, and a shift symbol is 40 px; the count (12) and the carbon bar are kept. |
| LED row width | about 52% of the bar | about 81% of the bar between the grips (634 of 784 px; 73% before v6) | Follows from the larger lenses. |
| Bottom status row (outside temperature, lamps, boxed icons, clock) | present | left out | None of it is in the telemetry; the brake and throttle bars and the badge plate take the row (DESIGN_BAR §2: drop what the game does not send). The real row also holds a battery bar (100 to 0, under CHARGE) and a fuel bar (0 to 1, with a pump icon) either side of the AMG logo (RM Sotheby's 2026 still): the charge is not in the packet, and `fuel` is an offset the golden packets do not cover (root AGENTS.md rule 1), so neither is drawn and the brake and throttle bars take their places. |
| Left stack | HV battery charge, oil and HV battery temperatures | torque, boost (or rpm), 0–100 time (or G) | Not in the packet; same three-row form. |
| Right meter | a traction-control dial (INACTIVE, TC, OFF and ON on the RM Sotheby's 2026 still; called a drive-mode dial here before 2026-12-08) | power on a round auto-ranging scale (0 to the scale's end, printed under the ring) | Not in the packet. |
| Selector row | R N D (P on the real car) | R N D with the gear's range lit | The game sends no Park. |
| Screen-face grain | anti-glare matrix | none | See the superseded line in section 8. |
| Rev fill at the limiter | the Race Dash family spec turns the lit rev segments to steady ink at the limiter | stays amber | The real screen's fill stays amber; the LED row alone signals the shift point. |
| READY | the family spec lights no green for a nominal state | green READY whenever the engine turns | The real screen's own word and colour (RM Sotheby's 2026 lot). |
| Housing | a thin metal frame round the screen (press kit) | an OSD option, off by default, drawn procedurally | DESIGN_BAR §2: the AMG dashes float, and the housing is the driver's choice. No Blender housing was made. |
| Lit LED brightness | not seen in any source | every lit stage is lifted to at least 0.42 relative luminance, so the red stage reads as a light red | The sign-off board's finding F1: each lit LED at least 3:1 over an unlit lens, also without colour. |
| Lit LED colours | not seen in any source | 4 green, 4 red, 4 blue; all blue at the shift point | Forza Horizon 5's order and the F1 convention; our reading. The thresholds are computed (the palette's first rev stage to the shift point, spread evenly), not the hardware's. |
| Fine rays above the rev rail | thin lines fan up from the rail (RM Sotheby's 2026 still, `real_screen_x6`) | none | Not built: missed until the review panel of 2026-12-08. Open for a rework. |
| Soft blue panel under the left stack | on the 2022 press photo (22C0211_047); not visible on the RM Sotheby's 2026 still | none | The build follows the newest screen. |
| Red zone's position | on the RM Sotheby's 2026 still the red marks and red numerals sit at 4 and 5 and the numerals 6 to 11 are dimmed (read as a lowered limit on a cold engine: an inference) | a fixed red block from the shift point's thousand to the limiter | The packet carries one limiter (`EngineMaxRpm`). |
| Shift row at the shift point | the tokens' wording: the whole row takes the shift colour at the shift rpm and strobes at the limiter | since v6 as the tokens word it: steady in the shift colour from the shift rpm, a strobe from 0.99 of the engine's maximum (`LIMITER_SHARE`) | 0.99 is set from the review harness, whose limiter bounce is 99.3% to 99.9% of the maximum; where the real game's rpm sits on its limiter is not verified. The shared tach (`common/tach.rs`) still strobes from the shift point. Open: a shared ruling, and a check in the real game. |
| Yoke | the top bar sweeps up at both ends into upright grips beside the screen (press photo 22C0211, `ref_01`) | a straight bar with a horizontal alcantara pad over each end | Not built, and not logged before the second review panel found it (2026-12-09). The bar was modelled from the top-bar crop of 22C0211_054 alone. Open for the next hardware round. |
| Road edges under lateral G | not seen in any source | the red edges and the rungs lean with lateral G | The floor is this screen's one place for a lateral cue. `AmgMbuxSuperscreen` tilts its road tunnel with G too: a shared behaviour, in a different form. |

**Sibling uniqueness.** What keeps this dash apart from its neighbours in the catalog:
- `AmgMbuxSuperscreen`: a wide MBUX screen with a dusk horizon and a road tunnel that tilts with G. Here the floor is the ONE's own flat grid inside one small screen, and the signature is the hardware row of 12 LEDs on the yoke's bar, which the Superscreen does not have.
- `AmgMbuxSupersport`: twin round dials in electric blue. Here there is no dial: a straight rev rail and a centre gear.
- `AmgMbuxTrackPace`: a lap and sector page. Here there is no lap data, only the 0–100 timer row.
- `ValkyrieLmp1`: a Le Mans prototype wheel display with its housing on by default and a flow-control page. Here the housing is off, and the LEDs are a separate bar under a road car's screen.
- `BoschDdu`: a motorsport logger with 16 pill LEDs in its own housing that fill outside in, and panel slots. Here 12 round LEDs fill left to right in three colour groups, on the wheel.
- Not compared here (found by the review panel, 2026-12-08): the other Race Dash members `Gt7ModularTripod`, `RackFocus` and `BionicSpaceframe` (`docs/design/families/race-dash.md`) and the catalog neighbours in rows 51 and 53. Open. Still open on 2026-12-09; `AmgMbuxClassic` is missing from the sibling list as well (second review panel).
- Shared with `AmgMbuxSuperscreen`: a road that answers lateral G (see the departures table).


## Feature inventory, measured (render of 2026-12-08 at `d05d7fd0`; the ring's end numerals moved to x ±34 and the rungs narrowed after the review panel)

The inventory was frozen on 2026-12-01 before the closing render (`mockups/AmgOneF1/review/closing_freeze.md`, lines F1 to F14). Render values are `visual-review probe` medians on `02_mid_cruise.png` (cockpit anchor) unless a state is named; sizes are the `Geom` constants of `mod.rs`, confirmed on 1:1 crops. Reference colours are read from the 6× crop of press photo 22C0211_047 and the RM Sotheby's 2026 lot photos, which are compressed photographs of a lit screen: a hue and a rough level, not a colour specification.

| # | Feature | Reference | Render (measured) | Result |
|---|---|---|---|---|
| F1 | Straight rev scale across the top, numbered from 1, red zone at the end | 22C0211_047: 1 to 11 across the screen's width, red from 10 | rail x −430 to 400 of a ±460 screen, numerals 1 to 8 for the review car's 8,700 rpm limiter (to 11 for the ONE's 11,000), red from the thousand at or below the shift point | matched; numbering follows the car (deliberate) |
| F2 | Thin ice-blue rail with white dots | customer cars in Race | rail `#617AA2` (OKLCH hue 260, luminance 0.167), a dot each 500 rpm, larger at each 1,000 | matched in form; the reference's dot count was not measured (the stills do not resolve the dots) |
| F3 | Amber fill from the left, glowing | customer cars in Race | `#FFC21A` (hue 85, luminance 0.60), 6 px with a sigma 5 glow; the part below idle printed at 0.19 | matched; a uniform bar, not the game's wedge (deliberate) |
| F4 | Red block over the zone | same | `#E4002B` (hue 24), 10 px against the rail's 2 px, with a white limiter mark at the shift point | matched; the mark is ours |
| F5 | Italic numerals; READY in green | RM Sotheby's 2026 | synthetic slant on Saira (cap 20), READY `#0E6033` median, hue 153 | matched |
| F6 | Gear between two blue bracket arcs, neighbours on the arcs, selector row above | 22C0211_047 | gear cap 120 at (0, −90); arcs r 118, hue 255; neighbours boxed on the arcs; R N D row at y −185 | matched: R N D as on the real row (P is the real car's gear at rest; the game sends no Park) |
| F7 | Red road edges from beside the gear to the lower corners | 22C0211_047; Race Plus and Strat 2 frames | cubic from (∓150, −112) to (∓440, 104), 6 px, hue 16, level 0.15 with a sigma 6 glow, fading in at the top | matched in path; thicker and in every mode (TJX: "Smooth thick red edges") |
| F8 | Teal floor glow brightest under the gear, perspective grid | RM Sotheby's 2026 | pool `#204D4D` (hue 195, luminance 0.06) centred at (0, −20), fan lines and rungs that run with speed | matched in place and hue; the level is a departure (reference about `#17A1A5`, luminance about 0.28; the pool is 0.06 so the floor stays under the static cap) |
| F9 | Blue crest with the speed under it | 22C0211_047 | crest hue 248 across the screen, from y 104 at its ends to about y 37 at its top, speed cap 56 at (0, 80) | matched |
| F10 | Left three-row label and value stack | 22C0211_047 | three centred rows at x −300, mixed-case labels (cap 18 since v6; cap 14 when measured) over values (cap 24) | matched in form; the rows' data is ours (not in the packet) |
| F11 | Round segmented right meter with a yellow mark | 22C0211_047 | 18 segments, r 66 and 10 px wide at (300, −100), lit hue 260 at 0.30, yellow arrow outside the ring | matched in form; the reference's segment count was not measured; shows power, not the traction-control state |
| F12 | Bottom bars with numbered scales, badge between | 22C0211_047 | brake and throttle bars with 100 / 50 / 0, the logo plate (160 × 30) between | matched in form; the status icons are left out |
| F13 | 12 round LEDs in the yoke's flat carbon top bar | 22C0211_054 (counted on a 4× crop) | 12 round lenses, pitch 54, r 20 since v6 (pitch 50, r 17 when measured), in the Blender carbon bar (`#1E1E1F` median, 4 px twill tow) | count and form matched; lenses larger than real (glance size, logged above) |
| F14 | Near-black background with a faint navy cast | RM Sotheby's 2026, about `#01050E` | `#040913` at the screen's corner (luminance 0.0027), hue 260 | matched |

Lit LED colours measured on the render: first stage `#5CE48C` (luminance 0.60) in `04_drift_braking`, shift stage `#A2B2FD` (0.47) in `03_redline_strobe`; no reference value exists (see the departures table).

## Corrections after the review panel (2026-12-08)
- Every "game frame" in this file is a Forza Horizon 5 frame (ref 12, a gameplay channel; files `frame_game_fh5_*`), not FH6 and not a real car. F9's fill order and F11 rest on those frames.
- The RM Sotheby's 2026 still is kept as `D:\FH6\dashes\amg_one_f1\research\references\ref_13_rm_sothebys_2026_display.webp` (not committed: a third-party photo). No frame of the Shmee150, carwow or Portelli videos is kept; their timestamps are in section "The most modern screen".
- Section 3, "Start-up": the two-stage greeting was not built. Section 5's pedal and boost rows are corrected above.
- Ideas of this research that were not built: the FLAT marker (D1), the engine-braking bar (H1), the power curve (E2) and the lap delta. None is on the real screen; the catalog's target for this dash is `recreation`, and TJX asked for the real screen's look (2026-11-29: "okay this looks nothing like the real life version"). The ignition sweep (G-B) and the downshift tick (G-C) were built in v6 on 2026-12-09 ("Hardware v6", TV6); their triggers (an engine seen standing in a race, then started; a gear lower than the last) are this thread's reading and were not checked in the real game.
- The typeface cannot be compared glyph by glyph: only P, 0 and the italic scale numerals are legible in the sources. The numerals' slant matches.

## Hardware v6 (2026-12-09): new wheel-bar plates and a new alcantara master

TJX, 2026-12-08, asked whether to merge with the panel's reported hardware gaps or hold for new plates: "New hardware images we want best of the best". The coordinator's reading: rebuild the wheel-bar hardware the panel reported (the weave that reads as basket, the corner sliver at 0.328, the bevel specks, the flat shoulders and lenses), make a new alcantara master copied from the real material with no invented shapes, and fix the other reported nos that can be fixed.

What the real bar shows (press photo 22C0211_054, crops at 3x and 6x in `D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v6_hardware\`): one carbon bar whose ends run under the grips, with a rolled top edge that carries the only long highlight; a 2×2 twill whose lit tows step along diagonals; twelve frosted, milky lenses that stand a little proud in thin dark seats, 0.66 to 0.74 of their pitch across (rim to rim, measured by hand at 6x); grips of black alcantara with a short, even nap and no pattern, rolled over at their edges.

### Kit and prebuild reuse gate for v6 (pre-ComfyUI and pre-Blender: KPR1, KPR4, KPR5, KPR8, KPR9)

- `KPR1`: yes. `assets/clusters/amg_one_f1/prebuild/manifest.json` was read again: `carbon_twill_rim` (a Blender swatch) and `antiglare_matte_grain` (computed). Neither is a wheel bar; the bar is rendered as one scene so that the weave, the lenses and the grips share one light. The swatch is not loaded by the dash (as before).
- `KPR4`: yes. The recipe is the hero library only: `Scene` over the dash's own `Frame`, `Part::extrude` (bar, grips), `Part::lathe` with the dash's own profile (lens caps, departure 7), `Part::ring` (lens seats), `mat::carbon`, `mat::leather` with the ComfyUI tile, `mat::led_cap`, `mat::matte`, `rig::Light`, `sdxl::Job` with `texture::recipe("alcantara_black")`'s prompt and `texture::NEGATIVE`, `img::make_seamless`. No bpy string of the dash's own, no ComfyUI graph of its own.
- `KPR5`: departures, each with its reason:
  1. The dash's own texture flow (`suede_texture`) in place of `texture::make_texture`: the library's seam repaint (masked img2img at denoise 0.55 over the centre cross) painted shapes into a material whose whole look is an even nap, which is what the panel found in the v5 master. The new flow is one txt2img at 1024², the 4x upscale, a resize to 4096² and `make_seamless` at 0.04, and an evenness check (`nap_evenness`: the ratio of 16×16 block means and of block deviations) that rejects a tile with a patch. Measured: the rejected v5 master 1.29 and 2.27 (fails the 1.6 contrast limit), the new tile 1.24 and 1.29.
  2. The dash's own rig (`bar_rig`) in place of `Rig::hero`: the hero rig's hard key at 2.6 puts a glint on every bevel (the specks and the 0.328 sliver), and a thin strip has no broad face to show a sky. The bar's rig is a broad top softbox that the rolled edge reflects as one long highlight, a low roll light for the weave, and the key at the kit's rest azimuth kept weak; the key leads the list so that `Scene::swing` turns the rig as the kit expects.
  3. The carbon's fibre colour is set to 0.12 (the library's default is 0.018): at 0.018 the tows reflect almost nothing off the coat's mirror direction and the weave only shows as a basket of glints; at 0.12 the lit tows step along diagonals as on the real bar. Tow 4 px is kept (the real tows are about 1/16 of the bar's height).
  4. The bar is a plain rectangle whose ends lie under the grips, and the grips are polygons from cubic curves (`grip_outline`), resampled evenly so the pillow bevel has no short edge to clamp on: the v5 sliver and the notch came from the bar's rounded corners meeting the shoulders' outline.
  5. Lenses are 40 px across at a 54 px pitch (0.74, inside the measured 0.66 to 0.74), up from 34 at 50: `fh6-visual-review` V8 asks 40 px of a shift symbol, and the real ratio allows it. The row is 634 px wide (was 584) and stays clear of the grips.
  6. The plates are tone-mapped once in the recipe (`soft_knee`: linear luminance above 0.14 rolls off towards 0.20, hue kept) and drawn at full light by the dash; `PLATE_LIGHT` and the painted catchlight are gone (the panel's findings 9, 10 and 11).
  7. The lens is a cap with its own lathe profile (`lens_profile`: a shallow smoked face of radius 17.4 px inside a rounded frosted lip 2.6 px wide) in place of `Part::dome`: the first v6 plate used the dome in one milky grey, and at 6x beside the real crop it read as a flat grey disc, the panel's "flat lenses" again. The real unlit lens shows a pale ring round a greyer face. Look-dev rounds 11 and 12 (ten variants; `renders\2026-12-09_v6_hardware\lookdev\lens\`) tried a wide and a thin lip, face greys from 0.6 to 1.8, a chamfered flat cap and two frosted-glass lenses over a die: the glass ones read as camera lenses, the wide lip as a gasket; the thin lip round a face at colour 1.5 came closest (face 0.080, lip 0.113 relative luminance as rendered). The face is `mat::led_cap`, the lip `mat::matte` with subsurface 0.3, the skirt the seat's matte black. A lit lens keeps the lip in the dash (`LED_LIP`).
- `KPR8`: yes, after the build. The tile at 1:1 and tiled 2 × 2: block means within 1.24×, block contrast within 1.29×, seam score 1.168, no seam, no patch. Each plate at 1:1, 3× and 6× beside the real crops (`D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v6_hardware\vet2\`): the weave steps along diagonals, the bar's ends run under the grips with no sliver at the corner, and the thread saw no notch and no speck on the top bevel (the second panel's technical artist checks both); bar p95 0.150 to 0.157 and max 0.195, grips max 0.098, 0 px over 0.20. Rejected on the way: the first v6 lens (a plain milky dome read as a flat disc at 6×) and the v5 tile `amg_one_alcantara_grip.png`.
- `KPR9`: yes. The prompt names only the material (black alcantara suede microfibre, nap, sheen, flat top-down, even light); the raw tile at 1:1 shows no glyph, numeral, stitch or object.

### TV6 ("2027 future"): the plan agreed with the Hypercar orchestrator (2026-12-09), not yet verified by the panel

The coordinator asked that TV6 be worked out with the Hypercar orchestrator. Its answer: keeping the real layout, the navy, the red edges and the teal, and adding the future through material, light, depth and live moments, is the right reading of TV6 for a recreation dash; its yes is the category's agreement, not TJX's, and TV6 counts as addressed only when the panel's seats answer it yes on the final build. What is built for it:

1. The hardware above (new plates, new alcantara).
2. Light: the housing's rim and the cover glass's edge catch the category's one light (`common::VirtualLight`, upper left at rest, swinging 25° with lateral G) through `common::bezel::lit_rim`. Both stand still while the car goes straight, so both count as static light. No anti-glare tone was added: it would lift the screen's black.
3. Depth: the floor's rungs rise to 0.14 near the driver (0.08 before). The floor stays the real screen's track floor: no sky, no walls, no vanishing glow, so it does not read as `AmgMbuxSuperscreen`'s sky tunnel.
4. Live moments: the ignition sweep (G-B) and the downshift tick (G-C) are built. The app builds a cluster again on every view change, so a once-per-session latch inside the dash cannot hold; the sweep is tied to an engine start the dash itself saw instead (rpm under 30% of idle for 0.5 s in a race, then up to 60% of idle). A dash built or shown again with the engine running never sweeps; a stall and restart sweeps again, at most once in 1.1 s, one rise and one fall per lens; reduced-flash mode fades the whole row once. Whether the game ever sends rpm 0 in a race is not checked against the real game. The review sequence holds no engine start and no downshift, so neither is seen by `visual-review flash` or the motion profile: both are verified by unit test only.
5. The shift row is steady from the shift point and strobes only at the limiter (tokens `revStages`: "At shiftRpm the whole row takes the shift colour; at the limiter the row strobes"). The orchestrator's yes asked for a frame of the real wheel's row ending on blue. None exists in the sources: searched again on 2026-12-09 in Mercedes-AMG's 6:29.09 Nordschleife onboard (`youtube.com/watch?v=yx80Q-CVcvA`; the wheel is a few pixels in the inset) and in carwow's drive video (`youtube.com/watch?v=_FIVA-UhmZQ`, 3:09 to 3:11; the cockpit close-up shows the screen in second gear to the upshift, but not the wheel's row). The lit colours stay "not seen in any source" (the table above); the steady blue stage rests on the tokens' rule, not on the real wheel.


### Unit factors (second review panel, 2026-12-09)
The module's conversion constants are the units' definitions (NIST SP 811, appendix B): 745.7 W per mechanical horsepower (550 ft·lbf/s = 745.69987 W), 0.737562 lb-ft per N·m (1 lb-ft = 1.3558179 N·m), 14.5038 psi per bar (1 psi = 6.894757 kPa) and 0.44704 m/s per mph (exact: 1 mile = 1609.344 m). **Computed**, not measured.

## v7 (2026-12-09): the road is the tach (rejected by TJX on 2026-12-10; superseded by v8 below)

TJX on the v6 render's top rev rail (the part TJX boxed): "do you see the issue. the rev limiter looks so out of place. it should be built into the aesthetic instead of just dots." Of three directions (A: road is tach, B: sky arc, C: horizon rev bar), TJX picked "A: road is tach". The rev-limiter law of 2026-12-09 (`D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, section 4 and item 6.6) binds the build.

**The departure:** the real ONE's straight top rail, with its dots, its fill and its red block, is not drawn. The two thick red road edges, which the real screen already has, carry the revs: each runs from its lower corner up beside the gear and on round it as an arch, and the two meet over the gear at the limiter. The live red fill climbs both edges from the corners as the revs rise; the path's length stands for 0 to the car's limiter, linearly. The 12 lenses on the wheel and the road are one instrument: a notch cuts the road at each lens's threshold, and the red zone on the track runs from the car's shift point to the apex.

**What each stage looks like (RL1, RL4):**

| State | The road | The arcs at the gear | The lenses |
|---|---|---|---|
| Rest (idle) | the dark track (0.015) and the static idle stretch (0.15) | ice blue (0.17) | dark |
| Build-up | the red fill (the primary at its own light, with a 2 px hot core lifted inside its hue to 0.36) past the notches | ice blue | four `go`, four `caution`, four `warning`, brighter at each step (0.30, 0.32, 0.34) |
| Shift (steady, at least 0.15 s) | the fill's glow widens (sigma 6 to 11, intensity 0.3 to 0.55) | `shift` at 0.46 | all twelve `shift` at 0.46 |
| Limiter (latched in at 98.5%, out under 97.5%) | the fills meet at the apex, at the limiter's mark | `shift` | the row strobes at 10 Hz, lit first; the gear pulses at 2 Hz, 25% deep, after 0.5 s |

**Numerals:** none on the road. The car's figures stay in the stack (rpm on a car without boost). The scale's numerals were the rail's; a road edge cut by figures would read as a ruler, not as the road.

**Changed with it:**
- The lens stages are `go`, `caution`, `warning`, then `shift` (the tokens' `revStages` roles). Before, LEDs 9 to 12 showed the shift colour before the shift point (spec 6.6 item 3).
- Every stage colour is set inside its own hue (OKLCH lightness), never mixed towards white.
- The shift point is held under the limiter's latch, so the limiter implies the shift at any OSD shift point, 1.00 included (RL6).
- The road's lateral-G bend now moves only the road's middle: the junction and the arch stay put.
- The rungs stop 12 px short of the road edges.
- The selector row (R N D) stays at y −185, inside the arch: the arch's inner edge is at y −238.6.

## v8 (2026-12-21): the revs light the room (a new design; replaces v7 and the look of v6)

TJX on v7: "it kind of looks ridiculous and nothing like any of the other dashes. It almost looks a little bit retro, but isn't. It's lacking a lot of depth and textures that the others have, but also creativity. It's rather basic and kind of not really what we want going on." So v8 is a new design. It starts from the real screen again, measured, and takes one idea of its own.

**The idea.** The real ONE's screen draws a room in one-point perspective: rays on the ceiling, a dotted floor, side walls, the gear hovering in the middle. v8 builds that room as a real, ray-traced hall behind the glass. The ceiling is the tachometer: light channels between machined fins, lit from left to right as the revs climb, so the revs light the room. The gear is a solid machined numeral standing in that light. The head of the light is the needle: an amber pointer on the scale line, as on the real screen, and from it a white beam falls through thin haze onto the numeral. The beam and the numeral's shadow swing across the hall as the revs climb and snap back on an upshift. That is the signature moment.

### The real screen, measured
Source: a 1920 x 1440 press photo in `D:\FH6\dashes\amg_one_f1\research\references\`, read at 4x or more. All numbers are its pixels.

| Part | Measured | In v8 |
|---|---|---|
| Tablet | 1480 x 600 (2.47 to 1), large top radii, a thin polished aluminium edge, brightest along the top; a wide black border inside the glass | housing 1412 x 558 local px, the same proportions. The plates so far fade to black only 9 to 27 px inside the glass: a fault, see "The black border and what it moves" |
| Vanishing point | (957, 690), shared by the floor seams and the ceiling rays | (0, -64) local; everything in the hall runs to it |
| Rev scale | a line at y 520, numerals under it; the steps grow toward the redline (62 px from 1 to 2, 168 px from 10 to 11) | the same opening scale: `x = -590 + 1180 * (e^(k r) - 1) / (e^k - 1)`, r = rpm / this car's limiter, k = 1.19 from the next pass on. The plates so far have 1.3, which misses the real marks by up to 23 px (1.19 by up to 8). The steps say the same: 168 over 62 is 2.7; 1.19 gives 2.65, 1.3 gives 2.9 |
| Rays | each thousand is a pair of thin lines fanning up and out from the vanishing point | light channels that run to the same point, a brighter pair at each thousand |
| Rev pointer | a shaft of amber light aimed through the vanishing point | an amber pointer on the scale line (6 x 23 px, in every state), amber channels behind it and a white beam aimed at the gear |
| Gear | cap 123, stem .21 and width .79 of the cap, hovers 17 px over its contact shadow | cap 196, Saira 720 (its face inside the bevel measures about 640), hovers 12 px |
| Side glasses | two glass crescents that hold R and D: a bright rim, clear inside | two glass crescents that hold the gear before and the gear after: the light sits in the rim, the middle is clear; a soft contact shadow under each, as on the real screen |
| Floor | a fine dot mesh, five seams to the vanishing point, a teal pool under the gear | black anodised plates with a fine perforation (pitch 5.5 px at the gear), lit from below by a navy pool (TJX: "Navy screen glow") that takes the room's colour at the shift and on the limiter |
| Side lines | thin bright lines, thick and red in the sport programs | red anodised blades with a light channel that glows softly in every state, under 0.20 (TJX: "Smooth thick red edges") |
| Ledge | two lips with a segmented band, CHARGE, 0 and POWER | a machined lip with an inlaid channel: BRAKE, 0, POWER (charge is not in the packet) |
| Right ring | nine segments, a bright inner edge, a gap at the bottom | nine slim glass blocks with a faint level and a bright inner line each: the segment facing the load lights, the G figure in the middle |
| Left block | a figure, a unit between two tapering amber lines, a figure | the same layout: boost now in psi, the word BOOST between two glass rods, this run's peak |
| Plinth | an arch in the bottom bezel with the maker's wordmark | the same arch with the driven car's logo or the driver's name |

### The black border and what it moves
Three rulings of Lead · Design, 2026-12-22, for the board and for every plate after it:
- **No. 112, a fault and no departure:** the top fifth and 7.5% at each side stay black, as on photo 13. That black is what takes the box away.
- **No. 113:** without the housing the hall ends in the dark. The light dies before the glass does, and the floor's front edge closes the foot. So the room is complete without its frame, and a housing, when it is switched on, stands outside that black.
- **No. 278:** the logo stands on its plinth with the housing, and without it in the same place on the glass, at most 0.20 and readable at 1:1.

A mask over the present room does not do it. Measured again on reference 13: the glass runs from x 222 to 1700 and from y 373 to 962, and its lit panel is 1,285 px wide (x 316 to 1601). In v8's local pixels the glass runs from (-688, -301) to (688, 239).

| | The real screen | v8 so far |
|---|---|---|
| Black on top | 17% of the glass, a fifth of the lit panel; here that is down to y -211 | 9 to 27 px |
| Black at each side | 6.5% of the glass, 7.5% of the panel; here that is from x 599 outwards | 9 to 27 px |
| Rev line, below the glass's top edge | 25% of the glass's height | 13% (y -232) |
| Vanishing point | 54% | 44% (y -64) |
| Cap of the gear | 21% | 36% (196 px) |

v8's lit ceiling (y -308 to -232) and its rev line lie inside the part that must be black. So the whole room has to come down: with the real proportions the rev line stands at y -167 and the vanishing point at y -11. The rail of 1,180 px still fits between the black sides. The gear (cap 196, y -168 to 28), the ledge (y 84) and the speed (baseline 187) then need new places, and the gear a smaller cap. Compose that in outline beside the photo before the card renders anything.

### The four rev pictures (RL4)
| State | What the hall shows |
|---|---|
| Rest | almost dark: the first channels lit at the left, the navy pool, the numeral |
| Build-up | the lit part of the ceiling grows and brightens in ice white behind the amber head; in cruise it stays at or under 0.20 (RL18); the navy floor fades as the revs climb; no red but the zone at the end of the scale |
| Shift | the whole room lights in the shift colour on one frame, white by default: ceiling, walls and floor; steady, the brightest it ever gets (RL11); the next gear lights in its crescent (RL20) |
| Limiter | the whole room turns red on one frame and stays steady: ceiling, walls, floor and both blades up to the gear; the numeral, the scale and the next gear stay white; only the tips of the two blades strobe, white-hot, 10 Hz, each in a box under 42 px with its glow, dark until the limiter (RL13); no digit flashes |

Why the whole room turns red (changed on 2026-12-22 after the cold review). The first version kept the ceiling white on the limiter, 7% under the shift, with only the blades in red. The reviewer could tell shift and limiter apart only by how bright the side lines were, and found the build-up with its red beam more alarming than the limiter itself. Orchestrator · Hypercar had asked the same question. Now red means one thing: too late. The build-up has no red, the shift is white, the limiter is red.

Its reason to stay white was that the shared `on_limiter` turns off again when the revs bounce 1% under it, so a red room would have flashed over a large area. The kit's `limiter_held` removes that: it is held for 0.5 s after the last limiter frame and ends on a gear change, or when the revs fall more than 10% under the limiter (RL13, Lead · Design's note of 2026-12-22; on `main` since that day). The room and the blades read `limiter_held`; the tips alone follow `on_limiter`, through `limiter_light_on(limiter_style)`. Orchestrator · Hypercar's limit of 10% between shift and limiter was for a signal that toggles. Red at full strength has a luminance of 0.23, so the shift stays the brightest picture by a wide margin (RL11), and without colour the two differ by brightness, blades and tips (RL19).

The strobe moved from the next gear's digit to the blade tips on 2026-12-22. Lead · Design's general ruling D of that day asks for a piece that stays dark until the limiter, also at the shift, and sits where the fill ends; a digit that flashes is hard to read; and in top gear there is no next digit, so nothing would have flashed.

Is the ceiling a row of lamps (Lead · Design's test C)? The press photo shows this row of rays in this place. Without it the hall has no roof, so the form is broken. No other part shows the revs. So it stays.

Any car (RL15): the ceiling's channels are baked without marks. The numerals, the thousand pairs and the red zone are drawn from this car's limiter and shift point.

### Departures from the real screen
1. **No row of LEDs and no wheel bar.** TJX on v6: "the rev limiter looks so out of place. it should be built into the aesthetic instead of just dots." The bar's carbon also failed Asset check three times.
2. **The ceiling is a tach.** On the real screen the rays are a still pattern and only the pointer moves.
3. **The light changes the room's colour.** On the real screen the drive program sets one colour (teal, red or yellow) and it stays. Here the revs set it: navy, white at the shift, red on the limiter.
4. **Previous and next gear** stand in the crescents in place of R and D: they are what a manual driver uses, and the gear is shown once.
5. **BRAKE, 0, POWER** replaces CHARGE, 0, POWER; **G** replaces the energy ring's value; **boost and its peak** replace the trip block. None of the real values is in the packet.
6. **No selector row, no battery and fuel bars, no clock.**
7. **The gear is larger:** its cap is 36% of the glass's height, on the real screen 21%. It is the first thing a manual driver reads. The black border takes part of that back.

### Motion plan (instrument-motion IM1)
| Part | Driven by | Moves |
|---|---|---|
| Lit channels, their head, the beam, the shadow | raw rpm, no smoothing; the lit channels `light_rpm()` | the line and the beam are drawn at the exact rpm; while the limiter look holds, the channels stay at the highest revs of the bounce; the room's light mixes the two nearest baked steps |
| Shift: ceiling, next gear's crescent and digit | `shift_rpm` | on the crossing frame, 0 ms, then steady; off 120 rpm under it |
| Limiter: the red room and the blades | `limiter_held` | on the crossing frame; held for 0.5 s after the last limiter frame, ended by a gear change or a fall of more than 10%, so a bouncing limiter does not flash the room |
| The two blade tips | `limiter_light_on(limiter_style)`, `StrobeClock` | 10 Hz, lit first, both together; reduced flash: 2 Hz breath at 40%; steady when flashing is off |
| Numeral on an upshift | gear | whole on its first frame; the light falls back along the ceiling with the revs, nothing else moves |
| Depth | lateral G | ceiling 2 px and housing 4 px per g against the numeral, critically damped at 12 rad/s |
| Everything | telemetry holds | still |

### Flash in quick upshifts and on the limiter (measured 2026-12-22 on the look-test plates)
Tool: `visual-review flash` on 60 Hz frames, at the panel's 200 nits peak.

| Run | Result | Largest box and area |
|---|---|---|
| Held limiter, 30 frames, final plates | yes | the two blade tips, 324 and 322 px; 10 Hz, 3 frames on, 3 off; worst field 324 of 21,526 px; red flash 153 px. Box of each tip with its glow (difference above 12 of 255): 26 x 41 px, compact 43 x 45 of 46 allowed there |
| Upshifts, 0.5 s per gear, 90 frames, first light mix | no | 23,657 px, 100 px tall against 42 allowed: the head and its beam sweep over a place and leave it again before each shift |
| The same after the two limits below | yes | 560 px, 10 px tall |

A place that the moving head crosses gets brighter and darker again, and then the shift lights it a second time. Two flashes per gear break the limit when gears follow within half a second. So the head stands out from the lit channels by less than 0.10 of relative luminance, and the light in the haze is rolled off below 0.10. The climb is then one flash per gear, however fast the gears come. Both numbers are measured again on the final plates. Nothing in this table has been run on the red room yet.

### Light levels (2026-12-22)
Relative luminance of a lit channel: 0.138 up to 75% of the shift point, 0.180 to 85%, 0.235 to 93%, 0.30 above; the head adds 0.035; the shift 0.97, the limiter 0.23 in red. The first mix had 0.150 at rest and in cruise, and 894 pixels of the ceiling were over the 0.20 of RL18: the light that each channel throws on the fins beside it was as bright as the channel. The lamps' own mirror images on the fins are left out of the steps now (they also made bright patches at the left end), and the fins' own glints stay under 0.035. Rest measures 0.185 at most, cruise 0.201.

These are the levels up to 10:55 UTC. The mix of 11:20 UTC (white room at the shift, red room on the limiter, an amber pointer in every state) has only the mixer's own numbers so far:

| | Rest | Cruise | Build-up | Shift | Limiter | Drift |
|---|---|---|---|---|---|---|
| Brightest pixel of the ceiling's part, linear, before the picture is clipped at 1 | 0.461 (the pointer, limit 0.50) | 0.461 | 0.582 | 1.445 | 0.994 | not noted |
| 95th percentile of the whole picture | 0.170 | 0.172 | 0.232 | 0.670 | 0.265 | 0.178 |

The glance test, the strobe boxes, the flash audit, the static parts, the light sums and the colour-vision views have not been run on it.

### The compact layout
The frozen box is 1200 x 540 local px with corners of 80, shown at 0.438 (GT-R) to 0.674 (Subaru Legacy). It is a layout of its own and not the big dash made smaller: the same hall, rendered again without the ring and the boost rods, the gear at cap 196, the neighbours' digits at cap 43, the speed at cap 87, thousand marks of 4 x 16 px without numerals, brake and power as lines without words, no frame. The hall fades to black over the last 40 px; whether ruling 112 asks for more in this box is a question for the board. The first try kept the scale numerals and small digits, and 12 readings missed the glance test at the GT-R's size; without them none does.

### Housing in the wheel delete
The housing is optional and off by default, as the AMG rule asks. By rulings 113 and 278 the dash has to be complete without it, logo included; no picture shows that yet. This is what it is when it is on.

TJX drives in the cockpit view with no steering wheel, so nothing stands in front of the dash. The real display is a tablet that stands free on the column. v8 draws it so: black glass in a slim polished edge, a lower lip of twill carbon, and the arched plinth in brushed dark titanium that carries it, with a pocket of black glass for the brand. The edge is darker than on the real tablet, for two reasons: the film stills' metal is dark and peaks at one place along an edge, and an evenly bright edge would stand at the static cap all the way round. The hall sits behind the glass. Everything unlit is `#000000`.

### Five-golden inspection for v8
Looked at on one sheet: `LiquidGlass` 02 and 03, `PorscheAnalog` 02, `BoschDdu` 02, `Gt7HoodPro` hood 02, `RetroCyber` 02.
- All five are objects that float on black. None shows a lit space, so the hall is this dash's own picture.
- `LiquidGlass`: figures stand on true black and only rims are lit. The hall keeps black behind the left block, the ring and the speed.
- `PorscheAnalog`: the depth comes from Blender parts at full strength, not from drawn shading.
- `BoschDdu`: a family sibling with a blue wedge under its gear and an even grey frame line. The hall's floor must read as a floor with seams and dots, not as a wedge, and the frame needs a lit side and a dark side.
- `Gt7HoodPro`: dark until needed. The ceiling follows that.
- `RetroCyber`: the frame, the cavity and the light belong to one device.

### Cold review of the draft board (2026-12-22, 11:00 UTC; it runs once for this round)
A fresh reviewer saw nine neutral pictures of the draft with the logo masked, and after that two photos of the real screen. It noticed the gear first, then "the blue-lit room with red light lines curving up at both sides", then the speed. Car or maker: "Don't know". The layout was the same as on both photos, in both orders. All eight gears and speeds were read right. Two rpm zones differ from the key: 7,100 rpm was read as mid (key: high), and the shift frame at 8,500 rpm as high (key: limiter).

"Mixed" below means seen in the half-size pictures of 11:20 UTC; "written" means in the scene for the next pass (`hall9.py`, `house9.py`, `chisel3.py`) and seen at most in a partial preview.

| What the reviewer said | What became of it |
|---|---|
| With everything lit the revs cannot be read; the tick at the true value is tiny | mixed: a pointer on the scale line in every state |
| Shift and limiter differ only in the side lines; the build-up looks more alarming than the limiter | mixed: white room, red room, no red in the build-up |
| The beam is muddy brown over the blue, with a hard edge, and leans away from the rev value | mixed: white, 13 degrees wide, soft. It still leans, because it points at the gear; the pointer marks the value |
| The scale's numerals are among the weakest text; no mark where the red zone starts | mixed: the numeral nearest the head lights up; a red line from the shift point on, with a taller tick |
| A patchy white pattern at the ceiling's left end | mixed: the lamps' mirror images are left out |
| Blue, red, purple, amber and white together look like gaming-PC lighting | mixed: the navy fades as the revs climb |
| Side lines look unlit; the tips look like stuck-on lens flare | mixed: a soft glow under 0.20; a gradient from red to white with a small halo. Contrast and box not measured again |
| BRAKE stays off-white while its bar is long and red; the short amber bar reads as a stray line | mixed: the words follow their bars, on one track in four parts |
| "mph" stands apart from a single 0 | mixed: it follows the digits |
| The N stays cold silver in the amber haze | mixed: better in the white beam; look again on the new plates |
| Black triangles where ceiling and walls should meet; thin upright lines on the walls | written: the ceiling runs out to the walls, the walls are one piece |
| The floor looks like a disco floor | written: perforation of half the pitch |
| The gear looks like stock 3D chrome lettering, with a dotted fringe under its edges | written: a slim satin edge; an even glow for what mirrors the floor |
| Its reflection is a stray grey mark on the floor | set in `st9p.json`, not mixed |
| The lit crescent looks like frosted plastic | contrast mixed, new rim written; the brackets have to become clear glass anyway ([AGENTS.md](AGENTS.md)) |
| Beside psi the live figure is unclear, and the thin bars are decoration | the layout with the word BOOST between two rods is mixed; the thicker rods are written |
| The ring looks broken, heavy and crowded by the side line | written: slimmer, further in, a bright inner line on every block |
| At 0.4 G two separate blocks light up and nothing says why | kept: the real ring is open at the foot, and the shared code shows the force the driver feels. The question whether the dial shows slip instead is open ([TASK.md](TASK.md)) |
| The speed is squeezed between the ledge and the plinth; the carbon is coarse and evenly lit | written in `h9.json` |
| The picture runs right up to the rim, "like a window or a game HUD" | open: ruling 112, "The black border and what it moves" |
| 4th gear shows 118 mph at 5,200 rpm and 109 mph at 8,000 | only the extra pictures of the blind read; the board's own states keep one ratio per gear |

### How the code can draw it, and what it costs (Orchestrator · Hypercar's check (c), 2026-12-22)
Every light in the hall is rendered on its own, so the kit adds the passes up in linear light and tints each one with a palette role. Nothing in a plate carries a state.

| Texture | Size | Pixels |
|---|---|---|
| The dark hall with its frame, the pool, the ceiling's channels, blades, ring, crescents | the 1440 x 560 envelope at 1:1, each part cut to its own box | about 2.2 MP |
| Room light, 12 steps along the ceiling | 720 x 280 each, one atlas | 2.4 MP |
| Room light, the same 12 steps added up from the left (so two draws light any length) | 720 x 280 each, one atlas | 2.4 MP |
| Gear cells: R, N, 1 to 10, each with rest, face and four light directions | 260 x 330 each | 6.2 MP |
| Beam and haze | 512 x 512 and 512 x 256 | 0.4 MP |

Together about 13.6 MP: 54 MB as RGBA8, 14 MB as BC7 (the kit loads BC7 from KTX2), a third more with mips. The smooth dark steps stay RGBA8 if BC7 bands, which makes about 29 MB.
Drawn per frame: the hall (0.8 MP), two pairs of room steps (4 x 0.8 MP, half-size textures), the ceiling (0.15 MP), one gear cell (6 x 0.09 MP), the small parts. That is about 5 MP of textured blending with no blur and no glass shader. v7 drew the four states in 0.224 to 0.299 ms on the test PC. The real number comes from `preview-export` once there is code; the limit stays 0.5 ms, parked and dimmed too.

### Kit & Prebuild Reuse Gate (v8)
- `KPR1`: yes. `assets/clusters/amg_one_f1/prebuild/manifest.json` lists two swatches: `carbon_twill_rim` (used: the carbon sill under the glass, as under the real tablet) and `antiglare_matte_grain` (not used: v8's glass is polished black).
- `KPR2`: yes. `Painter::image` with `ImagePaint.uv` and `tint` for the passes, `BlendMode::Add` for light, `Shape::Polyline` and `Glow` for the scale, the boost rods and the ledge's channel, `Spring` for the depth under G, `StrobeClock` and `Strobe::LIMITER` / `Strobe::breath` for the blade tips (the gear itself does not pulse, RL20), `CarLogo` through the shared logo zone, `Oklch` to lift a colour inside its hue.
- `KPR3`: yes. `common/label.rs` (logo zone, micro labels), `common/speed.rs` (`TabularSpeed`), `common/gball.rs` (`felt_force`), `housing.rs` (the frame is the optional housing), `review.rs` states.
- `KPR4`: yes. `hero::Rig`, `mat::{machined_alu, polished, anodised, carbon, piano_black}`, `geom` outlines and `img` atlas helpers, `hero::sdxl` for the haze plate.
- `KPR5`: three departures. (1) The hero camera has no lens shift, and a one-point room whose vanishing point sits above the frame's middle needs it: the recipe adds `shift_y` to `Frame::persp`. (2) The numerals are cut as chiselled solids from the outline's exact distance field, because Blender's curve bevel breaks at the inner corners of 4, 5 and 7. (3) Light passes in a scene of the dash's own, because `Scene::swing` turns the whole rig and this hall needs each lamp alone.
