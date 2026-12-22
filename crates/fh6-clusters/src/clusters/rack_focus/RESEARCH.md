# RackFocus: research note

Build #58, catalog row 38, Motorsport category, Target `concept`, Race Dash family, views cockpit and hood, new dash. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here from cited or repo values with the inputs and numbers shown (`python3 -I` with numpy). **Our reading** is a conclusion drawn for this dash, open to the direction check. "Unconfirmed" marks what step 1 must still check. Telemetry fields marked "decoded, offset confirmed at check C" are read by the decoder since main 60c99c9 and wait only for the real-game check at the PC.

## 1. The benchmark

**Benchmark: a Cooke S4/i cine prime (the 50 mm at T2 is used for the numbers below) performing a rack focus.** The dash borrows a lens behaviour, not a car display, so the benchmark is the lens and what its image does while focus or iris moves. What makes it recognisable:
1. **An eight-leaf iris.** The S4/i has "an eight-leaf linear module iris assembly" with a range of T2 to T22 (300 mm: T2.8) (**Cited**, [Cooke S4/i brochure 2017](https://www.afcinema.com/IMG/pdf/9/6/b/cooke_s4i-brochure-2017.pdf)). A slightly closed 8-blade diaphragm draws octagonal bokeh, and the same lens is "smooth" at full aperture (**Cited**, caption of the Canon 85 mm figure in [Wikipedia: Bokeh](https://en.wikipedia.org/wiki/Bokeh)). So the defocused highlight of a Cooke is an octagon while stopped down and close to a disc at T2 (**Our reading**; that the S4/i iris leaves the beam fully at T2 is unconfirmed).
2. **The "Cooke Look".** Cooke's own words: "a smooth roundness and dimensionality to the picture" (**Cited**, brochure). In practice that means a gentle roll-off from sharp to soft rather than a hard cut between planes (**Our reading**; step 1 should compare frames on [cookeoptics.com/cooke-look](https://cookeoptics.com/cooke-look/)).
3. **The focus scale.** "Two opposing focus scales, metric and footage", "Every index mark is labelled", more marks at close focus, and a focus rotation to the minimum-distance stop of 270 to 340 degrees by lens (**Cited**, brochure). The long throw is what lets a focus puller land a rack exactly.
4. **Breathing.** Breathing is the change of field of view when focus changes; it "will noticeably change the composition of the shot" during a rack, and higher-quality cine lenses are designed to reduce it (**Cited**, [Wikipedia: Breathing (lens)](https://en.wikipedia.org/wiki/Breathing_(lens))). The brochure does not state the S4/i's breathing (**Cited** by absence); its value is unconfirmed.

**The grammar it performs.** A rack focus shifts the focal plane between two subjects and with it the audience's attention; the speed is set by the action, the camera move and the tone; the best rack is "hidden inside the action" and lands when the action lands, never after it (**Cited**, [The Black and Blue, rack focus timing](https://www.theblackandblue.com/2012/09/12/rack-focus-timing/)). This is the dash's whole idea: the hard cornering is the action, and the rack is hidden inside it.

**Better real target?** None found that beats a real cine lens. A specific film shot was considered (The Graduate, 1967, is often cited for its racks) but no source read here describes its timing, so a shot is a weaker, unmeasurable benchmark (**Our reading**).

## 2. Reference photos

No image bytes could be saved from the cloud session; every item is listed for the PC to fetch.

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Ray diagram for the blur circle of a subject at S2 with focus at S1 | unknown (figure "Lens and ray diagram for calculating the circle of confusion diameter") | [Wikipedia: Circle of confusion](https://en.wikipedia.org/wiki/Circle_of_confusion) |
| 2 | Point too close, in focus and too far | unknown (lead figure) | same |
| 3 | Octagonal bokeh of a slightly closed 8-blade iris, smooth at full aperture | unknown (Canon 85 mm figure) | [Wikipedia: Bokeh](https://en.wikipedia.org/wiki/Bokeh) |
| 4 | Heptagonal bokeh, 7-blade iris at f/2 | unknown | same |
| 5 | Cooke S4/i barrels and the opposing metric and feet scales | unknown (brochure photos) | [Cooke S4/i brochure](https://www.afcinema.com/IMG/pdf/9/6/b/cooke_s4i-brochure-2017.pdf) |
| 6 | S4/i specification table (T-stops, rotation, close focus) | none (table) | same |
| 7 | Cooke Look example frames | unknown | [Cooke Look](https://cookeoptics.com/cooke-look/) |
| 8 | Cooke depth-of-field chart | none (chart) | [Cooke DoF chart](https://www.afcinema.com/IMG/pdf/3/c/d/cooke-cinematography-lens-depth-of-field-chart.pdf) |
| 9 | Video stills: a rack hidden in a door closing; a reveal rack on a dolly | unknown (video) | [The Black and Blue](https://www.theblackandblue.com/2012/09/12/rack-focus-timing/) |
| 10 | Interactive thin-lens depth-of-field figure | none (applet) | [Stanford CS178](https://graphics.stanford.edu/courses/cs178/applets/dof.html) |
| 11 | Post-process polygonal-aperture bokeh figures | unknown | [McIntosh, Riecke, DiPaola 2012](https://diglib.eg.org/handle/10.1111/v31i6pp1810-1822) |
| 12 | The seven real clusters tested for speedometer reading time | unknown | [Ružić et al. 2025](https://www.mdpi.com/2076-3417/15/4/1879) |

Drive `references` folder: [rack_focus/references](https://drive.google.com/drive/folders/1VvHH6-K0hvesUl8aMA7RZY8REDKMJOX9) (holds `SOURCES.md`).

## 3. How the real thing behaves, with motion notes

The lens's behaviour mapped to each dash state (**Our reading** unless marked):

| State | Lens or crew behaviour | What the dash does |
|---|---|---|
| Start-up | The puller checks marks before the take | First `race_on` 0 to 1 only: plane 2 starts soft (σ 8 px) and racks in over 500 ms (`motion.durations.long`) while gear and speed are live from frame 1. A rack in, never a sweep of data |
| Idle | Deep focus, everything readable | All planes sharp, σ 0; plane 2 at its 10% dimming step |
| Cruise | Same | Same; the light azimuth and parallax follow g_lat |
| Pull to the limiter | Focus is held on the subject | No rack is triggered by rpm; pods fill per car and per gear; ranks 1 to 3 never touched |
| Limiter | Not a lens event | Only the shift strip strobes, 10 Hz at 50% duty (3 on / 3 off at 60 fps), 2 Hz sine breath in reduced-flash (**Cited**, repo `data/design_tokens.json` `motion.limiterStrobe`) |
| Gear change | A quick rack between two subjects | The outgoing gear defocuses and shrinks (token motion: 50 ms to 0.92) while the incoming glyph is sharp from its first frame (scale from 1.12, 24 px slide, fast spring; **Cited**, tokens `motion.gearChange`) |
| Braking | The action the rack hides in | Brake ≥ 0.35 starts the rack out: plane 2 σ 0 to 8 px over 300 ms on emphasized decelerate, Cubic(0.05, 0.7, 0.1, 1.0) (**Cited**, [Flutter Material easing](https://api.flutter.dev/flutter/material/Easing/emphasizedDecelerate-constant.html) and tokens) |
| Drift, lateral G | Same | Combined G ≥ 0.85 g starts or holds the rack out; release below 0.5 g for 400 ms and never before 1.2 s after entry |
| Reverse, neutral | No lens analogue | Gear shows R in `warning`, N in ink at reduced alpha (family practice); no rack |
| Shut-down, pause | Cut | FH6 sends no data in menus, pauses, replays or rewinds (**Cited**, [FH6 Data Out](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation)); the host hides the dash; on return the rack state resets to sharp |

**Rack timing.** No source read here gives a number for a "typical" rack; the craft source sets the speed by the action and warns that a slow rack across empty depth leaves "excruciating few seconds or even half-seconds" with nothing in focus (**Cited**, The Black and Blue). So the brief's 300 ms is fast for cinema but right for this use, because it rides the braking onset, which is the action (**Our reading**). The rack back in on corner exit has no action to hide in; make it slower than the rack out, 500 ms (`long`), so the returning tiles do not pop into peripheral vision (**Our reading**). Step 1 can count frames on reference 9 to confirm.

**Breathing during the rack.** See section 4: honest breathing for this geometry is under 1%, and an iris pull has none.

## 4. The maths and physics

**Thin-lens blur circle** (**Cited**, [Wikipedia: Circle of confusion](https://en.wikipedia.org/wiki/Circle_of_confusion)): c = A · |S2 − S1| ÷ S2 · f ÷ (S1 − f), with A = f ÷ N the aperture diameter, focus at S1 and the subject at S2; equivalently c = |S2 − S1| ÷ S2 · f² ÷ (N(S1 − f)). Exact for a paraxial thin or symmetric lens. Rewritten in diopters (D = 1/S) with the image distance v = f S1 ÷ (S1 − f): **c = A · v · |1/S1 − 1/S2|** (**Computed**, algebra of the same formula).

**Catalog row check** (**Computed**): f = 50 mm, N = 2, S1 = 5 m, S2 = 2.5 m gives c = 2500 ÷ (2 × 4950) × 1 = **0.2525 mm**. The row is right.

**Disc to Gaussian** (**Computed**): a uniform disc of radius R has per-axis variance R²/4 (Monte Carlo on a unit disc: 0.2498), so the Gaussian with the same second moment has σ = R/2 = **c/4**. The row's σ = c ÷ 4 is the second-moment match. Other conventions exist: a rule of thumb ties σ to half the pillbox size (**Cited**, [Columbia depth-from-defocus monograph](https://cave.cs.columbia.edu/Statics/monographs/Depth%20from%20Defocus%20FPCV-3-4.pdf); the extracted text garbles the symbol, so whether it means the radius or diameter is unconfirmed). Keep c/4 and say why.

**Three planes, one camera** (**Computed**, 50 mm at T2, A = 25 mm, focus on plane 0 at S0 = 1.000 m, v = 52.63 mm):

| Plane | Depth | Dioptric offset from plane 0 | c at T2 | σ = c/4 in 4K px | Parallax |
|---|---|---|---|---|---|
| 0 (gear, speed, pods) | 1.000 m | 0 | 0 | 0 | 0 |
| 1 (60-segment bar) | 1.0909 m | 0.0833 D | 0.1096 mm | **4.00** | ±2 px |
| 2 (tiles, lamps) | 1.200 m | 0.1667 D | 0.2193 mm | **8.00** | ±4 px |

The scale is 0.006853 mm of sensor per 4K px, chosen so plane 2 lands on the brief's 8 px; it equals a 26.3 mm wide sensor across 3840 px, a Super 35 class format (**Computed**; the format class is **Our reading**).

**The key identity** (**Computed**): a camera shift t moves a plane's image by t · v · |ΔD| relative to plane 0, and the blur diameter is A · v · |ΔD|. So **parallax ÷ blur diameter = t ÷ A** for every plane. The brief's parallax (plane 1 ±2 px, plane 2 ±4 px) therefore fixes plane 1 at half of plane 2's dioptric depth, and an honest lens gives plane 1 σ = 4 px whenever plane 2 has 8 px. The brief keeps plane 1 sharp. That is not optically consistent; see section 9, item 1. The ±4 px parallax equals a virtual camera shift of 25 × 4 ÷ 32 = 3.125 mm.

**Which mechanism, honestly** (**Computed**): c is linear in |1/S_f − 1/S|, so a pure focus pull cannot keep plane 0 sharp in both states while plane 2 goes from 0 to 8 px; at best a split focus halves the blur. The mechanism that does exactly what the brief draws is an **iris pull with focus held on plane 0**: c ∝ A, so σ2 = 8 × 2 ÷ N px: T22 0.73 px, T16 1.0, T8 2.0, T4 4.0, T2 8.0. Rest is the pinhole limit (σ = 0). Animate A = A_max · e(t) with e the eased progress, which keeps σ linear in A and the ratio σ1 : σ2 = 1 : 2 at every frame. Cinema "racks" are named after focus, so the dash may keep the name; the maths is the iris pull (**Our reading**).

**Breathing** (**Computed**): for a unit-focusing thin lens, the image scale is S ÷ (S − f). Refocusing from 1.2 m to 1.0 m enlarges the image by 1.0088, a 0.87% change; the brief's 0.97 would need a 50 mm racked from infinity to 1.67 m. Breathing also scales the whole frame, never one plane. An iris pull has no breathing at all. At 0.97 the corner of a 1400 px plane 2 moves 700 × 0.03 = 21 px; at 0.99 it moves 7 px. Peripheral vision is drawn by motion, which is the brief's own risk "the focus change itself drawing the eye" (**Our reading**). Recommend 0.99 labelled as a stylised breath, or none.

**Defocus conserves light** (**Computed**): blur spreads energy and does not remove it, so the 35% dimming is a grade, not optics. Blur alone already lowers stroke peaks a lot. Peak of a stroke of width w under a Gaussian of σ = 8 px is erf(w ÷ (2√2 σ)):

| Stroke width | Gaussian peak | Disc (c = 32 px) peak | Gaussian peak × 0.35 |
|---|---|---|---|
| 3 px | 0.149 | 0.119 | 0.052 |
| 5 px | 0.245 | 0.198 | 0.086 |
| 8 px | 0.383 | 0.315 | 0.134 |
| 12 px | 0.547 | 0.466 | 0.191 |

A 5 px tile numeral at 8.6% of its sharp luminance has effectively vanished, which is the brief's first risk. Recommend dimming to 70% (5 px stroke at 17%), or no extra dimming (**Our reading**).

**Is a Gaussian a fair stand-in for the disc?** For text and thin strokes, yes: the peaks differ by about 20% (table) and the second moments match. A Gaussian defocus model fits within 1% MAE for small defocus, up to 10% depth variation at the focused depth (**Cited**, [Saadat 2026, arXiv 2601.04779](https://arxiv.org/abs/2601.04779)); plane 2 sits 20% deeper, outside that range, so the disc is the truer kernel here. The difference shows on small bright points: a point under the disc is a flat coin of peak 1/(πR²) = 0.00124 with a hard rim, under the Gaussian a blob of peak 1/(2πσ²) = 0.00249, twice as bright and rimless (**Computed**). The hard-rimmed coin is what reads as "lens". Recommendation: Gaussian for the tile layer, plus true octagon or disc coins only for the few bright point features of plane 2 (corner-tick ends, unlit lamp lenses), from a computed iris kernel (section 8). Polygonal-aperture bokeh can be done as a post-process at game cost (**Cited** by title, [McIntosh, Riecke, DiPaola 2012](https://diglib.eg.org/handle/10.1111/v31i6pp1810-1822); method details unconfirmed).

**Brief correction, performance line** (**Computed**): "half-res 720×260, separable 9-tap Gaussian, σ 8 px" undersamples. σ 8 full-res px is σ 4 at half res; 9 taps reach ±4 texels, ±1σ, 68.3% of the mass, which renders a box-like blur with visible edges. ±3σ needs 99.7%: 25 taps at half res, or 13 taps (7 bilinear fetches) at quarter res (360×130, σ 2). Use the quarter-res target or the mip chain the brief already names. The catalog's perf line needs fixing.

**Tests to assert without a GPU** (**Computed**): c(50 mm, N 2, 5 m, 2.5 m) = 0.2525 mm; σ = c/4; with the three-plane table, σ0 = 0, σ1 = 4.00, σ2 = 8.00 at full rack and 2.00, 4.00 at e = 0.5; parallax ÷ blur diameter = t/A for both planes; breathing 1.0 m against 1.2 m = 1.0088; the rack state machine: enter at |G| ≥ 0.85 or brake ≥ 0.35, leave only after |G| < 0.5 and brake < 0.35 for 400 ms continuously and at least 1.2 s after entry.

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Rack trigger | `acceleration_x`, `acceleration_z` via `Signals::g_lat`, `g_long`; `brake` | verified | combined G = √(g_lat² + g_long²); state machine in section 4 |
| Top rim light, 18/255 crescent | g_lat, g_long | verified | light azimuth on the light spring |
| Plane parallax 0 / ±2 / ±4 px | g_lat | verified | identity of section 4 keeps blur and parallax consistent |
| 10 slim pods, strobe | `current_engine_rpm`, `engine_max_rpm` | verified | `Signals::shift_rpm`, per-car, per-gear thresholds, 0 ms attack |
| Gear | `gear` | verified | `Gear` enum; outgoing glyph defocuses, incoming never |
| Speed | `speed_ms` | verified | `Signals::unit`, 0.6 hysteresis on the last digit |
| 60-segment bar, per-car numerals | rpm, max, `engine_idle_rpm` | verified | numerals every 1000, 500 below 6000 max, 2000 above 16000 |
| G-ball tile | g_lat, g_long | verified | ÷ 9.80665 |
| Inputs tile | `accel`, `brake` verified; `clutch`, `hand_brake` | decoded, offset confirmed at check C | 0 to 255 to 0 to 1 |
| Tyre quad: temperatures | `tire_temp_*` | decoded, offset confirmed at check C | unit not stated by FH6 (repo note: Forza titles have sent °F); bands set after check C reads a cold start |
| Tyre quad: grip use | `tire_combined_slip_*` | decoded, offset confirmed at check C | normalised: 0 full grip, above 1.0 loss of grip (**Cited**, FH6 Data Out) |
| Laps tile | `current_lap`, `last_lap`, `best_lap`, `lap_number`, `race_position` | decoded, offset confirmed at check C | seconds, 0.0 when not applicable (**Cited**); tile hidden in free roam; fallback timer from `timestamp_ms` |
| Δ best | `current_lap`, `best_lap`, `distance_traveled` | decoded, offset confirmed at check C | best lap stored as time against lap distance in a fixed table; Δ = current − t_best(d). Exact game times; only the interpolation is ours |
| LIM lamp | rpm, max | verified | rpm ≥ 0.99 × max |
| FUEL lamp | `fuel` | decoded, offset confirmed at check C | 0 to 1 (**Cited**); lit below 0.10; hidden if the value never changes in a session (family rule: no lamp that can never light) |
| SPIN lamp (MODEL) | `tire_slip_ratio_*` of the driven wheels by `drivetrain_type`, `accel` | decoded, offset confirmed at check C | any driven |ratio| > 1.0 with throttle > 0.2 for 100 ms |
| LOCK lamp (MODEL) | `tire_slip_ratio_*`, `brake` | decoded, offset confirmed at check C | any |ratio| > 1.0 with brake > 0.2 for 100 ms; sign convention unconfirmed |
| TYRE lamp | `tire_temp_*` | decoded, offset confirmed at check C | any tyre over the hot band once the unit is known |

**Lamps that can now be real.** The brief "synthesises" TC and ABS. FH6 still sends no assist or intervention state, so a lamp named TC or ABS would claim an intervention the dash cannot see. The slip it would act on is now in the packet: the normalised slip ratio, where above 1.0 means loss of grip (**Cited**, FH6 Data Out). So draw **SPIN** and **LOCK** from driven-wheel and braked-wheel slip, labelled MODEL in the handover, never TC and ABS (**Our reading**). With the game's TC on, SPIN will rarely light, which is the truth. The family spec's TC threshold "rear slip > 0.15" reads as a raw ratio; in FH6's normalised units 0.15 is near full grip, so the spec needs about 1.0 (**Computed** from the cited definition; the lead should report it for `docs/design/families/race-dash.md`). The "synthesised distance-based delta" is no longer synthesised: it is the game's lap timer against its own distance.

### What the game cannot send
Each dropped part with its **bold replacement** (R = recommended). Nothing is faked; anything modelled carries MODEL.
1. **TC and ABS intervention state.** **R: SPIN and LOCK lamps from slip (MODEL, above).** Second: per-wheel grip pips in the tyre quad that turn `warning` past 1.0, so lock and spin show where they happen.
2. **Sector splits, track sections** (FH6 has no track ordinal and no sectors, **Cited**). **R: Δ best by distance** on the laps tile. Second: **focus-puller's marks**: each lap logs the distances where the rack fired (brake ≥ 0.35) as engraved ticks on a short distance scale in the laps tile; on the next lap the coming mark slides towards a witness line, like marks on a follow-focus disc. Exact from `distance_traveled` and the trigger.
3. **Oil and water temperature and pressure, warnings and service messages.** **R: the tyre quad** (temperatures and grip use, decoded). Second: an engine LOAD readout, torque ÷ the car's learned peak torque (`torque`, decoded; fallback P × 60 ÷ (2π rpm)).
4. **Lens metadata of the benchmark** (focus distance and T-stop, as smart cine lenses report them). **R: an engraved focus scale** along the slab's lower edge, metric numerals 1.0, 1.1, 1.2 m at the three plane depths, with a witness mark that travels from plane 2's mark to plane 0's as the rack runs; driven by the rack state, so by telemetry. Second: a T-stop readout ("T22" at rest to "T2" racked), honest to the iris-pull model.
5. **Navigation, ADAS, media of the brief's references** (Lucid Gravity Zen, BMW Panoramic iDrive shy tech; not checked here, unconfirmed). **R: the shy idea itself**: plane 2 recedes and black OLED takes its place; no content is invented for the space. Second: `normalized_driving_line` (decoded, meaning unverified) as one hairline tick under the bar, showing which side of the line the car runs.

**User-changeable parts** (**Our reading**): trigger G and brake thresholds and the hold (`config.extra`, per the brief's "user thresholds in the OSD"), the rack depth (σ max 4, 8 or 12 px), dimming (100%, 70%, 35%), breath scale on or off, bokeh shape (octagon or disc), the numeral font through `display` and `text`, and all colours through palette roles.

## 6. Edge cases

1. **Glance safety, the basis of the trigger.** NHTSA's guidelines ask that a task need glances away from the road of 2 s or less, 85% of them 2 s or less, and 12 s cumulative; glances over 2 s are correlated with higher crash and near-crash risk, and instrument gauges and telltales are out of scope as primary displays (**Cited**, [78 FR 24818](https://www.federalregister.gov/documents/2013/04/26/2013-09883/visual-manual-nhtsa-driver-distraction-guidelines-for-in-vehicle-electronic-devices), [US DOT summary](https://www.transportation.gov/briefing-room/us-dot-releases-guidelines-minimize-vehicle-distractions)). Reading an analog speedometer takes about 0.5 to 1.2 s, a bus driver's mean speedometer glance is 0.65 s, and ISO 15005 caps transport-information glances at 1.5 s (**Cited**, secondary, in [Ružić et al. 2025](https://www.mdpi.com/2076-3417/15/4/1879)). Our reading: in hard cornering and braking the eyes belong on the apex, the cluster is seen only peripherally, and only large, high-contrast items survive that; hence plane 0 stays sharp and plane 2 recedes. The 1.2 s hold is about one speedometer read, so at most one transition falls inside any glance. ISO 15008 sets legibility requirements for in-vehicle displays; its numbers were not read (paywalled, unconfirmed).
2. **Lit alarms stay sharp.** A lit lamp is pulled to plane 0 depth for its lit time (σ 0, full luminance); it is the subject now.
3. **Car-dependent G.** 0.85 g is hard for a road car and routine for a race car on slicks, which would keep plane 2 soft most of a lap (**Our reading**; per-car grip in FH6 unconfirmed). Recommend the threshold as 75% of the car's learned combined-G 95th percentile, floor 0.6 g, cap 1.2 g, with 0.85 g until 30 s of driving are learned; reset on `car_ordinal` change.
4. **Max rpm 0 or tiny, idle near max.** Guard `shift_rpm.max(1.0)` and (max − idle) ≥ 1; hide pods and bar numerals, keep gear and speed.
5. **12,000+ rpm and diesels at 4,500.** Numeral step from the max (section 5); the 60 segments stay.
6. **EVs.** Single gear, no idle: the bar runs from 0; the rack is G-driven and works unchanged.
7. **Reverse, neutral, gear above 10.** `Gear::from_raw` maps anything above 10 to N (repo, `crates/fh6-kit/src/cluster.rs`); note it in the handover.
8. **Units.** Speed from `Signals::unit`; any power readout from `Signals::power_unit` (hp or kW).
9. **Limiter bounce of about 50 rpm a frame.** Hysteresis on the bar's top segment and LIM lamp; the rack is not rpm-driven.
10. **Spikes and crashes.** A combined G above 3 g for under 50 ms, or `smashable_vel_diff` > 0 (decoded, meaning unverified), is an impact: do not rack on it.
11. **Airborne.** G falls near 0, the rack releases by the normal rule; the landing spike is gated by item 10.
12. **Stale or paused stream.** The host hides the dash; the rack state resets to sharp, so it never resumes blurred.
13. **Reduced-flash mode.** The rack is not a flash: with the 1.2 s hold it can change at most 0.83 times a second, below the 3 Hz rule (**Computed**). Still, in reduced-flash run the rack at 500 ms each way and dim only to 85%.
14. **Palette extremes, random palettes.** A blurred bright `secondary` spreads over a large area; cap plane 2's blurred luminance so its mean never exceeds its sharp mean (defocus conserves light, section 4).
15. **Font swap.** Blur is independent of the face; tabular figures keep tile widths fixed so the sharp and soft states align.
16. **Cockpit and hood.** Hood: the slab widens to 1760×400 and the tiles move to the wings (brief); the wing tiles are furthest from the gaze, so they rack first, 50 ms ahead of the centre (**Our reading**).
17. **Colour-only cues and colour vision.** SPIN, LOCK, FUEL, LIM and TYRE carry text; Δ best carries a sign and an arrow as well as the `go` and `warning` roles.

## 7. Signature moments

**Limiter.** Only the pod strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode (**Cited**, tokens).
- **A (recommended): the strip is the subject.** At the limiter nothing else changes; the pods stay on plane 0, sharp, while plane 2 stays at whatever focus the corner set. Honest and quiet.
- **B: lens flare discipline.** The strobing pods are point sources, so on plane 2 (if racked out) their reflection in the slab's crescent shows as eight-sided coins that hold steady and never flash. Risky: a second lit area near the strip; the flash audit must pass.

**Gear change.**
- **A (recommended): the rack between two subjects.** The outgoing glyph goes soft (σ 0 to 6 px) and shrinks to 0.92 in 50 ms as it fades; the incoming glyph is sharp from its first frame on the fast spring, from 1.12 with the 24 px slide (tokens). Exactly the puller's job: the new subject is never soft.
- **B: the witness mark.** The focus scale's witness mark (section 5, item 4) ticks one detent per gear, like a follow-focus gear clicking.
- **C: the breath.** Instead of the 0.92 scale, the outgoing glyph breathes by 0.99 while it defocuses (honest breathing, section 4); subtler, maybe too subtle at 250 cap.

**The rack itself.** Rack out rides the braking onset (300 ms, emphasized decelerate); rack in on exit at 500 ms; the iris-pull maths keeps σ1 : σ2 = 1 : 2 if plane 1 is allowed to blur.

## 8. What it needs from the 4K library

The pre-build kit: none. PREBUILD.md on `origin/claude/project-thread-ib67x9` lists RackFocus among the dashes that are "procedural only by their briefs", `kits.rs` has no `rack_focus` entry, and no `assets/clusters/rack_focus/prebuild/manifest.json` exists (**Cited**, repo).

Shared parts to reuse: `assets/glass/blue_noise_128.png` (dither for the blur and dim ramps, against banding on black); fonts `assets/fonts/saira-condensed` and `titillium-web` (MSDF atlases by the kit); SimPitWall's kit sprites `shift_led_32_off` and `shift_led_32_on` (40 px at 1:1, PR #18 branch) as a stand-in if the slim pods are round.

CLUSTER_PROMPT requires at least one bespoke ComfyUI and one bespoke Blender asset in every dash, which the brief's "procedural only" does not meet, so:
- LIBRARY GAP: obsidian volcanic-glass macro texture, 4096×4096 seamless, ComfyUI SDXL base plus refiner; the slab face seen only in its 18/255 crescent and the 1 px rim (organic glass surface, a fit for SDXL).
- LIBRARY GAP: polished obsidian swatch, 4096×4096 seamless with normal and rough/metal/height passes, conchoidal micro-relief, Blender; the slab's rim and crescent highlight at the rest key and two G-swing azimuths.
- LIBRARY GAP: eight-leaf iris aperture kernels, 256×256 each, at T2 (disc), T2.8, T4, T5.6 and T8 (octagons rounding as they open), CPU exact computed; the bokeh coins of section 4. The S4/i leaf curvature is unconfirmed, so the T2 kernel is a disc.
- LIBRARY GAP: slim 34 px LED lens pod sprite, off and on, at the rest key and two swing keys, Blender; the brief's 10 slim pods, a size the brief states, unlike the 40 px round LED in the SimPitWall kit.

Layout-dependent (not gaps): the slab outline and its dimensions, the tile frames and the focus-scale engraving, all sized by the board.

## 9. Departures and open questions for the board

1. **Plane 1 sharp is not optically honest.** With the brief's ±2 / ±4 px parallax, a real lens blurs plane 1 by half of plane 2. Options: (a) plane 1 blurs to 4 px (breaks "ranks 1 to 3 never touched" if the bar is rank 3); (b) plane 1 moves to plane 0's depth, parallax 0, and the slab has two depths, not three; (c) plane 1 keeps ±0.5 px parallax and blurs to 1 px, almost sharp. Recommend (c): three depths stay visible and the maths holds.
2. **Iris pull, not focus pull.** Section 4 shows only an iris pull keeps plane 0 sharp while plane 2 goes 0 to 8 px. Keep the name, use the iris maths; say so on the product page.
3. **Scale 0.97 is not breathing.** Recommend 0.99 or none (section 4).
4. **Dim 35% makes tiles vanish.** Recommend 70% (section 4).
5. **Blur kernel and taps.** Gaussian at quarter res with 13 taps, octagon coins for bright points; correct the catalog's perf line.
6. **Trigger by car.** Learned threshold, section 6 item 3.
7. **Lamps renamed SPIN and LOCK**, MODEL; family spec threshold to about 1.0 normalised.
8. **Rack in slower than rack out** (500 against 300 ms), because the exit has no action to hide in.
9. **Distinct from siblings.** SimPitWall owns the friction circle and the analysis table; Gt7ModularTripod owns translucent panels and thin lines; BoschDdu owns the arched display and machined housing. RackFocus owns depth: no frame, three optical planes, and the only dash where data recedes by defocus. It must not grow a G-envelope or panels. Δ best also appears on SimPitWall's table, so here it lives inside a tile, never as a row.
10. **Anticipating the corner.** `normalized_ai_brake_difference` (decoded, meaning unverified) could start the rack before the driver brakes, as a puller watches rehearsals. Leave it out until check C explains the field.

## 10. Sources

Optics and lenses
- https://en.wikipedia.org/wiki/Circle_of_confusion
- https://en.wikipedia.org/wiki/Bokeh
- https://en.wikipedia.org/wiki/Breathing_(lens)
- https://www.afcinema.com/IMG/pdf/9/6/b/cooke_s4i-brochure-2017.pdf
- https://cookeoptics.com/cooke-look/
- https://www.afcinema.com/IMG/pdf/3/c/d/cooke-cinematography-lens-depth-of-field-chart.pdf
- https://graphics.stanford.edu/courses/cs178/applets/dof.html
- https://arxiv.org/abs/2601.04779
- https://cave.cs.columbia.edu/Statics/monographs/Depth%20from%20Defocus%20FPCV-3-4.pdf
- https://diglib.eg.org/handle/10.1111/v31i6pp1810-1822
- Not read, for step 1: Kingslake, Optics in Photography, ch. 5 Depth of Field (https://www.spiedigitallibrary.org/ebooks/PM/Optics-in-Photography/5/Depth-of-Field/10.1117/3.43160.ch5); Ray, Applied Photographic Optics.

Focus pulling
- https://www.theblackandblue.com/2012/09/12/rack-focus-timing/

Glance safety and HMI
- https://www.federalregister.gov/documents/2013/04/26/2013-09883/visual-manual-nhtsa-driver-distraction-guidelines-for-in-vehicle-electronic-devices
- https://www.transportation.gov/briefing-room/us-dot-releases-guidelines-minimize-vehicle-distractions
- https://www.mdpi.com/2076-3417/15/4/1879
- https://www.iso.org/standard/62784.html (ISO 15008, not read)

Telemetry and motion
- https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation
- https://api.flutter.dev/flutter/material/Easing/emphasizedDecelerate-constant.html
- Repo: `program/phases/07-cluster-factory/CATALOG.md`, `data/design_tokens.json`, `docs/design/families/race-dash.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, PREBUILD.md and `kits.rs` on `origin/claude/project-thread-ib67x9`.

## 11. Step 1 started ahead (orch-motorsport, 2026-12-01), paused

Started ahead of the dash thread by the Motorsport orchestrator and paused by the coordinator's pace rule before it was finished. Same labels as above; "Cited" here means read again on 2026-12-01. Nothing above this section was changed: where this section differs, this section wins. No cargo was run and no other repo file was changed.

### 11.1 Checks and corrections (done)

| # | Claim | Checked against | Result |
|---|---|---|---|
| C1 | Section 4: c = A · \|S2 − S1\| ÷ S2 · f ÷ (S1 − f), and the N form | Wikipedia, Circle of confusion | Confirmed, both forms. **Cited** |
| C2 | Section 1: 8-blade bokeh caption | Wikipedia, Bokeh | **Corrected wording.** The caption says the polygons come from "the 8-bladed aperture diaphragm being slightly closed"; it does not say "smooth at full aperture". The disc at T2 stays **Our reading**. The 7-blade caption ("at f/2") is confirmed. **Cited** |
| C3 | Section 1: breathing "will noticeably change the composition of the shot"; cine lenses reduce it | Wikipedia, Breathing (lens) | Quote confirmed. **Corrected:** the article says "some, often higher-quality, lenses" are designed against it, not cine lenses as such. **Cited** |
| C4 | Section 3: emphasized decelerate = Cubic(0.05, 0.7, 0.1, 1.0) | Flutter API page | Confirmed. **Cited** |
| C5 | Section 1 and 3: rack speed set by the action, "hidden inside the action", "excruciating few seconds or even half-seconds" | The Black and Blue | Confirmed, all three. The page gives no durations. **Cited** |
| C6 | Section 1, item 2: the Cooke Look | cookeoptics.com/cooke-look | The page now says "a sharp, subtle, smooth rendering that provides dimensionality, high contrast", with a soft fall-off out of focus and soft low-contrast flares. **Cited** |
| C7 | Section 1: S4/i brochure (eight-leaf iris, T2 to T22, 270 to 340 degrees) | afcinema.com PDF | **Not re-read:** HTTP 403. The 2026-11-28 citation stands. |
| C8 | Brief reference: "BMW Panoramic iDrive shy-tech" | BMW Group newsroom, CES 2025 release | **Corrected.** In BMW's words shy-tech is the steering wheel: "the relevant buttons are illuminated to highlight available functions". Panoramic Vision "reflects visible information from A-pillar to A-pillar onto a black printed surface in the lower section of the windscreen", with the most important driving information in the driver's line of sight on the left. So the borrowed idea is "lit only when available" (the shy lamps) and "information on a black band", not a receding display. **Cited** |
| C9 | Brief reference: "Lucid Gravity Zen theme" | InsideEVs (Lucid design head quoted), owner forum | **Corrected.** Lucid's own words found are "digital detox": the Gravity "reduces your display so only the essential information needed for driving". "Zen" is an owner name, unconfirmed by Lucid. No official image of the reduced display was found. **Cited** (press quote) |
| C10 | Brief reference: GT7 "Race Info Only" | GT7 online manual, GamePur guide | The manual page returned only its title to the fetcher. A third-party guide says "Race Info Only" removes the bottom HUD and leaves standings, lap count and track map in the top corners. The label is unconfirmed in the official manual. **Cited** (secondary) |

### 11.2 Kit facts found (done, from the code at head `b25c52cd`)

- K1. **The kit already blurs a layer.** `Painter::layer(LayerOptions::blurred(σ))` (`crates/fh6-kit/src/scene.rs`, `painter.rs`); the renderer picks a pyramid level `blur_level(σ) = ceil(log2(σ ÷ 2))`, at least 1 (`renderer.rs`), so σ 4 runs at half resolution and σ 8 at quarter resolution, at 2 texels each. `fs_blur` in `post.wgsl` takes 17 taps 0.75 texel apart (±6 texels, ±3σ at 2 texels). So the catalog's "13 taps at quarter resolution" is already met by the kit and needs no dash shader. The blur is clipped to the layer's drawn bounds (`blur_region`). **Cited** (repo). The comment over `fs_blur` still says "9 bilinear taps": stale, a note for the kit owner.
- K2. **The pyramid has a floor and steps** (**Computed**, a simple model of the 5-tap downsample and the bilinear upsample; to be measured on a render): any σ > 0 shows about 1.3 px of blur at level 1; requested 4.00 gives about 4.2 px, 4.01 about 4.7 px (level 2); 8.00 about 8.4 px, 8.01 about 9.5 px (level 3). A rack animated on the raw σ would pop at its start, at σ 4 and at its end. Fix in the dash, no kit change: ask for σ_req = √(σ_t² − v), with v ≈ 1.4 px² at level 1 (σ_t up to 4.17) and 6.4 px² at level 2 (σ_t up to 8.39), and below σ_t 1.4 cross-fade the sharp and blurred copies of the plane for those frames.
- K3. **The easing is front-loaded** (**Computed**, the cubic solved per frame at 60 fps): emphasized decelerate over 300 ms puts σ2 at 3.8 px after one frame and 5.9 px after three, close to a cut. `emphasized` (0.2, 0, 0, 1) gives 0.3, 1.6, 3.3 px over the first three frames and 8 at frame 18. For the rack in over 500 ms, decelerate drops σ2 from 8 to 5.2 in one frame; `emphasized` drops it to 7.9. Proposal for the board: `emphasized` both ways, 300 ms out, 500 ms in.
- K4. **Smoothed G cannot gate impacts.** `Signals::g_lat` and `g_long` pass a 60 ms smoother (`SignalSmoother`, `cluster.rs`); a 4 g spike of 50 ms still reads about 2.3 g, over the 0.85 g trigger (**Computed**). The impact gate of section 6, item 10 must read the raw `lateral_g()` and `longitudinal_g()`; the trigger itself may use the smoothed values.
- K5. **Shared lamp code still has the old TC threshold:** `common::race::TC_REAR_SLIP = 0.15` and `ABS_FRONT_SLIP = 0.08`. SPIN and LOCK must not call `tc_condition` or `abs_condition`; they need their own 1.0 thresholds (normalised slip). **Cited** (repo)
- K6. `common::ShiftLights` fills outside-in, landing on the centre pair for an even count: that is the Race Dash family signature, so the 10 pods can reuse it unchanged. `PodStyle` unlit alpha is 22/255, under the 0.20 cap; the prebuilt 40 px LED sprite of SimPitWall is not needed. `TachBar::with_segments(60, gap)` takes 60 segments (max 120). **Cited** (repo)
- K7. No `assets/clusters/rack_focus/` exists; `tools/asset-forge/src/recipes/rack_focus.rs` is the empty stub; PREBUILD.md lists RackFocus as procedural only. **Cited** (repo)
- K8. Whether bloom on a blurred layer blooms the sharp or the blurred light was not checked: NOT ASSESSED.

### 11.3 Photos (saved, not yet viewed)

Saved in `D:\FH6\dashes\rack_focus\research\references\`, bytes and SHA-256 in `FETCHED.md` pass 3. Copyrighted: never in the repo. None has been opened with Read yet.
- `ref_03_bokeh_8_blade_canon85.jpg`, `ref_04_bokeh_7_blade_heptagon.jpg` (Wikimedia, rows 3 and 4).
- `ref_05` to `ref_08_cooke_look_00N.png` (Cooke Look example frames, row 7).
- `ref_09` to `ref_12_bmw_…jpg` (BMW press: Panoramic iDrive, Panoramic Vision personalisation and configuration, 3D head-up display).
- `ref_13_lucid_gravity_wheel_display.jpg`: only 213 × 120, too small to use.
- Rows 1 and 2 (Wikimedia SVG thumbnails) failed: the server returned an HTML page.

### 11.4 What is left

- View every saved photo and say what the board takes from each.
- Fetch rows 1 and 2 again (the SVG at `upload.wikimedia.org`, rasterised locally), a usable Lucid Gravity driver-display image, and a GT7 "Race Info Only" screenshot.
- The 5-golden inspection (`DESIGN_BAR.md` §1): not started.
- The rest of the reuse gate (KPR1 to KPR5 written out in the house format; K1 to K7 above are its inputs).
- The board spec for the cockpit (1440 × 560, y −320 to +240) and hood (1760 × 400, y −220 to +180), with the open choices below, and the skeleton against BoschDdu, SimInputTrace and SimPitWall.
- Open for the board and the direction check: the catalog line makes plane 1 blur half as much as plane 2 (σ 4 at peak), while the brief keeps ranks 1 to 3 untouched; if the 60-segment bar is rank 3 the two conflict. The pod size: "10 slim 34 px pods" read as 34 px lens height (under the 42 px strobe cap) and about 60 px wide to meet the 720 px row span, unconfirmed.

Sections 11.5 to 11.8 were added on 2026-12-08 by the Motorsport orchestrator, finishing the items of 11.4. Same labels. Read again that day: every photo of 11.3 (opened with the Read tool at its saved size), the five golden images named in `DESIGN_BAR.md` §1, `crates/fh6-clusters/src/review.rs` (state 04), `tools/asset-forge/src/prebuild/kits.rs` (the new `rack_focus` entry, uncommitted in this worktree) and the board specs in the `RESEARCH.md` §11 of `BoschDdu`'s neighbours (`SimInputTrace`, `SimPitWall`, `Gt7ModularTripod`, `Gt7CockpitPro`; `BoschDdu` has no board numbers in its note, so its skeleton is read from its golden and its `RESEARCH.md`). No cargo was run.

### 11.5 Photos (opened; what the board takes from each)

Fetch results are in `FETCHED.md`, pass 4 (nothing new saved). All saved photos are copyrighted: they stay out of the repo.

| Ref | What it shows (read from the image) | What the board takes |
|---|---|---|
| ref_03 Canon 85 mm bokeh | Overlapping eight-sided coins in many colours on black, each with a slightly brighter edge than its middle | The coin shape for the bright points of plane 2 (corner-tick ends, unlit lamp lenses): an octagon with a faint bright edge, drawn in ink only. Not the colours. **Our reading** |
| ref_04 heptagon bokeh | A sharp bark and leaves against a soft green field; pale seven-sided coins, low contrast on the bright field | The roll-off from sharp to soft is gradual, and the coins are weak on a bright field. On OLED black they will be stronger, so the coin peak is capped (11.8, item 12). The shape is a heptagon, so it is a lesson in softness only |
| ref_05 Cooke Look 001 | A performer reaching to camera: face sharp, hands in front slightly soft, a white window behind soft and still readable as three panes | Shapes survive a moderate blur. Plane 2 at σ 8 must keep the tile frames and numeral widths readable, which is why dimming goes to 70% and not 35% |
| ref_06 Cooke Look 002 | Crew with a cine camera on a hazy field, dark figures lit from behind by a low sun | The look of the tool, and a rim of light on dark silhouettes: the model for the 1 px rim and the crescent on black. Nothing else |
| ref_07 Cooke Look 003 | A sharp face in a pink room, wall lamps behind as soft round glows, hue kept | The soft plane keeps its hue and its brightness; it is soft, not dark. Same finding as ref_05 for the dimming step |
| ref_08 Cooke Look 004 | Night street, a sharp face, city lights as soft coins, the dark parts staying black | Bright points on black become coins and the black stays black: the exact behaviour of plane 2's few bright points on OLED. The tile areas must not turn grey |
| ref_09 BMW Panoramic iDrive | A long black band across the dash, a few small lit items at the left in the driver's line, sparse, orange accents | Data on black, lit only where needed; large empty black is allowed when the lit items are placed by the gaze. Not the orange, not the band |
| ref_10 BMW personalisation | A row of small tiles, active ones lit with a thin top line, inactive ones dim | The muted look for tiles that await data: the "awaits check C" style of 11.8 (dim frame, label, no value). Not the touch UI |
| ref_11 BMW 3D HUD | The band in focus, the steering wheel in the near foreground out of focus; speed with a small unit, green only for the active assist | A real photograph with a defocused foreground plane next to a sharp readout: the target look of plane 2 beside plane 0. Green only by exception, as in the tokens |
| ref_12 BMW config | A showroom with a wide black band and blue light strips along the dash | Only the black band. The blue strip is a static bright line, which the OLED rule (DESIGN_BAR §4) forbids as chrome |
| ref_13 Lucid wheel display | 213 × 120: too small to read | Nothing. Skipped, as instructed |

Fetches: the Lucid Gravity reduced display and the GT7 "Race Info Only" screen returned no image (press text only; one 403; one title-only page). So the board has no real image of either. Their ideas stay as the text findings C9 and C10 of 11.1: Lucid's "reduces your display so only the essential information needed for driving" and GT7's "Race Info Only" hiding the bottom HUD. **Cited** (secondary, 11.1).

### 11.6 Five-golden inspection (`DESIGN_BAR.md` §1)

Opened at golden size from `tests/golden/images/`: `LiquidGlass_04_drift_braking`, `PorscheAnalog_02_mid_cruise`, `BoschDdu_04_drift_braking`, `Gt7HoodPro_hood_03_redline_strobe`, `RetroCyber_02_mid_cruise`. Findings only. **Our reading**.

- `LiquidGlass`. Does well: every instrument stands alone on true black with clear black between them; the light is in the figures, not in a panel; the rim is a thin physical highlight. RackFocus must match: black between the planes' parts, a rim that is a light and not a stroke. Must not copy: glass lenses, refraction, the blue ribbon, rounded pill panels (the glass rule does not apply to this family).
- `PorscheAnalog`. Does well: material depth (the metal rims catch the light), one clear hero (gear in a boss), strong figure contrast at a glance. RackFocus must match: the pods and the rim read as physical objects with a highlight, not flat fills. Must not copy: round dials, a needle, the five-gauge row.
- `BoschDdu`. Does well: a strict grid, tabular figures, labels small and grey, values large and white, one blue accent, lit LED caps with visible dark unlit lenses. RackFocus must match: the grid discipline and the unlit pods being visible as lenses at 22/255. Must not copy: the arched housing, the 2-6-2 brow with side lenses, the PEDALS / ENGINE column panels, the wedge behind the gear.
- `Gt7HoodPro`. Does well: hood legibility with black keylines and no box, a compact bar, the gear and speed as a pair with a clear divider, nothing lit that is not needed. RackFocus must match: the hood view keeps black keylines round the gear and speed and a black `Pool` behind them; no box. Must not copy: the swept red bar, the red gear tile, the boost dial.
- `RetroCyber`. Does well: unlit segments have visible form, so the dash reads as hardware even when dark; lit segments glow with a believable bloom. RackFocus must match: the 60 unlit bar segments keep form at under 0.20 luminance. Must not copy: the scanlines, the ghost 7-segment numerals, the cyan, the stepped chevron.

### 11.7 Reuse gate (pre-Penpot)

Inputs: K1 to K8 of 11.2, the library gaps of section 8, and one new fact: `tools/asset-forge/src/prebuild/kits.rs` now has a `rack_focus` entry (uncommitted in this worktree). It adds the key `RackFocus`, build 58, an obsidian ComfyUI texture `obsidian_volcanic_glass` (seed 580001), a Blender swatch `polished_obsidian` (a coated dielectric, roughness 0.05) and two Blender sprites, `slim_pod_34_off` and `slim_pod_34_on`: a 58 × 32 lens in a 64 × 38 black-chrome collar, 76 px canvas, the off sprite rendered with the swing keys and the on sprite without. `ORDER` lists `rack_focus` after `z_nismo_sport`; the doc comment no longer lists RackFocus as procedural only.

### Kit & Prebuild Reuse Gate
- `KPR1`: yes. Prebuild: `assets/clusters/rack_focus/` does not exist yet and there is no `prebuild/manifest.json`; the kit entry that will generate it is in `kits.rs` as above. `PREBUILD.md` line 25 still lists RackFocus as "procedural only by their briefs": that line is now stale and the coordinator, who owns the file, must drop RackFocus from it. The Drive folder `rack_focus\prebuild\` was not checked (the Drive app was not mounted); `D:\FH6\dashes\rack_focus\masters\` is empty.
- `KPR2`: yes. Kit: `Painter::layer(LayerOptions::blurred(σ))` and the pyramid (K1, K2, with the σ_req correction); `anim::Easing::cubic_bezier(0.2, 0, 0, 1)` for `emphasized` (K3); `Spring`, `Smoothed`, `Hysteresis` for the rack state machine and the light; `Strobe` / `StrobeClock` for the limiter; `Pool` for hood legibility; `shape::SegmentedBar` or `common::tach::TachBar` for the 60 segments; `shape::Outline` for corner ticks; `noise` / blue-noise dither `assets/glass/blue_noise_128.png` against banding in the blur and dim ramps. Not used: bloom on the blurred layer (K8, NOT ASSESSED), glass, fluid, particles, mesh, scrim code.
- `KPR3`: yes, with one open point. Reuse `common::ShiftLights` and `shift::draw_pod` / `PodStyle` (10 pods, K6), `hero_gear::HeroGear`, `speed::TabularSpeed`, `tach::TachBar::with_segments(60, gap)`, `race::{DataTile, TileFormat, draw_fixed, AlarmLamp}` for the tiles and lamps (frameless tiles with corner ticks: check `DataTile` before writing a new tile type), `gball::GBall`, `tyre_slip::TyreSlipQuad`, `signed_bar::SignedBar` for the inputs tile, `label::{micro_label, logo_zone, metric}`, `housing::shown` (no housing: the dash sets none), `review::{ReviewState, STATES, sequence_frame}`. Not used: `race::tc_condition` / `abs_condition` (K5: SPIN and LOCK have their own 1.0 thresholds). `review::RACE_PAGE` and `LapTracker`: still not on this checkout (the only hits are notes in other dashes), so the laps tile and Δ best keep their own distance-indexed buffer.
- `KPR4`: yes. The sprites and swatch are built from `hero::geom::Outline::rrect`, `hero::part::Part::extrude`, `hero::mat::{polished, metal::BLACK_CHROME, led_cap}` and the existing `tile` and `tex` helpers of `kits.rs`; no hand-rolled bpy and no ad-hoc ComfyUI graph. Shared prebuilds: no `kinetic_liquid_metal` or `liquid_glass` map is needed (no metal studio, no glass). `recipes/rack_focus.rs` is still the empty stub; it should call the kit entry.
- `KPR5`: yes, three departures, each justified. (1) The iris kernels (octagon coins, section 4 and 8 gap 3) are CPU maths in the dash, deferred in the kit entry: a coin is a shape, not an image, so no asset is needed; the maths goes into the unit tests, and `docs/specs/optics.md` is only touched if the kernel is added to the kit. (2) The σ_req correction and the cross-fade below σ 1.4 (K2) live in the dash, not the kit. (3) The pod sprite is 32 px high where the brief and the name say 34 (see Findings).
- `KPR6`, `KPR7`: NOT ASSESSED (closing gates).
- `KPR8`: NOT ASSESSED for the new assets: none has been rendered. At 1:1 the thread must check: the obsidian tile for seams and for fake conchoidal rings that read as a pattern; the pod sprites for the alpha fringe at the collar and the lens edge. Both sprites are used at 58 × 32 and under, so a fringe of 1 px shows.
- `KPR9`: yes (prompt only). The obsidian prompt is "macro photograph of polished black obsidian volcanic glass, faint conchoidal fracture ripples and subtle flow banding, near black, flat top-down view, even diffuse light, seamless tileable texture". It names no gauge, dial or numeral, and its negative list has `text` and `seams`. The 1:1 check of the raw SDXL tile is still to do.
- Findings:
  - Library gap 1 (obsidian texture): closed by the kit, pending the 1:1 vet. The texture is seen only in the 18/255 crescent, so a tile with strong relief will show as a pattern at that luminance; the thread should check it at 18/255.
  - Library gap 2 (polished obsidian swatch): closed for the rest key. The brief of section 8 asked for two G-swing azimuths; the kit entry says the swing is the kit's light (`swatch ... the G-swing azimuths are the kit's light`), which fits the crescent being drawn by the kit. Acceptable, as long as the crescent is not a baked texture.
  - Library gap 3 (iris kernels): not closed, by design (CPU, in the dash).
  - Library gap 4 (slim pod sprite): closed with two differences from section 8. The lens is 58 × 32, not 34 high (the sprite and its use line say "34"); and `slim_pod_34_on` is rendered without swing keys, so the lit pod cannot lean to the light as the unlit one does. Smallest fix: make the lens 58 × 34 inside a 64 × 40 collar (the strobe cap is 42 px, so 40 passes), and decide on the board whether the lit pod needs swing keys (the lit pod's own glow dominates, so no is acceptable).
  - `kits.rs` is also an edit outside this dash's folder: the coordinator should confirm who owns the commit.
  - `PREBUILD.md` line 25: drop RackFocus from the "procedural only" list.

### 11.8 Board spec (drawn offline as an SVG)

The board is one SVG per view at 3840 × 2160 frame pixels, black `#000000` background, text outlined, 1 unit = 1 frame pixel. Local coordinates below are px about the view's anchor, x right, y down; frame = anchor + local. Cockpit anchor (1920, 1835), hood anchor (1920, 1760). All numbers are **Our reading**, to be confirmed on the board; glyph widths are estimates (Saira Condensed digit about 0.5 em, cap about 0.7 em) and are measured on the board with the real font.

**Choices that decide the board**
1. **Plane 1: RESEARCH §9 option (c).** Plane 1 (the 60-segment bar) takes ±0.5 px parallax and blurs to σ 1.0 px at full rack. Reason: it keeps three visible depths, keeps the bar readable (rank 3, "ranks 1 to 3 never touched" holds to within 1 px), and it is the most the iris-pull maths allows without breaking the identity parallax ÷ blur diameter = t/A against the catalog's σ1 : σ2 line (honest ratio would be 4 : 8; (c) is a stated stylisation, labelled so in the handover).
2. **Iris-pull corrections win:** 13-tap quarter resolution is already the kit's blur (K1); scale 0.99 or none (the board draws none: scale 1.0); plane 2 dims to 70%; SPIN and LOCK, never TC or ABS; σ_req = √(σ_t² − v) (K2); `emphasized` easing, 300 ms out and 500 ms in (K3).
3. **Unverified fields (decoded, offset confirmed at check C): tyres, laps, fuel, slip lamps.** The board draws their slots in a muted "awaits check C" style and shows no value, no number and no colour for them: the tile frame (corner ticks), the label, and the tag `AWAITS CHECK C` (Titillium Web 600, cap 12, `inkGhost` 16/255 … `inkLabel` 120/255, never above 0.20 luminance). Lamps SPIN, LOCK, FUEL, TYRE are drawn unlit with their labels and the same tag in the lamp row's caption. Reason: the layout still needs reviewing and the slots must exist, but a number or a lit lamp on the board would claim a reading the decoder has not shown in the real game (root `AGENTS.md` rule 1; the packets cover only the `mock-udp` fields). Drawn in full: gear, speed, pods, the bar (rpm, max, idle), the G-ball (verified g_lat and g_long), the inputs tile with throttle and brake only (accel and brake verified; clutch and hand brake left out), and the LIM lamp (rpm, verified).
4. **State shown: 04 `drift_braking`** (from `review.rs`): rpm 7100, gear 3, 74 mph, throttle 0.30, brake 0.62, g_lat −0.96, g_long −0.58. Combined G = √(0.96² + 0.58²) = 1.122 g, over 0.85, so the rack is out. Plane 2 at σ 8 px, 70% light, offset −4 px in x (g_lat is negative; the sign convention is to be settled at the build: **Our reading**); plane 1 σ 1 px, offset −0.5 px; plane 0 sharp. 7100 ÷ 8680 (the max of state 03) = 82%: 49 of 60 bar segments lit; pods: 2 lit each side of the 10 (outside in) in `go`, the rest unlit at 22/255 (the build computes the real count from the per-car, per-gear thresholds).
5. **Racked-in reference** on the same frame: the same state with every σ = 0, offsets 0, plane 2 at 100%. Cockpit: reference slab at anchor (1920, 1215) above the working slab at (1920, 1835). Hood: reference at (1920, 1260) above the working slab at (1920, 1760). Each carries a board-only caption `REFERENCE: RACKED IN` at its top left, Titillium Web cap 20, 25% ink, outside the slab; the caption is not part of the dash.
6. **Palette:** INK `#F4F7FB`, `warning` `#FF2D3A`, `caution` `#FFB020`, `go` `#2BE37A`, `shift` `#2F6BFF`; units `inkMuted` (158/255), labels `inkLabel` (120/255), unlit `inkGhost` (16/255) or 22/255 for the pods. The bar fill is INK at 72% (the palette's `primary` role is not set on the board). Brake is `warning`, throttle `go`. At state 04 no lamp is lit and no `shift` colour appears (the limiter is state 03).
7. **Fonts:** Saira Condensed for every value (gear 800; speed and tile numerals 600, tabular); Titillium Web 600 for labels, units and tags.

**Cockpit.** Envelope x −720 to +720, y −320 to +240. The slab is 1400 × 500, x −700 to +700, y −290 to +210 (30 px margin top and bottom inside the envelope). Frame: x 1220 to 2620, y 1545 to 2045.

| Part | Local x | Local y | Size and detail |
|---|---|---|---|
| Rim (no frame) | −660 to +660 along the top, arcs r 28 to the corners | −290 | 1 px, `light`-driven, at most 0.20 luminance static, the one line that implies the slab |
| Crescent | −700 to +700 | −290 to −220 | segment of an ellipse rx 700, ry 70 under the rim, 18/255, biased to the light azimuth (state 04: to the left); the obsidian texture shows only here |
| Pods (10) | −356 to +356, pitch 72 | −262 to −222 (collar 40 high, lens 34; kit sprite as it is: 64 × 38 and 58 × 32) | plane 0; unlit 22/255; outside in; 0 ms attack; strobe on its own clock; row 712 wide |
| Logo zone | +480 to +640 | −262 to −222 | 160 × 40, plane 0, brand logo or the driver's name |
| Gear | centre −470 (a single digit −559 to −381; `10` −648 to −292) | −200 to +50 (baseline +50) | cap 250, Saira Condensed 800, INK, plane 0. State 04: `3` |
| Speed | right edge −20, 3 cells −260 to −20 | −62 to +50 (baseline +50) | cap 112, Saira Condensed 600 tabular, plane 0. State 04: `74` |
| Speed unit | right edge −20 | baseline +76, cap 18 | `MPH` or `KM/H`, Titillium Web 600, `inkMuted` |
| Lamps (5) | −690 to −58: starts −690, −562, −434, −306, −178, each 120 wide, gap 8 | +90 to +130 | order SPIN, LOCK, FUEL, TYRE, LIM; label cap 14 plus an 8 px lens at the left; plane 2; unlit; SPIN, LOCK, FUEL, TYRE carry the tag in the caption `AWAITS CHECK C` (cap 12, baseline +142); LIM drawn as live, unlit at state 04 |
| Tile frames (4) | +60 to +350 and +370 to +660 | −200 to −50 and −30 to +120 | each 290 × 150, plane 2, frameless: four corner ticks (1 px, arms 14 px, at most 0.12 luminance) |
| Tile 1, laps | in +60 to +350 | −200 to −50 | label `LAP` cap 13 at (+76, baseline −180); value area +76 to +334, −166 to −96 left empty; tag `AWAITS CHECK C` baseline −66. Free-roam fallback to trip distance is the build's, not drawn |
| Tile 2, tyres | in +370 to +660 | −200 to −50 | label `TYRES` cap 13 at (+386, −180); four slots 64 × 34 at x +402 and +498, y −160 and −112 (FL, FR, RL, RR), outline only 1 px at 0.12; tag baseline −66 |
| Tile 3, G-ball | in +60 to +350 | −30 to +120 | label `G` cap 13 at (+76, −10); ball ring Ø108 centre (+130, +45), inner ring Ø54, cross hairs 1 px, all at most 0.20 luminance; dot Ø10 at (g_lat −0.96, g_long −0.58) by the `GBall` mapping (full scale 1.5 g, 36 px per g); value `1.12` cap 30 Saira 600 at right edge +334, baseline +60, unit `g` cap 13 beside it |
| Tile 4, inputs | in +370 to +660 | −30 to +120 | label `INPUT` cap 13 at (+386, −10); two bars 22 × 90 at x +402 and +442, y +4 to +94, fills from the bottom: throttle 30% `go`, brake 62% `warning`; values `30` and `62` cap 26 at x +486 (left aligned), baselines +40 and +90; bar labels `THR` and `BRK` cap 12 at baseline +112 |
| 60-segment bar | −660 to +660 | +150 to +164 | plane 1; 60 cells of 18.07 with gaps of 4 (pitch 22.07); lit to 82% (49 cells), INK 72%; unlit 22/255; rank 3; no scale, ±0.5 px parallax, σ 1 px |
| Bar numerals | along the bar, at rpm ÷ max × 1320 − 660 | +172 to +188 (cap 16) | every 1000 (500 below a 6000 max, 2000 above 16000), Saira Condensed 600 tabular, `inkLabel`; with max 8680: 0 to 8 |

Checks (**Computed**): the lamp row ends at −58 and the tiles begin at +60, so no part crosses the middle column; gear `10` is 52 px inside the slab edge; the pod row is 712 against a 720 span; the gear to speed distance is about 210 px (under 460); the tile frames are 290 × 150 and a 4-digit power figure is not drawn here. Every part sits inside the slab and the slab inside the envelope.

**Hood.** Envelope x −880 to +880, y −220 to +180; the slab is the whole envelope, 1760 × 400. Frame: x 1040 to 2800, y 1540 to 1940. The scrim is forced to 0%; the gear and speed carry 2 px black keylines and a black `Pool` behind them (the `Gt7HoodPro` finding); no box.

| Part | Local x | Local y | Size and detail |
|---|---|---|---|
| Rim | −820 to +820 along the top, arcs r 28 | −220 | 1 px, same rules as the cockpit |
| Crescent | −880 to +880 | −220 to −150 | ellipse segment rx 880, ry 70, 18/255 |
| Pods (10) | −356 to +356, pitch 72 | −208 to −168 | as the cockpit |
| Gear | centre −200 (`10`: −322 to −78) | −152 to +28 (baseline +28) | cap 180, Saira Condensed 800, plane 0 |
| Speed | right edge +300, 3 cells +60 to +300 | −62 to +28 | cap 90 (the minimum is 84), tabular; unit cap 16, baseline +50, right edge +300 |
| Lamps (5) | −296 to +296, each 112 wide, gap 8 | +50 to +82 | cap 14, plane 2, as the cockpit; the tag baseline +94 |
| 60-segment bar | −420 to +420 | +100 to +112 | 60 cells of 11.05 with gaps of 3, plane 1 |
| Bar numerals | along the bar | +118 to +132 (cap 14) | as the cockpit |
| Logo zone | −80 to +80 | +136 to +176 | 160 × 40, plane 0 |
| Left wing tiles | −850 to −470 | −186 to −36 (laps) and −16 to +134 (tyres) | each 380 × 150, plane 2, corner ticks; contents as the cockpit tiles, scaled to the width |
| Right wing tiles | +470 to +850 | −186 to −36 (G-ball) and −16 to +134 (inputs) | same |

Checks: the pods are at least 114 px from the wing tiles (356 to 470); the bar ends 50 px from them (420 to 470); the logo zone is 4 px above the slab's lower edge, so the thread may lower the bar numerals by 4 px if the board shows it tight. The hood tiles are furthest from the gaze, so they rack first, 50 ms ahead (11.8 inherits section 6, item 16).

**What stays the same between the two views:** the planes, the pods and bar sizes, the rim and crescent, the rack rules and the state. **What differs:** the tiles move from the right half to the two wings; the gear and speed centre on the middle column; the slab widens to 1760 × 400.

**Rank and luminance caps** (relative luminance, `visual-review`): gear, speed and lit pods: full (rank 1 and 2); lit bar 72% INK (rank 3); tile values at 70% light at state 04, at most 35% when quiet (rank 4); everything static (rim, crescent, corner ticks, unlit pods and segments, labels, tags, cross hairs): at most 0.20 (rank 5).

**Skeleton against the siblings** (so that no two share a skeleton). RackFocus: no frame; gear and speed pair at the left, a 2 × 2 tile block at the right, the 60-segment bar as a floor across the bottom, the pod row on top. Hood: gear and speed in the middle, tiles on the wings, the bar as the floor.

| Sibling | Its skeleton | RackFocus differs by |
|---|---|---|
| `BoschDdu` | arched display low in the gap, a 2-6-2 brow plus side lenses, PEDALS / G-FORCE and ENGINE / SPEED columns, a housing | no housing and no arch; the pods are one flat row of ten slim pods; no lens columns; no edge panels; tiles are frameless with corner ticks, in a 2 × 2 block |
| `SimInputTrace` | gear at (0, −110), speed to its right, 16 LEDs on 780, a 1000 × 170 scrolling window across the bottom, 3 live bars | gear at x −470 and not centred, 10 pods, a 60-segment bar as the floor and not a scrolling window, nothing scrolls |
| `SimPitWall` | three columns: a 300 × 300 g-g square on the left, the gear stack in the middle, a seven-row table on the right; 14 round LEDs; a power-curve band | the gear is at the left, the right is a 2 × 2 block of four tiles (not a table), no g-g square, no power-curve band, 10 slim pods not 14 round LEDs, G only as a small ball inside a tile |
| `Gt7ModularTripod` | a three-pod trapezoid, a tick strip, translucent panels and thin lines, two big dials | no trapezoid, no dials, no panels, no tick strip; depth is defocus, not translucency |
| `Gt7CockpitPro` | a 95-tick arch, a pod, the suggestion tile, two slots, grip lamps, a tyre chip | no arch, no suggestion tile, no pod; the lamp row is under the speed and not in the corners |

Two shared traits are intended and named: the family's outside-in pod fill (also `BoschDdu`'s) and `GBall` (also in the GT7 dashes). Outside-in at the limiter makes RackFocus resemble `BoschDdu` there; the difference is the slim pods on plane 0 and no housing, and the board should keep the pod row visibly unlike Bosch's brow (one straight row, 72 px pitch, no centre group). **Open for the direction check:** whether to keep outside-in (the family rule) or follow the left-to-right choice that `SimPitWall` records as a risk of two dashes looking alike (`SimPitWall` §9, L-B); this note keeps the family rule.

**Open for the board:** the pod size (11.7: 34 against 32 px); the lit pod's swing keys; the sign of the plane 2 offset; whether the 2 × 2 tile block's right-hand placement and the left-hand gear leave the dash too weighted to one side at 4K (the board's balance check against the cockpit's centre line at x 0).

## 12. The hardware of board r7 (2026-12-22)

TJX drives in the no-wheel cockpit, where the dash is the only instrument and nothing of the car's own shows round it, and he raised the bar to film-grade hardware on 2026-12-21. So the slab and its row of pods became two real objects. This replaces sections 11.6 to 11.8 wherever they differ.

### 12.1 The two objects and their references

| Object | Real reference (viewed 2026-12-22 in the built-in browser, not downloaded) | What the plate takes from it |
|---|---|---|
| The lens barrel (plane 0) | Cooke S4/i 50 mm T2, black anodised with turned steel ends: [Visual Impact, S4/i 50 mm PL](https://www.visuals.co.uk/s4i-50mm-t2-lens-pl-mount.html) | Black anodised bands of different radius with bright cut edges, polished steel at the ends, a gear ring, white engraved figures that stand upright along the barrel, a fixed index line |
| The slab (plane 1) | Struck obsidian from Lipari: [Wikimedia Commons, Lipari-Obsidienne (5)](https://commons.wikimedia.org/wiki/File:Lipari-Obsidienne_(5).jpg) | A mirror-black face that shows nothing, and shells with ripples and fine radial lines where the edge was struck; the light is in the shells, never in the face |

Numbers used (**Cited**, [Cooke lens specifications brochure, 2021](https://cookeoptics.com/wp-content/uploads/2021/11/Cooke-Lens-Specs-Brochure.pdf) and [AbelCine, S4/i 50 mm](https://www.abelcine.com/buy/lighting/led/cooke-s4-i-50mm-prime-t20-pl-mount)): T2 to T22, an iris scale of 93 degrees, eight iris leaves, 0.8 module gears.

### 12.2 What each part reads

Nothing on the barrel is there for its looks alone.

- **Ten lamp windows and the jewel:** the shift lights and the limiter's one strobe (rev-limiter law).
- **The iris ring:** the T-stop of the rack, 2 divided by the blur amount. T22 at the index line means every plane is sharp, T2 means the rack is full out. Its scale is linear in stops, 13.44 degrees each (93 degrees over 6.92 stops, **Computed**), so it is the "lens metadata" of section 5 made real.
- **The gear ring** turns with the iris ring, as it is cut in it on the real lens. At 60 Hz a pull moves it several teeth a frame, so it smears from a quarter of a tooth and is all smear from half a tooth.
- **The name band** at the right end: the car's brand, or the driver's name.
- **The slab's black face** is the ground every label stands on. In the hood view that ground is solid, so nothing printed ever lies on a white bonnet.

### 12.3 Hood and compact box

- **Hood:** the slab is broken twice. The road shows through the two cracks, whose sides still match, and the wings stay the third plane.
- **Compact box (1200 x 540, orch-scrim, frozen 2026-12-16):** the short barrel has the lamps, the iris ring and the gear ring; the slab has the gear, the speed, the G dish, the pedals and the bar. The four warnings are words and not lamps, because a lamp's label under 42 px would not be read in the smallest car. The rack is the signature that stays.

### 12.4 Departures to name in the handover

- Plane 1 blurs by 2.2 px at full rack where the lens would give 4 (**Computed**, section 4): the rev bar and the tiles' figures must stay readable under load.
- Parallax keeps the brief's 4 px on plane 2 and 0.5 px on plane 1.
- The brief's drawn rim and crescent are now the barrel and the light on the struck edge.
- A lit warning lamp stays sharp while its plane is soft: a warning is never out of focus.
