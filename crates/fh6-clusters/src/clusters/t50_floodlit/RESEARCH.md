# T50Floodlit: research note

> **Read "Board v5 and its departures" (2026-12-22) first: it is the current design.** Before it, "Step 1 completed ahead" replaces the older text in sections 1 to 9 ("No photo was viewed", the matt black face, two visible hooded lamps, the Ø200 cap, 300 × 220 panes): the real face is a gunmetal sunburst lit from hidden rim lamps, the scale runs 0 to 13 from about 4:40 clockwise with its gap at 3 o'clock, and the panes are about as wide as the pod. The board's choices are in "Board v2 and its departures" at the end.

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
- **Font swap:** every numeral follows the user's font: gear, speed, pane digits and (changed 2026-12-22, checklist lines 17 and 29) the scale's figures, each no wider than the car's own. The printed words keep the car's lettering.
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

## Step 1 completed ahead (orch-hypercar, 2026-12-01)

Done ahead of the dash's own thread. Every photo below was viewed at full size with 1:1 crops of the dial and the panes. Labels as above: **Cited (file)** means read off the named photo; **Our reading** is a conclusion open to the direction check. Angles were measured on the crops from the hub to each numeral's centre; the photos are taken slightly off-axis, so they carry a few degrees of perspective error.

### Photos viewed
All in `D:\FH6\dashes\t50_floodlit\references\` (copied from the Drive `references` folder, plus the five Top Gear rows that failed on 2026-11-28 and now fetched; hashes in `FETCHED.md` there). Crops in `references\crops\`.
- `ref_01_topgear_revcounter.jpg`: the key photo. The dial at night, lit, oil lamp on. Crop `crops\ref_01_dial_night_crop.png`.
- `ref_02_topgear_interior.jpg`: cabin from the door; the pod, both knob clusters, the camera-mirror screens.
- `ref_03_topgear_wheel.jpg`: the front road wheel and the side badge (not the steering wheel; no instrument content).
- `ref_04_topgear_buttons.jpg`: the console start button and three screen buttons (back, home, voice).
- `ref_05_topgear_seats.jpg`: three-seat layout.
- `ref_06_interior_ref.jpg`, `ref_07_interior_ref.jpg`: cabin from the door; pod profile and the deep tube housing.
- `ref_08_interior_ref.jpg`: the driver's view in daylight, dial and both screens straight on. Crops `crops\ref_08_dial_day_crop.png`, `crops\ref_08_panes_day_crop.png`.
- `ref_09_details_ref.jpg`: the left knob cluster and the left screen close up.
- `ref_10_gma_2020_reveal_hero.jpg`: a green XP-series track car at night; no instrument content.
- Web search found no further night or instrument close-up beyond `ref_01`.

### Answers to the open questions
1. **End numeral and scale.** Cited (`ref_01`, `ref_08`): numerals 0 to 13, every thousand, with `RPM x1000` under the hub. The scale is **not** the family's symmetric 270°. Zero sits at about 4:40 o'clock, the scale runs clockwise through 6, 9 and 12 o'clock, and 13 sits at about 1:45 o'clock. Measured sweep 271° (`ref_01`) and 276° (`ref_08`): read it as 270°. The gap in the scale is on the right, centred near 3 o'clock, not at the foot. 12 o'clock reads about 10,500 rpm; 6 o'clock about 2,300; 9 o'clock about 6,200. The track runs a little past 13.
2. **Red zone.** Cited (`ref_01`, `ref_08`): no red sector is painted. `ref_01` does show a raised land behind the rail from 11,500 to 12,500 rpm, with chamfered ends, in the wall's own metal (found 2026-12-22): the car marks its power band in relief, not in colour. The outer track carries fine dense graduations near 0 to 1.5 and from about 11.5 to past 13, in the same grey as the other ticks. Our reading: the dash may keep a red sector (house rule), drawn as thin red paint on that fine band, never as a wide arc.
3. **Face colour and finish.** Cited (`ref_08`): a dark gunmetal face with a strong radial sunburst (rays out from the hub), not matt black. Cited (`ref_01`): at night only the light makes it read; the rays catch the light as blue-white streaks and the face is dark between them. **Correction:** the brief's "matt black centre" and "satin chapter ring" are not the car. There is no separate chapter ring; numerals and ticks sit on the one sunburst face.
4. **Numerals and type.** Cited (`ref_01`, `ref_08`): white, upright (never rotated), small (cap about 4% of the face diameter), set at about 0.85 R, inside a ring of raised block ticks at about 0.92 to 1.0 R. The face is squared with rounded corners (Eurostile lineage): the 4 has an open top, the 0 is a rounded rectangle. Our reading: closest shipped OFL faces are Michroma (wide) and Oxanium; test both at cap 22 to 26 on the board. The screens' type is a light geometric sans (`TYRE STATUS`, `19.0°`): Jost, already in the Hypercar type set.
5. **Needle.** Cited (`ref_01`, `ref_08`): one long, thin, straight, tapered needle, bare silver-white, with a **small red tip**; no visible tail or counterweight; its tip ends at 0.87 R, short of the raised blocks (measured on `ref_08`, 2026-12-22; the 0.95 R that stood here was wrong). Hub: a small round cap, about 8% of the face diameter, silver in daylight and a dark cap with a bright rim at night. **Correction:** the brief's Ø200 cap (42% of Ø480) is far larger than the car's hub.
6. **Lamps.** Cited (`ref_01`): no lamp is visible; the face is lit from its rim and the inner wall of the tube housing glows on the right. Light colour reads cool white to blue. Not settled: the number of lamps and their places; no photo shows them. Our reading: the lamps are hidden in the tube wall under the bezel lip. **Correction:** the brief's two visible hooded lamps on the rim are this dash's invention, not the car's; keep them only if the board needs them to explain the shadows.
7. **Needle shadows.** Cited (`ref_01`): no distinct needle shadow is visible at this resolution. The computed two-shadow signature stays this dash's own idea (section 4 still holds as maths).
8. **Oil lamp.** Cited (`ref_01`, `ref_08`): a small round lens at 12 o'clock about 0.27 R above the hub, with `OIL TEMP` engraved under it. Lit, its core is red-orange with an orange halo; off, a dark lens. R4 confirmed in place and look.
9. **Emblem.** Cited (`ref_01`, `ref_08`): a small white heraldic figure on the face at 3 o'clock, inside the scale's gap: a mermaid with a mirror and a comb, as on the [Murray clan crest](https://www.scotlandshop.com/tartan-finder/murray). Our reading: this is where the dash's logo zone goes (the car's brand dial logo or the driver's name, per the OSD and logo-zone rule).
10. **Shift lights.** Cited (`ref_01`, `ref_02`, `ref_08`): none on the pod, the hood or the screens. The strip stays a house addition (section 9 item 1).
11. **Side screens.** Cited (`ref_08`, `ref_09`): two wide rounded screens under dark hoods, with slatted air vents above each. Left: a telltale row on top (red seat belt, green side lights, red brake), a tyre page (car outline from above, a box per corner, `BAR` and `°C` columns, `TYRE STATUS`), the speed as large digits with dim leading zeros (`000`, `KM/H`), and two segmented vertical bars for fuel and coolant with a red top mark. Right: a ring reading `19.0°`, `AUTO`, `HVAC`, then the clock and outside temperature. White on black throughout. Cited (`ref_01`): at night a second left page shows `140` beside an arc.
12. **Where speed and gear appear.** Cited (`ref_08`): speed is on the left screen, not on the dial. No gear indicator is visible on any screen (H-pattern car). The gear on the hub remains a house departure (rank 1).
13. **Pod and housing.** Cited (`ref_02`, `ref_06`, `ref_08`): the dial sits deep in a cylindrical satin-black tube on a stalk, outer diameter about 1.2 times the face, with a fine knurled top lip and a thin bright edge at the face. The face is recessed well behind the lip.
14. **Rotary switches.** Cited (`ref_02`, `ref_09`, `ref_01`): three knurled black knobs each side on a bead-blasted aluminium carrier, each with a thin ring lit white. Not part of the binnacle.
15. **Symmetry.** Cited (`ref_08`): pod and screens are mirrored about the centre line; the dial's scale is not (its gap is on the right). **Correction:** "exact mirror symmetry" applies to the binnacle, not the scale.

### Corrections to the brief and section 1
- Face: dark gunmetal radial sunburst, not matt black with a satin chapter ring.
- Scale: 0 at about 4:40, clockwise to 13 at about 1:45; gap at 3 o'clock; not the family's 7:30 to 4:30.
- Hub: about 8% of the face, not Ø200.
- Lamps: hidden in the tube under the lip; cool white to blue; the brief's visible hoods are an invention.
- Needle: silver-white with a red tip; no tail.
- No red sector painted; the red is the needle tip and the oil lamp.
- Speed lives on the left screen in the real car.

### 5-golden inspection (one line each, `_02_mid_cruise`)
- `LiquidGlass`: take its true-black separation between floating parts; avoid any glass dome or refraction over this face (the T.50 is a metal instrument behind a lip).
- `PorscheAnalog`: take the rendered-hardware method and the needle spring; avoid its bright grey knurled bezels and lifted grey face (TJX rejected that dash on 2026-12-01).
- `BoschDdu`: take its strict tabular grid for the two panes' contents; avoid its glowing blue arc and boxed housing.
- `RetroCyber`: take the idea of a period light source that makes the look; avoid emissive segment ghosts and scanlines on the dial.
- `Gt7HoodPro`: take its dark-until-alert shift strip and keyline legibility; avoid its flat frameless bar, which would undo the deep-pod hardware.

### Reuse gate (kit-and-prebuild-reuse-gate, yes/no)
- `fh6-kit` `paint::Brushed` with `Grooves::Radial`: yes, the sunburst face, one pass per lamp with that lamp's direction as the key light.
- `fh6-kit` paint light model: no point or spot light; one directional key per paint. Each lamp's falloff over the face must come from the baked per-lamp plates or a radial gradient mask (gap below).
- `fh6-kit` `Painter::shadow` (offset and blur only): no for the projected shadow as such; yes for its blur. The projected shadow of a straight needle is a segment, so draw it as a capsule between the two projected end points, then blur.
- `fh6-kit` `anim` needle spring with feed-forward: yes.
- `fh6-kit` `logo` (`CarLogo`, `fit`): yes, the logo zone at 3 o'clock in the scale's gap.
- `common/needle_dial` `NeedleDial`: partly. Yes for ticks, numerals, afterimage (`Afterimage::Lfa`) and `HubStyle::External`. No for the scale's placement: `DialMode` has `Symmetric` (0 at 7:30) and `Track` (shift rpm at 12) only; the T.50 needs 0 rpm at about 52° clockwise from 3 o'clock (code gap). Its `Lume` has no "none" option and its face draws the family's sapphire sheen: check both before reuse.
- `common/bezel` `lit_rim`, `chamfer_level`: yes, the knurled lip and the bright face edge.
- `common/shift` `draw_pod`, `draw_rail`: yes, the house strip if kept.
- `common/hero_gear` `HeroGear`: yes, the gear on the hub.
- `common/speed` `TabularSpeed`: yes, but it draws ghost 8s; the car shows dim leading zeros. Pass `ghost: None` and draw dim zeros, or accept 8s as a departure.
- `common/gball` `GBall`: yes, right pane.
- `common/tyre_slip` `TyreSlipQuad`: yes, the left pane's tyre page (car outline and four corners, thermal steps), white-on-black styling to check.
- `common/label`, `common/type_sets` (Hypercar: Jost): yes for `OIL TEMP`, `RPM x1000` and the panes.
- `common/seg7`, `liquid`, `glass_plate`, `adas_road`: no.
- `assets/classic/dial_sunburst_slate_*` (albedo, lit, normal): yes, the closest existing asset to the real face; use the normal map under the lamps.
- Prebuild `dial_ring_480`: no as a face (bright spun aluminium, concentric grain, the wrong finish and value); yes only for its thin bright edge if the board keeps one.
- Prebuild `spun_aluminium_chapter`: no for the face; yes for the hub cap top.
- Prebuild `centre_cap_200`: yes in finish, no in size; re-render at the board's hub size.
- Prebuild `leather_binnacle_black`: yes, the pod's satin-black wall and hoods.
- Prebuild `carbon_twill_pane_frame`: no; the real screen hoods are plain dark satin, no visible carbon.
- `hakosuka_s20` `jewel_lamp_28_off`/`_on`: yes, the strip lenses if kept.
- `pagani_horologerie` `polished_steel_matcap`: yes, hub rim and needle edge.
- `bugatti_tourbillon` `brushed_steel_linear`: yes, base for the needle.
- `asset-forge` `hero::mat::sunray`: yes, the face in every Blender plate. `hero::rig::Light::soft` (small size, low elevation): yes, stands in for a point lamp; the rig has no point-light type. `hero::part` (`face`, `ring`, `lathe`, `dome`): yes, tube, face, hub.

LIBRARY GAP lines, checked:
- Dial lit by each lamp alone: **confirmed, corrected.** Face material `mat::sunray` on dark gunmetal, not spun aluminium; lamps inside the tube wall under the lip, not on the rim; include the tube's inner wall in the plate, because it glows.
- Hooded flood lamp: **corrected to optional.** The car shows no lamp. Needed only if the board keeps visible hoods.
- Milled aluminium needle: **confirmed, corrected.** Silver-white, red tip about the last 4% of its length, no tail, 0.87 R.
- Orange warning lens: **confirmed, corrected.** Red-orange core, at 12 o'clock about 0.27 R above the hub, with `OIL TEMP` engraved under it.
- ComfyUI texture: **confirmed.** Candidate unchanged: dark alcantara for the pod hood.
- Rotary switch: **confirmed optional;** add its thin white-lit ring.
- **New:** the deep cylindrical pod (satin-black tube wall, knurled lip, bright face edge), 1:1 at the board's size, three G keys; Blender.
- **New (code, not library):** a `DialMode` with a fixed start angle in `common/needle_dial`, and a per-lamp falloff mask if the kit stays directional.

### What the build thread can skip
- Fetching photos: all ten rows are on D: and viewed; no further instrument photo was found on the web.
- Reading the dial: end numeral, sweep, gap, red zone, numeral style, needle, hub, oil lamp and emblem are answered above.
- Reading the screens' real content: answered (item 11).
- Rechecking section 4's maths: it holds; only the lamp positions it assumed change.

### What is still open
- The number and exact places of the hidden lamps. No photo shows them; a night start-up video would.
- Whether the face has a glass over it (no clear reflection in either photo).
- Whether the needle sweeps at start-up.
- The board's choices: the rotated real scale or the family's symmetric one; hidden lamps or visible hoods; hub size against the gear (rank 1); panes at real size (about the pod's width each) or the brief's 300 × 220.
- Pane content mapping (section 5) still stands; the real tyre page and speed digits support it.

### Board v2 and its departures (orch-hypercar, 2026-12-08)
Board v2 answers a pre-review of v1 (a research check, a check against orch-reviewers' findings on BugattiTourbillon, an adversarial verify; fresh readers, findings and yes/no only). The kept findings and the reasons for the dropped ones: `D:\FH6\dashes\t50_floodlit\boards\v2\precheck_orch-hypercar.txt`; renders and the SVG source (`gen2.mjs`) in the same folder.

| Choice or departure | Why |
|---|---|
| Scale A(k) = 140° + 20.8° × k (0 at about 4:40, 13 at about 1:40, a 271° sweep) | Measured on photos 01 and 08 (a few degrees of perspective error); the numerals follow the car's max rpm at build |
| The gear on a dark spun cap over the hub (Ø 0.22 D, 66 px Saira Condensed 800), the needle passing under it; the real hub is about 0.08 D and the car shows no gear | The brief puts the gear on the cap (rank 1) and the glance rule wants it where the eye already is; v1 put it in the right pane, about 480 px from the needle |
| The speed stays in the left pane, as on the car, not in the foot of the scale | The brief's "open sector at the foot of the scale" is at 3 o'clock on the real dial, where the emblem (our logo zone) sits |
| Two hidden lamps at −32° and +50°, the right one brighter and wider | Photo 01 shows the glow strongest on the right; the real count and places are not visible |
| The lamps turn from white to the `shift` colour over the last tenth before the shift point, steadily | The brief's signature moment; the real lamp colour is unknown |
| The oil-temperature lens lights while the tyres are cold, at 0.40 R above the hub | No oil temperature in the packet (stand-in); 0.40 R instead of the measured 0.30 R so its label clears the gear cap |
| Seven 16 px stones on the pod crown as the shift lights, off at about 20%, white in the band, red strobe at the limiter | The car has no shift lights; the brief's ten-lamp straight strip would cross the pod in the cockpit envelope |
| Right pane: the car's ring holds a G-ball; power with a peak hold in the car's right column | The brief's pane contents; the real right pane is climate and clock, which the game does not send |
| Left pane as the car: tell-tales (brake red, side lights green, traction red; off states grey), tyre temperatures round the car with pads tinted by temperature, speed with dim leading zeros, fuel bar, and the hottest tyre in the coolant bar's place | The game sends no coolant temperature; colour is never the only cue (the figures are there) |
| Brake and throttle as thin bars on the panes' inner edges | The brief |
| Panes scaled to 420 × 268 px with their inner edges curving round the pod | The 1,440 px envelope: pod and two car-proportioned panes would be about 1,584 px |
| Face floor #0A1118 with uneven brushed rays faint everywhere and bright only where the lamps fall; numeral band darkened so the numerals keep contrast | The car's face stays visibly textured in shadow (photo 01); OLED static rule |

Not measured on the board: the 960 × 540 blur gate and the static-luminance percentiles (the `visual-review` tool needs a build); the build thread runs them.

### Board v3 and its departures (orch-hypercar, 2026-12-09)

Board v3 answers orch-reviewers' review of v2 (`D:\FH6\dashes\t50_floodlit\boards\v2_review_orch-reviewers\FINDINGS.md`: not a pass, held for plates). Renders, guides and source (`gen3.mjs`) are in `D:\FH6\dashes\t50_floodlit\boards\v3\`, with checks in `v3\check\`. The Blender recipe (`tools/asset-forge/src/recipes/t50_floodlit.rs`) is updated to the same geometry, so the plates the review asks for come from the same layout.

| Review item | v3 |
|---|---|
| 1. Floodlit falloff and a lit lip from placed lamps | Two hidden lamps on the rim at −34° and 62° (right brighter and wider, as ref_01). Each floods the face with a smooth falloff from its own point and grazes the bezel's inner edge as a soft crescent with a bright core. Nothing else lights the face. |
| 2. Lamps change colour smoothly | The lamp light ramps from cool blue-white to the shift colour over the last tenth before shift (state 05 shows the ramp, state 03 the full colour). The seven crown dots are removed and nothing strobes. The red zone on the chapter track (12–13) brightens at the limiter. |
| 3. Spun hub cap, larger digit | The cap is R 100 (spec Ø200), with circular grain, a bow-tie highlight toward the bright lamp, a lit chamfer and a studio catchlight. The gear is Saira Condensed 800 196 px (cap about 137 px); glance 14.2–15.7:1. |
| 4. The needle's two soft shadows | One shadow per lamp, projected P' = L + (P − L)·H/(H − h) with the lamps low on the rim (H 40, h 5): a core (1.5 px blur) and a penumbra that widens toward the tip (5 px blur). They fall where the lamp light is, so they read on the lit face. The needle is a milled blade with a lit flank and a shaded flank. |
| 5. Brushed face and machined bezel | Face: dark spun base, fine circular grain (one ring every 1.7 px) and soft anisotropic streaks only where the lamps fall (blurred 1.6 px, no stepped wedges). Bezel: a chunky machined ring R..R+22 with the studio catchlight at the VirtualLight (−135° + 25°·gLat). The Blender plate replaces both at build. |
| 6. Sweep 271° | 0 at 137° (about 4:30) clockwise to 13 at 48°, as measured on ref_01; the knurl opens over the same gap. |
| 7. Curved panes | Each pane's hood has an arched top and rounded outer corners; the screen's inner edge still follows the pod. |
| 8. Crown dots | Removed (the car has none). |
| 9. LOGO placeholder | Gone from the exports. The logo zone (56×56 at 92°, 140 px from centre, where ref_01 carries the badge) shows only in the `_guide` renders. |

Checks:
- Static p95 0.096 over five states (`check\static_v3.txt`; v2 0.029).
- The areas over 0.20 are legible marks, named here:
  - the white chapter numerals 8–13 (the needle does not reach them in these states);
  - the TYRE STATUS (0.41) and POWER (0.60) labels;
  - the gear strokes the five gears share (an artefact of the picture count).
- Glance (`check\glance_v3.txt`): all 35 zones pass.
  - Gear: 14.2–15.7:1.
  - Speed: 5.3–6.6:1.
  - Numerals 0, 6, 10 and 13: 5.9–8.6:1.
  - RPM label: 6.1–6.5:1.

Departures:
- The numerals are white Oxanium 800 at 33 px, with a halo and a soft blurred shade under their circle; they must pass 4.5:1 at glance on the lit side. The real numerals are slimmer and grey-white.
- The RPM label is drawn with a 1.3 px stroke for the same gate.
- The cap is the spec's Ø200, much larger than the real car's small hub (the gear needs it; logged since v1).
- The lamp positions are inferred from ref_01's glow; the lamps themselves are not visible on the car.

### Board v5 and its departures (T50Floodlit, 2026-12-22)

Board v5 replaces v4.1. Next to the film stills and the photos, plate v3.7 was 20% lit where the film's hardware is 80%, and the board itself missed most of the car. v5 is redrawn from measurements of ref_01, ref_02, ref_08 and ref_09. Lead · Design's R0 answer: six times yes (2026-12-22). Source `gen5.mjs`, renders and checks: `D:\FH6\dashes\t50_floodlit\boards\v5\`.

**Measured on the photos, and used.** Photo px divided by the pod's outer radius, times our 264.

| Part | Car (ref_08) | Ours |
|---|---|---|
| Pod's outer radius | 211 photo px | 264 |
| Foot of the inner wall | 206 | 207 |
| Printed rail | 196 to 205 | 196.5 to 205 |
| Raised block at each thousand | 190 to 215, 9 wide | 190 to 217, 9.8 wide |
| Numeral circle | 168 to 170 | 166 |
| Brow's crest above the dial centre | 231 | 242 |
| Vent opening above the centre | 154 to 66 | 155 to 66 |
| Vanes, from the centre | 319, 420, 525 | 319, 420, 521 |

The rail has a rung every 100 rpm at both ends of the scale only, as on the car.

**Corrections to the sections above**
- **Face:** the grain is turned (circular), not a radial sunburst. ref_01 unrolled shows twelve streaks that bend by 3 to 15° from rim to hub; a turned face lights one streak toward each lamp and one opposite it. Our reading: six lamps in the lip. No source gives the number (R3).
- **Inner wall:** at night it is the brightest large area of the dial, so the lamps light a conical wall, not only a lip.
- **Thousand marks:** raised metal blocks that stand from the wall across the rail, not printed ticks.
- **Brows:** smooth navy leather (ref_09). Dark suede lines the hood's underside, blue suede the lower dash (ref_02, ref_06, ref_08).
- **Switches:** they stand beside the screens in every press photo, so they are part of the binnacle here. The carriers are bright bead-blasted aluminium (ref_09); the plates on them are dark grey with white print, and the knobs black with straight flutes, a smooth thick rim, a flat recessed face and a dim red-brown dot (ref_08).

**Read again at 4x and 6x (2026-12-22), after the board had passed.** Lead · Design answered what follows from it at 13:07 UTC; board, code and recipe hold it.
- **Needle:** a parallel blade 5.0 to 5.9 px wide that ends at r 179. The raised blocks start at r 190, so the car's needle never touches them.
- **Streaks:** straight, not bent. Each runs through the dial's centre toward its lamp, 2.6 to 3.0° wide at half height and equally bright from hub to rim; only lamps that stand far away compared with the dial give that. The bend read earlier came from the photo's perspective.
- **Blocks:** bars as tall as the wall is deep, with a dark top (0.03), lit flanks and a thin bright chamfer on every edge, and their own shadow on the wall.
- **The 4** is open at the top.
- **Wall:** brightest just under the lip, about six times darker at its foot.
- **Rim (ref_08, unrolled, our px):** r 226 to 252 nearly black (0.006 to 0.012 of white), one thin light line at 254 to 256 all the way round, a dark step at 256 to 259, then a light band at 260 to 268 with 160 places 2.25° apart: a small square notch at each, except under a smooth key block at twelve.
- **Panel under the dial:** dark satin, from the pod down to the rail's foot between the two struts.
- **Suede (ref_02, one photo px = 0.52 of ours):** brushed, the strokes from the upper left to the lower right and twice as long as wide. Contrast (deviation of the light's logarithm) by the size of the marks: under 0.7 px 0.113, to 1.4 px 0.072, to 2.8 px 0.081, to 5.6 px 0.115, to 11 px 0.159, to 22 px 0.207.
- **Grain:** fine turned grooves 1.5 to 2 px apart with low contrast; along a streak the brightness ripples by 7 to 9%.
- **How the lamps' colour changes with their level (ref_01):** green against blue 0.27 where the light is 0.012 to 0.05 of white, 0.34 at 0.08 to 0.12, 0.41 at 0.12 to 0.2, 0.53 at 0.2 to 0.35, 0.69 above that. Weak light is a deeper blue.

**Each streak's strength (ref_01, the brightest of the twelve = 1 = 0.33 of white).** A lamp makes one streak on its own side of the hub and one opposite. The second pair of numbers says how many times brighter each is at the rim than half way out.

| Lamp (from twelve, clockwise) | Own side | Opposite | Rim, own side | Rim, opposite |
|---|---|---|---|---|
| 326° | 0.61 | 0.48 | 1.2 | 1 |
| 62° | 0.42 | 0.10 | 2 | 1.4 |
| 96° | 0.76 | 0.14 | 1.5 | 1.6 |
| 178° | 0.30 | 0.40 | 1 | 1 |
| 208° | 0.21 | 0.06 | 1 | 1 |
| 292° | 0.26 | 1.0 | 1.2 | 1 |

Across a streak at r 125 the light keeps 72% of its peak 1° off, 48% at 1.5°, 31% at 2°, 13% at 3°, 8% at 4°, 5% at 5° and 2% at 8°.

| Departure from the car | Why |
|---|---|
| The gear stands on a Ø160 cap; the car's hub is about Ø38 and it shows no gear | Rank 1 in the glance order |
| Numerals 25 px high; to scale they would be 17.5 | They must pass the 960 × 540 glance |
| The lens at 12 o'clock stands 135 px above the centre (the car's: 63) and reads `TYRE TEMP`; it lights while the tyres are cold | The gear cap covers the real place, and the game sends no oil temperature |
| The lamps' light turns from blue to amber, lamp by lamp, before the shift point; the wall turns red on the limiter | The car has no shift cue; the house rule needs one |
| One lamp window in the lip's flat at 12 o'clock is dark until the limiter, then flashes at 10 Hz | The car has no limiter cue; it is the only flashing part |
| The screens are 0.7 of their real width | The binnacle is about 2,200 px wide at this scale and the envelope is 1,440 |
| Left screen: tyre temperatures, speed, fuel, tyre heat (the car's coolant bar). Right: a G meter in the climate ring, power and peak in place of the clock and outside temperature, and the brand | What the game sends |
| The brand stands on the right screen, not on the dial's 3 o'clock | Readable at 1:1 there |
| The red dot under `AUTO` on the right switch stays dark | Red means an alarm here |
| The scale follows the driven car: 0 to 13 on the T.50, 0 to 8 or 9 on most | House rule |

## Housing in the wheel delete

TJX, 2026-12-16: "each scrim and dash fit is custom for each dash we make".

**What it is.** The car's own binnacle, not a case round a screen: the pod on its stalk, two leather brows with vents under them, two screens, a satin rail with struts up to the pod, and a switch plate at each end. In the cockpit view it stands where the wheel's column would be.

**Hardware, all in one Blender scene**
- **Pod:** a satin-black tube with a finely toothed lip, a conical inner wall and a recessed, turned face.
- **Brows:** padded navy leather over a black suede underside. Each ends at the pod in a blunt point against the leather of the pod's shoulder, which shines and runs on behind the rim (ref_08).
- **Vents:** a satin frame, a black opening and three thin vanes on each side.
- **Rail and struts:** satin aluminium, with blue suede below.
- **Switches:** bead-blasted aluminium carriers behind black plates, three ribbed knobs each.

**Sources.** Every part is on the car: ref_01, ref_02, ref_06, ref_08 and ref_09. The measurements are in the table above.

**What is ours, not the car's**
- The factory dials behind it are covered by the scrim, on every car, so the space round the binnacle is black.
- The binnacle is 1,488 px wide, narrower than the real one, with its parts closer together.

**In a tight binnacle** (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`): the pod alone, with a larger gear cap (Ø212) and every second numeral, speed at its left, power and the brand at its right. Brows, vents, switches and suede are left out.

**Turned off in the OSD** (once `housing::default_for` lists this dash): the light, the scale, the needle, the gear and the readouts stay, on black.

**Open:** the row in `housing::default_for` and the compact layout's registration are shared code (requested in `HANDOVER.md`).
