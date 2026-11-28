# T50Floodlit: research note

Build #43, catalog row 63, category Hypercar, Target `inspired`, family Classic Analog, view cockpit only. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

**Labels.** **Cited** means the fact was read on the named page on 2026-11-28 (the link is given). **Computed** means it was worked out with `python3` from cited inputs or from stated assumptions, and the inputs and numbers are shown. **Our reading** is a conclusion or idea drawn for this dash, open to the direction check. "Unconfirmed" marks a point no page opened today settles, and says what step 1 must check. The leads file `hypercar-clusters.json` was written from memory and was used only as a list of things to look up; every one of its six T.50 claims is now confirmed by a source below (the 663 PS figure only for the 2020 release, see R12). The earlier `webcheck/T50Floodlit.md` was rechecked page by page and holds.

**No photo was viewed.** No tool in this session can open image bytes, so every statement about how the instrument looks comes from text written by people who saw it, and the face, numerals, needle colour and lamp positions stay unconfirmed. Step 1 looks at photo 1 in section 2 (Top Gear's rev-counter close-up) before the board.

## 1. The real display: parts kept and departures

### 1.1 What the sources establish (T.50, in the game as the 2022 Gordon Murray T.50, brand key DEFAULT)

| # | Feature | Label and source |
|---|---|---|
| R1 | **One large analogue rev counter, front and centre**, ahead of the three-spoke carbon wheel: "a large (120 mm) analogue, flood lit rev counter", "its needle milled from aluminium". | Cited: [GMA press release, 4 Aug 2020](https://www.gordonmurray.com/press/t50-global-reveal); [GMA T.50 page](https://www.gordonmurray.com/automotive/t50) ("A large analogue rev counter dominates the instrumentation") |
| R2 | **It is a real mechanical instrument**: "Of course the rev counter is mechanical" (the designer, interviewed). | Cited: [Top Gear geek-out, 2020](https://www.topgear.com/car-news/british/geek-out-murray-t50s-amazing-details) |
| R3 | **Lit from the side, not described as backlit**: "It's lit from the side and looks stunning at night." No source gives the number of lamps, where they sit, their colour or whether the face is also backlit. | Cited: [Top Gear interior review, 2023](https://www.topgear.com/car-reviews/gordon-murray-automotive/t50/interior); lamp count and place unconfirmed |
| R4 | **One orange warning light set inside the dial**, for oil temperature. While it is lit the rev limit is lowered; Sport is only offered once it goes out. | Cited: Top Gear interior review; [evo 2025 review](https://evo.co.uk/gma/t50/207787/gordon-murray-automotive-t50-2025-review-the-ultimate-analogue-hypercar) ("the little orange light on the central rev-counter"); [autozine](https://www.autozine.org/Archive/GMA/new/T50.html) (from cold the car waits for oil temperature "before allowing you to access the upper rev range") |
| R5 | **A boldly numbered scale.** The forward view is "interrupted chiefly by the ludicrously-numbered rev counter". The end numeral and the red zone are not given in any text. | Cited: Top Gear geek-out. Our reading: large numerals running into the teens of thousands; step 1 counts them in photo 1 |
| R6 | **Driver-centred, exactly symmetric view**: "the view forward clean, perfectly symmetrical"; central seat, a passenger each side, slightly behind. | Cited: Top Gear geek-out; GMA T.50 page ("removing asymmetry") |
| R7 | **Two plain screens either side of the dial.** Left: car, engine and aero information (fan speed, tyre temperature, the static and underbody pressure of the fan and diffuser system); right: sat nav, media, infotainment. "White graphics on a plain black background"; "no fancy dancing graphics". Air vents are hidden under the screen hoods. | Cited: GMA press release; Top Gear geek-out; Top Gear interior review ("white on black: crisp and legible") |
| R8 | **The stability-control warning flashes on the left screen** as the car nears the limit of grip. | Cited: [Hagerty, T.50 meets F1, 2024](https://www.hagerty.com/media/driving/exclusive-gma-t-50-finally-meets-its-ancestor-the-mclaren-f1/) |
| R9 | **No touchscreens, no stalks.** Three aerospace-grade aluminium rotary switches each side of the wheel (right: heating, ventilation, air conditioning; left: wipers and lights, and the top-left aero dial marked with a fan graphic); indicators are thumb buttons on the wheel's horizontal spokes; clickwheels drive the screens. The aim was the feel of a high-end camera. | Cited: GMA press release; Top Gear interior review; Top Gear geek-out |
| R10 | **Lineage**: "the central analogue rev counter is a pared-back tribute to the one in the McLaren F1". | Cited: [CarExpert, 2020](https://carexpert.com.au/car-news/gma-t-50-mclaren-f1s-spiritual-successor-revealed-in-full) |
| R11 | **Camera mirrors**: rear-view displays near the A-pillars replace the mirrors; a third camera in the fan spindle for reversing. | Cited: GMA press release; autozine |
| R12 | **Engine facts the scale needs**: Cosworth GMA 3.9 l V12, 12,100 rpm redline. Power and torque differ by date: 663 PS at 11,500 rpm and 467 Nm at 9,000 rpm (2020 release as reprinted by Motor1); 670 PS (the same release as GMA now hosts it); 650 PS at 11,500 rpm and 479 Nm at 8,000 rpm (GMA spec table today). Revs build at 28,400 rpm/s (2020 release) or 50,000 rpm/s (evo 2025); idle to redline in 0.3 s (Top Gear geek-out). | Cited: [Motor1 reprint](https://www.motor1.com/news/437374/gordon-murray-automotive-t50-debut/); GMA pages; evo; Top Gear geek-out |
| R13 | **Engine maps**: GT, limited to 9,500 rpm and 600 PS, and Power, the full 12,100 rpm (2020 release); the 2023 to 2025 road tests describe GT (default) and Sport throttle maps, Sport only once the oil light is out; rev-matching is selectable in a menu. | Cited: Motor1 reprint; Top Gear geek-out ("one that limits you to 9,500rpm"); evo; Hagerty |
| R14 | **Six-speed Xtrac H-pattern manual**; revs fall so fast that "they're back at idle by the time the gearlever passes through the centre of its open gate". | Cited: Motor1 reprint; [Top Gear driving review, 2023](https://www.topgear.com/car-reviews/gordon-murray-automotive/t50/driving) |
| R15 | **How the needle is used**: "the needle flicks around the dial"; most quick road driving at 6,000 to 9,000 rpm; beyond 10,000 rpm only "a couple of times each day". | Cited: Top Gear driving review |

### 1.2 The T.33 (not in the game; same grammar)
The T.33 has "a flood-lit, 120mm diameter rev counter" at centre stage ([Top Gear first look, 2022](https://www.topgear.com/car-news/first-look/gordon-murray-automotive-reveals-607bhp-v12-engined-t33)), "slap bang in front of the driver and flanked by a brace of information screens" ([Goodwood, 2022](https://www.goodwood.com/grr/road/news/gordon-murray-reveals-t.33-supercar)), with milled aluminium rotary controls and no touchscreen ([Hagerty T.33, 2022](https://www.hagerty.com/media/news/t-33-gordon-murray-introduces-diet-t-50-hypercar/)). Its V12 redlines at 11,100 rpm (Goodwood; Hagerty). **Our reading:** the floodlit 120 mm dial between two plain screens is GMA's house instrument across both cars, so the dash reads as "GMA" for any car and needs no T.50-only detail. Only the T.50 is in `assets/car_brands/car_brands.json`.

### 1.3 Parts kept, measured, and departures
- **Kept:** one central round rev counter (R1); a face seen only by side light (R3), so the face is black where no light falls; a long machined aluminium needle (R1); exact mirror symmetry (R6); two equal plain panes either side, white on black, under hoods, with no animated graphics (R7); a single orange lamp inside the dial (R4); a bold, generous numeral scale (R5).
- **Measured, Computed:** the real dial is Ø120 mm; the brief's Ø480 px makes 4 px per mm, so a needle floating 2 mm above the face is 8 px and a lamp 20 mm up is 80 px (used in section 4).
- **Departures (Our reading, each in section 9):** a 10-lamp shift strip (the real car has none that any source mentions); the panes' contents (the game sends no navigation or media); the orange lamp's meaning (no oil temperature in the 88 fields); the scale follows the driven car, not 12,100 rpm.

### 1.4 Realistic hardware, and what step 1 must read off photo 1
TJS asked for realistic hardware that the user can recolour ("you can change for example needle color etc"). Unconfirmed, to be read from photo 1 and photos 2 to 9 at full size: the face colour and finish (the brief's "matt black centre" and "satin chapter ring" are its own); numeral style, size and the closest font; tick pattern and red zone; needle colour, shape, counterweight and hub cap; bezel finish and whether there is a glass; the lamps (count, hood shape, position, colour temperature) and whether the light shows a hot spot and falloff. A floodlit dial is lit by reflection, so its look is set by the lamp geometry and the face's matt finish, not by an emission colour (section 4 computes the falloff).

**Better target?** None found. The T.50 is the only GMA car in the game and the T.33 confirms the same instrument, so the T.50 stays the target.

## 2. Reference photos

None was viewed (see the note above). Content is from the page's alt text.

| # | What it shows (alt text) | Direct image URL | Source page |
|---|---|---|---|
| 1 | "speedometer": the rev-counter close-up (the article's only instrument photo) | https://www.topgear.com/sites/default/files/2023/11/13-Gordon-Murray-Automotive-T.50.jpg | Top Gear interior review |
| 2 | "interior": cabin | https://www.topgear.com/sites/default/files/2023/11/10-Gordon-Murray-Automotive-T.50.jpg | same |
| 3 | "wheel": steering wheel, thumb buttons | https://www.topgear.com/sites/default/files/2023/11/7-Gordon-Murray-Automotive-T.50.jpg | same |
| 4 | "buttons": likely the aluminium rotary switches | https://www.topgear.com/sites/default/files/2023/11/12-Gordon-Murray-Automotive-T.50.jpg | same |
| 5 | "seats": three-seat layout | https://www.topgear.com/sites/default/files/2023/11/11-Gordon-Murray-Automotive-T.50.jpg | same |
| 6 | "interior" | https://images.evo.co.uk/evo/2025/04%20April/GMA_T50_driven_evo_09_ziinfc.jpg | [evo 2025 gallery](https://www.evo.co.uk/gma/t50/207788/gma-t50-review-pictures) |
| 7 | "interior" | https://images.evo.co.uk/evo/2025/04%20April/GMA_T50_driven_evo_14_s6mkdq.jpg | same |
| 8 | "interior" | https://images.evo.co.uk/evo/2025/04%20April/GMA_T50_driven_evo_15_sjactk.jpg | same |
| 9 | "details" | https://images.evo.co.uk/evo/2025/04%20April/GMA_T50_driven_evo_18_mudbaj.jpg | same |
| 10 | GMA press hero image for the 2020 reveal (content unknown) | https://cdn.sanity.io/images/hmnrtxod/production/ebc34609264282423eaef582de29af10627c5b14-2400x1600.jpg | GMA press release |
| 11 | 38-photo gallery including the cabin and the "stunning central tachometer" | page only | Hagerty T.50 meets F1 |
| 12 | T.33 gallery (GMA press photos), central rev counter and screens | page only | Hagerty T.33 |
| 13 | General-aviation panel photo beside the text on post and flood lighting (the floodlit-instrument benchmark) | page only | [AOPA, panel lighting, 2018](https://aopa.org/news-and-media/all-news/2018/september/11/aircraft-maintenance-aircraft-cockpit-lighting) |

Video to find at step 1: an owner or press night drive showing the lit dial, and a start-up showing whether the needle sweeps. Drive `references` folder: https://drive.google.com/drive/folders/1U_fs0q1KfLRDz6GbkeK8kMc7nnVoRnz- (holds `SOURCES.md`; no image bytes saved, the PC fetches them).

## 3. How the real thing behaves, with motion notes

| State | What the sources say | Label |
|---|---|---|
| Start-up | Press the key; one press of the start button under the red cover "brings the screens to life", which "cycle through for a few seconds"; a second press runs the 48 V starter-generator, and the V12 fires about 3.5 s later and settles instantly to idle. No needle sweep or lamp sequence is reported. | Cited: Hagerty T.50 meets F1; Top Gear driving review |
| Cold engine | The orange oil light is on; upper revs and Sport are withheld until it goes out. | Cited: Top Gear interior; evo; autozine |
| Idle, cruise | The needle holds; screens show static white-on-black pages. 6,000 to 9,000 rpm is the usual quick-road band. | Cited: Top Gear driving; Our reading |
| Pull to the limiter | Revs build at 28,400 to 50,000 rpm/s, so the needle "flicks around the dial". No shift lights are reported. | Cited (R12, R15); shift lights unconfirmed |
| Gear change | H-pattern manual; on a lazy upshift the revs fall to idle before the lever crosses the gate, so the needle drops hard. Rev-matching blips downshifts when selected. | Cited: Top Gear driving; evo; Hagerty |
| Braking | The fan's Braking mode stabilises the car; nothing on the dial is reported. | Cited: GMA release; Our reading |
| Lateral G, drift | The ESC lamp flashes on the left screen as intervention begins; ESC can be switched off. | Cited: Hagerty; GMA release |
| Reverse, neutral | A fan-spindle camera gives the reverse view; how R and N are shown is unreported. | Cited camera; rest unconfirmed |
| Night | The side-lit dial "looks stunning at night". | Cited: Top Gear interior |
| Shut-down | Not reported. | Unconfirmed |

**Motion notes, Computed.** On the brief's 0 to 13 scale over the family's 270° sweep (20.77° per 1,000 rpm), the real car's rev rates are 590°/s (28,400 rpm/s), 768°/s (idle to redline in 0.3 s, 37,000 rpm/s) and 1,038°/s (50,000 rpm/s): far past the family's 180°/s afterimage threshold, so the needle afterimage shows on every blip. The kit's `needle` spring (T 0.07 s, ζ 0.75, ω = 2π/T, `crates/fh6-kit/src/anim.rs`) lags a ramp by 2ζ/ω = 0.0167 s without feed-forward: 9.9° at 590°/s and 17.3° at 1,038°/s, so feed-forward from `rpm_rate` is required. The lamps never move; only the needle, its two shadows, the cap numeral, the strip and the pane values move.

## 4. The maths

Row in "Real geometry and maths": the shadow of a needle under a point lamp. **Checked, Computed: the row is correct.** For a lamp at height H above the face whose foot is L, the ray through a point P at height h meets the face at parameter t = H/(H − h), so P' = L + (P − L)·H/(H − h); h = 0 gives P' = P, and the offset from L grows by H/(H − h). No catalog correction.

Assumptions for the numbers (Our reading, the board may change them): dial R 240 px, lamps on the rim at ±35° from 12 o'clock (radius 240), lamp height H = 80 px (20 mm), needle height h = 8 px (2 mm), tip radius 210 px, lamp aperture W = 24 px.

- **Shadow offset, Computed:** |P' − P| = |P − L|·h/(H − h) = 0.111·|P − L|. Tip-shadow offsets (left lamp, right lamp) by rpm on the 0 to 13 scale: 0 rpm 38.4 and 49.8 px; 3,000 rpm 16.5 and 40.4; 4,815 rpm 3.3 and 28.8 (the needle points at the left lamp); 6,500 rpm 15.4 and 15.4 (12 o'clock); 8,185 rpm 28.8 and 3.3; 11,737 rpm 47.5 and 30.1. When the needle points at a lamp its shadow lies on the needle's own line, shifted toward the hub, and hides under it: the brief's "fold".
- **Where the lamps fall on the scale, Computed:** 12 o'clock is 6,500 rpm; the lamps at ±35° sit at 4,815 and 8,185 rpm. On the T.50 the needle passes between the lamps across the 6,000 to 9,000 band the road testers use most (R15). On other cars the band follows their own scale.
- **Shadow leaves the ring, Computed:** at 0 rpm the right lamp's tip shadow lands at radius 259.6 px, outside a 240 px dial. Clip the shadow to the chapter ring, as the brief says.
- **Penumbra, Cited formula, Computed value:** for parallel planes the penumbra width is w = (d_receiver − d_blocker)·w_light/d_blocker ([Fernando, NVIDIA, PCSS](https://developer.download.nvidia.com/shaderlibrary/docs/shadow_PCSS.pdf)). Here d_receiver = H, d_blocker = H − h, so w = h·W/(H − h) = 2.67 px. A physically sized lamp gives a crisp shadow; the brief's "soft-edged" needs W of about 60 px (w = 6.7 px) or a larger h.
- **Lamp falloff, Computed:** a point lamp lights the face as E ∝ cos θ/d² = H/(H² + ρ²)^(3/2). With both lamps, relative to a numeral at 12 o'clock (r 200): 3 o'clock 0.218, centre 0.250, 0 rpm at 7:30 0.071, 6 o'clock 0.052. Raising the lamps evens this out but shortens the shadows: H 160 px gives 0.104 at 6 o'clock and a 23.6 px longest tip shadow; H 240 px gives 0.187 and 15.5 px (against 0.052 and 49.8 px at H 80). This is the central trade of the dash; the contrast gate with the lamps at their dimmest is measured at the bottom numerals.
- **End numeral:** next whole thousand above `max_rpm`; 12,100 gives 13 (the brief's rule, not the real car's, R5).
- **Shift-colour window:** with the fallback shift rpm limiter × 0.97 = 11,737 and idle 1,000 (assumed), "the last tenth of the revs" is 10,663 to 11,737 rpm if measured over idle to shift, or 10,563 if 0.9 × shift. Step 1 picks one and the test asserts it.
- **Torque fallback, Computed:** τ = P·60/(2π n). 663 PS (487.6 kW) at 11,500 rpm gives 404.9 Nm; 650 PS gives 397.0 Nm; 467 Nm at 9,000 rpm is 440.1 kW (598.4 PS); 479 Nm at 8,000 rpm is 401.3 kW (545.6 PS). Tests should assert the formula, not a quoted torque.

Unit tests to assert: h = 0 leaves P unchanged; offset ratio H/(H − h) = 1.111 for H 80, h 8; needle aimed at a lamp gives a shadow collinear with it and nearer the hub; penumbra 2.67 px for the inputs above; falloff ratio 0.052 at 6 o'clock; end numeral 13 for 12,100 rpm; lamps at 4,815 and 8,185 rpm on a 0 to 13, 270° scale.

## 5. Telemetry mapping

Keys are the Inputs table of `docs/TELEMETRY_USAGE_MATRIX.md`. "Verified" = long-verified against the golden packets; "Decoded" = decoded, offset confirmed at check C.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Needle and its two shadows | `rpm`, `idle_rpm`, `max_rpm` (Signals `rpm_rate`) | Verified | 270° scale, end numeral per car; `needle` spring with feed-forward; shadows from section 4 every frame |
| Scale numerals and red zone | `max_rpm`, car profile `shift_rpm` | Verified | red from shift rpm (fallback limiter × 0.97) |
| Lamp colour (white to `shift`) | `rpm`, `shift_rpm` | Verified | steady ramp over the last tenth before shift (section 4) |
| Shift strip and limiter strobe | `rpm` + thresholds | Verified | outside-in, 10 Hz at 50% duty at the limiter |
| Gear on the cap | `gear` | Verified | R in `warning`, N at 72% ink, 10+ as two digits |
| Speed digits | `speed` | Verified | tabular, user units |
| Power with peak hold (pane) | `power` | Verified | `signals.power_unit`; peak of the pull held until the next throttle rise |
| G-ball (pane) | `g_lat`, `g_long` | Verified | `gBall` spring |
| Pedal bars on the panes' inner edges | `throttle`, `brake` | Verified | 0 to 1 |
| Tyre page (left pane, section below) | `tyre_temp` | Decoded | four corners in °C or °F, white on black |
| Ride-height drop (left pane) | `suspension_m` | Decoded | front and rear axle mean compression from the value at rest; fallback none (hide) |
| Orange lamp in the dial (section below) | `tyre_temp` or `tyre_slip_ratio` | Decoded | steady on below a temperature, or while slip exceeds a threshold |
| Torque figure (optional) | `torque` | Decoded | fallback P·60/(2π n) |

**What the game cannot send, and its replacement** (one recommended in each):
1. **Oil temperature (the orange lamp, R4).** Not in the 88 fields. **Bold idea (recommended): the same single orange lamp reads "tyres not up to temperature"** from `tyre_temp` (decoded): lit until the mean tyre temperature passes a threshold step 1 sets, then out for the drive, as the real lamp goes out once the oil is warm. It keeps the real lamp's place, colour and warm-up meaning. Second: **a grip lamp** lit steadily while driven-wheel `tyre_slip_ratio` exceeds a threshold, standing in for the ESC lamp the car flashes on its left screen (R8), steady here because only the strip may flash.
2. **Fan speed and underbody pressure (left screen).** Not sent. **Recommended: an "aero platform" line from `suspension_m`**: how far each axle is pulled down below its rest height, which at speed is mostly downforce, labelled MODEL where it is called downforce and shown as measured millimetres otherwise. Second: a MODEL downforce bar proportional to speed squared, labelled MODEL.
3. **Sat nav, media and infotainment (right screen).** Not sent. **Recommended: the brief's power pane with the pull's peak held**, white on black, plus the G-ball below it, so the right pane is live data in the car's plain style. Second: a lap page from `race_progress` (current, last and best lap, position; decoded) in races, falling back to power in free roam.
4. **The GT, Power and Sport maps, the six aero modes and rev-matching.** Not sent. **Recommended: show none of them.** Second: one MODEL word on the left pane, BRAKING while brake is high above a speed, because the real car's fan does that automatically; labelled MODEL.
5. **Camera mirrors and the reversing camera.** Outside the binnacle and not sent: dropped. **Replacement: in reverse the right pane shows a plain reversing page**, R large and a rearward speed figure from `velocity` (verified).
6. **The rotary switches, aero dial and wheel buttons.** Controls, not data: drawn only as static edge hardware if the board wants them (section 8).

## 6. Edge cases
- **Max rpm 0 or tiny:** needle at rest, scale 0 to 8 by default, strip and lamp ramp off until `max_rpm` > 1,500; shadows still computed. **Idle near max:** shift rpm at least idle + 10% of the range.
- **High-revving engines (12,000+):** the end numeral goes to 13 or more with whole-thousand numerals; past 16 use even thousands so numerals keep their size. **Diesels (4,500):** 0 to 5 with half-thousand ticks.
- **EVs:** no idle, one gear; the needle follows motor rpm on its own scale; the gear cap shows the single gear and does not change; the orange tyre lamp still works.
- **Reverse:** R in `warning` on the cap; reversing page (section 5). **Neutral:** N at 72% ink. **Gear above 10:** two digits on the cap.
- **Units:** km/h or mph, hp or kW from `AppConfig`; tyre temperature in the user's unit.
- **Limiter bounce (about 50 rpm a frame):** the needle rides its spring; strip thresholds and the lamp-colour ramp take 150 rpm hysteresis so the lamps never visibly pulse; no rpm digits.
- **Crashes, huge G, airborne:** clamp the G-ball and any light swing; suspension at full droop when airborne hides the ride-height line rather than reading a false lift.
- **Stale or paused stream:** the app hides the dash.
- **Palette extremes, random palettes:** the lamp's white end and the `shift` end both come from palette roles; a lamp colour too dark to light the numerals is clamped to a minimum luminance; red stays for the red zone.
- **Font swap:** gear, speed and pane digits follow the user's font; ring numerals use the `dial` role on MSDF.
- **Reduced-flash mode:** the strip breathes at 2 Hz; the lamps' colour ramp is steady in every mode.
- **Colour-only cues, colour vision:** the shift cue is carried by strip length and needle position, never by the lamp colour alone; the orange lamp is also a shape (a lit lens) that is either on or off.
- **Cockpit only;** no hood variant.

## 7. Signature moments

**Limiter (only the shift strip strobes, 10 Hz at 50% duty; 2 Hz breath in gentle mode).**
- A (recommended): **the strip lives in the brow of the binnacle hood, between the two lamp hoods**, its lamps set in a machined rail; at the limiter only it strobes, while the two flood lamps hold a steady `shift` colour and the dial, ring and needle stay lit by that steady light. The real car has no shift lights (R3, R5), so the strip is the house addition, placed where hardware already is.
- B: the brief's straight 760 × 28 strip of 10 lamps above the dial, as a separate floating part.

**Gear change.**
- A (recommended): **the needle drop is the event.** The real engine is back at idle before the lever crosses the gate (R14), so on an upshift the needle falls hard, the afterimage shows, and both shadows swing wide as the needle moves away from the lamps; the new numeral settles on the cap from 1.12 to 1.0 on the fast spring, and nothing else moves.
- B: **the cap clicks one detent**, like the T.50's aluminium rotary switches (R9): the lamps' highlight on the spun cap jumps by one detent angle on each gear edge, then the numeral changes. Light only, no flash.

## 8. What it needs from the 4K library

Kit `t50_floodlit` (PR #18 branch `origin/claude/project-thread-ib67x9`, `tools/asset-forge/src/prebuild/kits.rs`; `assets/clusters/t50_floodlit/prebuild/manifest.json`):
- Swatch `spun_aluminium_chapter` (Blender disc, 4096²): the chapter ring's circular grain.
- Swatch `carbon_twill_pane_frame` (Blender tile, 4096²): the pane frames.
- Sprite `dial_ring_480` (496 px, rest and two G-swing keys): the thin polished bezel over a spun chapter blank, no numerals.
- Sprite `centre_cap_200` (212 px, three keys): the spun cap over the hub; also the surface for gear-change idea B.
- Computed `leather_binnacle_black` (4096²): the binnacle surround.

Shared parts it can reuse: `jewel_lamp_28_off` and `jewel_lamp_28_on` (HakosukaS20, 28 px lenses on a 740 × 28 strip) for the 10 strip lamps; `polished_steel_matcap` (PaganiHorologerie) for the bezel and cap chamfers; `brushed_steel_linear` (BugattiTourbillon) as a base for a machined needle.

The kit's sprites are lit by the hero rig's key light at −135° with ±25° swing keys, not by the two lamps, so they do not yet show the floodlit look.

LIBRARY GAP: the dial lit by each flood lamp alone: `dial_ring_480` and `centre_cap_200` (and a matt black face disc Ø480) rendered once with a point lamp at the left hood (rim −35°, 20 mm up at 4 px/mm) and once at the right (+35°), no other light, 1:1 at 496 px, linear HDR so the app can mix brightness and colour per lamp; Blender (asset-forge prebuild sprite with a custom light rig).
LIBRARY GAP: the hooded flood lamp: a small machined aluminium hood with a lens, about 40 × 28 px at 1:1, mirrored pair, lens off and lens lit, rest and two G-swing keys; Blender.
LIBRARY GAP: the milled aluminium needle: about 220 × 14 px at 1:1 (family needle 92% of radius, base 14 px), tip, tail and machined facets, three G keys, plus its silhouette mask for the shadow pass; Blender.
LIBRARY GAP: the orange warning lens set in the dial: about 18 px, off and lit; Blender.
LIBRARY GAP: a bespoke ComfyUI texture: the kit has none, and the asset rules need one (CLUSTER_PROMPT asset rules). Candidate: seamless black alcantara or suede for the hood underside the lamps sit in, 4096²; ComfyUI SDXL.
LIBRARY GAP (optional): the aerospace aluminium rotary switch, about 90 px, knurled skirt and pointer, three keys, for edge hardware (R9); Blender.

## 9. Departures and open questions for the board
1. **Shift strip.** The real car shows no shift lights; the house rule needs one. Recommended: in the hood brow (section 7 A).
2. **Pane contents.** Real: car and aero page left, infotainment right. Recommended: left pane = tyre temperatures and the ride-height line, right pane = power with peak hold and the G-ball (section 5). The brief had power left and G-ball right.
3. **The orange lamp.** Keep it, reading cold tyres (section 5, item 1); its real meaning, oil temperature, is not sent.
4. **Lamp height.** Low lamps give long shadows and a dark lower dial; high lamps the reverse (section 4). Pick H on the board against the contrast gate at 6 o'clock.
5. **Soft shadows.** The physical penumbra is 2.7 px; "soft-edged" needs a wide lamp aperture or a larger needle height.
6. **Face, numerals, needle colour.** Not established; read them from photo 1 and follow the real car where it is legible on the OLED.
7. **The 0 to 13 scale.** The brief's rule, not the car's; the car's end numeral is unconfirmed (R5).
8. **Where gear and speed appear.** No source says how the real car shows them; the cap and the foot of the dial are this dash's choice.
9. **Distinct from siblings.** `BugattiTourbillon`: three dials, skeleton bridges, jewels, concentric hands. `PaganiHorologerie`: two bright-metal dials in a crescent, a date window, portholes. `PorscheAnalog`, `HakosukaS20`: tube dials. This dash: one dial, no backlight, two visible lamps with computed shadows, exact mirror symmetry, two plain white-on-black panes, black where no light falls.

**Customisable without losing the realism** (TJS, 10:55: "you can change for example needle color etc"):

| Part | Maps to | Default (real car where known) |
|---|---|---|
| Needle finish or colour | palette `primary` (needle) or `config.extra` "needle": bare aluminium, painted | bare milled aluminium (R1) |
| Flood lamp colour and brightness | palette `secondary` (lamp white end) and `AppConfig` brightness; the `shift` end stays a role | warm white, unconfirmed |
| Face finish | `config.extra` "face": matt black, satin grey | matt black (brief; unconfirmed) |
| Chapter ring finish | `config.extra` "ring": spun aluminium, black anodised | spun aluminium (kit) |
| Numeral colour and font | palette `ink` and font role `dial` | unconfirmed; white |
| Lamp height (shadow length) | `config.extra` "lampHeight": low, medium, high | set on the board (item 4) |
| Orange lamp meaning | `config.extra` "warnLamp": cold tyres, wheelspin, off | cold tyres |
| Pane pages | `config.extra` "panes": car / power, lap / power | car / power |
| Units | `AppConfig` speed, power and temperature units | user setting |

## 10. Sources

**Gordon Murray Automotive**
- https://www.gordonmurray.com/press/t50-global-reveal (press release, 4 Aug 2020)
- https://www.gordonmurray.com/automotive/t50 (T.50 page and spec table)

**Reviews and press, T.50**
- https://www.motor1.com/news/437374/gordon-murray-automotive-t50-debut/ (C. Bruce, 2020, with the release reprinted)
- https://www.topgear.com/car-news/british/geek-out-murray-t50s-amazing-details (O. Marriage, 2020)
- https://www.topgear.com/car-reviews/gordon-murray-automotive/t50/interior (O. Marriage, 2023)
- https://www.topgear.com/car-reviews/gordon-murray-automotive/t50/driving (O. Marriage, 2023)
- https://evo.co.uk/gma/t50/207787/gordon-murray-automotive-t50-2025-review-the-ultimate-analogue-hypercar (H. Catchpole, 2025)
- https://www.evo.co.uk/gma/t50/207788/gma-t50-review-pictures (gallery)
- https://www.hagerty.com/media/driving/exclusive-gma-t-50-finally-meets-its-ancestor-the-mclaren-f1/ (H. Catchpole, 2024)
- https://carexpert.com.au/car-news/gma-t-50-mclaren-f1s-spiritual-successor-revealed-in-full (S. Collie, 2020)
- https://www.autozine.org/Archive/GMA/new/T50.html (2026)

**T.33**
- https://www.topgear.com/car-news/first-look/gordon-murray-automotive-reveals-607bhp-v12-engined-t33 (J. Barlow, 2022)
- https://www.goodwood.com/grr/road/news/gordon-murray-reveals-t.33-supercar (H. Biggs, 2022)
- https://www.hagerty.com/media/news/t-33-gordon-murray-introduces-diet-t-50-hypercar/ (G. Green, 2022)

**Floodlighting and shadow maths**
- https://aopa.org/news-and-media/all-news/2018/september/11/aircraft-maintenance-aircraft-cockpit-lighting (J. Simon, 2018: face, post, flood and back lighting; flood lights in the glare shield directed down across the panel)
- https://developer.download.nvidia.com/shaderlibrary/docs/shadow_PCSS.pdf (R. Fernando, NVIDIA: penumbra width estimate)

**Repo**: `program/phases/07-cluster-factory/CATALOG.md` (brief, category, flash rules, maths row); `crates/fh6-clusters/src/clusters/t50_floodlit/spec.md`; `docs/design/families/classic-analog.md`; `docs/TELEMETRY_USAGE_MATRIX.md`; `crates/fh6-kit/src/anim.rs` and `src/cluster.rs`; sibling notes in `bugatti_tourbillon/` and `pagani_horologerie/`; PR #18 branch `origin/claude/project-thread-ib67x9` (`PREBUILD.md`, `kits.rs`, the kit manifest); `assets/car_brands/car_brands.json`; `/mnt/project-files/dash-research/webcheck/T50Floodlit.md` and `hypercar-clusters.json` (leads).
