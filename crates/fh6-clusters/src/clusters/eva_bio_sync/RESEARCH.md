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


## 11. Ahead-of-build status (orch-sci-fi, 2026-12-01)

**Status: complete (orch-sci-fi, 2026-12-08).** Started 2026-12-01 by the orch-sci-fi pass, paused under the pace rule, finished 2026-12-08: the left items are done (11.8 to 11.10), the board geometry is final (11.5) and 11.6 lists what the build thread can skip. What cannot be done by reading is listed in 11.7. Sections 1 to 10 are kept; where this section differs, this section wins.

### 11.1 Facts re-checked against sources

- **FH6 Data Out** (re-read 2026-12-01, same URL as section 10). **Cited:** frame comment "In the car's local space; X = right, Y = up, Z = forward" (acceleration, velocity); "Angular velocity in the car's local space (rad/s); X = pitch, Y = yaw, Z = roll"; combined slip "= 0 means 100% grip and |slip| > 1.0 means loss of grip"; Steer "-127 = full left, 0 = center, 127 = full right". **Computed** from the page's field order: AngularVelocityY at byte 48 and TireCombinedSlip FL/FR/RL/RR at 180/184/188/192, as `fh6_core::telemetry::decode` reads them; Steer at 320.
- **Correction to section 4 and 5 (telemetry status).** "Offset confirmed at check C" is wrong: check C (the real-game capture) has not run. `angular_velocity_y` and `tire_combined_slip_*` are decoded at documented offsets only; the 20 golden packets carry neither field (their JSON lists only the `mock-udp` fields; `Steer` is non-zero in 5 of them). So the catalog's "Flash and telemetry" bullet ("yaw rate, tyre slip ... not verified") is still right. The dash keeps a_lat ÷ V and the slip-free SYNC fallback, both labelled `MODEL`, and says "decoded, unverified until check C" in its handover (97% rule).
- **Yaw sign.** X right, Y up, Z forward is a left-handed frame; by the left-hand rule a positive rotation about +Y turns +Z toward +X, a right turn (**Our reading**, consistent with steer + = right and AccelerationX + = right in a right turn; check C confirms).
- **SYNC formula.** 100 × (1 − clamp(mean |s|, 0, 1)) matches the page's normalisation (**Cited** above); the `abs` is needed.
- **Bicycle model.** Wikipedia (re-read): understeer gradient positive = understeer; characteristic and critical speed defined in words; Gillespie pp. 226 to 230 and SAE J670 / ISO 8855 cited there (**Cited**). US 6,643,573 B2 eq. 10 gives the steady-state yaw rate from V, δ, L and K_us in deg/g with the 57.3 ÷ g conversion (**Cited**, text extraction garbled; the form matches r = V δ ÷ (L + K_us V²)). Every number in section 4 was re-run today with awk and holds (**Computed**): 11.1111 1/s neutral at 30 m/s; K_us 1/2/3/4 deg/g give 6.9739/5.0817/3.9972/3.2941 1/s; steer 13 at 30 m/s gives r 0.29182 rad/s, a_y 0.8927 g; cap 0.32689 rad/s; V 10 steer 64 gives 0.92511 rad/s; V 50 steer 5 gives 0.09521 rad/s. K_us = −1 deg/g gives 27.32 1/s at 30 m/s (below its 38.95 m/s critical speed).
- **IntelliVue configuration guide** (downloaded full text 2026-12-01, archive.org). **Cited:** factory colours ECG `Green`, SpO2 `Cyan`, ABP `Red`, PAP `Yellow`, ICP and CPP `Magenta`, each with `White` as the alternative; `Global Speed` 25 mm/s, `RespiratorySpeed` 6.25 mm/s, fixed channel speeds 6.25 / 12.5 / 25 / 50 mm/s. **Corrections to section 1:** `Wave Style` Filled applies only to CO2, AWF, AWP and AWV waves; `Wave Line Style` offers Thin, Medium, Thick and Extra Thick ("for better visibility over a distance ... Medium or Thick"). `Keep Blinking` sets whether numerics in alarm keep flashing; `Hide Alarm Info` names "alarm limits next to the numerics" (**Cited**).
- **Alarm rates** (Edan elite V5 manual p. 57, re-read): high red 1.4 to 2.8 Hz "***", medium yellow 0.4 to 0.8 Hz "**", low constant yellow or blue (**Cited**). The TI article returned only its title today.
- **Screen photo (new ref 15).** A live IntelliVue-dialect screen shows waves left, numerics right, limits as two small stacked figures beside each numeric, scale lines in the wave colour, a red "***" banner, and a vertical erase gap through every wave at one x (**Cited**, photo; the brand is **Our reading** from its labels). Pleth is yellow there: colours are configured per site. The erase-bar choice of section 3 is now backed by a photo.
- **Red Dot MX800** (re-read): "dark front to increase contrast and readability", printed foil and transparent resin (**Cited**); no display size given.
- **Bioreactor** (Sartorius Biostat B, re-read): one DCU tower, 12-inch touch screen, an advanced DO controller holding "the DO set point" (**Cited**). SP / PV as trace labels is generic process-control usage (**Our reading**); ref 18 shows a SIMATIC HMI with set-point boxes.
- **Honeycomb.** Expanded core is made by bonding foil sheets along offset node lines and expanding the block; cell size is quoted flat to flat (**Cited**, Hexcel guide summary and a core patent via search; the Hexcel PDF could not be read here). So the walls at the bonded nodes are two foils thick (**Our reading**, visible in ref 19). By the industry convention "44 px cell" means 44 flat to flat, which overflows (section 4); this pass uses 44 corner to corner (38.1 flat to flat).
- **Hexagon rings:** 6k per ring, 3k(k + 1) + 1 cumulative (**Computed**, holds).

### 11.2 Reference photos

19 rows: 11 copied from Drive and 5 new photos to `D:\FH6\dashes\eva_bio_sync\references\` (16 image files, SHA-256 in its `SOURCES.md`); rows 12, 13 (SVG) and 14 (copyright) are URL only. New: 15 live monitor screen (public domain), 16 MP30 housing, 17 bench bioreactor, 18 bioreactor with HMI, 19 stainless honeycomb core. Correction: ref 01 shows the X2 in "Companion Mode" (text screen), not waves.

### 11.3 Five-golden inspection (DESIGN_BAR §1; goldens read 2026-12-01)

- `LiquidGlass`: take the true-black separation and the single bright gear lens; avoid frosted pills and a glass look (this dash is not glass).
- `PorscheAnalog`: take hardware depth on the one physical part (the capsule bezel's machined rim and inner lip); avoid dials, needles, chrome rings.
- `BoschDdu`: take tabular discipline (fixed figure cells, unit labels in micro type, a shift row that fills in order); avoid the framed screen slab and boxed tiles.
- `Gt7HoodPro`: take "dark until alert" for the strip and keylined, boxless numerals; avoid its single horizontal bar tach.
- `RetroCyber`: take the family rules (cavity-only texture, ghost segments at low alpha, magenta only at the limiter); avoid the chamfered frame, 7-segment digits and the chevron staircase, which are its signature.

### 11.4 Kit and prebuild reuse gate (pre-Penpot)

- `KPR1`: yes. `assets/clusters/eva_bio_sync/prebuild/manifest.json` lists one item, computed `cell_nucleus_grain` (4096² 16-bit masters, seed 640001). The Drive `prebuild/textures/cell_nucleus_grain.png` and Drive `prebuild/repo/manifest.json` are the superseded ComfyUI version (8-bit, seam score 1.562); the repo manifest replaced it. Do not ship the ComfyUI file.
- `KPR2`: yes. Cells, capsule and pods: `Shape::Polygon` and stroke; traces: `Shape::Polyline`; lit-cell nucleus: `Gradient` paint; bloom on lit cells; `anim::Hysteresis`, `Strobe`, `Spring`; `logo` for the logo zone. Nothing needs a new shader.
- `KPR3`: yes, with a no. Reuse `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `ShiftLights` (fill logic), `LimiterCue`, `bezel::lit_rim` / `over_clear` / `level_alpha`, `label::micro_label` / `logo_zone`, `housing::shown`, `review` states. **No:** `common::shift::PodShape` has Pill, RoundRect, Jewel and Diamond, no hexagon; a hex pod needs either a shared `PodShape::Hexagon` (coordinator) or a dash-private draw.
- `KPR4`: no (not yet). `tools/asset-forge/src/hero/` has no hexagon primitive (`geom::Outline` has `rrect` and `circle_union`), but `Outline { points }` is public, so `Part::extrude` with a 6-point outline makes the capsule bezel and cell sprites without new hero code. Recipe `recipes/eva_bio_sync.rs` is still empty.
- `KPR5`: yes. The departures (30° lattice sweep, 44 px corner to corner) are justified in 11.5.
- `KPR6`, `KPR7`: NOT ASSESSED (no code yet).
- `KPR8`: yes. `cell_nucleus_grain_master.png` vetted at 1:1: soft round granules, no outlines or glyphs; wrap seams measured: mean row difference across the wrap 1.32 against 1.04 to 1.28 inside, columns 1.23 against 1.25 to 1.27 (8-bit), so it tiles. Finding: some granule clusters show a faint radial crease where discs overlap; invisible at the 4 to 6% modulation the brief allows.
- `KPR9`: NOT ASSESSED for new work (no SDXL job yet). The superseded ComfyUI prompt described material only.

### 11.5 Board geometry, final (anchor-relative 4K px; y down; envelope x −720..720, y −320..240)

Status: final for the board (orch-sci-fi, 2026-12-08). Every number is **Computed** from the lattice below unless marked **Our reading**. The full 84-cell list (index, column, centre, rpm fraction) is in `D:\FH6\dashes\eva_bio_sync\research\cells.csv`.

**One lattice for everything.** Flat-top cells, circumradius R = 22 (44 corner to corner, 38.105 flat to flat, a regular hexagon: 44 ÷ 38.105 = 1.1547), gap 4, neighbour pitch d = 42.105, column pitch 36.464, odd columns offset 21.053. The lattice origin is the capsule centre (0, −129.6). Even columns hold sites at y = −129.6 + 42.105 j; odd columns at y = −129.6 + 42.105 (j + ½). All 84 cell centres, 14 pods and the capsule were checked to sit on lattice sites.

| Part | Geometry |
|---|---|
| Gear capsule | Pointy-top hexagon, circumradius 150 (300 corner to corner, 259.8 flat to flat), centre (0, −129.6). Outer vertices: (0, −279.6), (129.9, −204.6), (129.9, −54.6), (0, 20.4), (−129.9, −54.6), (−129.9, −204.6). Lit 1 px inner lip at inset 8 (circumradius 140.76): (0, −270.4), (121.9, −200.0), (121.9, −59.2), (0, 11.2), (−121.9, −59.2), (−121.9, −200.0). Faces at 20% luminance at most. |
| Gear glyph | Saira Condensed 800, cap 210, centred on (0, −129.6) (section 11.8: fits). "10" is the one two-digit case: cap 170 with the same tabular advance (section 11.8). |
| Wing cells | 84 cells, 14 columns × 3 cells per wing. Right wing column c = 5..18 at x = 36.464 c; the three cells at y = b, b − 42.105, b − 84.21 with bottom b = 102.0 − 21.053 (c − 5). The left wing is the mirror (x → −x). Each wing is a straight 30.00° band along a lattice axis. Extents x ±160.3..±678.4, y −275.0..+121.1 (cell tips ±19.05 vertical). Table below. |
| Shift strip, 14 pods | Flat-top hex pods, 36 flat to flat (41.6 corner to corner), 7 per side on lattice sites one row above the wing: right pods (218.8, −45.4), (291.7, −87.5), (364.6, −129.6), (437.6, −171.7), (510.5, −213.8), (583.4, −255.9), (656.4, −298.0); the left seven mirror. Pod height 36 (≤ 42), top edge −316.0, outer-pod to outer-pod chord 1312.8 horizontal (≥ 720), 1354 including pod width; each arm rises 252.6 px along the wing, 5 px clear of the cell tips. Each pod caps two columns: pod at column c covers columns c and c − 1 (pod 18 covers 18 and 17, pod 6 covers 6 and 5). |
| Speed | Saira Condensed 700, cap 100, centred (0, 84), y 34..134, clear width 320 between the wing roots (x ±160.3). Unit ("km/h" or "mph") in Titillium Web 600 micro type, cap 16, left edge x 112, baseline y 126. |
| Sync scope | 1 px elongated hexagon frame, vertices (−420, 191), (−394, 146), (394, 146), (420, 191), (394, 236), (−394, 236) (pointed ends 26 px). Trace area x −380..250, y 154..228, mid-line y 191, scale ±34 px for ± the grip-capped rate, 256 samples at 2.46 px, erase bar 14 px wide (about 6 samples), 4 s sweep at 157.5 px/s, one sample per frame at 64 Hz. SYNC numeric x 262..354 (Saira Condensed 700, cap 44, three tabular digits 92 px wide); limit stack and asterisks x 360..400 (two figures, micro cap 14). Unglowing; 4% matte grain inside. |
| Braking barrier rims | 1 px octagons centred on the capsule centre (0, −129.6); inradius grows 160 → 300 (circumradius 173.2 → 324.7), alpha ≤ 40 fading to 0 at 300, emitted at ≤ 0.8 Hz. Clipped to the envelope at the top (−129.6 − 300 = −429.6 is above −320) and masked out of the speed box (x −120..120, y 20..145) and the scope frame, so no rim crosses a numeral. Drawn behind the cells. |
| Input ticks | On the capsule's lower slanted edges, inside y −20..15. |
| Logo zone | Lower left, x −700..−480, y 180..224 (wordmark 220 × 44); 60 px clear of the scope's left point. |

**Cell table (right wing; the left wing lights at the same moment).** Ignition runs along one serpentine spine per wing, tips inward: column 18 bottom to top, column 17 top to bottom, and so on to column 5. Cell k (0 to 41) lights at wing fraction f = (k + 1) ÷ 42, where f = (rpm − idle) ÷ (shift − idle); both wings together. In rpm ÷ max rpm: u = i + f (s − i), with i = idle ÷ max and s = shift_rpm ÷ max (default 0.97). The u columns use i = 0.15, s = 0.97 as an example (**Our reading**; the real i comes from the car).

| Col | x | Cell y in lighting order | k | f first..last | u first..last (i 0.15) |
|---|---|---|---|---|---|
| 18 | 656.4 | −171.7, −213.8, −255.9 | 0..2 | 0.024..0.071 | 0.170..0.209 |
| 17 | 619.9 | −150.6, −192.7, −234.8 | 3..5 | 0.095..0.143 | 0.228..0.267 |
| 16 | 583.4 | −129.6, −171.7, −213.8 | 6..8 | 0.167..0.214 | 0.287..0.326 |
| 15 | 547.0 | −108.5, −150.6, −192.7 | 9..11 | 0.238..0.286 | 0.345..0.384 |
| 14 | 510.5 | −87.5, −129.6, −171.7 | 12..14 | 0.310..0.357 | 0.404..0.443 |
| 13 | 474.0 | −66.4, −108.5, −150.6 | 15..17 | 0.381..0.429 | 0.462..0.501 |
| 12 | 437.6 | −45.4, −87.5, −129.6 | 18..20 | 0.452..0.500 | 0.521..0.560 |
| 11 | 401.1 | −24.3, −66.4, −108.5 | 21..23 | 0.524..0.571 | 0.580..0.619 |
| 10 | 364.6 | −3.3, −45.4, −87.5 | 24..26 | 0.595..0.643 | 0.638..0.677 |
| 9 | 328.2 | 17.8, −24.3, −66.4 | 27..29 | 0.667..0.714 | 0.697..0.736 |
| 8 | 291.7 | 38.8, −3.3, −45.4 | 30..32 | 0.738..0.786 | 0.755..0.794 |
| 7 | 255.2 | 59.9, 17.8, −24.3 | 33..35 | 0.810..0.857 | 0.814..0.853 |
| 6 | 218.8 | 80.9, 38.8, −3.3 | 36..38 | 0.881..0.929 | 0.872..0.911 |
| 5 | 182.3 | 102.0, 59.9, 17.8 | 39..41 | 0.952..1.000 | 0.931..0.970 |

Hysteresis 100 rpm on every threshold (section 6). Unlit cells are neutral rims at alpha 22 (8.6%, under the 20% static cap).

**Pod thresholds (strip).** Per-car thresholds win; the fallback is rpm ÷ shift_rpm for step j = 1..7 (outermost pair first, both sides together): 0.75, 0.79, 0.83 (go), 0.87, 0.91 (caution), 0.95, 0.99 (warning), from the token revStages 0.75 / 0.85 / 0.93 (**Our reading** for the even spacing of 0.04). At shift rpm the whole strip takes the shift colour; at the limiter only the strip strobes.

**Intensity cap (Our reading, to hold on the board).** Areas (**Computed**): a cell is 1257 px², 84 lit cells are 105,600 px²; the 14 pods are 15,700 px²; a gear "8" at cap 210 inks roughly 9,000 px². Cells outnumber the gear 11 to 1 in area, so rank 1 must win on luminance and compactness, not size. Cap: a lit cell's nucleus gradient peaks at 0.35 of the primary's full luminance in its centre and falls to 0.15 at the rim (mean about 0.25), steady at the limiter plateau at 70% of that (0.245 peak); gear glyph and lit pods run at 1.0; no bloom on cells (bloom only on the gear, the pods and the one newest-lit cell, for one frame step). With the mean 0.25, all 84 cells carry about 26,400 px²-equivalents against about 24,700 for gear plus strip at full, parity at worst, with the gear alone at 1.0 and four times brighter than any cell. The board checks it with the 960 × 540 blur gate: the gear and the strip must still win the glance with all 84 cells lit. If they do not, drop the cell peak to 0.30 before changing any geometry. This replaces section 7's "70% luminance" wording: the plateau is 70% of the cap.

**Fit checks (Computed).** Everything is inside the envelope: x extremes ±678.4 (cells), ±677.2 (pods, 656.4 + 20.8); top −316.0 (pods; 4 px inside −320), bottom 236 (scope; 4 px inside 240), logo x −700. Speed centre to gear centre 213.6 px (≤ 460). Strip 36 px (≤ 42) and chord 1312.8 (≥ 720). Wing to capsule: the capsule's vertical side (x = 129.9) is 30.4 px from the wing's inner edge (x 160.3) in x, and the nearest cell (column 5, y 17.8 to 102) lies below the side's end (y −54.6); the strip's inner pod (edge x 198) is 68 px clear of the side. Nothing needs a departure from the envelope. Departures from the catalog brief stay: 44 px measured corner to corner, a 30° lattice sweep, 84 cells with no shoulder cells.

**Does not fit, or needs a board decision:** (a) the barrier rims cross the speed numerals and the scope unless masked (mask specified above); (b) only 4 px of margin top (pods) and bottom (scope), so the user scale range (0.7..1.4) and the OLED pixel orbit move the dash as a whole, and nothing may grow; (c) the gear "10" drops from cap 210 to 170.

**Sibling separation (Our reading).** The drawn boards: ChronoEventHorizon (black hole, inclined ellipse), F35HelmetHmd (one-green helmet display), NeuralCyberSynapse (dendrite tree widening up to a straight strip of 16 round boutons), SolarisWarpCore (twin plasma columns), AeroPlasmaBlade (hood, delta wing). The close pair is NeuralCyberSynapse, since both rise to a crown strip. How EvaBioSync stays apart, in order of what reads at thumbnail size: (1) the strip: here two diagonal arms of 7 hexagonal pods each, rising 252 px at 30° outward with a 437 px empty notch between the inner pods (centre x −218.8..218.8) and no pod above the capsule; NeuralCyberSynapse has one straight horizontal row of round boutons across the top centre. (2) The mass: here two filled, straight-edged honeycomb bands (84 solid 44 px cells, 105,600 px²) running up and out from the lower sides, with a solid hexagonal capsule in the middle top; NeuralCyberSynapse has hairline fibres that branch and taper to the crown, with its soma low in the centre and no filled area. (3) Where the bright centre sits: here the gear in the capsule at mid-height (y −129.6) with the strip at the sides, black above the capsule; there the soma at the base and the crown at the top. (4) Edges: all straight lines at 30° and 90° here, curved and organic there. Check on the board: a thumbnail of both side by side at 480 px wide, then a silhouette (threshold) test; if the two shapes still read alike, the fix is to keep the central notch black and the arms diagonal; do not flatten the strip into a row.

### 11.6 What the build thread can now skip

- Re-reading the FH6 Data Out page, the IntelliVue guide, the Edan rates and the bicycle-model numbers (11.1).
- Fetching reference photos (11.2) and the five-golden inspection (11.3).
- The pre-Penpot reuse inventory and the 1:1 vet of `cell_nucleus_grain` (11.4).
- Deriving the lattice, the capsule, wings, strip, speed, scope, rims and ignition order: start the Penpot board from 11.5 and `cells.csv`, which is complete.
- The font-width and glyph-fit checks (11.8) and the honeycomb proportion check (11.9).
- The monitor-layout read from the photographs (11.10).

What it must still do: confirm the lattice drawing on the board at 1:1, run the blur gate with 84 lit cells (the intensity cap), the sibling thumbnail check, the check C telemetry items, and the reference-vs-render sheet.

### 11.7 Left and open questions

Left: only items that need something other than reading. (1) The Philips MX800 Quick Guide PDF is a single page of images; its text could not be read (the fetch returned only structure), so the monitor facts of 11.10 come from the photographs and the configuration guide. (2) The Hexcel "Honeycomb Attributes and Properties" PDF body was not read; its cell-size convention was cited from search results (11.9). (3) The Edan iM80 paced marker and the Biostat B brochure layout stay unread; neither blocks the board.

Open for the board: (1) 30° sweep and 44 corner to corner, or the brief's wording. (2) Hex pods: shared `PodShape::Hexagon` or dash-private (coordinator). (3) Steer lock θ_hw 450° and speed-dependent lock (check C). (4) Yaw sign (check C). (5) Gear "10" at cap 170 tabular (or 190 with natural advance). (6) Sweep: erase bar (recommended) or scroll. (7) The 4 px top and bottom margins. (8) Whether the cell peak of 0.35 holds the glance; fall back to 0.30. (9) Unit label position (specified right of the speed digits, left edge x 112).

### 11.8 Font-width checks (Computed, from the TTFs in `assets/fonts/saira-condensed/`)

Method: the glyph outlines of `SairaCondensed-ExtraBold.ttf` (800) and `-Bold.ttf` (700) were parsed from the `glyf` table, curves flattened, then placed with the digit centred on its tabular cell and the cap height (the OS/2 sCapHeight, 688 of 1000 em, so the token's 0.7 ratio overstates the cap by 1.7%: a cap of 210 needs size 305.2, not 300) centred on the capsule centre, and tested against the pointy-top hexagon. Digit advances in em: 0 .479, 1 .319, 2 .456, 3 .443, 4 .473, 5 .459, 6 .475, 7 .427, 8 .489, 9 .475 (800); the widest is 8 at .489, so a tabular cell is 0.489 em; Bold is within 0.003 em of these, widest 8 at .487.

- **Single digit, cap 210, capsule lip at inset 8 plus 8 clearance (hexagon circumradius 131.5):** every digit 0 to 9 fits, with room up to cap 259 (the search ceiling). The earlier bounding-box estimate (half-width 77.9 at the glyph's top) was too strict: the real outlines are narrower at the top and bottom than the box.
- **"10":** with the same lip and clearance, the largest fitting cap is 192 with natural advances and 174 with a tabular cell for both digits (205.5 and 186 with the lip but no clearance). Recommended: cap 170 tabular (the same advance rule as every other digit, so the figures never jump), or 190 with natural advances if the board wants it larger. Rank 1 minimum is 150 (token `gearCapMinPx`), so both pass.
- **Speed, Saira Condensed 700, cap 100** (size 145.3 for the real cap ratio): tabular cell 0.487 em = 70.8 px; three digits 212 px, four digits 283 px, against 320 px clear. Unit label 44 px wide at cap 16 fits to x 156, 4 px short of the wing's edge at 160.3.
- Letters R and N are narrower than 8; the board checks them as a formality.

### 11.9 Honeycomb check (Hexcel and photographs)

- **Cited** (Hexcel honeycomb pages and designation guides, via search results 2026-12-08; the PDF body was not read): hexagonal core is sold as regular hexagonal or over-expanded (OX, elongated); the cell size is the nominal distance across the flats; designations carry cell size, alloy, nominal foil thickness and density; density tolerance ±10%; unbonded nodes are allowed up to a gap of three cell sizes.
- **Our reading:** a regular hexagon has corner to corner ÷ flat to flat = 2 ÷ √3 = 1.1547; the dash's 44 ÷ 38.105 matches, so the cells are regular, not OX. Real walls are thin: a foil of 0.002 in in a 1/8 in cell is a wall-to-cell ratio of 0.016 (an illustrative pairing, **Computed**; typical ratios sit near 0.01 to 0.05). The drawn 1 px rim on a 38.1 px cell is 0.026, inside that range, so the rim is honest; the 4 px gap (0.105) is a deliberate stylisation for lit-cell separation. Walls at the bonded nodes are two foils thick, the double wall already in section 11.1 (visible in ref 19): draw the 1 px rim as 2 px on every third wall, along the lattice axis that runs with the wing (so the doubling alternates and reads as a real expanded core).
- Unconfirmed: Hexcel's exact foil-to-cell tables and the relative-density formula (not read here).

### 11.10 Monitor layout read (ref 15 photograph and the configuration guide)

- **Cited** (ref 15, read 2026-12-08): each parameter is one row: wave on the left, then its label with the scale numbers beside it (the upper limit above the lower, small, in the wave's colour), then the numeric very large on the right (about a third of the row height in cap). Horizontal scale lines run across the wave in the same colour. Row colours in the photo: green, yellow-green, red, yellow, white. A red banner with "***" sits at the top right. Every wave stops short of the right edge with a blank gap (the erase bar), then the newest samples begin again after it.
- **Cited** (configuration guide, 11.1): one colour per parameter, shared by its wave and numeric.
- **Fused waveforms.** No real monitor fuses two waves into one "sync" trace. The monitor draws separate rows or, when the site configures it, overlays two pressure waves on one scale (**Unconfirmed**: not read in the guide today). The dash's fusion is **Our reading**: draw demand (primary, dim) and response (secondary) on one scale; when they agree within 5% of the cap the overdraw adds to one bright line and the response colour fades into the demand colour; as they split the second colour shows at its own brightness and the gap shades caution.
- **Not read:** the Quick Guide's own screen picture (single page of images). Nothing in the build depends on it.

### Board round 2 (orch-reviewers' round 1 findings, 2026-12-09)
- Lit wing cells brighter (peak channel 170, rim 235) for the 3:1 live-graphic gate.
- Shift lamps are round with a raised rim, so unlit ones no longer read as stray cells.
- Scope: both traces always drawn, steer dashed white and car solid cyan, with a two-line legend.
- Pedal marks 11 px. The braking barrier rims sit behind the cells.
- Open: painted optics (build), `flash` on a sequence, separation from NeuralCyberSynapse. Exports `r2_*.png`.
- Round 3: the STEER / CAR legend is 32 px bold (`r3_02`, `r3_04`).
