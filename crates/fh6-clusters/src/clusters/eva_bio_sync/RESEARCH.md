# EvaBioSync: research note

Build #64, catalog row 21, category Sci-Fi, Target `concept`, family Sci-Fi (FUI / film dialect, rebuilt here on real hardware), view cockpit only, a rebuild. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 in the source linked (section 10 lists every URL). **Computed** means worked out here with `python3 -I` and numpy from cited equations; inputs and outputs are given so step 1 can re-run them. **Our reading** is a conclusion for this dash, open to the direction check. **Unconfirmed** means it was not read in a source today and step 1 must check it.

**Originality.** The module name is an internal label only. This dash names, quotes and imitates no anime, film franchise, character, logo or screen design. The catalog brief's References line names two film interfaces; this note drops both and grounds the look in three kinds of real hardware: the bedside patient monitor, the bioreactor controller and the aerospace honeycomb sandwich panel.

## 1. The benchmark

**The benchmark is the Philips IntelliVue MX800 bedside patient monitor**, with the IntelliVue configuration guide as its rulebook for colours and sweep speeds. A `concept` dash needs one real object for the visual review, and this is the one most people have seen in an ICU.

What makes it recognisable:
1. **A dark front.** Red Dot 2011: the configurable interface "is equipped with a dark front to increase contrast and readability", behind a printed-foil and resin surface that resists disinfectants (**Cited**, Red Dot). That suits OLED black.
2. **Waves left, numerics right, one colour per parameter.** Each measurement owns a colour that its wave and its numeric share. The configuration guide's factory defaults: ECG `Green`, SpO2 and pleth `Cyan`, arterial pressure `Red`, other pressures `Yellow`, `Magenta` or `Cyan`, each with `White` as the alternative (**Cited**, IntelliVue MP2-90 Configuration Guide, measurement settings).
3. **Fixed sweep speeds.** `Global Speed` 25 mm/s for ECG and pressure waves, `RespiratorySpeed` 6.25 mm/s (**Cited**, same guide). Per-channel speeds can override the global one.
4. **Alarm priority by colour, lamp and asterisks.** Red alarms light a red lamp and red messages with the high-priority tone; yellow alarms are medium; low-priority alarms are blue (**Cited**, MX400-800 Quick Guide). Its own examples read "** SpO2 94<96" and "*** Asystole" (**Cited**, same).
5. **Alarm limits next to the numerics**, when `Alarm Limits` is Yes and there is room, and numerics in alarm "keep flashing" if configured (**Cited**, configuration guide).
6. **A SmartKey row at the bottom and a grey information line at the top** (**Cited**, Quick Guide). The dash drops both (section 5).
7. **Wave style.** `Wave Style` is `Line` or `Filled`: filled waves shade the area under a respiratory wave in its colour; `Wave Line Style` is `Thin` or `Medium` (**Cited**, configuration guide).

Two more real objects dress the benchmark, without replacing it. **Bioreactor controllers** (Sartorius Biostat B with its DCU tower, which runs "Automatic DO Control" and feed control for cell cultivation; **Cited**, Sartorius) give the idea of a set point against a process value, which is exactly the scope's demand against response (**Our reading**; the DCU screen layout itself is **unconfirmed**: step 1 reads the Biostat B brochure PDF). **Aerospace honeycomb sandwich panels** (NASA and San Diego Air and Space Museum photographs, section 2) give the wings their physical cell walls.

No better real target was found: no production car cluster shows demand against response as two traces.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Philips IntelliVue X2 module monitor in use at a hospital: dark screen, waves left, numerics right (WTFPL) | https://upload.wikimedia.org/wikipedia/commons/9/91/Philips_IntelliVue_M3002A_X2_medical_monitor_at_Campbell_County_Memorial_Hospital_in_Gillette%2C_Wyoming.jpg | https://commons.wikimedia.org/wiki/File:Philips_IntelliVue_M3002A_X2_medical_monitor_at_Campbell_County_Memorial_Hospital_in_Gillette,_Wyoming.jpg |
| 2 | The same monitor's input and output side: housing, connectors, plastics (CC0) | https://upload.wikimedia.org/wikipedia/commons/7/73/Philips_IntelliVue_M3002A_X2_medical_monitor_at_Campbell_County_Memorial_Hospital_in_Gillette%2C_Wyoming_%28input_output%29.jpg | Commons file page of the same name |
| 3 | ICU central station showing many patients' heart traces (US Navy, public domain) | https://upload.wikimedia.org/wikipedia/commons/a/a5/US_Navy_030423-N-6967M-090_A_central_computer_system_monitors_the_heart_rates_of_each_patient_in_the_Intensive_Care_Unit_%28ICU%29_to_ensure_a_quick.jpg | Commons file page of the same name |
| 4 | A monitor in its real setting beside an ICU bed, Germany 2015 | https://upload.wikimedia.org/wikipedia/commons/5/53/Patient_lying_in_hospital_bed_in_intensive_care_unit_in_Germany_in_2015.jpg | Commons file page of the same name |
| 5 | NASA honeycomb panel test, 1970: cut-open hexagonal core (public domain) | https://upload.wikimedia.org/wikipedia/commons/e/ed/Honeycomb_panel_test_%28S70-41982%29.jpg | https://commons.wikimedia.org/wiki/File:Honeycomb_panel_test_(S70-41982).jpg |
| 6 | Metal-bonded honeycomb sandwich panel (SDASM archive, public domain) | https://upload.wikimedia.org/wikipedia/commons/7/79/Catalog_26_0005568_410787581_Piction_ID_-Metally_Bonded_Honeycomb_Sandwich_Panel_%2855619785478%29.jpg | Commons file page of the same name |
| 7 | Adhesive-bonded honeycomb core in a fighter's outer wing trailing edge (SDASM, public domain) | https://upload.wikimedia.org/wikipedia/commons/5/5d/Catalog-26_0006987_413833809_Piction_ID_McDonnell_Douglas_F-4_Outer_Wing_Panel_trailing_edge_-_adhesive_bonded_honeycomb_core_sandwich_construction_%2855628036514%29.jpg | Commons file page of the same name |
| 8 | Stainless-steel honeycomb sandwich for a supersonic leading edge (SDASM, public domain) | https://upload.wikimedia.org/wikipedia/commons/b/bb/Catalog_26_0009311_410906305_Piction_ID_-High_Temperature_Stainless_Steel_Honeycomb_Sandwich_Structures_for_XB-70A_Leading_Edge_Section_With_stabilator_panels_for_the_McDonnell_F-4H_in_foreground_%2855619807298%29.jpg | Commons file page of the same name |
| 9 | Aluminium honeycomb panel, close view of cell walls (CC BY 4.0) | https://upload.wikimedia.org/wikipedia/commons/8/86/Aluminium_honeycomb_raised_access_floor_panel.jpg | Commons file page of the same name |
| 10 | Laboratory cell-culture bioreactor | https://upload.wikimedia.org/wikipedia/commons/0/08/Bioreactor_for_cell_culture_in_the_laboratory.jpg | Commons file page of the same name |
| 11 | NASA Bioreactor Demonstration System culture cylinder, STS-70 (public domain) | https://upload.wikimedia.org/wikipedia/commons/a/a3/STS070-326-029_-_STS-070_-_Bioreactor_Demonstration_System_%28BDS%29_cell_culture_growth_cylinder_-_DPLA_-_717688478b2ca7db5239c24654a147af.jpg | Commons file page of the same name |
| 12 | Photoplethysmogram pulse wave, labelled (CC BY 4.0) | https://upload.wikimedia.org/wikipedia/commons/f/fe/Photoplethysmogram_%28PPG%29_pulse_wave.svg | Commons file page of the same name |
| 13 | Short PPG signal, several beats (CC BY 4.0) | https://upload.wikimedia.org/wikipedia/commons/6/6d/Short_photoplethysmogram_%28PPG%29_signal.svg | Commons file page of the same name |
| 14 | IntelliVue MX800 award photo (the front, the dark screen) | not known (the page's image) | https://www.red-dot.org/project/intellivue-mx800-34592 |

Drive `references` folder: https://drive.google.com/drive/folders/1iwVWIgFFsnoPEciQIVZQf2NZlQDO3YaD (holds `SOURCES.md`; no image bytes saved here, the PC fetches each URL listed).

## 3. How the real thing behaves, with motion notes

| State | The real monitor | This dash |
|---|---|---|
| Start-up | Admit, profile and screen selection on the grey line (Quick Guide, **Cited**); no boot timing found (**unconfirmed**). | Family sector boot under 1 s: lattice rims draw ring by ring outward from the capsule; gear and speed live from frame 1. |
| Idle | Waves sweep at a fixed speed whether or not anything changes; a flat input draws a flat line. | Both traces flat and fused at zero, SYNC 100%; wing cells at the idle fraction; nothing else moves. |
| Cruise | Steady sweep, numerics change only on new values. | Gentle steering draws two fused traces; SYNC holds high; digits change only past hysteresis. |
| Pull to limiter | Not applicable. | Wing cells ignite wingtips inward along the spine; the strip fills outside-in. |
| Limiter | High priority would flash red at 1.4 to 2.8 Hz (IEC 60601-1-8 rate, **Cited** via the Edan manual). | House rule wins: only the strip strobes (10 Hz, 50% duty; 2 Hz breath gentle). Capsule rim steady accent. |
| Gear change | Paced beats get a marker on the ECG wave (Edan iM80: a paced symbol is displayed, **Cited**). | Hex ring ripple plus a shift marker on the sweep (section 7). |
| Braking | Not applicable. | Barrier rims expand from the capsule below −0.2 g (brief), at most 0.8 Hz (section 7). |
| Drift / lateral G | A desaturation shows as the SpO2 numeric falling and its limit crossed ("** SpO2 94<96"). | The traces split; the gap shades caution; SYNC falls; its limit sits beside it. |
| Reverse / neutral | Not applicable. | R or N in the capsule; traces keep running; wing fill follows rpm. |
| Shut-down | Not covered. | Stream stops: the host hides the dash. |

**Sweep and erase.** Bedside monitors draw a wave from left to right and overwrite the oldest data at a moving gap (the "erase bar"), or scroll; a patent describes converting "an erase bar ECG waveform display to a scrolling ECG waveform display" (**Cited**, title of US 5,953,018; the text was not read). Our reading: use the erase bar, it is the signature of a real monitor and nothing else in the Sci-Fi shelf sweeps that way. Sweep time is set by the board; a 4 s sweep over the scope is the analogue of 100 mm at 25 mm/s (**Computed**: 100 ÷ 25 = 4 s).

**Alarm visuals (IEC 60601-1-8 as implemented).** High priority: red lamp flashing at 1.4 to 2.8 Hz, "***". Medium: yellow at 0.4 to 0.8 Hz, "**". Low: constant yellow (physiological) or constant blue (technical), "*" (**Cited**, Edan elite V5 manual, which also offers 1 Hz text or background flash). The TI article confirms the three priorities and their colours (**Cited**).

## 4. The maths and physics

**Model.** The steady-state single-track (bicycle) model. Gillespie's steer equation δ = L ÷ R + K_us a_y, with r = V ÷ R and a_y = V² ÷ R, gives the expected yaw rate **r = V δ ÷ (L + K_us V²)**, K_us in rad per m/s² (**Computed** from the cited form; the same expression, written r = (V ÷ L) δ ÷ (1 + K V²), is "the core of every ESC reference model", **Cited**, NovaSolver, which follows Gillespie). Understeer if K_us > 0, neutral at 0, oversteer below 0 (**Cited**, Wikipedia, citing SAE J670 and ISO 8855). Characteristic speed √(L ÷ K_us); critical speed √(L ÷ |K_us|) for oversteer.

**Catalog row recomputed.** Neutral steer, L = 2.7 m, V = 30 m/s: r ÷ δ = 30 ÷ 2.7 = **11.1111 per second** (**Computed**). The row's value holds.

**Understeer gradient.** Production targets are about +1 to +4 deg/g (**Cited**, NovaSolver; a secondary source, and its own worked example is inconsistent: with its stated stiffnesses K comes out at −0.70 deg/g, not +0.8, **Computed**. Its default case does check: 3.647 deg/g. Step 1 confirms the range in Gillespie pp. 195 to 230 or Milliken). Conversion: 1 deg/g = 0.0017797 rad per m/s².

| K_us (deg/g) | K_us (rad per m/s²) | r ÷ δ at 30 m/s (1/s) | Characteristic speed |
|---|---|---|---|
| 0 | 0 | 11.1111 | none (neutral) |
| 1 | 0.001780 | 6.9739 | 38.95 m/s (140.2 km/h) |
| 2 | 0.003559 | 5.0817 | 27.54 m/s (99.1 km/h) |
| 4 | 0.007119 | 3.2941 | 19.47 m/s (70.1 km/h) |
| −1 | −0.001780 | (diverges at 38.95 m/s, critical speed) | |

All **Computed**, L = 2.7 m, g = 9.80665. Our reading: default K_us = 2 deg/g, user-adjustable in `config.extra`.

**Steer byte to road-wheel angle.** `Steer` is S8, "−127 = full left, 0 = center, 127 = full right" (**Cited**, FH6 Data Out). It is the driver's input, not a road-wheel angle, and the game sends no lock angle. Mapping: δ = (steer ÷ 127) × θ_hw ÷ 14, with θ_hw the half lock of the handwheel. With θ_hw = 450° (900° lock to lock, **Our reading**, unconfirmed for FH6 cars): full lock δ = 32.143° = 0.5610 rad; steer 64 gives 16.198°; steer 13 gives 3.290°; steer 1 gives 0.253° (**Computed**). Whether FH6 reduces lock with speed for pad players is **unconfirmed** (check C).

**Grip cap.** A linear reference must be limited by friction: |r_exp| ≤ μ g ÷ V (an ESC "coefficient of friction dependent limitation of the reference yaw rate", **Cited**, title of US 5,671,143; Rajamani's bound of this kind is **unconfirmed** here). FH6 sends no μ, so the dash learns μ g as the peak |a_lat| seen in grip (MODEL), seeded at 1.0 g: at 30 m/s the cap is 0.32689 rad/s (**Computed**).

**Measured response.** `AngularVelocityY` is "angular velocity in the car's local space (rad/s); X = pitch, Y = yaw, Z = roll" (**Cited**, FH6 Data Out), decoded at byte 48 and already in `Signals::yaw_rate`: **decoded, offset confirmed at check C**. Fallback r ≈ a_lat ÷ V, exact only when the body slip angle is steady, since a_y = V (r + dβ/dt) (**Computed** from kinematics). Sign: steer + is right (**Cited**); that positive yaw is also a right turn in the game's X right, Y up, Z forward frame is **unconfirmed** (check C).

**Test values for the unit tests** (all **Computed**, L = 2.7 m, ratio 14, θ_hw = 450°):
- V = 30, K_us = 0: gain 11.1111 1/s.
- V = 30, K_us = 2 deg/g: gain 5.0817 1/s; steer 13 gives δ = 0.057427 rad, r = 0.29182 rad/s (16.72 deg/s), a_y = 0.8927 g; neutral gives 0.63806 rad/s, which the 1.0 g cap clips to 0.32689.
- V = 10, steer 64, K_us = 2: δ = 0.28271 rad, r = 0.92511 rad/s, a_y = 0.9433 g (cap 0.98067, not clipped).
- V = 50, steer 5, K_us = 2: r = 0.09521 rad/s.
- SYNC from combined slip [0.2, 0.2, 0.4, 0.4]: mean 0.3, SYNC 70%; [1.3, 0.9, 1.1, 1.0] clamps to 0%.

**Hexagon rings.** Ring k of a hexagonal lattice holds 6k cells; rings 0 to k hold 3k(k + 1) + 1 (**Computed**: 1, 7, 19, 37, 61). The row's "ring k holds 6k cells" holds. For the wings: three full rings round a capsule that replaces rings 0 to 3 (37 cells) hold 24 + 30 + 36 = **90 cells**, the brief's "about 90 hex SDFs"; two wings of 14 columns by 3 cells, one column per strip pod, hold 2 × 14 × 3 = **84 cells**, the brief's "some 84 cells" (**Computed**). Our reading: 84 lit cells, with the 6 capsule-shoulder cells as unlit rims (90 drawn).

**Fit in the envelope** (1440 wide). With 44 px flat to flat and 4 px gaps the pitch is 48 px and a 14-column wing is 672 px: 300 + 2 × 672 = 1644 px flat, 1464 px at a 30° sweep, both too wide. With 44 px corner to corner (38.1 flat to flat) a 14-column wing at a 20° sweep is 1408 px and fits (**Computed**). The board must say which 44 px means.

**Catalog correction.** The maths row says "Yaw rate is not verified telemetry: until it is, the measured rate is a_lat ÷ V". That is out of date since main 60c99c9: yaw rate (`angular_velocity_y`) and `tire_combined_slip_*` are decoded, label "decoded, offset confirmed at check C". The row should read: measured rate = `AngularVelocityY` (decoded, check C), fallback a_lat ÷ V labelled MODEL. The "Flash and telemetry" bullet that lists yaw rate and tyre slip as not verified needs the same fix.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Wing cells (84) | `rpm`, `idle_rpm`, `shift_rpm` | verified | fraction (rpm − idle) ÷ (shift − idle); 14 columns per wing, wingtip first, one column = one pod's step |
| Shift strip (14 pods) | `rpm`, `shift_rpm` | verified | outside-in; 100 rpm hysteresis; 10 Hz strobe at the limiter |
| Capsule glyph | `gear` | verified | R, N, 1 to 10+ |
| Speed | `speed`, `unit` | verified | Saira Condensed 700, cap 100 |
| Demand trace | `steer`, `speed` | verified | r_exp = V δ ÷ (L + K_us V²), grip-capped (MODEL) |
| Response trace | `yaw_rate` | decoded, offset confirmed at check C | rad/s, same scale; fallback a_lat ÷ V (MODEL) |
| Trace gap shading | r_meas − r_exp | derived | caution fill between traces, alpha by abs(gap) ÷ cap |
| SYNC numeric | `tyre_combined_slip` x4 (packet, via `ctx.telemetry`) | decoded, offset confirmed at check C | 100 (1 − clamp(mean abs(s), 0, 1)); fallback 100 (1 − clamp(abs(gap) ÷ cap)) (MODEL) |
| Barrier rims | `g_long` | verified | below −0.2 g; count and radius by decel |
| Light azimuth on capsule rim | `g_lat` (felt) | verified | `light` spring |
| Input ticks on capsule base | `throttle`, `brake` | verified | two short ticks |
| Under / over label | sign of r_meas − r_exp versus steer | derived | "US" if abs(r_meas) < abs(r_exp) same sign, "OS" if larger or opposite |

`Steer` and the combined slips are not in `Signals`; the dash reads them from `ctx.telemetry`. The dash's row in `docs/TELEMETRY_USAGE_MATRIX.md` (now `rpm`, `max_rpm`, `gear`, `speed`) gains `steer`, `yaw_rate`, `tyre_combined_slip`, `g_long`, `g_lat`, `throttle`, `brake`, `idle_rpm`.

### What the game cannot send

The benchmark is a patient monitor, so the parts to replace are its body signals and its ward functions. Nothing is faked; modelled values say MODEL.

1. **ECG and heart rate.** Recommended: **engine pulse**: a third, faint wave in the ECG colour slot showing rpm as a sweep, with a beat mark per 1,000 rpm crossed, drawn under the two sync traces (verified). Second: heart-rate style numeric of rpm ÷ 100 with the shift rpm as its alarm limit beside it.
2. **SpO2 and pleth.** Recommended: **the SYNC numeric is the SpO2 slot**: big cyan-role digits, its low limit printed beside it like "94<96", and a pleth-like grip wave of 1 − mean combined slip (decoded, check C). Second: pleth amplitude bar from |a_lat| ÷ learned peak.
3. **Blood pressure and NBP countdown.** Recommended: **brake pressure as a filled wave** (`Wave Style` Filled), the area under the brake input shaded. Second: the NBP countdown graphic becomes a lap-time ring from `current_lap` (decoded, check C).
4. **Respiration at 6.25 mm/s.** Recommended: **a slow lane at a quarter of the sweep speed** showing longitudinal G, so braking zones read as breaths. Second: suspension travel mean (decoded, check C).
5. **Alarm messages and lamp.** Recommended: **priority marks without flashing**: "*" steady when SYNC is under its limit, "**" in caution under 70%, "***" in warning under 40%; steady colour, never a flashing area. Second: the capsule rim's colour carries the same three steps.
6. **SmartKeys and info line.** Recommended: **drop both** and give the space to the strip, which caps the wings. Second: a one-line micro readout of car class and PI (decoded, check C).
7. **Bioreactor set point and process value.** Recommended: **the two traces are SP and PV**, labelled "DEMAND" and "RESPONSE" in Chakra Petch micro type. Second: a pH-style dial is not used.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max.** Span = max(shift − idle, 500 rpm); under 1,000 rpm max the cells and strip stay dark; scope, gear and speed still draw.
- **12,000+ rpm and 4,500 rpm diesels.** Fraction-based; only thresholds change.
- **EVs.** Idle 0, one gear: cells start at the wingtip; no strobe if no limiter is reached.
- **Low speed.** Below 3 m/s the expected rate tends to zero and the a_lat ÷ V fallback blows up: hold both traces at zero gain under 3 m/s and blend in to 6 m/s.
- **Reverse.** V negative in `velocity_z`: use |V| and flip the demand sign, or hold the scope flat in R (board decides).
- **Neutral, gear above 10.** N in the capsule; two digits fitted to the 300 px hexagon.
- **mph and km/h, hp and kW.** From `unit` and `power_unit`; the model works in m/s always.
- **Limiter bounce (about 50 rpm a frame).** 100 rpm hysteresis on cells and pods; strobe latched 150 ms.
- **Spikes, crashes, airborne.** Clip traces at the cap; airborne (all four combined slips 0 and `g_vert` near 0, or yaw rate wild) holds the response trace flat with a dashed segment, as a monitor shows a lead-off.
- **Stale or paused stream.** The host hides the dash.
- **Palette extremes and random palettes.** Demand and response take primary and secondary; if they are too close (ΔE under 20) the response trace goes dashed. A red primary hands the traces to accent so red stays reserved.
- **Font swap.** Gear fitted to the hexagon; SYNC digits in tabular figures.
- **Cockpit only.** No hood variant.
- **Reduced flash.** Strip strobe becomes a 2 Hz breath; ripple and barrier rims become 150 ms fades.
- **Colour-only cues and colour vision.** Priority is also the asterisk count; under or over steer is also a text label and the side of the gap; demand and response also differ by line style (solid and dashed when close).

## 7. Signature moments

**Limiter / shift strobe** (only the strip strobes):
- A. The brief: strip at 10 Hz, capsule rim steady accent.
- B. **Recommended: full culture.** All 84 cells lit, their nucleus gradients settle to a steady plateau at 70% luminance, the capsule gains a second 1 px inner rim in accent (the double node wall of real honeycomb, section 8), steady. Only the strip strobes.
- C. Saturated sweep: the erase bar halts at the limiter and the traces hold, then resume on lift.

**Gear change:**
- A. The brief: one hex ring ripples out through the lattice in 150 ms (Computed: six rings, 25 ms per ring).
- B. **Recommended: A plus a shift marker**: a 1 px vertical marker drops into the sweep at the moment of the shift with the new gear number, like the paced-beat marker on an ECG, so the scope keeps a record of the last shifts until the erase bar passes.
- C. Cells reseed: the wing drops to the new rpm with cells dimming in spine order over 120 ms.

**Braking barrier rims.** Our reading: emit new rims at most 0.8 Hz (the IEC medium-priority rate) instead of the brief's 3 Hz; they are motion, not flashes, but a slow rate keeps them calm.

## 8. What it needs from the 4K library

From the pre-build kit (PR #18 branch, `PREBUILD.md`, `assets/clusters/eva_bio_sync/prebuild/manifest.json`):
- `cell_nucleus_grain` (computed, seamless 4096² master, seed 640001): soft 26 px Worley granules over 400 px fbm, grey 0.35 to 0.6, with height and normal: optional modulation of the lit-cell gradient. No sprites, swatches or ComfyUI textures were pre-built.

Shared parts it can reuse: `shift_led_32_off` / `_on` (SimInputTrace, SimPitWall) as a stand-in for the 36 px pods; `antiglare_matte_grain` (SimInputTrace and others) as a 4% micro-grain over the scope window, the monitor's resin front; Saira Condensed and Chakra Petch in `assets/fonts/`. RevueltoCorsa's kit lists the same missing pieces ("no hexagon outline yet", "no hexagon perforation yet"), so one hexagon set serves both.

The asset rules ask for at least one bespoke ComfyUI and one bespoke Blender asset, both visibly used. Still needed:

LIBRARY GAP: `honeycomb_cell_44` off and lit, Blender sprite, 44 px at 1:1 (2x master), rest plus the two G-swing keys: one cell of expanded aluminium honeycomb seen face-on, thin foil walls with two opposite walls doubled at the bonded nodes (unconfirmed detail, check against the Hexcel HexWeb pages), a dark cavity so the nucleus gradient reads inside; tinted by the kit. Blender hero library (needs a hexagon primitive).

LIBRARY GAP: `hex_capsule_300`, Blender sprite, 300 px pointy-top at 1:1 (2x master), rest plus two G-swing keys: a machined hexagonal bezel with a lit 1 px inner lip and dark faces at 20% luminance at most, the gear capsule. Shared with RevueltoCorsa's 300 px hexagon pod. Blender hero library.

LIBRARY GAP: `hex_pod_cap_36` off and on, Blender sprite, 36 px: hexagonal LED caps for the 14-pod strip, tinted go / warning / shift by the kit. Blender hero library.

LIBRARY GAP: `confluent_culture_defocus_4096`, ComfyUI (SDXL base and refiner), seamless 4096² greyscale: an out-of-focus phase-contrast cell monolayer (cobblestone cells with bright halos), luminance at most 6% after tint, the depth behind the wings; distinct from NeuralCyberSynapse's neuropil plate. Dressing only.

## 9. Departures and open questions for the board

1. **Film references dropped.** Replaced by the patient monitor, bioreactor and honeycomb (originality rule).
2. **What "44 px cells" measures.** Flat to flat does not fit 14 columns in 1440 px (section 4); decide corner to corner, a 20° sweep, or 12 columns.
3. **84 or 90 cells.** Recommended 84 lit, 6 unlit shoulders.
4. **Steer model.** Nominal L 2.7 m, 14:1, θ_hw 450°, K_us 2 deg/g, all MODEL; open: learn the in-grip steer gain per speed band live (a `[f32; 8]` table), so traces fuse on every car and part only in a slide.
5. **Alarm flashing.** IEC rates are shown as steady colour and asterisks, never as flashing areas (house flash rule).
6. **Erase bar or scroll.** Recommended erase bar (section 3).
7. **Barrier rate.** 0.8 Hz instead of 3 Hz (section 7).
8. **Bioreactor screen.** Its layout is unconfirmed; step 1 reads the Biostat B brochure before using SP and PV labels.

## 10. Sources

Benchmark and monitors:
- https://www.red-dot.org/project/intellivue-mx800-34592
- https://archive.org/stream/manual_Philips_IntelliVue_MP2-90_Patient_Monitor_-_Configuration_manual/Philips_IntelliVue_MP2-90_Patient_Monitor_-_Configuration_manual_djvu.txt
- https://www.philips.cl/c-dam/b2bhc/master/Specialties/covid/MX400-800_Quick%20Start_453564859801.pdf
- https://www.manualslib.com/manual/2985592/Edan-Elite-V5.html?page=57
- https://www.manualslib.com/manual/1397520/Edan-Im80.html?page=72
- https://www.ti.com/document-viewer/lit/html/sszt261
- US 5,953,018 (title only, via search): https://patents.google.com/patent/US5953018

Bioreactor and honeycomb:
- https://www.sartorius.com/en/products/fermentation-bioreactors/benchtop-bioreactors/biostat-b
- https://www.hexcel.com/Products/Honeycomb/ (not read; step 1)
- Commons photographs in section 2

Vehicle dynamics and telemetry:
- https://en.wikipedia.org/wiki/Understeer_and_oversteer (Gillespie 1992 pp. 226 to 230; Milliken 1994)
- https://novasolver.jp/en/tools/vehicle-cornering-stiffness.html
- US 5,671,143 (title only, via search)
- https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation
- Rajamani, Vehicle Dynamics and Control (not read today; step 1)

