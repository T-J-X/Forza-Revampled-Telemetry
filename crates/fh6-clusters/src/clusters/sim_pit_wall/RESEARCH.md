# SimPitWall: research note

Build #49, catalog row 65, Motorsport category, Target `concept`, Race Dash family, view cockpit. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here from cited or repo values, with the inputs and numbers shown (`python3 -I`). **Our reading** is a conclusion drawn for this dash, open to the direction check. "Unconfirmed" marks what step 1 must still check. Telemetry fields marked "decoded, offset confirmed at check C" are read by the decoder since main 60c99c9 and wait only for the real-game check at the PC.

## 1. The benchmark

**Benchmark: MoTeC i2 Pro in its dark colour scheme**, the analysis software of the professional logger that sim racers also run. Why this one and not the others:
- **The sim audience already knows it.** i2 Pro "is free for non professional use", and Assetto Corsa Competizione exports "in MoTec i2 native format" and ships a workspace made "with a racing engineer" (**Cited**, [ACC blog on OverTake](https://overtake.gg/threads/acc-blog-motec-telemetry-and-dedicated-acc-workspace.165714/)). Community workspaces exist for iRacing and rFactor 2 ([SDMotecWorkspace](https://raw.githubusercontent.com/stevendaniluk/SDMotecWorkspace/master/README.md), [rF2 workspace](https://orion-miller.github.io/rfactor2-motec-workspace)).
- **Its parts are published.** MoTeC's product page, feature guide and brochure document the components this brief names (scatter plot, channel report, time/distance graph, gauges), and the screenshots in refs 1 to 5 show them.
- **The others, checked.** McLaren ATLAS is the pit-wall standard of Formula 1 ("live telemetry from the car to the pit wall and the factory", **Cited**, [ATLAS docs](https://docs.atlas.mclarenapplied.com)) and has the best public documentation of display anatomy, so it is used below as the cross-check; but it is a closed team product few drivers have seen. Cosworth Pi Toolbox is free in a Lite tier and official for iRacing since September 2025 ([iRacing](https://www.iracing.com/cosworth-pi-toolbox/), [The Drive](https://www.thedrive.com/news/iracing-just-gave-sim-racers-a-tool-that-formula-1-teams-use)); its product sheet lists an X/Y display, Histogram, Summary and Time/Distance Chart but no friction-circle view (**Cited**, [Pi Toolbox product information](https://www.cosworth.com/media/2erfisc1/pi-toolbox-product-information-v2.pdf)). AiM Race Studio is the club logger; its own webinar on friction circles says the plot is for playback and "real-time display is not" available (**Cited**, [AiM Q&A](https://www.aimsports.com/webinars/QandA/4.28.20FrictionCirclesandOtherXYPlotsQA.pdf)). **Our reading:** i2 is the one owners would recognise, and ATLAS supplies the measurable anatomy where MoTeC's pages are silent.

What makes the benchmark recognisable (all **Cited** unless marked):

| # | Feature | Source |
|---|---|---|
| B1 | **Worksheets of mixed components.** A worksheet holds "any combination of analysis components like graphs, histograms and gauges"; workbooks are tabs of worksheets. | [MoTeC i2 page](https://www.motec.com.au/i2/) |
| B2 | **The g-g plot is an XY scatter: lateral G on X, longitudinal G on Y**, braking at the bottom and drive at the top; a novice's data is "really a perfectly straight line" between peak braking and peak cornering, a pro's fills the curve between. The real shape is "egg shaped" because braking exceeds drive. | [HP Academy, GG Diagram](https://www.hpacademy.com/courses/professional-motorsport-data-analysis/cornering-performance-gg-diagram/) 01:10 to 01:18; [HP Academy, Traction Circle](https://www.hpacademy.com/courses/data-analysis-fundamentals/the-data-analysis-tool-box-traction-circle/) 02:01 to 02:54; [AiM Q&A](https://www.aimsports.com/webinars/QandA/4.28.20FrictionCirclesandOtherXYPlotsQA.pdf) |
| B3 | **Points coloured by a third channel.** MoTeC's XY graph colours the trace by a selected parameter (RPM against road speed, coloured by gear); in i2, colouring a g-g by speed shows "high speeds ... in orange and red with low speeds in blue". | [Interpreter manual p.31](https://www.manualsdir.com/manuals/322348/motec-interpreter.html?page=33); HP Academy GG Diagram 10:18 to 10:48 |
| B4 | **Overlay colours:** the fast lap in colour, the slower lap in white; or reference solid, comparison dashed. | HP Academy GG Diagram 03:03; [Coach Dave Academy](https://coachdaveacademy.com/tutorials/how-to-use-motec-data-in-assetto-corsa-competizione/) |
| B5 | **Channel reports are tables of statistics:** "minimum, maximum, average and standard deviation" per lap or section, with text, chart and split views. | MoTeC i2 page; [i2 V1.1.4 Feature Guide](https://www.motec.com.au/hessian/uploads/i2_V1_1_4_Feature_Guide_0d03b00fa8.pdf) pp. 22 to 23 |
| B6 | **Time or distance on the X axis**, channels "overlapped" on one scale or "tiled", toggled by one key; dual cursors give min, max, average and the delta between them. | MoTeC i2 page; [i2 brochure](https://www.highspeedracing.se/res/MoTeCecutechdata/i2brochure.pdf) |
| B7 | **Colour schemes:** the default is a white background, and a dark background can be chosen for indoor and outdoor light; channel colours, units and scales are set once, globally, so every component agrees. | i2 brochure; MoTeC i2 page ("Global Channels Colours, Scales and Units") |
| B8 | **Binned averages on a scatter** drawn "as a red diamond" per bin, joined by "A dotted line" (bins of, for example, 100 rpm). | Feature Guide p. 8 |
| B9 | **Live scatter with persistence.** MoTeC's live Scatter Plot component samples at 50 Hz and each point "will stay displayed on the screen for a configurable length of time". | [MoTeC M1 Tune help](https://help.motec.com.au/m1/tune/1.5/Topics/Scatter_Plot_Component_1.5.html) |
| B10 | **Time Variance Plot:** "where time has been gained or lost between laps". | MoTeC i2 page |
| B11 | **Cross-check, ATLAS Scatterplot anatomy:** plot area, axes, optional grid (Fine, Normal, Coarse or custom; vertical, horizontal or all), optional "Zero Axes" at X = 0 and Y = 0, a colour bar for a Z channel, draw styles including "Line Forward Only"; its Summary display is a "Min/Max/Mean per lap" table and its Numeric display has "colour thresholds". Live data scrolls; clicking pauses it. | [ATLAS Displays](https://docs.atlas.mclarenapplied.com/key-functionality/analyse/viewer/displays/), [ATLAS Scatterplot](https://docs.atlas.mclarenapplied.com/key-functionality/analyse/viewer/displays/scatterplot/) |

**Unconfirmed, step 1 measures it from refs 1 to 5:** the dark scheme's exact plot-area colour, grid colour and weight, the default channel palette, the UI font and whether figures are tabular. **Our reading of the recognisable core:** a black plot square with a thin cross of zero axes and a fine grey grid, a cloud of coloured dots that is wider than tall and heavier at the bottom, a curve over an rpm axis, and a dense, right-aligned table of MIN / MAX figures beside it, all flat, with no glow and no ornament. The dash keeps that grammar at rank 4 and lays the race-display ranks (gear, speed, LEDs) over it.

## 1b. The hardware's benchmark: an X-Y pen recorder (2026-12-22)

i2 is software, so it gives the dash its data grammar and no hardware. The machine that draws a g-g diagram and a power curve on paper is an X-Y recorder: a flat bed, an arm that crosses it on one axis, and a pen that rides the arm on the other. **Reference: the Coulter X-Y Recorder II**, front view (`ref_14`, [Wikimedia Commons, Hgrobe, CC BY-SA 3.0](https://commons.wikimedia.org/wiki/File:Coulter-plotter_hg.jpg); studied, never shipped).

| # | What the photo shows | What the dash does with it |
|---|---|---|
| X1 | A white ruler along the whole top rail, 0 to 15, with ten fine ticks to a step, between two dark end caps | The rev ruler on the beam over the plot, dark tape between two cast cheeks, numerals in thousands |
| X2 | The arm hangs from the ruler. A small triangle at its head points at the scale | The arm's top shoe carries an index that touches the ticks |
| X3 | The pen stands off its arm on a bracket, to the side | The g-g pen stands 16 px beside its slide's rod, so the rod hides none of the trace under the pen |
| X4 | A pointer on the pen's carriage reads a second scale on the arm | The slide and the pen read against the g-g recorder's two rulers, at the top and at the side |
| X5 | The lower rail is the widest metal, and it carries the print: the maker on its left, the model on its right | The brushed rail under the rev plot: what the plot shows and its units on the left, the engine's peak and the shift point in a window on the right |
| X6 | Small screws along the bed's lower edge, just above that rail | The rail's own screws |
| X7 | The bed is pale aluminium with holes and slots that hold the paper down | Not taken. The bed is black, because every live mark lies on it and the panel is an OLED |

**Measured on that photo at 1:1** (960 x 845 px; the machine is 864 px wide, its bed 836), 2026-12-22. Light is relative luminance, where the bed reads 0.71 to 0.75.

| Part | Size (px) | Light |
|---|---|---|
| Top rail, from the top: black cap, white ruler with its ticks, black lip, the bed's raised edge, a black joint | 13, 31, 10, 7, 1 | 0.03, 0.87, 0.02, 0.65, dark |
| Lower rail, from the top: a step down in the bed, a lit edge, a black joint, the brushed face, a lit lower edge, a black lip | 18, 2, 2, 27, 1, 12 | 0.54, 0.6, 0.07 to 0.12, 0.42 rising to 0.53, 0.80, 0.03 |
| Arm: a lit left edge, the face, a black joint on the right | 1, 36, 2 | 0.99, 0.73, 0.04 |
| The arm's shadows: a hard one on its left, a soft one on its right | 11 and 17 | 0.23 and 0.57, so a third and four fifths of the bed's light |
| The pen carriage's shadow | about 10, on both sides | soft |
| Screws, each in a dark ring | 10 across | the head darker than the bed |
| Slots, with round ends, 81 px apart | 23 x 7 | a dark upper edge, a light floor |

What makes it read as metal is small: every joint is a black line of 1 or 2 px, every face ends in one lit edge, and each moving part throws two shadows of different strength.

**Our reading:** the hardware is allowed because every moving part of it carries a live value: the arm the revs, its pen the power the engine makes now, the slide and its pen the G. Lead · Design agreed on 2026-12-22 ("it is not ornament").

**The stone.** Metrology plates are cut from black gabbro and sold as black granite: Mitutoyo's is ["exceptionally fine-grained"](https://www.tequipment.net/Mitutoyo/Granite-Surface-Plate/Surface-Plates/), and Starrett's black ["creates little glare"](https://starrett.com/dms/flipbooks/Cat-33/inc/html/416.html). Reference photo: a polished slab, [Antik Nero gabbro](https://commons.wikimedia.org/wiki/File:Antik_Nero_gabbro_texture_Luhove_deposit_Ukraine.jpg) (CC BY-SA 4.0), measured on its 960x514 preview:

| Reading | The slab | What the recipe does with it |
|---|---|---|
| Luminance at 5, 25, 50, 75, 95 and 99% | 0.0093, 0.0187, 0.0301, 0.0528, 0.1224, 0.2241: a bell curve on a logarithmic scale | The texture gives only the crystals' places; the brightness follows this curve. The palest twentieth starts 4.1 times over the median, calibrated at the size of one 4K pixel |
| Colour, RGB over luminance | 0.86, 1.03, 1.12 in the darkest quarter; 0.95, 1.01, 1.03 in the palest fiftieth | The ground is a little blue, the crystals almost neutral |
| Crystals | Short laths about 2 px long and wide, no direction (autocorrelation 0.57 at 1 px and 0.10 at 2 px, the same both ways) | One to three px across on the rim |

[A close-up of a sister rock](https://commons.wikimedia.org/wiki/File:Impala_Black_Granite_(gabbronorite)_Bushveld_Complex.jpg) (CC BY 2.0) shows why it sparkles in every direction: the pale feldspar grows as straight-edged laths that lie across one another, with black pyroxene between them.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | i2 scatter plot of tyre slip angle against lateral force, coloured points | https://raw.githubusercontent.com/stevendaniluk/SDMotecWorkspace/master/img/slip_angle.png | [SDMotecWorkspace README](https://raw.githubusercontent.com/stevendaniluk/SDMotecWorkspace/master/README.md) |
| 2 | i2 time/distance graph of oversteer with a track map | https://raw.githubusercontent.com/stevendaniluk/SDMotecWorkspace/master/img/oversteer.png | same |
| 3 | i2 worksheet of roll rates (graphs and scatter) | https://raw.githubusercontent.com/stevendaniluk/SDMotecWorkspace/master/img/roll_rates.png | same |
| 4 | i2 ride-height worksheet | https://raw.githubusercontent.com/stevendaniluk/SDMotecWorkspace/master/img/ride_height.png | same |
| 5 | i2 rFactor 2 workspace overview screenshot | https://orion-miller.github.io/assets/images/2025-08-03-rfactor2-motec-workspace/1.jpg | [rF2 MoTeC workspace](https://orion-miller.github.io/rfactor2-motec-workspace) |
| 6 | i2 data article banner (ACC) | https://coachdaveacademy.com/wp-content/uploads/2020/11/banner-blog-understanding-motec-data-02.jpg | [Coach Dave Academy](https://coachdaveacademy.com/tutorials/how-to-use-motec-data-in-assetto-corsa-competizione/) |
| 7 | i2 g-g plot beside time/distance traces, fast lap in colour and slow lap in white; g-g coloured by speed (video frames 02:44 and 10:40) | page only | [HP Academy, GG Diagram](https://www.hpacademy.com/courses/professional-motorsport-data-analysis/cornering-performance-gg-diagram/) |
| 8 | Traction-circle scatter with the fitted circle through the peaks (video) | page only | [HP Academy, Traction Circle](https://www.hpacademy.com/courses/data-analysis-fundamentals/the-data-analysis-tool-box-traction-circle/) |
| 9 | The 1984 Formula 1 g-g diagram from Race Car Vehicle Dynamics, and a g-g-V figure | page only (figures 6 and 7) | [F1technical, The vehicle performance envelope](https://www.f1technical.net/features/10697) |
| 10 | MoTeC live Scatter Plot component, example figure | page only | [MoTeC M1 Tune help](https://help.motec.com.au/m1/tune/1.5/Topics/Scatter_Plot_Component_1.5.html) |
| 11 | MoTeC XY graph, RPM against road speed coloured by gear | page only (p. 31) | [Interpreter manual](https://www.manualsdir.com/manuals/322348/motec-interpreter.html?page=33) |
| 12 | ATLAS Scatterplot and Summary display figures | page only | [ATLAS Scatterplot](https://docs.atlas.mclarenapplied.com/key-functionality/analyse/viewer/displays/scatterplot/) |
| 13 | Pi Toolbox display list and screenshots | page only | [Pi Toolbox product information](https://www.cosworth.com/media/2erfisc1/pi-toolbox-product-information-v2.pdf) |

Drive `references` folder: https://drive.google.com/drive/folders/161rLc8pQxo1ORrXrISDn2gL-903v9Z0k (`SOURCES.md` lists all of them with the six direct URLs; no image bytes could be saved here, the PC fetches them).

## 3. How the real thing behaves, with motion notes

An analysis tool has no start-up show: its "states" are what the data draws. Everything not cited is **Our reading** for this dash.

| State | The benchmark (cited where marked) | What SimPitWall does |
|---|---|---|
| Start-up | A worksheet opens with empty axes until data loads (B1). | Axes, rings, grid and table labels draw at once; the envelope is empty, the table shows `--` for every MAX, the rev bar is plain (no curve until three bands hold data, brief). Nothing animates in. |
| Idle | A live scatter holds the last points for its persistence time, then empties (B9). | The dot sits at 0, 0 with its 500 ms trail collapsed onto it; nothing moves. |
| Cruise | Small cloud near the centre. | Dot and trail wander inside the 0.5 g ring; table live values tick; MAX values stay. |
| Pull to the limiter | Power against rpm builds a curve band by band (B8 binned averages). | Each 250 rpm band the needle passes stores its peak power; the curve grows left to right under the rev bar; LEDs fill (section 7). |
| Limiter / shift | Not an analysis state. | Only the LED row strobes, 10 Hz at 50% duty (`motion.limiterStrobe`, 3 on / 3 off at 60 fps). |
| Gear change | Gear channel steps on the time axis. | The upshift marker drops on the rev bar from the rpm before to the rpm after, over the curve (brief). |
| Braking | Dots run down the Y axis; the envelope's bottom is the braking limit (B2). | Dot moves down; `BRK G` live and MAX rows update; the envelope's lower sectors grow. |
| Drift, lateral G | Dots spread left and right; combined loading fills the shoulders (B2). | Lateral sectors grow; the tyre mini circles show which axle has passed 1.0 (section 5). |
| Reverse, neutral | Not described. | Gear shows `R` or `N`; G still plots, but no envelope growth and no power learning (section 6). |
| Shut-down, pause | FH6 sends nothing "during menus, pauses, replays, rewinds" (**Cited**, [FH6 Data Out](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation)); the host hides the dash on a stale stream. | Learned envelope and curve are kept in memory for the car; they clear only when `car_ordinal` changes (brief). |

Motion rules (**Our reading**): the dot is the only continuous motion in rank 4 and follows the smoothed G of `Signals` (60 ms time constant, `SignalSmoother::new`), with no extra spring, so it never lags the car; the trail is 32 points of 15.625 ms (500 ms at 64 Hz bins, the time base SimInputTrace uses) fading linearly; envelope growth snaps in one frame and its highlight holds 1.5 s steady then fades over 150 ms; table figures change in place with no roll; the gear uses the token gear motion and is the only large moving element.

## 4. The maths

The catalog has no maths row for this dash; these are the values its unit tests can assert without a GPU.

**The g-g diagram.** Milliken and Milliken give the g-g diagram its own chapter (Chapter 9, "'g-g' Diagram", glossed as "Maneuvering Envelope") (**Cited**, [Race Car Vehicle Dynamics back cover](https://www.millikenresearch.com/rcvdbak.pdf); SAE R-146, [SAE](https://saemobilus.sae.org/content/R-146)). The "first published reference ... was in 1970", a CAL report that collapsed the four tyre friction circles "into a single equivalent ... 'vehicle friction circle'" (**Cited**, [F1technical](https://www.f1technical.net/features/10697)). The limit is a G-sum, √(lat² + long²) (**Cited**, AiM Q&A).
- Inputs: `acceleration_x` (X = right) and `acceleration_z` (Z = forward), both in the car's local space (**Cited**, FH6 Data Out). g = a ÷ 9.80665, the conventional g_n of the 3rd CGPM, "980.665 cm/s2" (**Cited**, [BIPM 1901 declaration 2](https://www.bipm.org/committees/cg/cgpm/3-1901/resolution-2)); the decoder already uses 9.80665.
- **Plotted as the car's acceleration, not the felt force**: x = g_lat, y = g_long, drive up, braking down (B2). Gt7HoodPro and Gt7CockpitPro draw the felt force (−a) on their G pucks; this dash follows the engineer's convention and labels its axes, which also tells it apart (**Our reading**).
- **Sector index:** θ = atan2(x, y) mod 2π, measured from straight-ahead drive, clockwise towards right; k = ⌊24 θ ÷ 2π⌋, so each sector is 15°. Tests (**Computed**): (0, 1.0) → k 0; (1.2, 0) → k 6; (0, −1.1) → k 12; (−0.9, 0) → k 18; (0.8, −0.8) → θ 135°, k 9, r 1.131371; (0.2588, 0.9659) → θ 14.9993°, k 0; (0.26, 0.97) → θ 15.0049°, k 1.
- **Envelope:** r_k ← max(r_k, |g|) for the sector k of each accepted sample, a fixed `[f32; 24]`, drawn as a closed polygon through the 24 sector centres (7.5° + 15° k). Gain tag: new − old, two decimals, shown only when ≥ 0.02 g (proposed); 1.23 → 1.27 g shows `+0.04 g`.
- **Scale:** the brief fixes Ø300 and rings every 0.5 g but no full scale. Proposed 2.0 g at the rim: 75 px per g, rings at 37.5, 75, 112.5 and 150 px (**Computed**). At 1.5 g full scale a 1.5 g ring would sit on the rim (100 px per g); at 3.0 g, 50 px per g. A car whose envelope passes 1.9 g steps the scale once to 3.0 g and keeps it for that car.
- **Corner circles:** the largest circle that fits a corner of the 300 × 300 square, tangent to both edges and to the Ø300 circle, has r = 150 (√2 − 1) ÷ (√2 + 1) = 25.74 px, its centre 124.26 px from the diagram centre on each axis (**Computed**). That is the room for the four tyre circles of section 5.

**The learned power curve.** `power_watts` is "Power in watts" (**Cited**, FH6 Data Out; verified field). Each band holds the peak power seen in it.
- Band index b = ⌊rpm ÷ w⌋ in a fixed `[f32; 48]`. **Catalog correction:** with w = 250 rpm the 48 bands reach only 12,000 rpm, but the edge-case list includes engines above 12,000. Use w = max(250, max_rpm ÷ 48): w is 250 up to a 12,000 rpm limit, 260.42 at 12,500, 375 at 18,000, 416.67 at 20,000 (**Computed**). Bands used: 18 at a 4,500 rpm diesel, 28 at 7,000, 32 at 8,000, 48 at 12,000. 6,240 rpm at w 250 → band 24 (6,000 to 6,250); 15,000 rpm at w 375 → band 40.
- Learn only with throttle ≥ 0.95, gear ≥ 1, `speed_ms` > 3 and the clutch released (`Signals::clutch` ≤ 0.1; its byte is decoded, not yet seen in the real game, so the pedal counts only once it has been seen let go); peak-hold means a lift or a fuel cut never lowers a band.
- **Torque**, the brief's τ = P × 60 ÷ (2π n): 300 kW at 6,000 rpm → 477.465 N·m; 100 kW at 3,000 → 318.310 N·m; 500 kW at 8,000 → 596.831 N·m (**Computed**). Below 500 rpm, no torque figure (division guard). The packet's own `torque` ("Torque in newton-meters", **Cited**, FH6 Data Out) is decoded, offset confirmed at check C: check C compares it with the derived value, which stays the fallback.
- **Units:** one mechanical horsepower is 550 ft·lbf/s = 550 × 0.3048 × 0.45359237 × 9.80665 = 745.69987 W (**Computed** from the exact foot and pound); 300 kW = 402.31 hp; 314.159 kW = 421.29 hp. 1 N·m = 0.737562 lb·ft.
- **Test curve A** (τ = 500 N·m to 6,000 rpm, then falling 0.1 N·m per rpm to 300 at 8,000): peak power exactly 100,000 π W = 314.159 kW at 6,000 rpm; 306.305 kW at 6,500, 251.327 kW at 8,000 (**Computed**).
- **Optimal upshift (MODEL, used in section 7):** at one road speed the wheel force is power ÷ speed in either gear, so the best upshift is the rpm n where P(n) = P(r n), r being the next gear's rpm ratio (learned live from speed ÷ rpm per gear, the catalog's `[f32; 10]`). Curve A: r 0.70 → shift 7,500, lands 5,250; r 0.78 → 7,100, lands 5,538; r 0.85 → 6,750, lands 5,738. **Test curve B** (500 N·m to 5,500 rpm, then down to 380 at 8,000) peaks at 7,960 rpm (318.36 kW), almost at the 8,000 limiter: no crossover for r 0.70, 0.78 or 0.85, so the answer is "shift at the limiter" (**Computed**).
- **Landing check:** at 40 m/s with k3 = 40 ÷ 7,000 and k4 = 0.00727 m/s per rpm, an upshift from 7,000 lands at 5,502 rpm (r 0.786); on curve B that is 90.5% of peak power (**Computed**).

**LED row:** 14 caps of 32 px on 760 px: pitch (760 − 32) ÷ 13 = 56.0 px, gap 24.0 px (**Computed**). Token fallback from 0.75 of shift rpm (`revStages.stage1.from`) to shift rpm (0.97 × max): 7,000 max → 5,092 to 6,790, step 130.6 rpm; 12,000 → 8,730 to 11,640, step 223.8; 4,500 diesel → 3,274 to 4,365, step 83.9, under the 120 rpm off-hysteresis, which is accepted as in SimInputTrace's note.

**Lap delta** (B10 replacement): time into the current lap at each 10 m of distance into the lap (`distance_traveled` minus its value at the lap start, decoded, offset confirmed at check C), in a fixed `[f32; 1024]` (10.24 km, 4 KB) for the best lap; Δ = t_now(d) − t_best(d). Test: best 30.00 s at 1,000 m, now 30.42 s → `+0.42`. A lap longer than 10.24 km shows no delta.

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| g-g dot, 500 ms trail | `acceleration_x`, `acceleration_z` via `Signals::g_lat`, `g_long` | verified | ÷ 9.80665, 60 ms smoothing, 32-bin trail |
| 24-sector envelope, gain tag | same | verified | section 4, with the gates of section 6 |
| Table rows LAT G L / LAT G R / BRK G / ACC G (live and MAX) | same | verified | signed split by sign; MAX is the session peak for this car |
| TOP SPEED row | `speed_ms` | verified | `Signals::unit`, 0.6 hysteresis on the live digit |
| PEAK POWER row | `power_watts` | verified | `Signals::power_unit` (HP or kW) |
| Learned power curve under the rev bar | `power_watts`, `current_engine_rpm` | verified | section 4, cleared when `car_ordinal` changes |
| Torque readout (optional, curve cursor) | `torque` | decoded, offset confirmed at check C | fallback P × 60 ÷ (2π rpm) |
| Rev bar, 14 LEDs, limiter | `current_engine_rpm`, `engine_max_rpm`, `engine_idle_rpm` | verified | `Signals::shift_rpm`, per-gear landing rpm learned live |
| Gear numeral, upshift marker | `gear` | verified | `Gear` enum; marker from rpm before to rpm after |
| Gear rpm ratios for the marker and optimal shift | `speed_ms`, rpm, `gear` | verified | speed ÷ rpm per gear, `[f32; 10]` |
| Four tyre circles in the diagram's corners | `tire_slip_ratio_*` (Y), `tire_slip_angle_*` (X), `tire_combined_slip_*` | decoded, offset confirmed at check C | dot at (angle, ratio), ring at 1.0, which the doc defines as "loss of grip" (**Cited**); check C tests whether combined ≈ √(angle² + ratio²), for example 0.6 and 0.8 give 1.0 |
| Tyre circle rim tint | `tire_temp_*` | decoded, offset confirmed at check C | thermal steps; the doc states no unit (Forza titles have sent °F), so check C reads a cold start before bands are set |
| Δ BEST row (races) | `current_lap`, `best_lap`, `lap_number`, `distance_traveled` | decoded, offset confirmed at check C | section 4; hidden when `best_lap` is 0 |
| Boost row (free roam, optional) | `boost_psi` | verified | psi, or bar on a metric setting |
| Airborne and crash gates | `normalized_suspension_travel_*`, `smashable_vel_diff` | decoded, offset confirmed at check C | section 6 |

**Ranks stay clean (Our reading):** the four tyre circles are rank 5 (dim, 1 px rings, no fill) inside the diagram's own square, so they add no box; the table keeps six rows, and the seventh row is Δ BEST in a race and BOOST in free roam, never both.

### What the game cannot send
Each part of the benchmark FH6 cannot drive, with its **bold replacement** (R = recommended). Nothing is faked; anything modelled carries `MODEL`.

1. **Other laps and drivers as overlays** (B4). No reference data arrives. **R: the car's own envelope is the overlay**: the held 24-sector edge plays the role of the white "other lap" and the live dot the coloured one. Second: in races, the best lap's envelope kept separately and drawn dashed.
2. **Brake pressure, damper and ride-height channels, aero loads.** Not in the packet. **R: tyre-limit circles from the normalised slips** (above), the closest real channel to "how hard each corner works". Second: a **damper velocity histogram**, d(`suspension_travel_meters`)/dt per wheel, the i2 suspension worksheet in miniature (exact derivative, decoded, offset confirmed at check C), as a table page.
3. **Engine temperatures and pressures, lambda, ECU errors** (i2 gauges and alarms). Absent. **R: the learned power curve** is the engine page: where the power is, measured live. Second: the **optimal-upshift tick** on the rev bar from section 4, labelled `MODEL`.
4. **Sector and section times, beacons, track sections** (B5 per section). FH6 has lap times but no sectors or track ordinal. **R: Δ BEST by distance** (B10's variance in one figure). Second: **per-corner minimum speed**, logged between a brake application and the next full throttle, shown on the TOP SPEED row as `MIN` for the last corner.
5. **Third-channel colouring by speed or gear** (B3) needs a hue ramp, which would put many colours on rank 4. **R: colour the trail by gear in two palette roles only** (odd gears `primary`, even gears `secondary`, at rank-4 luminance), so a downshift shows in the trail without a rainbow. Second: none, single colour.
6. **ABS and TC activity, steering angle in degrees.** Absent, as SimInputTrace found. **R: none drawn**; the tyre circles already show lock and spin as a dot past the ring.

**User-changeable parts** (Our reading): dot, trail and envelope roles (`primary`, `secondary`, `accent`), the full scale (auto, 1.5, 2.0 or 3.0 g) and the trail length (250, 500 or 1000 ms) as `config.extra`; table units follow `SpeedUnit` and `PowerUnit`; the numeral font through the swappable `display` font; tyre circles on or off; the anodised edge finish fixed by the asset rule.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| Max rpm 0 or tiny | `Signals` clamps max to 1; LEDs and rev bar dark, curve learning off below a 1,000 rpm limit; g-g and table still run. |
| Idle near max | LED thresholds clamp to idle + one step; if shift rpm ≤ idle, LEDs stay dark. |
| 12,000+ rpm, diesels at 4,500 | Band width from section 4; rev-bar numerals every 1,000 (2,000 above 12,000). |
| EVs | One gear: no upshift marker or optimal tick; the curve learns against motor rpm; no idle shoulder. |
| Reverse, neutral, gear above 10 | `R`, `N`; a raw gear above 10 decodes to N. No power learning and no envelope growth outside gears 1 to 10. |
| mph, km/h, hp, kW | `Signals::unit` and `power_unit`; torque in N·m (lb·ft is open question 6). |
| Limiter bounce (about 50 rpm a frame) | LED hysteresis 120 rpm; the power band edge does not flicker because bands only grow. |
| Spikes and crashes | Growth needs 3 consecutive frames past the old edge and grows by the smallest of them; |g| above 3.5 g is ignored; no growth for 0.5 s after `smashable_vel_diff` > 0. A single 6 g frame changes nothing (test). The dot itself clamps at the rim with a clipped cap. |
| Airborne | All four `normalized_suspension_travel` under 0.02 (full stretch) means airborne: no growth then and for 200 ms after landing. Before check C, the 3-frame rule alone. |
| Stale or paused stream | The host hides the dash; learned data stays. |
| Palette extremes, random palettes | Dot, envelope and highlight must differ by role and by form (filled dot, 1 px line, 2 px highlight); if two roles fall within 60° of hue, form alone carries them. |
| Font swap | Gear and speed in `display` with a tabular-figures check; table figures in a tabular font or fixed-advance layout so columns never jump. |
| Cockpit only | No hood layout in the catalog. |
| Reduced flash | The LED strobe becomes the 2 Hz breath; the envelope highlight is steady already. |
| Colour-only cues, colour vision | MAX values are small, dim and labelled `MAX` (brief); live values bright and tabular; growth is a thicker line plus the `+0.04 g` tag, not only a colour; tyre circles show limit by position past the ring. |

## 7. Signature moments

**Limiter / shift strobe** (only the shift strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode):
- **L-A (recommended): the power-band fill.** Until the curve holds three bands, the token thresholds of section 4 apply. Once learned, the first LED lights where the curve first reaches 90% of its peak power and the last at the optimal-upshift rpm of the current gear (section 4, `MODEL`), clamped to at most shift rpm; at the limiter the row strobes. The LEDs then tell the driver what this car's engine does, which is the dash's point, and it differs from SimInputTrace's fixed sim-wheel fill.
- L-B: the family's outside-in fill onto the centre pair (BoschDdu's signature). Safe, but it makes the two Race Dash Motorsport dashes look alike at the limiter.

**Gear change:**
- **G-A (recommended): the landing marker** (brief): in the shift frame a 1 px tick drops on the rev bar at the rpm after the shift, joined by a short bracket to the rpm before, over the curve, with the landing share of peak power, for example `91%`; held 1.5 s, steady.
- G-B: the marker leaves a faint tick per gear that stays for the session, so the rev bar collects where each gear lands.
- G-C: the numeral's token motion only; no marker.

**Bigger envelope** (the brief's own signature): the edge of the sector that grew turns 2 px `accent` for 1.5 s, with the `+0.04 g` tag outside the rim at that sector's angle. A second idea: a short 1 px radial tick at the sector's old radius stays 1.5 s, so the gain reads as a length.

## 8. What it needs from the 4K library

The pre-build kit (PR #18 branch `claude/project-thread-ib67x9`, `kits.rs` "sim_pit_wall", `assets/clusters/sim_pit_wall/prebuild/manifest.json`):
- **Swatch `carbon_twill_carrier`** (Blender, 4096² seamless, with normal and rough/metal/height): the LED carrier surface.
- **Sprites `shift_led_32_off`** (rest −135°, swing −160° and −110°) **and `shift_led_32_on`** (rest key only), 40 px at 1:1: the 14 LEDs, tinted by palette role; the same design as SimInputTrace's.
- **Computed `antiglare_matte_grain`** (4096² master, Worley 22 px cells, luminance ±4%): micro-grain over the screen face.

Shared parts to reuse: `assets/glass/blue_noise_128.png` (dither for the trail fade); fonts in `assets/fonts` (`saira-condensed`, `chakra-petch`, `titillium-web`).

Still needed:
- LIBRARY GAP: anodised frame-edge profile strip for the diagram square and the table, about 4096 × 64 seamless along its length, at the rest key and two light azimuths (Blender); the brief names "thin anodised frame edges ... with three light azimuths" and the kit has none.
- LIBRARY GAP: one bespoke ComfyUI texture, a 4096² seamless macro of etched anti-glare cover glass (SDXL plus refiner), because CLUSTER_PROMPT requires a visible bespoke ComfyUI asset and every kit item here is Blender or computed (the brief lists the anti-glare matrix as ComfyUI).
- LIBRARY GAP (only if the lit LEDs swing with G like the unlit ones): `shift_led_32_on` at the two swing keys (Blender).

Layout-dependent (not gaps): the LED carrier bar and the housing, sized by the board.

## 9. Departures and open questions for the board

1. **Telemetry line of the brief is out of date.** Tyre, suspension, torque and lap fields are decoded since 60c99c9; this note adds the four tyre circles and Δ BEST now, each gated by check C (catalog and spec.md wording to fix).
2. **Band width.** 48 × 250 rpm stops at 12,000 rpm; use max(250, max_rpm ÷ 48) (section 4, catalog correction).
3. **Full scale of the g-g.** Proposed 2.0 g with one step to 3.0 g; the brief gives no number.
4. **Acceleration, not felt force,** on the g-g, unlike the Gt7 pucks; the axes are labelled.
5. **Benchmark colour scheme.** i2 defaults to white; the dash uses i2's dark scheme on OLED black. Step 1 measures refs 1 to 5 for grid weight and channel colours.
6. **Torque unit.** N·m always, or lb·ft when the power unit is HP; no setting exists today.
7. **Persistence.** Envelope and curve live for the session only (brief: never a curve from another car). Saving them per car in `car_profiles.json` is a later choice for the coordinator.
8. **Table paging.** Six rows plus one race/free-roam row; a TYRES or DAMPER page (Bosch-style event page, rank 4 only) is optional and off by default, so ranks 1 and 2 stay clear.
9. **Telling it apart.** Against SimInputTrace (a wide strip of scrolling input lines): no scrolling, no inputs; a square plot, a table and a curve. Against BoschDdu (carbon U housing, pods over a giant gear, long-G bar): no housing slab, a two-axis plot instead of a bar. Against RackFocus (G-ball tile, focus pulls): nothing blurs. Against Gt7ModularTripod (power on a prism face): the curve here is learned and sits under the rev bar.
10. **Benchmark choice.** If step 1 finds the ATLAS or Pi Toolbox look better documented in screenshots than i2's dark scheme, say so; the inventory of B11 already measures against ATLAS's anatomy.

## 10. Sources

Benchmark tools:
- MoTeC i2 product page: https://www.motec.com.au/i2/
- MoTeC i2 V1.1.4 Feature Guide: https://www.motec.com.au/hessian/uploads/i2_V1_1_4_Feature_Guide_0d03b00fa8.pdf
- MoTeC i2 brochure (dealer copy): https://www.highspeedracing.se/res/MoTeCecutechdata/i2brochure.pdf
- MoTeC M1 Tune, Scatter Plot Component: https://help.motec.com.au/m1/tune/1.5/Topics/Scatter_Plot_Component_1.5.html
- MoTeC Interpreter manual, XY Graph: https://www.manualsdir.com/manuals/322348/motec-interpreter.html?page=33
- ACC blog, MoTeC telemetry and workspace: https://overtake.gg/threads/acc-blog-motec-telemetry-and-dedicated-acc-workspace.165714/
- Coach Dave Academy, MoTeC in ACC: https://coachdaveacademy.com/tutorials/how-to-use-motec-data-in-assetto-corsa-competizione/
- SDMotecWorkspace README: https://raw.githubusercontent.com/stevendaniluk/SDMotecWorkspace/master/README.md
- rFactor 2 MoTeC workspace: https://orion-miller.github.io/rfactor2-motec-workspace
- ATLAS docs home, Displays and Scatterplot: https://docs.atlas.mclarenapplied.com , https://docs.atlas.mclarenapplied.com/key-functionality/analyse/viewer/displays/ , https://docs.atlas.mclarenapplied.com/key-functionality/analyse/viewer/displays/scatterplot/
- Cosworth Pi Toolbox and product information: https://www.cosworth.com/motorsport/products/pi-toolbox , https://www.cosworth.com/media/2erfisc1/pi-toolbox-product-information-v2.pdf
- iRacing, Cosworth Pi Toolbox: https://www.iracing.com/cosworth-pi-toolbox/ ; The Drive: https://www.thedrive.com/news/iracing-just-gave-sim-racers-a-tool-that-formula-1-teams-use
- AiM webinar Q&A, Friction Circle and Other X/Y Plots: https://www.aimsports.com/webinars/QandA/4.28.20FrictionCirclesandOtherXYPlotsQA.pdf

Vehicle dynamics and constants:
- HP Academy, GG Diagram: https://www.hpacademy.com/courses/professional-motorsport-data-analysis/cornering-performance-gg-diagram/
- HP Academy, Traction Circle: https://www.hpacademy.com/courses/data-analysis-fundamentals/the-data-analysis-tool-box-traction-circle/
- W. F. Milliken and D. L. Milliken, Race Car Vehicle Dynamics (SAE R-146), contents: https://www.millikenresearch.com/rcvdbak.pdf ; SAE: https://saemobilus.sae.org/content/R-146
- F1technical, The vehicle performance envelope: https://www.f1technical.net/features/10697
- BIPM, 3rd CGPM (1901) declaration 2, g_n: https://www.bipm.org/committees/cg/cgpm/3-1901/resolution-2

Telemetry:
- Forza Horizon 6 Data Out documentation: https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation

Repo: `program/phases/07-cluster-factory/CATALOG.md` (brief, Motorsport row, Flash and telemetry, Tell it apart), `CLUSTER_PROMPT.md` ("The bar"), `docs/design/families/race-dash.md`, `data/design_tokens.json` (`revStages`, `limiterStrobe`), `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs` (`Signals`, `SignalSmoother`), `docs/TELEMETRY_USAGE_MATRIX.md` (Inputs), `crates/fh6-clusters/src/clusters/sim_input_trace/RESEARCH.md`, PR #18 `PREBUILD.md`, `kits.rs` and the sim_pit_wall manifest.

## 11. Step 1 finished ahead (orch-motorsport, 2026-12-01)

Done before the dash thread starts, so the thread can begin at the board and the assets. Same labels as above: **Cited** (read on 2026-12-01 unless marked), **Measured** (pixel values read from the saved reference images on the PC), **Computed**, **Our reading**. No cargo was run and no other repo file was changed.

### 11.1 Checks and corrections

| Point | Result |
|---|---|
| B2, HP Academy GG Diagram | **Cited, holds:** "With braking at the bottom, drive at the top and cornering horizontally". **Correction:** the page does not say "almost a straight line"; its words are "really a perfectly straight line" between peak braking and peak lateral, for the novice's trace. B2 has them now. |
| B3, colour by speed | **Cited, holds:** "high speeds are shown in orange and red with low speeds in blue". The Interpreter manual's XY graph: "the color of the trace being the gear selected" (p. 31, ref 11). |
| B4, overlay colours | **Cited, holds:** "everything that's shown in colour is for the faster lap and everything that's shown in white is for the slower lap". |
| B9, live scatter | **Cited, holds:** 50 Hz, and "Each plotted value will stay displayed on the screen for a configurable length of time" (MoTeC M1 Tune help, ref 10). |
| B11, ATLAS Scatterplot | **Cited, holds:** grid sizes Fine, Normal, Coarse, Custom; grid lines None, Vertical, Horizontal, All; "Zero Axes: Optional reference lines at X=0 and Y=0"; a colour bar for the Z axis; draw styles include Line Forward Only. |
| Section 4, g-g history | **Cited, holds:** "The first published reference to the g-g diagram was in 1970", and the "vehicle friction circle" sentence (F1technical). |
| Sign convention | **New finding.** The 1984 Formula 1 g-g of Race Car Vehicle Dynamics (ref 9) puts **braking at the top** and accelerating at the bottom; HP Academy, i2 and the ATLAS figure (ref 12, braking to −4 g at the bottom) put braking at the bottom. Both are real conventions. Keep section 4's choice (drive up, braking down, as i2 and ATLAS) and label the axes `ACC` and `BRK` so no driver has to know which. |
| B1, B5, B6, B7 (MoTeC i2 page), FH6 Data Out page, OverTake ACC blog | **Not re-read:** the i2 page returned only its title to the fetcher, and support.forza.net and overtake.gg answered HTTP 403. The 2026-11-28 citations stand; the build thread re-reads them in a browser if it quotes them again. The decoder's own comments agree with the Data Out lines used here (`torque` "states no unit", `tire_temp_*` "states no unit", offsets 236 to 314). |
| i2 Feature Guide, i2 brochure, AiM Q&A, Pi Toolbox product sheet (PDFs) | **Not re-read:** the PDFs are compressed and no PDF text tool is on the PC. Their 2026-11-28 citations stand unchanged. |
| B7, "dark scheme selectable" | **Our reading, now from pictures:** refs 1, 2, 4 and 5 all show i2 with black plot areas, so the dark look is real and common in sim workspaces; whether it is a named "scheme" or per-component colours is still unconfirmed (the brochure is a PDF, above). |
| Section 4, power learning gate | **Correction:** `clutch` is a `u8` in the packet; `Signals::clutch` is the 0 to 1 value (`clutch_pct`). The gate "clutch ≤ 0.1" must read `Signals::clutch`, not the raw byte (raw ≤ 25). Section 4 and the code do. |
| Section 8, recipe | `tools/asset-forge/src/recipes/sim_pit_wall.rs` exists as an empty stub from the code re-cut; the thread fills it and never edits the shared lists. Done on 2026-12-22. |
| LED hardware | **Cited (search excerpts; MoTeC's Zendesk page itself answered 403):** the MoTeC SLM has 8 RGB LEDs set in five engine-speed stages, each stage with an rpm per gear and a colour and intensity per LED; warnings can override shift lights by priority. The SLM-C (club) has fixed colours and uses LED 1 and 8 as warning lights and LEDs 2 to 7 as shift lights (MoTeC CTN0030, M1 Tune guide). No source names the exact default colour order. |

### 11.2 Photos

Saved on the PC in `D:\FH6\dashes\sim_pit_wall\research\references\` (bytes and SHA-256 in `FETCHED.md`, pass 3). Copyrighted: never in the repo.
- `ref_09_f1_1984_gg_diagram.jpg`: Race Car Vehicle Dynamics figure via F1technical (row 9).
- `ref_10_motec_m1_live_scatter_plot.png`: MoTeC's own live Scatter Plot example (row 10).
- `ref_11_motec_interpreter_xy_by_gear.png`: Interpreter manual p. 31, rpm against speed coloured by gear (row 11).
- `ref_12_atlas_scatterplot_display.png`: McLaren ATLAS Scatterplot, g-lat against g-long, coloured by vCar (row 12).
- Still none for rows 7 and 8 (video frames) and 13 (figures inside a PDF). Ref 6 is a photo of a team's data desk, not a screen; it adds nothing to the look.

### 11.3 The benchmark's confirmed look

**Measured** from refs 1, 5, 10 (MoTeC i2 and M1, dark plot areas) and 12 (ATLAS). Hex values are the most frequent pixel values in the named areas.

| Part | MoTeC i2 / M1 | ATLAS (cross-check) |
|---|---|---|
| Plot area | `#000000` | `#000000` |
| Grid | 1 px dotted, about 2 px on and 2 px off, `#4A4A4A` (relative luminance 0.068) | 1 px solid, dark navy `#0D233F` |
| Region outside the current lap (time graph) | `#323232` (0.032) | none seen |
| Plot border and tick marks | thin light grey; axis figures `#F0F0F0` | 1 px light cursor lines `#7D8375` |
| Scatter marks | hollow circles about 7 px across at 1 px stroke, coloured by a third channel on a blue → cyan → green → yellow → orange → red ramp, with a binned key (value and count per bin) at the right | small `+` crosses on a yellow → orange → red ramp, with a colour bar |
| Channel colours | speed `#2F97FF`; G lat `#40FF40`; G long `#2BFFFF`; G combined `#FF6ADA`; ramp stops `#40FFA9`, `#6BFF40`, `#C1FF40`, `#FFEC40` | channel name in light blue |
| Channel legend | a box `#272727` at the plot's top left: name and unit left (`G Lat [G]`), live value right, in the channel's colour | name and live value beside the axis |
| Component title bar | grey gradient `#767676` to `#8E8E8E` (i2); orange `#DF4800` (M1, also the active-panel edge in ref 1) | `#38373C` |
| Type | a Windows UI sans (Tahoma-like) at about 11 to 12 px, proportional figures, no bold; units in square brackets | Windows UI sans, axis figures with two decimals |
| Density | figures are small and right-aligned against the value column; no glow, no gradient fills, no shadows | same |

**Our reading:** the recognisable core is now confirmed and matches section 1's guess: a black square, a fine dotted grey grid, light zero axes, a cloud of hollow marks wider than tall, a channel key in the top-left corner with the name in the channel's colour and the live figure right-aligned, and units in square brackets (`[G]`). Take the grammar, not the fonts: the dash keeps its OFL type (Titillium Web labels, Chakra Petch 500 table figures in tabular mode), and the hue ramp is replaced by the two-role trail of section 5, item 5. The `[G]` bracket units and the top-left channel key are the cheapest true quotes of i2 and are kept. The i2 grid luminance (0.068) sits well under the 20% static cap, so the dotted grid can be copied at that level.

### 11.4 Five-golden inspection

Viewed `tests/golden/images/` BoschDdu 01 to 04, Gt7HoodPro_hood_02, LiquidGlass_02, PorscheAnalog_02, RetroCyber_02, and SimInputTrace_02 (still the scaffold).

| Golden | Must match or beat | Yes/no | Finding |
|---|---|---|---|
| BoschDdu | Tabular figures on a strict grid, one giant gear, data aligned not boxed | match: yes | Its right column (POWER, BOOST, SHIFT) is the model for the table: label left, figure right, unit small. |
| BoschDdu | Housing and LEDs | beat: yes, required | The housing is a grey outline with no carbon or bevel, and unlit LED pods read as flat grey lozenges (visible in 01 and 02). SimPitWall has no housing slab; its LED caps sit in the rendered carbon carrier and unlit caps stay at `revStages.unlitAlpha` 22 or below. |
| BoschDdu | Decoration | beat: yes | The blue wedge under the gear and the G-force ring are decoration and a dial; here nothing sits behind the gear, and G is a real two-axis plot. |
| BoschDdu | Real LED colour stages | match: yes | 04 shows green then amber stages and 03 the violet shift strobe; the same token stages are used here (11.5). |
| Gt7HoodPro (hood 02) | No box around data, shift strip dark until its threshold | match: yes | The table and the g-g sit on black with no tiles; LEDs dark below stage 1. |
| LiquidGlass 02 | True-black separation, nothing lit between elements | match: yes | Between the three columns only `#000000`; no pools or washes behind rank 4. |
| PorscheAnalog 02 | Rendered hardware depth | match: partly | Its rendered bezels set the bar for the LED carrier and the frame edges only. TJX called the merged dash "amater hour" on 2026-12-01, so a golden is not proof of acceptance; copy nothing else from it. |
| RetroCyber 02 | Honest emissive figures | match: yes | Lit figures, nothing glowing that is not data. Its thick bright static outline frame is the burn-in pattern to avoid: SimPitWall frame edges stay under 20% luminance. |
| SimInputTrace 02 | Sibling | NOT ASSESSED | Still a scaffold golden; the skeleton check below uses its catalog brief. |

### 11.5 Kit and prebuild reuse gate

- `KPR1`: yes. `assets/clusters/sim_pit_wall/prebuild/manifest.json` read: `carbon_twill_carrier` (4096² swatch, master on Drive only), `shift_led_32_off` (keys 0, 1, 2) and `shift_led_32_on` (key 0), 40 px at 1:1, `antiglare_matte_grain` (4096² computed master). `sheet.png` viewed.
- `KPR2`: yes. Kit mapping: `Painter` SDF circles, rings and `sd_polyline` for the grid, rings, axes and trail; `sd_polygon` for the 24-point envelope; `anim::Hysteresis` for live digits, `Strobe` and `StrobeClock` for the limiter, `Smoothed` where needed; `Signals` (`g_lat`, `g_long`, `shift_rpm`, `power_unit`, `clutch`) and `SignalSmoother`; `TextStyle::tabular` and `tabular_cell` for every figure; `logo::CarLogo` through the host. No optics, fluid, particles, mesh, pools or bloom are needed.
- `KPR3`: yes. Reuse: `common::ShiftLights` and `shift::draw_pod` / `PodStyle` (14 pods); `hero_gear::HeroGear`; `speed::TabularSpeed`; `race::draw_fixed` and `format_fixed` for table figures with no allocation; `race::DataTile` only if its frameless mode fits the 3-column row (check before writing a new row type); `label::micro_label`, `metric`, `logo_zone`; `ribbon::PathRibbon` for the 48-point curve (129-point limit); `bezel::over_clear` / `level_alpha` for the frame edges; `housing::shown`; `review::STATES`. `review::RACE_PAGE` and `LapTracker` are not on `main` (no match anywhere under `crates/`), so Δ BEST keeps its own distance-indexed buffer (section 4).
- `KPR4`: yes for the plan. Recipes call `hero::mat::anodised` for the frame-edge strip and `hero/sdxl.rs` for the anti-glare macro; the carrier reuses the prebuilt carbon swatch, not a new render.
- `KPR5`: yes, two departures justified. `common::GBall` is not reused for the dot: it plots felt force (`felt_force`, −a) on springs, and this dash plots acceleration with no extra lag (section 4). `common::tyre_slip::TyreSlipQuad` is not reused for the corner circles: it draws a car's four tyres, not four friction circles in a plot's corners.
- `KPR6`, `KPR7`, `KPR9`: NOT ASSESSED (closing review).
- `KPR8`: no, one finding. On `sheet.png` the unlit cap `shift_led_32_off_0` is a mid-grey lens (about 50% grey with bright specular nicks on the collar): drawn as is, 14 static caps would break the 20% static cap and repeat BoschDdu's grey lozenges. Tint it to `inkGhost` at `unlitAlpha` 22 or below, or use the lit sprite's lens over a dark tint. Collar nicks and alpha fringes still need the 1:1 check with `visual-review`.
- Findings: the `shiftLights` tokens allow a linear (left to right) fill only for the `linear16` variant, and `common::ShiftLights` fills outside-in only (`common/mod.rs`, "pods light outside-in"). A 14-pod left-to-right row needs either a fill mode added to the shared `ShiftLights` (a shared-code request to the coordinator) or the level computed in the dash and the pods drawn with `draw_pod`, with the departure written down (11.6).

Not carried over: its sections 11.6 to 11.8, a first board spec with a row of 14 LEDs and two lists for the build chat. Boards r3 to r5c took their place (section 12).

## 12. What the board settled (r5b, 2026-12-22)

Section 9's open points, and two of section 7's ideas, as they stand now:

| Point | Settled |
|---|---|
| Shift lights (section 7, L-A and L-B) | Neither. The 14 LEDs went on board r3, because they were BoschDdu's vocabulary. The revs light a pipe under the curve, in the shared stages (75, 85, 93 and 100% of the shift rpm). No optimal-upshift model is drawn |
| Gear change (section 7, G-A) | Taken: the marker drops at the rpm the new gear lands on, with its share of the engine's best power, and holds for 1.5 s |
| 1, lap and tyre fields | Not drawn. The report's seven rows are the G to each side, under braking and on power, the speed, the power and the boost, each now and at its best |
| 2, band width | max(250, max rpm ÷ 48) rpm |
| 3, full scale of the g-g | 2.0 g, and one step to 3.0 g when an edge passes 1.9 g |
| 4, acceleration and not felt force | Taken; the diagram names its directions ACC, BRK, L and R |
| 6, torque | Not drawn |
| 7, persistence | One car's sheet lasts for the session. It outlives a camera change, because the host builds the dash anew on each one, and it is dropped for another car |
| 8, table paging | None |
| The trace | Rings in the colour of the car's speed, five bands of equal lightness, no red one. One for each place the pen has been, 0.065 g from every other on the 2.0 g scale, in the speed of its last visit; the last 256 places, which is all of a lap |

## Recovered branch checkpoint (historical, not an active ruling)

The current research and latest review rulings above govern. These exact branch-side conflict sections are retained for development continuity; any superseded board geometry or instructions remain archival and no visual acceptance is implied.

### Recovered section 1

````markdown
| B2, HP Academy GG Diagram | **Cited, holds:** "With braking at the bottom, drive at the top and cornering horizontally". **Correction:** the page does not say "almost a straight line"; its words are "really a perfectly straight line" between peak braking and peak lateral, for the novice's trace. Fix the quote in B2. |
````

### Recovered section 2

````markdown
| Section 4, power learning gate | **Correction:** `clutch` is a `u8` in the packet; `Signals::clutch` is the 0 to 1 value (`clutch_pct`). The gate "clutch ≤ 0.1" must read `Signals::clutch`, not the raw byte (raw ≤ 25). |
| Section 8, recipe | `tools/asset-forge/src/recipes/sim_pit_wall.rs` exists as an empty stub from the code re-cut; the thread fills it and never edits the shared lists. |
````

### Recovered section 3

````markdown
### 11.6 Board spec (cockpit envelope 1440 × 560)

Origin at the envelope centre, x right, y down, layout px. Every number is **Computed** from the brief's sizes; **Our reading** for the board, open to the direction check.

**Skeleton: three columns on one 300 px band.** Left the g-g square, centre the gear stack, right the table; the LED row and the power-curve rev bar run across the top. Nothing scrolls and nothing spans the bottom.

| Element | Rank | Box (x0, y0 to x1, y1) or centre | Detail |
|---|---|---|---|
| LED row | 1 | (−380, −272) to (380, −240) | 14 caps Ø32, centres x = −364 + 56 i, gap 24; carbon carrier 792 × 44 behind, (−396, −278) to (396, −234), 1 px lit rim under 20% |
| Power-curve band | 3 | (−520, −232) to (520, −186) | 48 bands over 0 to max rpm; curve 1.5 px line, area under it at 12% of `primary`; plain bar until 3 bands hold data |
| Rev bar fill | 3 | (−520, −192) to (520, −186) | 6 px, 72% of `primary` (family rule); upshift marker 1 px tick to the band top, `91%` tag cap 12 |
| Rev numerals | 5 | baseline y −166, cap 14 | every 1,000 rpm (2,000 above 12,000), Titillium Web 600, 25% |
| Gear | 1 | centre (0, −60), cap 200 | Saira Condensed 800 (brief); spans y −160 to 40 |
| Speed | 2 | centre (0, 120), cap 100 | Saira Condensed 600, tabular, 3 cells ≈ 258 px; spans y 70 to 170 |
| Speed unit | 5 | baseline y 202, cap 16 | `KM/H` or `MPH` |
| Logo zone | 5 | (−80, 222) to (80, 262) | 160 × 40 so a square emblem is 40 px, not 15 |
| g-g square | 4 | (−670, −110) to (−370, 190), centre (−520, 40) | Ø300 at 2.0 g full scale, 75 px per g; rings at 37.5, 75, 112.5, 150 px, 1 px; dotted i2 grid every 0.5 g; zero axes 1 px; 24 sectors of 15° |
| g-g dot and trail | 4 | inside the square | dot Ø10 filled; trail 32 points over 500 ms, 1.5 px, fading to 0; odd gears `primary`, even `secondary` |
| Envelope | 4 | inside the square | closed 24-point polygon, 1.5 px; growth edge 2 px `accent` for 1.5 s, tag `+0.04 g` cap 14 just outside the rim at the sector angle |
| Corner tyre circles (after check C) | 5 | r 24 at (±124.3, ±124.3) from the square's centre | 1 px rings, no fill (section 4: max r 25.74) |
| g-g key and axis labels | 5 | key at the square's top left, cap 12; `ACC` top, `BRK` bottom, `L` and `R` at the sides | `G LAT [G]` style units, as i2 |
| Table header | 5 | y −128 to −117, x 370 to 690 | `CHANNEL`, `LIVE`, `MAX`, cap 11; one 1 px rule under it at 15% |
| Table rows | 4 | 7 rows from y −110 to 190, pitch 42.86 (300 ÷ 7), so the table's height equals the square's | label left at x 370 (Titillium Web 600 caps, cap 13); live right-aligned at x 600 (Chakra Petch 500 tabular, cap 24); MAX right-aligned at x 690 (cap 15) |
| Rows | | | `LAT G L`, `LAT G R`, `BRK G`, `ACC G`, `TOP SPD`, `PEAK PWR`, then `Δ BEST` in a race or `BOOST` in free roam |

Checks (**Computed**): left margin 50 and right margin 30 inside ±720; top margin 6 above the carrier, bottom margin 18 under the logo. `PEAK PWR` at 1,000 hp: live 4 cells of 20.6 px = 82 px fits between x 510 and 600; MAX 4 cells of 12.9 px = 52 px fits in its 90 px column. Gear `10` at cap 200 is about 250 px wide, inside the centre column (x −350 to 350).

**LED behaviour (from 11.1 and the tokens):** fill left to right, as a single strip like the SLM's shift LEDs 2 to 7, in the token stages `go` `#2BE37A` from 0.75, `caution` `#FFB020` from 0.85, `warning` `#FF2D3A` from 0.93 of shift rpm, the whole row `shift` (`#978DFC` default) at shift rpm, strobe at 10 Hz on the limiter; 0 ms attack, ≤ 50 ms release, 120 rpm hysteresis. With the learned curve (section 7, L-A) the same three stages are spread from 90% of peak power to the optimal upshift. The colour order is the repo's token order; no source names MoTeC's default order. This left-to-right fill is the dash's own; BoschDdu fills outside-in and SimInputTrace's brief asks for a green, red, blue sim-wheel order.

**Luminance caps** (relative luminance on the C1, `visual-review`):
- Rank 1 and 2 (gear, speed, lit LEDs): full.
- Rank 3 (rev fill 72% of `primary`; curve line at most 35%; curve area at most 12%).
- Rank 4 (g-g dot, trail, envelope, table live figures): at most 35%; table MAX figures at most 20%; the growth highlight in `accent` at most 35%, steady.
- Rank 5 and everything static (grid, rings, axes, frame edges, labels, unlit caps): at most 20%, the i2 grid near 7%.
- Zen tier hides the table; the g-g keeps only the dot and envelope.

**Told apart (skeleton):**
- Against `SimInputTrace`: its brief puts gear at (0, −110) with speed to its right, 16 LEDs on 780, and a 1000 × 170 scrolling trace window across the bottom at (0, 110). Here the gear is at (0, −60) with speed under it, 14 LEDs on 760, a 300 × 300 square on the left and a table on the right, and nothing scrolls or spans the bottom.
- Against `BoschDdu`: no housing slab, no wedge behind the gear, no G ring, no alarm-lamp columns; a two-axis plot and a 7-row table instead of tiles; LEDs fill left to right, not outside-in.
- Against `Gt7HoodPro` and `Gt7CockpitPro`: acceleration on labelled axes, not a felt-force puck.

### 11.7 What the build thread can skip

- The benchmark choice and the reading of refs 1 to 5, 10 and 12 (11.3); the colour and grid values are measured.
- Fetching the reference images (rows 1 to 6 and 9 to 12 are saved).
- Re-checking the HP Academy, M1 Tune, ATLAS and F1technical citations (11.1).
- The five-golden inspection (11.4) and `KPR1` to `KPR5` of the reuse gate (11.5).
- The starting numbers for the Penpot board (11.6) and the maths of section 4.

### 11.8 What it still must do

- Fix the B2 quote and the clutch gate (11.1) where they are used.
- Decide the token question for a 14-pod linear fill (a `linear14` note, or a justified departure), and tint the unlit LED sprite (`KPR8`).
- Draw the Penpot board first, from 11.6, and post it; then the two library gaps of section 8 (anodised frame-edge strip on Blender, anti-glare macro on ComfyUI with a raw-material prompt, `KPR9`) through `asset-forge` and the GPU lock.
- Wait for check C before the corner tyre circles, Δ BEST, torque and the airborne gate leave their fallbacks.
- Run `KPR6` to `KPR9`, the visual review, the panel and the merge gate as usual.
````
