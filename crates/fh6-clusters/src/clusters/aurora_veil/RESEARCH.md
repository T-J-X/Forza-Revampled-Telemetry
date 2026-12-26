# AuroraVeil: research note

Build #32, catalog row 45, category Psychedelic, Target `concept`, family Sci-Fi (Design Council 3C, FUI dialect), view cockpit. A polar-night curtain whose 64 rays are the tach, rising from a 1 px field arc over the gear. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read on 2026-11-28 in the source linked; **Computed** means worked out here with `python3 -I` (numpy, scipy) from cited constants or from the brief's own numbers, with inputs and results given so the thread can re-run them; **Our reading** is a conclusion drawn for this dash, open to the direction check. Anything the dash draws that is modelled rather than exact is marked MODEL.

## 1. The benchmark

**One benchmark: a rayed auroral curtain (a discrete arc, "rayed band" in the observers' code) seen from the ground in the auroral zone, as in the US Air Force photograph "Aurora borealis over Eielson Air Force Base, Alaska" (ref. 1).** All-sky time-lapse and keograms (refs 8, 9) are the motion reference for the same object. What makes it recognisable:

| # | Feature | Source |
|---|---|---|
| B1 | **Pickets in a fence.** Rays stand in the arc "like pickets in a fence", lined up with the magnetic field, which is nearly vertical; seen overhead they are tight spirals "only a kilometer or two across". | **Cited**, Davis, Alaska Science Forum, [gi.alaska.edu](https://www.gi.alaska.edu/alaska-science-forum/auroral-rays) |
| B2 | **A sharp lower edge and a soft top.** Few oxygen atoms below about 100 km give the "abrupt-looking end of the lower edges of the curtains"; thinning oxygen makes the tops faint. | **Cited**, [Wikipedia, Aurora](https://en.wikipedia.org/wiki/Aurora), "Colours and wavelengths" |
| B3 | **Green body, red crown.** Green 557.7 nm between about 100 and 150 km; red 630.0 nm from 150 km up to about 250 km, rarely beyond 600 km, because below 150 km the red state is lost to collisions. | **Cited**, Atmospheric Optics, [atoptics.co.uk](https://www.atoptics.co.uk/blog/glowing-gases-aurorae/) |
| B4 | **Folds.** "The similarity to curtains is often enhanced by folds within the arcs"; arcs can break up into rapidly changing rayed features. | **Cited**, Wikipedia, "Forms" |
| B5 | **Five ground forms**, faintest to most visible: glow, patches, arcs, rays, coronas (rays that "diverge from one point"). Shape letters A arc, B band, C corona, D drapery, R rays; structure H homogeneous, R rayed, P pulsating. | **Cited**, Wikipedia, "Forms"; Bureau of Meteorology, [sws.bom.gov.au](https://www.sws.bom.gov.au/Educational/1/1/8) |
| B6 | **Black sky between.** Stars show "undiminished through the glow"; IBC I (1 kR) is as bright as the Milky Way, IBC IV (1000 kR) as the full moon. | **Cited**, Wikipedia, "Forms"; BoM IBC table |

**Our reading:** the benchmark is mostly black. Its light is a thin, near-vertical comb with a hard bottom edge and a long fading top, which suits an OLED and the brief's "the sky stays black". The visual review asks: does the render show a picket-fence comb, a sharp lower border, a fade upward and a fold, and nothing else lit? The brief's other references (Lucid Gravity's black glass, BMW Panoramic Vision's dark band) are restraint references for the housing, not the benchmark. No better real target was found: no production car shows an aurora figure.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: green rayed curtain over a lake, the lower border sharp, rays fading upward, a fold at left (public domain, USAF) | https://upload.wikimedia.org/wikipedia/commons/d/d3/Aurora_borealis_over_Eielson_Air_Force_Base%2C_Alaska.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_borealis_over_Eielson_Air_Force_Base,_Alaska.jpg) |
| 2 | Eight forms side by side, Iceland 2014, two exposure rows (30 to 20 s and 4 s): the naked-eye look versus the camera look | https://upload.wikimedia.org/wikipedia/commons/2/29/Aurora_shapes.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_shapes.jpg) |
| 3 | Rare strong red crown over green, Tromsø 2011 (B3) | https://upload.wikimedia.org/wikipedia/commons/1/1a/Red_and_green_auroras.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Red_and_green_auroras.jpg) |
| 4 | Corona: looking straight up into the divergence point, magenta, G5 storm, Sweden 2024 | https://upload.wikimedia.org/wikipedia/commons/e/e3/Magenta_G5_aurora_over_Tuntorp%2C_Lysekil_Municipality_11.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Magenta_G5_aurora_over_Tuntorp,_Lysekil_Municipality_11.jpg) |
| 5 | Corona overhead, Iowa, 10 May 2024 | https://upload.wikimedia.org/wikipedia/commons/4/4f/Auroral_Corona_Onawa_IA.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Auroral_Corona_Onawa_IA.jpg) |
| 6 | Purple aurora, Alaska (Geophysical Institute, CC BY-SA 4.0): the violet and pink end of the palette | https://upload.wikimedia.org/wikipedia/commons/1/12/Aurora2.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora2.jpg) |
| 7 | Seen from the ISS, August 2017: the layered curtain edge-on, green below, red above | https://upload.wikimedia.org/wikipedia/commons/5/52/Aurora_australis_ISS.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_australis_ISS.jpg) |
| 8 | Keogram explainer: one all-sky night (2 s frames, Dawson City 2021) reduced to a time-by-latitude strip | https://upload.wikimedia.org/wikipedia/commons/d/d0/Keogram_explainer.gif | [Commons](https://commons.wikimedia.org/wiki/File:Keogram_explainer.gif) |
| 9 | Time-lapse of a curtain, northern Norway (video, 19 s) | https://upload.wikimedia.org/wikipedia/commons/4/4f/Aurora_timelapse.ogv | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_timelapse.ogv) |
| 10 | Blue-through-red rays from southern England, 10 May 2024 | https://upload.wikimedia.org/wikipedia/commons/f/fa/AuroraBorealisOkeford20240510-01.jpg | [Commons](https://commons.wikimedia.org/wiki/File:AuroraBorealisOkeford20240510-01.jpg) |
| 11 | Green arcs over Vadsø, Norway (public domain) | https://upload.wikimedia.org/wikipedia/commons/f/f9/Polarlicht2012.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Polarlicht2012.jpg) |
| 12 | Magnetosphere schematic, the field lines that guide the rays (NASA, public domain) | https://upload.wikimedia.org/wikipedia/commons/b/bb/Structure_of_the_magnetosphere_LanguageSwitch.svg | [Commons](https://commons.wikimedia.org/wiki/File:Structure_of_the_magnetosphere_LanguageSwitch.svg) |

Drive `references` folder (with `SOURCES.md`): https://drive.google.com/drive/folders/16YxqscXV85I3EK_4TQLsj_0w-jdhLsNZ (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\aurora_veil\references\`). No image bytes were saved here; the PC fetches the listed URLs. **Our reading on photos:** long exposures (ref. 2, top row) smear rays into smooth bands and saturate the colour; the 4 s row is nearer what the eye and the dash should show.

## 3. How the real thing behaves, with motion notes

### 3.1 The physics of time

| # | Fact | Source |
|---|---|---|
| T1 | 557.7 and 630.0 nm are forbidden transitions of atomic oxygen; their lifetimes set "the graduality ... of flaring and fading". **Corrected 2026-12-01:** Wikipedia now gives "0.7 seconds" for the green and "up to two minutes" for the red, not 107 s; atoptics gives "an immense 110 seconds" for the red and "roughly one second" for the green. Published values for O(¹S) run 0.7 to 0.84 s and for O(¹D) 110 to 120 s, depending on the transition probabilities used. The dash's 0.74 s is **Our reading**, inside that range. | **Cited**, Wikipedia, "Colours" (read 2026-12-01); atoptics (read 2026-12-01); Sandahl et al. 2008 §2 ([pdf](https://amisr.com/publications/media/pub-pdfs/2008_Sandahl_10.1016j.jastp.2008.08.016.pdf)); 0.84 s and 110 to 120 s from a search of the O(¹D)/O(¹S) literature, e.g. [ACP 20, 2221 (2020)](https://acp.copernicus.org/articles/20/2221/2020/acp-20-2221-2020.html) (abstracts only) |
| T2 | The green lifetime "will obscure fast temporal variations" in TV frames. Nitrogen transitions are "much faster" (prompt). | **Cited**, Sandahl 2008; Wikipedia |
| T3 | Curls: typical size 1 to 2 km, preferred spacing 3 km, lifetime 0.25 to 0.75 s (Trondsen and Cogger 1998); Hallinan (1976): spacing about 8 km, lifetimes of a few seconds, drift 10 to 20 km/s. Rays can cross the sky at "one hundred times" jet speed, though from the ground they look slower because they are far away (Davis, 30 March 1981). Measured sideways ray speeds: about 13 km/s east or west from keograms, and 10 to 20 km/s for rays in barium clouds during active aurora; a whole rayed form usually drifts slowly with the E×B drift. | **Cited**, Sandahl 2008 §3; gi.alaska.edu (re-read 2026-12-01). The 13 km/s and 10 to 20 km/s figures are **Cited from search excerpts only** (a Dartmouth rocket-lab poster and an OSTI barium-cloud record, [osti.gov 6873560](https://www.osti.gov/scitech/biblio/6873560)); the full texts were not opened. |
| T4 | Hallinan and Davis (1970) attributed curls to a Kelvin–Helmholtz instability driven by E×B drift shear; Trondsen and Cogger found arc width against wavelength consistent with it; Vogt et al. (1999) found growth faster than the shear alone explains, which an Alfvén wave could supply. | **Cited**, Sandahl 2008 §3 |
| T5 | Flickering aurora: typically 3 to 20 Hz. | **Cited**, Sandahl 2008 (Oguti 1981; Sakanoi and Fukunishi 2004) |
| T6 | Pulsating aurora: periods typically 2 to 20 s, with peak heights about 8 km lower. Measured at 3.3 Hz, patch on and off times are "erratic" and "not regularly periodic". | **Cited**, Wikipedia, "Changes with time"; Humberset et al. 2016, [arXiv 1612.00592](https://arxiv.org/abs/1612.00592) |
| T7 | Alfvén waves travelling Earthward accelerate the auroral electrons; their Poynting flux can power about a third of global auroral light, up to half before midnight. Lab measurements showed the resonant energy transfer. | **Cited**, Schroeder et al., Nat. Commun. 12, 3103 (2021), [PMC8184961](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8184961/) |
| T8 | A field line oscillating with a period of about six minutes made the aurora brighten and dim at the same pace (field-line resonance, THEMIS). | **Cited**, [NASA, 2016](https://www.nasa.gov/missions/themis/nasas-themis-sees-auroras-move-to-the-rhythm-of-earths-magnetic-field) |
| T9 | Substorm: quiet arcs turn active "in a few minutes" and recover over 1 to 3 hours; over a night forms run glow to corona and fade in reverse order. | **Cited**, Wikipedia, "Changes with time" |
| T10 | The ~3 Hz modulation inside pulsating patches named in this run's brief: **unconfirmed** (the sources read do not give it). Step 1 checks a pulsating-aurora review. | unconfirmed |

### 3.2 Every state of the dash, from the physics

| State | What the real aurora offers | Motion note for the dash (Our reading) |
|---|---|---|
| Start-up | A night runs glow, arc, rays, corona (T9) | The arc draws first as a 1 px line from the centre out (≤ 1 s, the family's sector boot), then the rays grow from both ends to the live rpm. Gear and speed live from frame 1. Skippable. |
| Idle | A quiet homogeneous arc | Short, still rays at the idle rpm; no drift, no pulsation (idle is still). Pulsating aurora (T6) is erratic, so it is never used as an idle animation. |
| Cruise | Steady rayed band | Ray heights hold; only distance moves the fold drift (brief). |
| Pull to limiter | Brightening and expansion before breakup | Heights grow from the ends inward; boost raises brightness on a log (IBC-like) scale. |
| Limiter | Breakup, corona | §7. Only the strip strobes. |
| Gear change | Energy arriving down the field line (T7) | §7. The reading drops at once; the glow decays with a 0.74 s time constant, inside the cited 0.7 to 0.84 s green lifetime (T1). |
| Braking | none specific | Longitudinal G compresses the curtain on the fluidSlosh spring (brief). |
| Drift, lateral G | Shear makes curls and folds (T3, T4) | Lean up to 12 deg; slip seeds Kelvin–Helmholtz curls along the base (§4.4). |
| Reverse, neutral | none | §6. |
| Shut-down, stale stream | Fade in reverse order (T9) | The host hides the dash; nothing to draw. |

## 4. The maths and physics

### 4.1 Catalog row, checked

Row: q(y) = q_max · exp(1 − y − e^(−y)); tan I = 2 tan λ; colours from 557.7, 630.0 and 427.8 nm through `spectrum_to_linear_srgb`. Tests: the profile peaks at 1 for y = 0 and integrates to e; the dip is 76.88° at 65°.

- **Computed: both test values hold.** ∫ q dy = 2.718281828 = e (scipy quad over −20 to 60; exactly, with u = e^(−y) the integral is e ∫ e^(−u) du = e). tan I = 2 tan 65° = 4.289, I = 76.876°.
- **The form is the Chapman production function** for one wavelength absorbed in an isothermal exponential atmosphere, at zero zenith angle, with y the height above the peak in scale heights. **Cited (2026-12-01):** a NASA technical report gives the "normalized Chapman production function q(z, χ)/q₀ = exp(1 − z − e^(−z) sec χ)" ([NTRS 19650007912](https://ntrs.nasa.gov/api/citations/19650007912/downloads/19650007912.pdf); quoted from a search excerpt, the PDF not opened). At χ = 0, sec χ = 1 and this is the row's q(y) exactly. The AFRL Handbook chapter 9 is still not read; it is not needed.
- **The dip formula, Cited (2026-12-01):** "tan I = 2 tan λ" ([Wikipedia, Magnetic dip](https://en.wikipedia.org/wiki/Magnetic_dip)). For a centred dipole λ is the magnetic latitude, which is how the row uses it (Our reading; the article says only "latitude"). Auroral electrons deposit energy with a different profile (Rees 1963; the Fang et al. 2010 parameterisation, [UCAR](https://data.ucar.edu/sq/dataset/electron-impact-ionization-a-new-parameterization-for-100-ev-to-1-mev-electrons)). So the ray profile is labelled MODEL. Its shape is right for the benchmark: a super-exponential fall below the peak (the sharp lower border, B2) and an e^(−y) tail above (the soft top). y must increase **upward**; flipped, the curtain has a soft bottom and a hard top, which no aurora shows.
- **Correction 1 (the catalog row needs fixing):** `spectrum_to_linear_srgb` cannot carry line spectra. It sums the colour matching functions on a 5 nm grid from 380 to 780 nm and balances the result for a reflectance under white light (`crates/fh6-kit/src/optics.rs`, line 302). 557.7 and 427.8 nm fall between samples (nearest 560 and 430), so a narrow line returns black; 630.0 hits a sample only by chance. The dash evaluates `cie_xyz(λ)` at each line, converts with `xyz_to_linear_srgb`, then maps into the sRGB gamut (§4.3). Suggested row text: "Colour of each emission line from `cie_xyz` at its wavelength, mapped into sRGB at constant OKLab hue."
- **Correction 2 (physics, not a number):** the blue 427.8 nm line is not a lower band. A statistical study of 57,907 simultaneous height pairs found green and blue both peak near 114 km (median 114.0 and 115.0 km; mean 114.84 and 116.55 km), "contrary to a common misconception that blue peaks below green"; blue is the more likely to peak high (above 130 km). **Cited**, Whiter et al., Ann. Geophys. 41, 1 (2023), [angeo](https://angeo.copernicus.org/articles/41/1/2023/angeo-41-1-2023.html). The red-violet lower border of intense displays comes from excited molecular nitrogen (**Cited**, atoptics; Wikipedia says blue and purple at the lower edges at the highest activity). So the violet belongs mixed through the green body, with a pink-violet fringe only at the bottom of bright rays.

### 4.2 Values the unit tests can assert (Computed)

| Quantity | Value |
|---|---|
| q(0), ∫q dy | 1, e = 2.718282 |
| q(−2), q(−1), q(−0.5), q(0.5), q(1), q(2), q(3), q(4) | 0.0124, 0.4876, 0.8618, 0.8989, 0.6922, 0.3213, 0.1288, 0.0489 |
| Half maximum at | y = −0.9852 and +1.4612 (FWHM 2.4464 scale heights) |
| 10% and 1% points | −1.5871 / +3.2644 and −2.0332 / +5.6015 |
| Light below height y (closed form) | exp(−e^(−y)), a Gumbel CDF: 0.3679 below the peak; 30% of the light lies below y = −0.1856, 90% below +2.2504 |
| Dip I and lean from vertical, 90° − I | 60°: 73.898° / 16.102°; 65°: 76.876° / 13.124°; **67°: 78.017° / 11.983°**; 70°: 79.686° / 10.314° |

- **Our reading: the lean.** The auroral zone is centred on 67° magnetic latitude (**Cited**, Wikipedia, "Characterisation"), where the field is 11.98° from vertical. That is the brief's "rays lean up to 12 deg" to 0.02°: the brief's maximum lean is the real field-line tilt at the centre of the auroral zone. Recommend latitude 67° as the model constant and the 12° cap as its consequence.
- **Our reading: why the rays still look vertical.** Arcs run east–west and the field tilts in the north–south plane, so a curtain seen broadside (as in ref. 1 and on the dash) shows its rays nearly upright; the tilt shows when looking along the arc. So rest is upright, and lateral G "turns the viewer" toward the arc's end, revealing up to the 12° tilt. This keeps "settles perfectly still" honest.
- **Ray profile on screen (Computed, proposal).** Put the arc at the lower 10% point (y = −1.587) and the reading edge (the ray top) at the upper 10% point (y = +3.264): 4.851 scale heights. At a 160 px ray the scale height is 32.98 px, the peak sits 52.3 px above the arc (32.7% of the ray, close to the brief's "lower 30% emissive") and the reading edge is a crisp palette-coloured tip at 160 px. The scale height scales with the rpm fraction, so the shape never changes, only its size.
- **Spring (Computed from `anim.rs`, period = undamped).** fluidSlosh T 0.62 s, ζ 0.35: ω = 10.134 rad/s, damped period 0.662 s, overshoot 30.9%, envelope τ 0.282 s, 2% settling 1.13 s (1.08 s simulated). Lean 12° over 160 px moves the tip 34.0 px if the ray is sheared (160 tan 12°, height kept), or 33.3 px if it is rotated (160 sin 12°, height drops to 156.5 px). Shear keeps the rpm reading exact, so shear is the right choice (Computed, re-run 2026-12-01).
- **Arc (Computed).** 1300 px span, 100 px sagitta: radius 2162.5 px, half-angle 17.49°, arc length 1320.4 px; 64 rays at 20.96 px pitch along the arc. If rays follow arc normals instead of the vertical, the end rays splay 17.5° outward: a corona seen from far off, an option for §7.

### 4.3 The emission colours (Computed with the kit's own `cie_xyz` fit)

| Line | CIE xy | Linear sRGB at Y = 1 (out of gamut) | Most saturated sRGB at the same OKLab hue | OKLCH hue | Nearest reserved token |
|---|---|---|---|---|---|
| O 557.7 nm green | 0.3603, 0.6369 | 0.294, 1.328, −0.168 | `#9CFF00` (L 0.90) | 132.1° | `go` `#2BE37A` at 151.9° |
| O 630.0 nm red | 0.7134, 0.2866 | 6.528, −0.536, −0.065 | `#FF0034` (L 0.63) | 23.4° | **`warning` `#FF2D3A` at 24.8°** |
| N₂⁺ 427.8 nm violet | 0.1647, 0.0061 | 18.2, −18.7, 145.3 | `#7600FF` (L 0.52) | 290.6° | **default `shift` `#7C5CFF` at 286.2°** |

- **The eye's weights** (ȳ at the line): 0.9955, 0.2637 and 0.009. For equal radiance the violet line is a hundred times dimmer than the green: physically the dash's violet is a faint tint, never a band.
- **Our reading: 557.7 nm is yellow-green**, not the emerald of camera photographs; the eye sees `#9CFF00`, cameras record bluer.
- **Conflict for the board:** the red line sits 1.4° of hue from the fixed `warning` red, which TOKENS.md keeps for redline, brake and alarms ("red is never structural", a palette primary within 15° of warning is rejected). The violet line sits 4.4° from the default `shift` colour, which the brief gives the ray tips at the shift rpm. §9 sets out the options.

### 4.4 Kelvin–Helmholtz curls (Computed)

The inviscid Rayleigh equation for the shear layer U(y) = U₀ tanh(y/δ), solved by finite differences (600 points on ±12δ): the fastest-growing wave has kδ = 0.445, growth rate 0.1897 U₀/δ, wavelength **14.12 δ**. Against T3, a 3 km curl spacing gives δ = 0.21 km and 8 km gives 0.57 km, the same order as the thin-arc widths Sandahl reviews (0.5 to 1.5 km gap, about 900 m Alfvénic arcs; **Cited**). For the dash: the base line's thickness sets δ, curls appear at 14.1 δ spacing, and they grow at 0.19 U/δ with U from the slip (§5). The thread re-checks kδ = 0.4446 and 0.1897 against Michalke (1964), whose values these match from memory only.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Ray reading height (tip) | `rpm`, `idle_rpm`, `max_rpm` | verified | f = (rpm − idle) ÷ (max − idle), clamped; 32 ray pairs light from both ends inward, each pair 3.125% of f; the tip is exact and never springs |
| Ray glow body | rpm via the tip | MODEL | Chapman profile scaled to the tip (§4.2); afterglow e^(−t/0.74 s) on fall only |
| Shift closing at the centre, tip colour | `shift_rpm` (Signals) | verified | steady at f ≥ shift fraction |
| Strip (16 pods) | `rpm`, `shift_rpm` | verified | family stages; limiter strobe (§7) |
| Gear, speed | `gear`, `speed` and its unit | verified | Saira 600 cap 200, Saira 300 cap 96 |
| Curtain shear and lift | `g_lat`, `g_long` (felt G = −acceleration) | verified | fluidSlosh; lean = 12° × clamp(g_lat ÷ 1.2 g) (the 1.2 g scale is a proposal) |
| Brightness | `boost` (psi) | verified | log scale, alpha ≤ 64 (brief); a car without boost uses `throttle` (verified) |
| Lower-border sharpness and violet fringe | `throttle` or `power` | verified | MODEL: harder precipitation reaches lower (the most energetic electrons reach about 80 km, atoptics; soft electrons below about 4 keV peak above 110 km, Whiter 2023) |
| KH curls along the base | body slip β = atan2(v_x, v_z) | derived from verified velocity | amplitude ∝ growth 0.19 U/δ with U from \|β\|, on a spring; zero below 3° slip |
| Fold drift | `distance_traveled` | decoded, offset confirmed at check C | fallback: integrate `speed_ms` × dt (exact enough); parked = still |
| Heading tape | `yaw` (orientation) | decoded, offset confirmed at check C | ticks every 15°; fallback: hide the tape (there is no verified heading) |
| Horizon line (§5.1) | `roll` | decoded, offset confirmed at check C | fallback: static line |
| Airborne | `g_vert` (acceleration_y), suspension | g_vert verified; suspension decoded, check C | §6 |

### 5.1 What the game cannot send

The benchmark is a natural light, so its "dropped parts" are the space weather and the scene around it. None of it may be faked.

| Real part | Replacement ideas (driven by telemetry) |
|---|---|
| Solar wind speed, IMF Bz, the Kp index | **(recommended) The car is the solar wind:** felt G drives shear and lift (brief) and power drives the "characteristic energy" (MODEL); no Kp readout is drawn. Second: a 0 to 9 ladder labelled RPM, never Kp. |
| The keogram scientists read the night by (ref. 8) | **(recommended) A drive keogram:** a thin rank-4 ribbon under speed and gear where each column is the curtain's height profile one second ago, scrolling left: the last 60 s of real rpm as an aurora scientist would plot it. No glow (rank 4). |
| Magnetic latitude and dip | **(recommended) A fixed model constant, 67°**, giving the 12° lean cap (§4.2). Second: tie latitude to car class (`car_class`, decoded, check C) so a faster class leans more: MODEL, weaker. |
| The landscape and lake under the arc (ref. 1) | **(recommended) A 1 px horizon silhouette** at ≤ 20% luminance that tilts with roll (check C) and is static until then: TJX's "subtle horizon" idea. Second: a faint reflection of the curtain in a "lake" band under the strip, mirrored live, alpha ≤ 16. |
| Stars | **(recommended) The `star_field_tile`** of the `Gt3RsApogee` kit at ≤ 8% luminance, static, masked to the sky above the arc. Second: none (pure OLED black). |
| Pulsating and flickering aurora (T5, T6) | Not reproduced: flicker is 3 to 20 Hz and pulsation is erratic, both forbidden as area motion. **(recommended)** The 10 Hz strip strobe is the only flicker, and it lies inside the natural 3 to 20 Hz band. |
| Navigation (heading is not navigation), media, phone, range, temperatures, warnings | Dropped: the benchmark has none and the brief needs none. Fuel is decoded (check C) but has no physical role in an aurora; leave it out. |

## 6. Edge cases

| Case | What the dash does |
|---|---|
| max_rpm 0 or below idle + 200 | f = 0; rays at the idle height; no shift closing; no division by zero (guard the span). |
| Idle near max | The 32 pairs still span idle to max; at least one pair lit whenever the engine runs. |
| 12,000+ rpm or diesel 4,500 | f is a fraction, so the curtain looks the same; the strip and shift fraction follow `shift_rpm`. |
| EV (single gear, odd rpm) | Same mapping; if max_rpm is implausible (≥ 25,000) the reading uses speed ÷ the learned top speed (MODEL), labelled. |
| Reverse, neutral | Glyph R or N; reverse mirrors the fold drift direction (distance runs back); neutral at idle is the still arc. |
| Gear above 10 | Glyph shows the number in fixed cells; the `[f32; 10]` table clamps. |
| mph and km/h, hp and kW | From `Signals.unit` and `power_unit`; no figure depends on the unit. |
| Limiter bounce ±50 rpm a frame | The tips follow exactly; the shift closing and tip colour use 2% hysteresis so the centre does not chatter. |
| Huge G (crash) | Lean clamps at 12°, lift at ±25%; the spring overshoot (31%) is clamped too. |
| Airborne | g_vert near 0: lift relaxes to rest; no special effect. |
| Stale or paused stream | The host hides the dash; springs freeze. |
| Palette extremes, random palettes | Tip and strip follow palette roles; the emission layer (if chosen, §9) is fixed and does not recolour. Test a black-ish primary: the tip keeps a 1 px rim at alpha ≥ 60. |
| User font swap | Cap-height sizing; the curtain does not depend on the font. |
| Reduced flash | Strip strobe becomes the 2 Hz breath; afterglow and curls stay (they are slow). |
| Colour-only cues, colour vision | Every stage is also a position: the closing at the centre and the pods. Red/green deuteranopia merges the green body and red crown, so the crown is never information. |

## 7. Signature moments

**Limiter and shift.** Only the 16-pod strip strobes: 10 Hz at 50% duty, a 2 Hz breath in reduced-flash mode.
1. **(recommended) Breakup.** At the shift rpm the last pair closes the curtain at the centre and every tip turns the palette `shift` colour, steady (brief). The strip's 10 Hz sits inside the real flicker band (T5), so the strobe reads as the aurora flickering at its edge. Nothing else flashes.
2. **Corona.** On the limiter the ray directions ease (fluidSlosh) from vertical to the arc normals, so the comb splays 17.5° at its ends toward a convergence point below the gear: the divergence point of refs 4 and 5. Steady; it relaxes when the rpm falls.
3. **Red crown.** Held on the limiter, a faint upper crown fills in with a slow time constant, like 630 nm with its 107 s lifetime scaled down (MODEL). Weakest: it needs a red that clashes with `warning` (§4.3).

**Gear change.**
1. **(recommended) Alfvén pulse.** An upshift sends one brightening down every ray from tip to base in about 120 ms (energy arriving down the field line, T7), then the green afterglow fades with the real 0.74 s lifetime while the tips drop instantly with the rpm. The brief's 1 px fold then travels along the base from the centre outward. Downshift: the fold travels inward and the pulse runs upward.
2. **Curl train.** The gear change seeds a Kelvin–Helmholtz wave at 14.1 δ spacing that rolls outward along the base and decays on the spring (§4.4).
3. **Afterglow only.** Just the 0.74 s decay of the old curtain behind the new, lower tips: the quietest option. It leaves 87.4%, 50.9% and 25.9% of the glow at 0.1, 0.5 and 1.0 s (Computed with τ = 0.74 s; **corrected 2026-12-01**: the earlier 86.7%, 49.0% and 24.0% were worked out with τ = 0.70 s).

## 8. What it needs from the 4K library

- **This dash's kit:** none. `kits.rs` lists AuroraVeil among the dashes with nothing layout-independent to make, and PREBUILD.md says it "draws its figure from the model". No `assets/clusters/aurora_veil/prebuild/manifest.json` exists on the PR #18 branch.
- **Shared parts to reuse:** `star_field_tile` (ComfyUI, seed 200003, kit `Gt3RsApogee`) for the optional faint sky; `mat::piano_black()` in the hero library for a black-glass binnacle face; the Saira and Chakra Petch fonts are in `assets/fonts/`.
- **The bespoke rule** (one ComfyUI and one Blender asset, visibly used) is not met by the library today.

LIBRARY GAP: ComfyUI `polar_night_airglow_plate`, a 3840 px wide sky plate of a faint airglow band low over a black horizon with sparse stars, ≤ 8% luminance, seamless left to right; the dash's bespoke ComfyUI asset behind the curtain (never the figure); asset-forge prebuild, ComfyUI lane.
LIBRARY GAP: Blender swatch `black_glass_gloss`, a 4096² seamless tile of deep black glass with a faint polished sheen and the normal and roughness passes; the floating black-glass face of the brief's Lucid Gravity reference and the dash's bespoke Blender asset; asset-forge prebuild, Blender lane.
LIBRARY GAP: computed `aurora_line_colours`, a 16-bit linear table of the three line colours (§4.3) and a 256 × 1 ramp along the Chapman height from violet-tinted green to red, made exactly on the CPU from `cie_xyz`; layout-independent and shared with any dash using the colour law's emission clause; asset-forge prebuild, computed lane.

## 9. Departures and open questions for the board

1. **Which layer is the figure.** The colour law allows the emission colours "on the rank-4 figure, and only there", but the brief makes the curtain the rank-3 tach and the heading tape rank 4. Recommended: the tips (the reading) stay on palette roles; the glow body below them is declared the rank-4 figure and may take the emission colours. The handover names this.
2. **Emission colours or palette.** Recommended default: green body (`#9CFF00` mapped, or the palette ramp per the law) with the violet only as a tint; the red crown off, because 630.0 nm is 1.4° from `warning`. Offer `config.extra.aurora_colour = "palette" | "emission"`, default "emission" without the crown.
3. **The tip colour at shift.** The default `shift` violet is 4.4° from the 427.8 nm violet. If the body carries violet, the shift tip needs its higher luminance and the closing position to stay distinct.
4. **The heading tape.** Yaw is now decoded (check C). Recommended: draw it once check C confirms the offset, hidden until then, as the category note says.
5. **Catalog row text** (`spectrum_to_linear_srgb` for lines, §4.1): the lead reports the fix.
6. **Rays vertical or along the arc normals.** Recommended vertical at rest (broadside view, §4.2) and normals only at the corona moment.
7. **Lean scale.** 12° at 1.2 g is a proposal; check against the felt-G range of the test cars.
8. **Customisable without losing the physics:** palette or emission colours (above), curtain brightness (alpha cap 64 and lower), star field on or off, horizon on or off, keogram on or off, ray count (48 or 64), all as `config.extra` keys; font through the user font role. Defaults: emission body, stars off, horizon on, keogram on, 64 rays.

### 9.4 Colours on real cars (2026-12-22)

The board uses the default palette. In the game the palette comes from the car's brand (`assets/car_brands/car_brands.json`), and there the look Lead · Design passed breaks (`boards\preflight\P2_brand_colours_1118.png`):

| Car | What the brand palette does to the board |
|---|---|
| Porsche, Ferrari, Toyota, Nissan, Honda and others | The beads turn alarm red; the shift border turns white |
| The 111 cars without a brand palette | The shift border turns red |
| Alfa Romeo | The shift border turns the curtain's own green |
| Subaru, Volkswagen, Aston Martin, Jaguar | The beads are too dark to see |
| Lamborghini, Lotus | The beads are as green as the curtain |

**The rule for the build:**

- **Beads:** the first of the brand's primary, accent and secondary colours that has a chroma of 0.06 or more and lies at least 25° of hue from alarm red (24.8°), 35° from the curtain's green (159°) and 20° from the border's violet (286.2°). It is lifted to an OKLCH lightness of 0.74 or more at the same hue. If none fits, ice blue `#2EE6FF`. Of 693 cars, 434 keep a colour of their brand and 259 get the ice blue (Porsche: the crest's gold).
- **Shift border:** the nitrogen violet `#7C5CFF` on every brand palette. It follows `palette.shift` only when the driver has set a palette of their own, and falls back to the violet if that colour is within 35° of the curtain's green. **RL21, a logged departure** from "shift lights stay on the palette": in this dash the colour comes from the model, because the violet is the nitrogen line at 427.8 nm. Lead · Design, 2026-12-22 11:22 UTC: "Yes: the shift border stays nitrogen violet on every brand palette, and follows `palette.shift` only when the driver has set a palette of their own." The beads' rule has the same yes. TJX has said nothing on it.
- A unit test runs the rule over every brand palette, a red, a green and a black custom palette, and random ones.

## 10. Sources

**Physics and observation**
- Whiter, Partamies, Gustavsson, Kauristie, "The altitude of green OI 557.7 nm and blue N2+ 427.8 nm aurora", Ann. Geophys. 41, 1–12 (2023): https://angeo.copernicus.org/articles/41/1/2023/angeo-41-1-2023.html
- Sandahl, Sergienko, Brändström, "Fine structure of optical aurora", JASTP 70, 2275–2292 (2008): https://amisr.com/publications/media/pub-pdfs/2008_Sandahl_10.1016j.jastp.2008.08.016.pdf
- Humberset et al., "Temporal characteristics and energy deposition of pulsating auroral patches", JGR (2016): https://arxiv.org/abs/1612.00592
- Schroeder et al., "Laboratory measurements of the physics of auroral electron acceleration by Alfvén waves", Nat. Commun. 12, 3103 (2021): https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8184961/
- NASA, "THEMIS sees auroras move to the rhythm of Earth's magnetic field" (2016): https://www.nasa.gov/missions/themis/nasas-themis-sees-auroras-move-to-the-rhythm-of-earths-magnetic-field
- Davis, "Auroral rays", Alaska Science Forum (1981): https://www.gi.alaska.edu/alaska-science-forum/auroral-rays
- Atmospheric Optics, "Glowing gases: aurorae": https://www.atoptics.co.uk/blog/glowing-gases-aurorae/
- Wikipedia, "Aurora" (sections Characterisation, Altitude, Forms, Colours, Changes with time): https://en.wikipedia.org/wiki/Aurora
- Bureau of Meteorology, "Characterising the aurora" (forms code, IBC): https://www.sws.bom.gov.au/Educational/1/1/8
- IAGA Resolution 4 (1973), brightness reporting: https://www.iaga-aiga.org/index.php?id=res4-73

**Leads not read in this run (step 1)**
- AFRL Handbook of Geophysics (1985), ch. 9 (Chapman function): https://www.ngdc.noaa.gov/stp/space-weather/online-publications/miscellaneous/afrl_publications/handbook_1985/Chptr09.pdf
- Fang et al. 2010, electron impact ionisation parameterisation: https://data.ucar.edu/sq/dataset/electron-impact-ionization-a-new-parameterization-for-100-ev-to-1-mev-electrons
- Baranoski et al., simulating auroral dynamics (graphics): http://cuca.cs.uwaterloo.ca/resources/docs/aurora-dynamics.pdf
- Mesoscale auroral curls, GRL 2024: https://agupubs.onlinelibrary.wiley.com/doi/full/10.1029/2023GL107889

**Images:** the twelve Wikimedia Commons pages in §2.

**Repository:** `program/phases/07-cluster-factory/CATALOG.md` (brief, category note, colour law, maths row); `docs/design/TOKENS.md` (warning, shift, go, strobe, budget); `docs/design/families/sci-fi.md`; `crates/fh6-kit/src/optics.rs` (`cie_xyz`, `spectrum_to_linear_srgb`); `crates/fh6-kit/src/anim.rs` and `tokens.rs` (fluidSlosh); `docs/TELEMETRY_USAGE_MATRIX.md`; PR #18 branch `PREBUILD.md` and `tools/asset-forge/src/prebuild/kits.rs`.

## 11. Pre-build check (orch-psychedelic, 2026-12-01)

Done ahead of the dash thread, without builds or GPU. Reference list: `D:\FH6\dashes\aurora_veil\references\SOURCES.md` (nine links with licences, no files saved).

### 11.1 Facts checked against sources

| Item | Result | Label |
|---|---|---|
| q(y) = q_max exp(1 − y − e^(−y)) is the Chapman production function | Holds: NASA gives q/q₀ = exp(1 − z − e^(−z) sec χ); χ = 0 gives the row. | **Cited** (§4.1) |
| Peak 1 at y = 0, integral e | Holds: q(0) = 1; numeric integral 2.718282. Every value in §4.2 (q at eight points, half-max, 10% and 1% points, Gumbel 30% and 90%) re-run and matches. | **Computed** (re-run with awk, 2026-12-01) |
| tan I = 2 tan λ; 76.88° at 65° | Holds: 2 tan 65° = 4.289, I = 76.876°. Lean at 67° is 11.983°. | **Cited** (Wikipedia, Magnetic dip) and **Computed** |
| Auroral zone centred on 67° | Holds: "centred on 67° north and south", about 6° wide. | **Cited** (Wikipedia, Aurora) |
| 557.7 nm at about 100 to 150 km | Holds. | **Cited** (atoptics) |
| 630.0 nm above 200 km (the task's wording) | **Corrected:** red spans 150 to 250 km, rarely past 600 km; "above 200 km" is too high for its lower edge. | **Cited** (atoptics) |
| 427.8 nm altitude | Holds as §4.1 Correction 2: green and blue both peak near 114 km (medians 114.0 and 115.0 km, 57,907 pairs). Wikipedia still says blue sits lower; Whiter 2023 calls that a misconception. | **Cited** (Whiter et al. 2023) |
| 630.0 nm lifetime ~110 s | Holds (atoptics 110 s; others 110 to 120 s). The note's "107 s" from Wikipedia is **corrected**: Wikipedia now says "up to two minutes". | **Cited** (T1) |
| 557.7 nm lifetime ~0.7 s | Holds as a range, 0.7 to 0.84 s. The dash's 0.74 s is a choice inside it. | **Cited** range, **Our reading** value |
| Afterglow at 0.1, 0.5, 1.0 s | **Corrected:** 87.4%, 50.9%, 25.9% at τ 0.74 s (the old figures used 0.70 s). | **Computed** |
| Spring numbers (fluidSlosh 0.62 s, ζ 0.35) | Hold: ω 10.134, damped period 0.662 s, overshoot 30.9%, τ 0.282 s. Token confirmed in `crates/fh6-kit/src/tokens.rs` line 112. | **Computed** |
| Arc (1300 span, 100 sagitta) | Holds: R 2162.5 px, half-angle 17.49°, length 1320.4 px; 20.96 px is the centre pitch of 64 rays end to end (63 gaps). | **Computed** |
| Ray structure | Holds: "pickets in a fence", spirals "a kilometer or two across". | **Cited** (Davis 1981) |
| Ray speed | Added: ~13 km/s (keograms), 10 to 20 km/s (barium-cloud rays); "a hundred times a jet". From the ground they look slower. | **Cited** (search excerpts; T3) |
| Emission colours (§4.3) | xy and linear sRGB for all three lines re-run from the kit's `cie_xyz` fit and match to the digits given. | **Computed** |
| `spectrum_to_linear_srgb` cannot carry a line | Holds: `crates/fh6-kit/src/optics.rs` line 357 sums a 5 nm grid from 380 to 780 nm and normalises to white. Use `cie_xyz` (line 331) and `xyz_to_linear_srgb` (line 345). | **Our reading** of the code |
| ~3 Hz modulation in pulsating patches (T10) | Still unconfirmed. Wikipedia gives only 2 to 20 s periods. Not used. | unconfirmed |

### 11.2 Five-golden inspection (DESIGN_BAR §1)

Read at the `02_mid_cruise` state with the Read tool on 2026-12-01.
- **LiquidGlass:** the gear is a real optical object with rim light and true black around it. The aurora's black sky must be as clean: off pixels stay `#000000` between rays, and the gear must read as a lit object, not a flat numeral.
- **PorscheAnalog:** every readout sits inside an instrument with ticks and a bezel. The curtain needs a scale too: a few fine ticks or numerals on the field arc so the ray tips read as rpm, not decoration.
- **BoschDdu:** a strict grid and labelled tiles, one hierarchy. The gear, speed and strip need a fixed grid under the arc; nothing floats at random.
- **Gt7HoodPro:** a dark-until-alert strip and a compact hardware rail. The 16-pod strip should be dark and formed when unlit (caps with their own shape), lit only by rpm.
- **RetroCyber:** the family pattern-setter: a true-black cavity with emission inside it, a ghosted scale and labels under every zone. The curtain is emission in a cavity in the same way; ghost ray stubs at low alpha can show the full scale at idle.

### 11.3 Kit and prebuild reuse gate (`kit-and-prebuild-reuse-gate`, pre-Penpot lines)

- `KPR1`: yes. No `assets/clusters/aurora_veil/` folder exists on this branch. `PREBUILD.md` line 25 says AuroraVeil "draw[s] its figure from the model"; `tools/asset-forge/src/prebuild/kits.rs` line 13 lists it with nothing to prebuild. `tools/asset-forge/src/recipes/aurora_veil.rs` is an empty stub.
- `KPR2`: yes. The figure maps to existing kit parts: rays as `Shape::Polyline` or gradient strips with `Paint::Gradient` (route (a) of the maths section), bloom from the kit's bloom pass, the lean and lift on `anim::Spring` with the `fluid_slosh` token (`tokens.rs` 97, 112), shift hysteresis on `anim::Hysteresis`, the strobe on `anim::Strobe`/`StrobeClock`, colour from `optics::cie_xyz` + `xyz_to_linear_srgb` and `color::Oklch` for the gamut map, legibility from `pool.rs` `Pool`. No new shader is needed.
- `KPR3`: yes. Reuse `common::hero_gear::HeroGear` (gear), `common::speed::TabularSpeed` (speed), `common::shift` (`PodStyle`, `draw_pod`, `LimiterCue`) for the 16-pod strip, `common::label` (`micro_label`, `logo_zone`) for labels and the brand zone, `review.rs` for the states. `housing.rs`: the brief has no housing. `common::tach` and `common::ribbon` do not fit a comb of rays; the comb is the dash's own code.
- `KPR4`: NOT ASSESSED (pre-cloud). Note for that step: `star_field_tile` (seed 200003) is in `assets/clusters/gt3_rs_apogee/prebuild/manifest.json` with `"runtime": []`, so only its Drive master exists; a runtime copy must be made before this dash can load it. `mat::piano_black()` is at `tools/asset-forge/src/hero/mat.rs` line 221.
- `KPR5`: yes. The departures are the three LIBRARY GAP lines of §8, each with its reason. No new optical effect: emission colour uses existing `optics.rs` functions, so `docs/specs/optics.md` needs nothing.
- `KPR8`, `KPR9`: NOT ASSESSED (no asset made yet). `star_field_tile`'s manifest records a seam score of 1.0866 but no 1:1 inspection for this dash's use.
- **`spectrum_to_linear_srgb` exists:** yes, `crates/fh6-kit/src/optics.rs` line 357. It is the wrong tool for line spectra (11.1).

### 11.4 Siblings and the repeated skeleton

AuroraVeil is the only Psychedelic dash whose figure is light in an empty sky. KineticLiquidMetal is a chrome blob with an oil film, CymaticResonanceField sand on a tilted plate, ChronoMultiverse black ferrofluid spikes on an arc, HarmonographDrive a pendulum figure in a drawing table, IsochromaticLoadPath fringes in a top-down car, AbyssalShearBloom two glowing wake wings, AeroSmokeTunnel smoke lines round a car plan. Its nearest look-alikes are ChronoMultiverse (a row of vertical features along a 1300 px crown arc, growing with rpm) and, in the Sci-Fi family, SolarisWarpCore (rising soft-edged plasma filaments). AmgMbuxSuperscreen's 3D trail curtain is a third. To stay apart: AuroraVeil's rays are soft, light-only, sharp at the bottom and fading at the top, with no solid body and no rim; ChronoMultiverse's spikes are black solids with specular rims, sharp at the top. At thumbnail the comb must read as hanging light, not bars.

**Skeleton flag: yes, partly.** The brief puts the gear at the centre under the apex, speed "beside the gear", a straight bead strip above the gear, and Chakra Petch labels: the audit's repeated skeleton (centre object, plain speed to the side, bead row above), less the wordmark. **Bare-text flag: yes.** Speed (Saira 300, cap 96) is bare type beside the gear, and G has no readout at all, only the sway. The board should give the speed an instrument of its own (for example a short scaled section of the field arc, or a second, smaller curtain read on the same law) and decide whether felt G needs a visible scale.

### 11.5 Open questions

1. Which layer is the figure (rank 3 tach or rank 4 glow) under the colour law: §9.1 still needs a ruling.
2. Is the 630.0 nm red crown allowed at all, given `warning` is 1.4° of hue away (§4.3)? Recommended off.
3. How does the board avoid the audit skeleton: does speed move off the gear's side, and does it get an instrument?
4. Is a runtime copy of `star_field_tile` wanted, or are the stars dropped (pure black)?
5. The 1.2 g lean scale (§9.7) still needs the felt-G range of the test cars.
6. The ~3 Hz pulsation (T10) stays unconfirmed; nothing depends on it.

### 11.6 What the build thread can skip

- Re-checking the Chapman form, the dip formula, the test values and every number in §4.2 and §4.3: done above, all hold.
- Looking for a source for the 630.0 and 557.7 nm altitudes and lifetimes, the 427.8 nm height and the 67° zone: cited above.
- Finding reference photos: nine are listed with licences in `SOURCES.md`.
- The five-golden inspection and the pre-Penpot lines of the reuse gate (`KPR1`, `KPR2`, `KPR3`, `KPR5`): done in 11.2 and 11.3. The thread still runs `KPR4`, `KPR8` and `KPR9` before any cloud job.
- Looking for a prebuild set: there is none, and none is due.

## 12. Recovered draft research checkpoint — 2026-12-22 (historical evidence)

The original AuroraVeil draft at `eba963d7` is retained verbatim below for its reference updates, board evidence, pre-flight charts and model proposals. Current sections 1–11 remain the operative research and corrections; the separately retained dated section 9.4 records the specifically approved RL21 colour departure. Any other disagreement remains subject to the actual board and runtime checks, not accepted by this source-only transfer.

~~~~markdown
# AuroraVeil: research note

Build #32, catalog row 45, category Psychedelic, Target `concept`, family Sci-Fi (Design Council 3C, FUI dialect), view cockpit. A polar-night curtain whose 64 rays are the tach, rising from a 1 px field arc over the gear. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read on 2026-11-28 in the source linked; **Computed** means worked out here with `python3 -I` (numpy, scipy) from cited constants or from the brief's own numbers, with inputs and results given so the thread can re-run them; **Our reading** is a conclusion drawn for this dash, open to the direction check. Anything the dash draws that is modelled rather than exact is marked MODEL.

## 1. The benchmark

**One benchmark: a rayed auroral curtain (a discrete arc, "rayed band" in the observers' code) seen from the ground in the auroral zone, as in the US Air Force photograph "Aurora borealis over Eielson Air Force Base, Alaska" (ref. 1).** All-sky time-lapse and keograms (refs 8, 9) are the motion reference for the same object. What makes it recognisable:

| # | Feature | Source |
|---|---|---|
| B1 | **Pickets in a fence.** Rays stand in the arc "like pickets in a fence", lined up with the magnetic field, which is nearly vertical; seen overhead they are tight spirals "only a kilometer or two across". | **Cited**, Davis, Alaska Science Forum, [gi.alaska.edu](https://www.gi.alaska.edu/alaska-science-forum/auroral-rays) |
| B2 | **A sharp lower edge and a soft top.** Few oxygen atoms below about 100 km give the "abrupt-looking end of the lower edges of the curtains"; thinning oxygen makes the tops faint. | **Cited**, [Wikipedia, Aurora](https://en.wikipedia.org/wiki/Aurora), "Colours and wavelengths" |
| B3 | **Green body, red crown.** Green 557.7 nm between about 100 and 150 km; red 630.0 nm from 150 km up to about 250 km, rarely beyond 600 km, because below 150 km the red state is lost to collisions. | **Cited**, Atmospheric Optics, [atoptics.co.uk](https://www.atoptics.co.uk/blog/glowing-gases-aurorae/) |
| B4 | **Folds.** "The similarity to curtains is often enhanced by folds within the arcs"; arcs can break up into rapidly changing rayed features. | **Cited**, Wikipedia, "Forms" |
| B5 | **Five ground forms**, faintest to most visible: glow, patches, arcs, rays, coronas (rays that "diverge from one point"). Shape letters A arc, B band, C corona, D drapery, R rays; structure H homogeneous, R rayed, P pulsating. | **Cited**, Wikipedia, "Forms"; Bureau of Meteorology, [sws.bom.gov.au](https://www.sws.bom.gov.au/Educational/1/1/8) |
| B6 | **Black sky between.** Stars show "undiminished through the glow"; IBC I (1 kR) is as bright as the Milky Way, IBC IV (1000 kR) as the full moon. | **Cited**, Wikipedia, "Forms"; BoM IBC table |

**Our reading:** the benchmark is mostly black. Its light is a thin, near-vertical comb with a hard bottom edge and a long fading top, which suits an OLED and the brief's "the sky stays black". The visual review asks: does the render show a picket-fence comb, a sharp lower border, a fade upward and a fold, and nothing else lit? The brief's other references (Lucid Gravity's black glass, BMW Panoramic Vision's dark band) are restraint references for the housing, not the benchmark. No better real target was found: no production car shows an aurora figure.

### 1.1 The five golden dashes (2026-12-22)

Looked at side by side with board r2.1 in mid cruise (goldens of `02_mid_cruise`; Gt7HoodPro in its hood view).

| Golden | What it does well | What this dash takes from it |
|---|---|---|
| `LiquidGlass` | The revs arch over the gear; thin light on true black | The same order: revs on top, gear under the apex, black between the parts |
| `PorscheAnalog` | Rendered hardware with real light and depth | The depth has to come from the massif: snow and rock from Blender, lit by the live curtain |
| `BoschDdu` | A strict grid; the gear is the largest thing | One baseline for logo, gear, speed and unit (y 1944), one for the keogram (y 2050) |
| `Gt7HoodPro` | Dark until there is something to say | The bead over the gear stays dark until the limiter |
| `RetroCyber` | Light that looks emitted: bright core, soft glow, faint ghost segments | Rays with a bright core and a soft top; the quiet arc as the curtain's ghost |

Two honest differences: this dash prints four live values (revs, gear, speed, the last minute) where the goldens print six or more, because G, boost and slip show as movement here; and its KEOGRAM and NOW labels are larger than any label on the goldens. The second goes to the direction check.

### 1.2 The seven sibling dashes (2026-12-22)

| Sibling, newest board | Its figure | The revs run | Can it be confused with this dash? |
|---|---|---|---|
| `KineticLiquidMetal` v14 | A puddle of liquid metal round the gear | Clockwise on a dial | no |
| `CymaticResonanceField` r1.2 | Sand figures on a plate in perspective | Round the plate's rim | no |
| `ChronoMultiverse` r6.1 | Ferrofluid spikes on an arched bar | Left to right | Nearest in layout: an arch over its numerals, the gear under the apex, the logo at the lower left |
| `HarmonographDrive` r3.3 | A pendulum drawing between two dials | Round a dial | no |
| `IsochromaticLoadPath` r3 | Stress fringes in a wishbone-shaped body | Left to right on a straight bar | no |
| `AeroSmokeTunnel` r3 | Smoke lines round a model car in a milled frame | Left to right in a glass tube | no |
| `AbyssalShearBloom` r2 | Glowing plankton in a flask-shaped channel | Along the channel | Nearest in light: a blue glow on black |

AuroraVeil is the only one whose revs close from both ends, the only green one, the only one with a landscape, and the only one with no frame or hardware at all.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: green rayed curtain over a lake, the lower border sharp, rays fading upward, a fold at left (public domain, USAF) | https://upload.wikimedia.org/wikipedia/commons/d/d3/Aurora_borealis_over_Eielson_Air_Force_Base%2C_Alaska.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_borealis_over_Eielson_Air_Force_Base,_Alaska.jpg) |
| 2 | Eight forms side by side, Iceland 2014, two exposure rows (30 to 20 s and 4 s): the naked-eye look versus the camera look | https://upload.wikimedia.org/wikipedia/commons/2/29/Aurora_shapes.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_shapes.jpg) |
| 3 | Rare strong red crown over green, Tromsø 2011 (B3) | https://upload.wikimedia.org/wikipedia/commons/1/1a/Red_and_green_auroras.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Red_and_green_auroras.jpg) |
| 4 | Corona: looking straight up into the divergence point, magenta, G5 storm, Sweden 2024 | https://upload.wikimedia.org/wikipedia/commons/e/e3/Magenta_G5_aurora_over_Tuntorp%2C_Lysekil_Municipality_11.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Magenta_G5_aurora_over_Tuntorp,_Lysekil_Municipality_11.jpg) |
| 5 | Corona overhead, Iowa, 10 May 2024 | https://upload.wikimedia.org/wikipedia/commons/4/4f/Auroral_Corona_Onawa_IA.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Auroral_Corona_Onawa_IA.jpg) |
| 6 | Purple aurora, Alaska (Geophysical Institute, CC BY-SA 4.0): the violet and pink end of the palette | https://upload.wikimedia.org/wikipedia/commons/1/12/Aurora2.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora2.jpg) |
| 7 | Seen from the ISS, August 2017: the layered curtain edge-on, green below, red above | https://upload.wikimedia.org/wikipedia/commons/5/52/Aurora_australis_ISS.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_australis_ISS.jpg) |
| 8 | Keogram explainer: one all-sky night (2 s frames, Dawson City 2021) reduced to a time-by-latitude strip | https://upload.wikimedia.org/wikipedia/commons/d/d0/Keogram_explainer.gif | [Commons](https://commons.wikimedia.org/wiki/File:Keogram_explainer.gif) |
| 9 | Time-lapse of a curtain, northern Norway (video, 19 s) | https://upload.wikimedia.org/wikipedia/commons/4/4f/Aurora_timelapse.ogv | [Commons](https://commons.wikimedia.org/wiki/File:Aurora_timelapse.ogv) |
| 10 | Blue-through-red rays from southern England, 10 May 2024 | https://upload.wikimedia.org/wikipedia/commons/f/fa/AuroraBorealisOkeford20240510-01.jpg | [Commons](https://commons.wikimedia.org/wiki/File:AuroraBorealisOkeford20240510-01.jpg) |
| 11 | Green arcs over Vadsø, Norway (public domain) | https://upload.wikimedia.org/wikipedia/commons/f/f9/Polarlicht2012.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Polarlicht2012.jpg) |
| 12 | Magnetosphere schematic, the field lines that guide the rays (NASA, public domain) | https://upload.wikimedia.org/wikipedia/commons/b/bb/Structure_of_the_magnetosphere_LanguageSwitch.svg | [Commons](https://commons.wikimedia.org/wiki/File:Structure_of_the_magnetosphere_LanguageSwitch.svg) |

Drive `references` folder (with `SOURCES.md`): https://drive.google.com/drive/folders/16YxqscXV85I3EK_4TQLsj_0w-jdhLsNZ (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\aurora_veil\references\`). No image bytes were saved here; the PC fetches the listed URLs. **Our reading on photos:** long exposures (ref. 2, top row) smear rays into smooth bands and saturate the colour; the 4 s row is nearer what the eye and the dash should show.

## 3. How the real thing behaves, with motion notes

### 3.1 The physics of time

| # | Fact | Source |
|---|---|---|
| T1 | 557.7 and 630.0 nm are forbidden transitions of atomic oxygen; their lifetimes, 0.7 s and 107 s, set "the graduality ... of flaring and fading". Other sources give 120 s and 110 s for the red line. | **Cited**, Wikipedia, "Colours"; Sandahl et al. 2008 §2 ([pdf](https://amisr.com/publications/media/pub-pdfs/2008_Sandahl_10.1016j.jastp.2008.08.016.pdf)); atoptics |
| T2 | The green lifetime "will obscure fast temporal variations" in TV frames. Nitrogen transitions are "much faster" (prompt). | **Cited**, Sandahl 2008; Wikipedia |
| T3 | Curls: typical size 1 to 2 km, preferred spacing 3 km, lifetime 0.25 to 0.75 s (Trondsen and Cogger 1998); Hallinan (1976): spacing about 8 km, lifetimes of a few seconds, drift 10 to 20 km/s. Rays can cross the sky at "one hundred times" jet speed. | **Cited**, Sandahl 2008 §3; gi.alaska.edu |
| T4 | Hallinan and Davis (1970) attributed curls to a Kelvin–Helmholtz instability driven by E×B drift shear; Trondsen and Cogger found arc width against wavelength consistent with it; Vogt et al. (1999) found growth faster than the shear alone explains, which an Alfvén wave could supply. | **Cited**, Sandahl 2008 §3 |
| T5 | Flickering aurora: typically 3 to 20 Hz. | **Cited**, Sandahl 2008 (Oguti 1981; Sakanoi and Fukunishi 2004) |
| T6 | Pulsating aurora: periods typically 2 to 20 s, with peak heights about 8 km lower. Measured at 3.3 Hz, patch on and off times are "erratic" and "not regularly periodic". | **Cited**, Wikipedia, "Changes with time"; Humberset et al. 2016, [arXiv 1612.00592](https://arxiv.org/abs/1612.00592) |
| T7 | Alfvén waves travelling Earthward accelerate the auroral electrons; their Poynting flux can power about a third of global auroral light, up to half before midnight. Lab measurements showed the resonant energy transfer. | **Cited**, Schroeder et al., Nat. Commun. 12, 3103 (2021), [PMC8184961](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8184961/) |
| T8 | A field line oscillating with a period of about six minutes made the aurora brighten and dim at the same pace (field-line resonance, THEMIS). | **Cited**, [NASA, 2016](https://www.nasa.gov/missions/themis/nasas-themis-sees-auroras-move-to-the-rhythm-of-earths-magnetic-field) |
| T9 | Substorm: quiet arcs turn active "in a few minutes" and recover over 1 to 3 hours; over a night forms run glow to corona and fade in reverse order. | **Cited**, Wikipedia, "Changes with time" |
| T10 | Pulsating patches carry an inner modulation of about 3 Hz (3 ± 1 Hz, up to about 20% of the brightness). The dash does not use it. | **Cited**, from search extracts on 2026-12-22, not the full texts: Kawamura's thesis ([UEC](https://uec.repo.nii.ac.jp/record/9968/files/1841002_Thesis.pdf)); Nanjo et al. ([preprint](https://egusphere.copernicus.org/preprints/2026/egusphere-2026-2506/)) |

### 3.2 Every state of the dash, from the physics

| State | What the real aurora offers | Motion note for the dash (Our reading) |
|---|---|---|
| Start-up | A night runs glow, arc, rays, corona (T9) | The arc draws first as a 1 px line from the centre out (≤ 1 s, the family's sector boot), then the rays grow from both ends to the live rpm. Gear and speed live from frame 1. Skippable. |
| Idle | A quiet homogeneous arc | Short, still rays at the idle rpm; no drift, no pulsation (idle is still). Pulsating aurora (T6) is erratic, so it is never used as an idle animation. |
| Cruise | Steady rayed band | Ray heights hold; only distance moves the fold drift (brief). |
| Pull to limiter | Brightening and expansion before breakup | Heights grow from the ends inward; boost raises brightness on a log (IBC-like) scale. |
| Limiter | Breakup, corona | §7. Only the strip strobes. |
| Gear change | Energy arriving down the field line (T7) | §7. The reading drops at once; the glow decays with the real 0.74 s green lifetime. |
| Braking | none specific | Longitudinal G compresses the curtain on the fluidSlosh spring (brief). |
| Drift, lateral G | Shear makes curls and folds (T3, T4) | Lean up to 12 deg; slip seeds Kelvin–Helmholtz curls along the base (§4.4). |
| Reverse, neutral | none | §6. |
| Shut-down, stale stream | Fade in reverse order (T9) | The host hides the dash; nothing to draw. |

## 4. The maths and physics

### 4.1 Catalog row, checked

Row: q(y) = q_max · exp(1 − y − e^(−y)); tan I = 2 tan λ; colours from 557.7, 630.0 and 427.8 nm through `spectrum_to_linear_srgb`. Tests: the profile peaks at 1 for y = 0 and integrates to e; the dip is 76.88° at 65°.

- **Computed: both test values hold.** ∫ q dy = 2.718281828 = e (scipy quad over −20 to 60; exactly, with u = e^(−y) the integral is e ∫ e^(−u) du = e). tan I = 2 tan 65° = 4.289, I = 76.876°.
- **The form is the Chapman production function** for one wavelength absorbed in an isothermal exponential atmosphere, at zero zenith angle, with y the height above the peak in scale heights (Our reading from the standard form; step 1 cites a textbook for it, for example chapter 9 of the AFRL Handbook of Geophysics 1985, [ngdc.noaa.gov](https://www.ngdc.noaa.gov/stp/space-weather/online-publications/miscellaneous/afrl_publications/handbook_1985/Chptr09.pdf), not read in this run). Auroral electrons deposit energy with a different profile (Rees 1963; the Fang et al. 2010 parameterisation, [UCAR](https://data.ucar.edu/sq/dataset/electron-impact-ionization-a-new-parameterization-for-100-ev-to-1-mev-electrons)). So the ray profile is labelled MODEL. Its shape is right for the benchmark: a super-exponential fall below the peak (the sharp lower border, B2) and an e^(−y) tail above (the soft top). y must increase **upward**; flipped, the curtain has a soft bottom and a hard top, which no aurora shows.
- **Correction 1 (the catalog row needs fixing):** `spectrum_to_linear_srgb` cannot carry line spectra. It sums the colour matching functions on a 5 nm grid from 380 to 780 nm and balances the result for a reflectance under white light (`crates/fh6-kit/src/optics.rs`, line 302). 557.7 and 427.8 nm fall between samples (nearest 560 and 430), so a narrow line returns black; 630.0 hits a sample only by chance. The dash evaluates `cie_xyz(λ)` at each line, converts with `xyz_to_linear_srgb`, then maps into the sRGB gamut (§4.3). Suggested row text: "Colour of each emission line from `cie_xyz` at its wavelength, mapped into sRGB at constant OKLab hue."
- **Correction 2 (physics, not a number):** the blue 427.8 nm line is not a lower band. A statistical study of 57,907 simultaneous height pairs found green and blue both peak near 114 km (median 114.0 and 115.0 km; mean 114.84 and 116.55 km), "contrary to a common misconception that blue peaks below green"; blue is the more likely to peak high (above 130 km). **Cited**, Whiter et al., Ann. Geophys. 41, 1 (2023), [angeo](https://angeo.copernicus.org/articles/41/1/2023/angeo-41-1-2023.html). The red-violet lower border of intense displays comes from excited molecular nitrogen (**Cited**, atoptics; Wikipedia says blue and purple at the lower edges at the highest activity). So the violet belongs mixed through the green body, with a pink-violet fringe only at the bottom of bright rays.

### 4.2 Values the unit tests can assert (Computed)

| Quantity | Value |
|---|---|
| q(0), ∫q dy | 1, e = 2.718282 |
| q(−2), q(−1), q(−0.5), q(0.5), q(1), q(2), q(3), q(4) | 0.0124, 0.4876, 0.8618, 0.8989, 0.6922, 0.3213, 0.1288, 0.0489 |
| Half maximum at | y = −0.9852 and +1.4612 (FWHM 2.4464 scale heights) |
| 10% and 1% points | −1.5871 / +3.2644 and −2.0332 / +5.6015 |
| Light below height y (closed form) | exp(−e^(−y)), a Gumbel CDF: 0.3679 below the peak; 30% of the light lies below y = −0.1856, 90% below +2.2504 |
| Dip I and lean from vertical, 90° − I | 60°: 73.898° / 16.102°; 65°: 76.876° / 13.124°; **67°: 78.017° / 11.983°**; 70°: 79.686° / 10.314° |

- **Our reading: the lean.** The auroral zone is centred on 67° magnetic latitude (**Cited**, Wikipedia, "Characterisation"), where the field is 11.98° from vertical. That is the brief's "rays lean up to 12 deg" to 0.02°: the brief's maximum lean is the real field-line tilt at the centre of the auroral zone. Recommend latitude 67° as the model constant and the 12° cap as its consequence.
- **Our reading: why the rays still look vertical.** Arcs run east–west and the field tilts in the north–south plane, so a curtain seen broadside (as in ref. 1 and on the dash) shows its rays nearly upright; the tilt shows when looking along the arc. So rest is upright, and lateral G "turns the viewer" toward the arc's end, revealing up to the 12° tilt. This keeps "settles perfectly still" honest.
- **Ray profile on screen (Computed, proposal).** Put the arc at the lower 10% point (y = −1.587) and the reading edge (the ray top) at the upper 10% point (y = +3.264): 4.851 scale heights. At a 160 px ray the scale height is 32.98 px, the peak sits 52.3 px above the arc (32.7% of the ray, close to the brief's "lower 30% emissive") and the reading edge is a crisp palette-coloured tip at 160 px. The scale height scales with the rpm fraction, so the shape never changes, only its size.
- **Spring (Computed from `anim.rs`, period = undamped).** fluidSlosh T 0.62 s, ζ 0.35: ω = 10.134 rad/s, damped period 0.662 s, overshoot 30.9%, envelope τ 0.282 s, 2% settling 1.13 s (1.08 s simulated). Lean 12° over 160 px moves the tip 34.0 px.
- **Arc (Computed).** 1300 px span, 100 px sagitta: radius 2162.5 px, half-angle 17.49°, arc length 1320.4 px; 64 rays at 20.96 px pitch along the arc. If rays follow arc normals instead of the vertical, the end rays splay 17.5° outward: a corona seen from far off, an option for §7.

### 4.3 The emission colours (Computed with the kit's own `cie_xyz` fit)

| Line | CIE xy | Linear sRGB at Y = 1 (out of gamut) | Most saturated sRGB at the same OKLab hue | OKLCH hue | Nearest reserved token |
|---|---|---|---|---|---|
| O 557.7 nm green | 0.3603, 0.6369 | 0.294, 1.328, −0.168 | `#9CFF00` (L 0.90) | 132.1° | `go` `#2BE37A` at 151.9° |
| O 630.0 nm red | 0.7134, 0.2866 | 6.528, −0.536, −0.065 | `#FF0034` (L 0.63) | 23.4° | **`warning` `#FF2D3A` at 24.8°** |
| N₂⁺ 427.8 nm violet | 0.1647, 0.0061 | 18.2, −18.7, 145.3 | `#7600FF` (L 0.52) | 290.6° | **default `shift` `#7C5CFF` at 286.2°** |

- **The eye's weights** (ȳ at the line): 0.9955, 0.2637 and 0.009. For equal radiance the violet line is a hundred times dimmer than the green: physically the dash's violet is a faint tint, never a band.
- **Our reading: 557.7 nm is yellow-green**, not the emerald of camera photographs; the eye sees `#9CFF00`, cameras record bluer.
- **Conflict for the board:** the red line sits 1.4° of hue from the fixed `warning` red, which TOKENS.md keeps for redline, brake and alarms ("red is never structural", a palette primary within 15° of warning is rejected). The violet line sits 4.4° from the default `shift` colour, which the brief gives the ray tips at the shift rpm. §9 sets out the options.

### 4.4 Kelvin–Helmholtz curls (Computed)

The inviscid Rayleigh equation for the shear layer U(y) = U₀ tanh(y/δ), solved by finite differences (600 points on ±12δ): the fastest-growing wave has kδ = 0.445, growth rate 0.1897 U₀/δ, wavelength **14.12 δ**. Against T3, a 3 km curl spacing gives δ = 0.21 km and 8 km gives 0.57 km, the same order as the thin-arc widths Sandahl reviews (0.5 to 1.5 km gap, about 900 m Alfvénic arcs; **Cited**). For the dash: the base line's thickness sets δ, curls appear at 14.1 δ spacing, and they grow at 0.19 U/δ with U from the slip (§5). **Checked on 2026-12-22 with a second method** (Runge–Kutta shooting on the Rayleigh equation, using the layer's symmetry): growth 0.1897 at kδ = 0.4446, wavelength 14.13 δ, the same. A published viscous run of the same layer peaks at 0.45 ([arXiv 1410.0522](https://arxiv.org/abs/1410.0522), search extract). Michalke's 1964 paper itself was not read.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Ray reading height (tip) | `rpm`, `idle_rpm`, `max_rpm` | verified | f = (rpm − idle) ÷ (max − idle), clamped; 32 ray pairs light from both ends inward, each pair 3.125% of f; the tip is exact and never springs |
| Ray glow body | rpm via the tip | MODEL | Chapman profile scaled to the tip (§4.2); afterglow e^(−t/0.74 s) on fall only |
| Shift closing at the centre, tip colour | `shift_rpm` (Signals) | verified | steady at f ≥ shift fraction |
| Strip (16 pods) | `rpm`, `shift_rpm` | verified | family stages; limiter strobe (§7) |
| Gear, speed | `gear`, `speed` and its unit | verified | Saira 600 cap 200, Saira 300 cap 96 |
| Curtain shear and lift | `g_lat`, `g_long` (felt G = −acceleration) | verified | fluidSlosh; lean = 12° × clamp(g_lat ÷ 1.2 g) (the 1.2 g scale is a proposal) |
| Brightness | `boost` (psi) | verified | log scale, alpha ≤ 64 (brief); a car without boost uses `throttle` (verified) |
| Lower-border sharpness and violet fringe | `throttle` or `power` | verified | MODEL: harder precipitation reaches lower (the most energetic electrons reach about 80 km, atoptics; soft electrons below about 4 keV peak above 110 km, Whiter 2023) |
| KH curls along the base | body slip β = atan2(v_x, v_z) | derived from verified velocity | amplitude ∝ growth 0.19 U/δ with U from \|β\|, on a spring; zero below 3° slip |
| Fold drift | `distance_traveled` | decoded, offset confirmed at check C | fallback: integrate `speed_ms` × dt (exact enough); parked = still |
| Heading tape | `yaw` (orientation) | decoded, offset confirmed at check C | ticks every 15°; fallback: hide the tape (there is no verified heading) |
| Horizon line (§5.1) | `roll` | decoded, offset confirmed at check C | fallback: static line |
| Airborne | `g_vert` (acceleration_y), suspension | g_vert verified; suspension decoded, check C | §6 |

### 5.1 What the game cannot send

The benchmark is a natural light, so its "dropped parts" are the space weather and the scene around it. None of it may be faked.

| Real part | Replacement ideas (driven by telemetry) |
|---|---|
| Solar wind speed, IMF Bz, the Kp index | **(recommended) The car is the solar wind:** felt G drives shear and lift (brief) and power drives the "characteristic energy" (MODEL); no Kp readout is drawn. Second: a 0 to 9 ladder labelled RPM, never Kp. |
| The keogram scientists read the night by (ref. 8) | **(recommended) A drive keogram:** a thin rank-4 ribbon under speed and gear where each column is the curtain's height profile one second ago, scrolling left: the last 60 s of real rpm as an aurora scientist would plot it. No glow (rank 4). |
| Magnetic latitude and dip | **(recommended) A fixed model constant, 67°**, giving the 12° lean cap (§4.2). Second: tie latitude to car class (`car_class`, decoded, check C) so a faster class leans more: MODEL, weaker. |
| The landscape and lake under the arc (ref. 1) | **(recommended) A 1 px horizon silhouette** at ≤ 20% luminance that tilts with roll (check C) and is static until then: TJX's "subtle horizon" idea. Second: a faint reflection of the curtain in a "lake" band under the strip, mirrored live, alpha ≤ 16. |
| Stars | **(recommended) The `star_field_tile`** of the `Gt3RsApogee` kit at ≤ 8% luminance, static, masked to the sky above the arc. Second: none (pure OLED black). |
| Pulsating and flickering aurora (T5, T6) | Not reproduced: flicker is 3 to 20 Hz and pulsation is erratic, both forbidden as area motion. **(recommended)** The 10 Hz strip strobe is the only flicker, and it lies inside the natural 3 to 20 Hz band. |
| Navigation (heading is not navigation), media, phone, range, temperatures, warnings | Dropped: the benchmark has none and the brief needs none. Fuel is decoded (check C) but has no physical role in an aurora; leave it out. |

## 6. Edge cases

| Case | What the dash does |
|---|---|
| max_rpm 0 or below idle + 200 | f = 0; rays at the idle height; no shift closing; no division by zero (guard the span). |
| Idle near max | The 32 pairs still span idle to max; at least one pair lit whenever the engine runs. |
| 12,000+ rpm or diesel 4,500 | f is a fraction, so the curtain looks the same; the strip and shift fraction follow `shift_rpm`. |
| EV (single gear, odd rpm) | Same mapping; if max_rpm is implausible (≥ 25,000) the reading uses speed ÷ the learned top speed (MODEL), labelled. |
| Reverse, neutral | Glyph R or N; reverse mirrors the fold drift direction (distance runs back); neutral at idle is the still arc. |
| Gear above 10 | Glyph shows the number in fixed cells; the `[f32; 10]` table clamps. |
| mph and km/h, hp and kW | From `Signals.unit` and `power_unit`; no figure depends on the unit. |
| Limiter bounce ±50 rpm a frame | The tips follow exactly; the shift closing and tip colour use 2% hysteresis so the centre does not chatter. |
| Huge G (crash) | Lean clamps at 12°, lift at ±25%; the spring overshoot (31%) is clamped too. |
| Airborne | g_vert near 0: lift relaxes to rest; no special effect. |
| Stale or paused stream | The host hides the dash; springs freeze. |
| Palette extremes, random palettes | Tip and strip follow palette roles; the emission layer (if chosen, §9) is fixed and does not recolour. Test a black-ish primary: the tip keeps a 1 px rim at alpha ≥ 60. |
| User font swap | Cap-height sizing; the curtain does not depend on the font. |
| Reduced flash | Strip strobe becomes the 2 Hz breath; afterglow and curls stay (they are slow). |
| Colour-only cues, colour vision | Every stage is also a position: the closing at the centre and the pods. Red/green deuteranopia merges the green body and red crown, so the crown is never information. |

## 7. Signature moments

**Limiter and shift.** Only the 16-pod strip strobes: 10 Hz at 50% duty, a 2 Hz breath in reduced-flash mode.
1. **(recommended) Breakup.** At the shift rpm the last pair closes the curtain at the centre and every tip turns the palette `shift` colour, steady (brief). The strip's 10 Hz sits inside the real flicker band (T5), so the strobe reads as the aurora flickering at its edge. Nothing else flashes.
2. **Corona.** On the limiter the ray directions ease (fluidSlosh) from vertical to the arc normals, so the comb splays 17.5° at its ends toward a convergence point below the gear: the divergence point of refs 4 and 5. Steady; it relaxes when the rpm falls.
3. **Red crown.** Held on the limiter, a faint upper crown fills in with a slow time constant, like 630 nm with its 107 s lifetime scaled down (MODEL). Weakest: it needs a red that clashes with `warning` (§4.3).

**Gear change.**
1. **(recommended) Alfvén pulse.** An upshift sends one brightening down every ray from tip to base in about 120 ms (energy arriving down the field line, T7), then the green afterglow fades with the real 0.74 s lifetime while the tips drop instantly with the rpm. The brief's 1 px fold then travels along the base from the centre outward. Downshift: the fold travels inward and the pulse runs upward.
2. **Curl train.** The gear change seeds a Kelvin–Helmholtz wave at 14.1 δ spacing that rolls outward along the base and decays on the spring (§4.4).
3. **Afterglow only.** Just the 0.74 s decay of the old curtain behind the new, lower tips: the quietest option. It leaves 86.7%, 49.0% and 24.0% of the glow at 0.1, 0.5 and 1.0 s (Computed).

## 8. What it needs from the 4K library

- **This dash's kit:** none. `kits.rs` lists AuroraVeil among the dashes with nothing layout-independent to make, and PREBUILD.md says it "draws its figure from the model". No `assets/clusters/aurora_veil/prebuild/manifest.json` exists on the PR #18 branch.
- **Shared parts to reuse:** `star_field_tile` (ComfyUI, seed 200003, kit `Gt3RsApogee`) for the optional faint sky; `mat::piano_black()` in the hero library for a black-glass binnacle face; the Saira and Chakra Petch fonts are in `assets/fonts/`.
- **The bespoke rule** (one ComfyUI and one Blender asset, visibly used) is not met by the library today.

LIBRARY GAP: ComfyUI `polar_night_airglow_plate`, a 3840 px wide sky plate of a faint airglow band low over a black horizon with sparse stars, ≤ 8% luminance, seamless left to right; the dash's bespoke ComfyUI asset behind the curtain (never the figure); asset-forge prebuild, ComfyUI lane.
LIBRARY GAP: Blender swatch `black_glass_gloss`, a 4096² seamless tile of deep black glass with a faint polished sheen and the normal and roughness passes; the floating black-glass face of the brief's Lucid Gravity reference and the dash's bespoke Blender asset; asset-forge prebuild, Blender lane.
LIBRARY GAP: computed `aurora_line_colours`, a 16-bit linear table of the three line colours (§4.3) and a 256 × 1 ramp along the Chapman height from violet-tinted green to red, made exactly on the CPU from `cie_xyz`; layout-independent and shared with any dash using the colour law's emission clause; asset-forge prebuild, computed lane.

## 9. Departures and open questions for the board

1. **Which layer is the figure.** The colour law allows the emission colours "on the rank-4 figure, and only there", but the brief makes the curtain the rank-3 tach and the heading tape rank 4. Recommended: the tips (the reading) stay on palette roles; the glow body below them is declared the rank-4 figure and may take the emission colours. The handover names this.
2. **Emission colours or palette.** Recommended default: green body (`#9CFF00` mapped, or the palette ramp per the law) with the violet only as a tint; the red crown off, because 630.0 nm is 1.4° from `warning`. Offer `config.extra.aurora_colour = "palette" | "emission"`, default "emission" without the crown.
3. **The tip colour at shift.** The default `shift` violet is 4.4° from the 427.8 nm violet. If the body carries violet, the shift tip needs its higher luminance and the closing position to stay distinct.
4. **The heading tape.** Yaw is now decoded (check C). Recommended: draw it once check C confirms the offset, hidden until then, as the category note says.
5. **Catalog row text** (`spectrum_to_linear_srgb` for lines, §4.1): the lead reports the fix.
6. **Rays vertical or along the arc normals.** Recommended vertical at rest (broadside view, §4.2) and normals only at the corona moment.
7. **Lean scale.** 12° at 1.2 g is a proposal; check against the felt-G range of the test cars.
8. **Customisable without losing the physics:** palette or emission colours (above), curtain brightness (alpha cap 64 and lower), star field on or off, horizon on or off, keogram on or off, ray count (48 or 64), all as `config.extra` keys; font through the user font role. Defaults: emission body, stars off, horizon on, keogram on, 64 rays.

### 9.1 Decisions (2026-12-22)

| Item | Choice | Decided by |
|---|---|---|
| 1 Figure layer | The curtain is the tach and may carry the emission colours; the two beads that read the revs take the car's brand colour by the rule of section 9.4. | Lead · Design's pass of board r2 |
| 2 Colour | Emission body, taken from the green of reference photo 1 instead of the yellow-green a dark-adapted eye sees, with the violet N2 fringe along the base. No red crown. | Lead · Design: "greener" |
| 3 Shift | At the shift point the curtain's whole lower border turns the palette's `shift` violet, thick and steady. The cruise fringe is thin and redder (hue 318), so the two cannot be confused. | Lead · Design, change 1 |
| Limiter | Only the bead over the gear flashes: 10 Hz, lit on its first frame, 32 x 35 px with its glow. Everything else holds still at 60%. The corona splay on the limiter is dropped. | Lead · Design, change 1 (RL13) |
| Bead before the limiter | Dark, at the shift too: a hole in the violet border with its printed red ring, as in cruise. The dark half of the flash is the same hole, so the flash reads 18.7:1 (it was 4.2:1). The bead reads `on_limiter`; the 60% reads `limiter_held` (pull request 183). | Lead · Design's pass of r2.1 |
| 4 Heading tape | Not drawn. The keogram has the bottom row. | this thread |
| 6 Rays | Vertical at rest; the whole curtain leans with side load, 12 degrees at most. | this thread |
| 7 Lean scale | 12 degrees at 1.2 g stays a proposal until it runs on real data. | open |
| 5, 8 | Not settled: the catalog row's colour text, and the `config.extra` keys. | open |
| Compact | Laid out again at 1200 x 540: gear, speed, curtain, logo. No keogram, no mountains. | this thread |
| Bespoke Blender asset | The snow massif replaces `black_glass_gloss`: the finding on board r2 asks for terrain lit by the curtain, and the black-glass swatch has no place left on the board. | Lead · Design ("start both now") |

### 9.2 Kit and prebuild reuse gate (KPR1 to KPR5, 2026-12-22)

- `KPR1`: yes. `PREBUILD.md` made no kit for this dash, `assets/clusters/aurora_veil/` does not exist, and the FH6 drive's masters folder holds no `prebuild`.
- `KPR2`: yes. Rays: `Painter::image` with a tint, a transform and `BlendMode::Add`, one sprite per ray on a folded base line. Folds and ray phases: `noise::simplex2` and `simplex3`. Lean and lift: `anim::Spring` on fluidSlosh. Limiter: `StrobeClock`. Digits: `Hysteresis`. Colours: `Oklch`. Mountains: `ImagePaint` with a tint per light group.
- `KPR3`: yes. `HeroGear`, `TabularSpeed`, `LimiterCue`, `label::logo_zone`, `label::micro_label`, and the review states of `review.rs`.
- `KPR4`: yes. The recipe (`recipes/aurora_veil.rs`) makes the sky with `hero::sdxl::Job` and `hero::texture::Models`, saves, fades and scales with `img`, and runs Blender through the shared prelude (`recipes::PRELUDE`). `hero/` has no terrain, sky light or snow, so the massif's scene is its own (`KPR5`).
- `KPR5`: yes. One departure: nothing in `hero/` makes terrain, so the massif needs its own erosion model (stream power, thermal creep, snow laid by slope, lee and hollow) and its own scene.

### 9.3 Pre-flight charts (2026-12-22)

**The rev scale on eight cars** (Computed; drawn on the board's painter, `boards\preflight\P1_scale_eight_limiters_1030.png` on the FH6 drive). The arc's half length is 660 px and runs from idle to `limiter_rpm`, so the limiter is always the bead over the gear. The rule:

- A numeral every 1,000, 2,000, 5,000 or 10,000 rpm: the first step that puts 100 px or more between two. A long tick every step of at least 60 px, a short one between them where they stand 24 px apart.
- A numeral keeps 68 px from the end of the arc (78 px with two digits), so that it clears the peaks by 12 px or more, and 200 px from the middle, so that it clears the gear.
- No tick within 16 px of the middle: at 7,050 rpm the ticks of 7,000 would stand as a pair under the bead.

| Limiter (rpm) | Idle | Numerals (x 1,000) | Spacing (px) | Shift zone at 97% (px) |
|---|---|---|---|---|
| 4,500 (diesel) | 700 | 2, 3 | 174 | 35 |
| 7,000 | 850 | 2, 3, 4 | 107 | 23 |
| 7,050 | 850 | 2, 3, 4 | 106 | 22 |
| 8,700 (the test car) | 900 | 2, 4, 6 | 169 | 22 |
| 9,500 (V12) | 1,000 | 2, 4, 6 | 155 | 22 |
| 12,000 | 1,300 | 4, 6, 8 | 123 | 22 |
| 18,000 (V10) | 3,500 | 5, 10 | 228 | 25 |
| 21,000 (electric) | 0 | 5, 10 | 157 | 20 |

**No comb in the rays** (Computed). 64 rays stand 20.6 px apart and need a sigma of 10.7 px before the gaps drop under 1%, which is too soft for a ray. The curtain uses 340 rays 3.9 px apart with a sigma of 4.6 px or more, and their gaps vanish (ripple 2e-12). The narrowest bright ray is 5.2 px wide at half height on a 4K screen and 2.6 px on 1080p, so none flickers as it drifts.

**What the curtain costs** (Computed; to be measured on the first build). All rays together cover 2.6 megapixels in cruise and 5.7 at the shift, where the wide soft rays of the back sheet are 3.3 of it. 48 back rays instead of 110 still leave no gaps and bring the shift to 3.8. That is about 390 sprites, far under the kit's limits (16,384 shapes, 2,048 paints).

**The look holds with plain sprites** (three states drawn both ways on 2026-12-22, `boards\preflight\kit_sprites_vs_board_1047.png` on the FH6 drive; script beside it). The board's painter softens bright light per pixel and blurs it; the kit does neither in a dash. The build gets the same picture this way:

- One additive image per ray: a Gaussian across, the Chapman profile up, sheared for the lean. The image holds the profile in steps of 1/8 of overdrive, each already bent by the soft cap (straight to 55% of the cap, then easing into it). A ray takes the step of its neighbourhood: the summed light of the rays round it, its local top, divided by the cap.
- Only the bright middle of a ray is held down that way. Its violet foot and blue top keep their strength, as on the board.
- The glow is not a blur. The 48 wide rays behind carry 30% of the light in front of them, in a slightly bluer green.
- Overlaps still push single points over the cap (drawn: 0.59 for a cap of 0.50 in cruise; 1.05 for 0.82 at the shift, at the feet of the brightest rays, whose violet light is not held down). So the build caps the foot's own light too, sets the curtain's cap lower, and a unit test sums the rays and checks the drawn maximum.

**It moves as planned** (motion study of 6.6 s at 60 fps, `boards\preflight\aurora_motion.mp4`; script beside it). Drawn with the same sprites from a made-up drive: pull, shift point, 0.8 s on the limiter, upshift, a corner at 1.05 g with slip, braking at 0.95 g. `visual-review flash` over the limiter hold: only the bead flashes, 30 x 30 px, 3 frames on and 3 off, 674 px² in the worst field of view where 21,526 are allowed. `visual-review motion`: no stall; every large change is an event (shift point, limiter, upshift, a digit).

The same check over the upshift, the corner and the braking (frames 216 to 395) stays inside the 10-degree limit: 13,583 of 21,526 px² in the worst field. The tool's last line, "no taller than the shift strip", says no there, and that line is meant for the limiter hold. What it marks:

- **The MPH label jumped with every digit.** The study sets the speed in proportional digits. The build sets them in equal cells (`common::speed`), so the label moves only when a digit is added or dropped.
- **The speed's last digit** at 0.95 g of braking, which is the car's real speed changing 20 times a second.
- **The beads and the rays passing by** while the curtain leans. In steady driving the rays never flash: opposing changes of 0.1 or more in luminance lie 20 px apart at the closest, so they pass slower than 3 Hz up to 60 px/s, which at 0.40 px per metre is 150 m/s.

### 9.4 Colours on real cars (2026-12-22)

The board uses the default palette. In the game the palette comes from the car's brand (`assets/car_brands/car_brands.json`), and there the look Lead · Design passed breaks (`boards\preflight\P2_brand_colours_1118.png`):

| Car | What the brand palette does to the board |
|---|---|
| Porsche, Ferrari, Toyota, Nissan, Honda and others | The beads turn alarm red; the shift border turns white |
| The 111 cars without a brand palette | The shift border turns red |
| Alfa Romeo | The shift border turns the curtain's own green |
| Subaru, Volkswagen, Aston Martin, Jaguar | The beads are too dark to see |
| Lamborghini, Lotus | The beads are as green as the curtain |

**The rule for the build:**

- **Beads:** the first of the brand's primary, accent and secondary colours that has a chroma of 0.06 or more and lies at least 25° of hue from alarm red (24.8°), 35° from the curtain's green (159°) and 20° from the border's violet (286.2°). It is lifted to an OKLCH lightness of 0.74 or more at the same hue. If none fits, ice blue `#2EE6FF`. Of 693 cars, 434 keep a colour of their brand and 259 get the ice blue (Porsche: the crest's gold).
- **Shift border:** the nitrogen violet `#7C5CFF` on every brand palette. It follows `palette.shift` only when the driver has set a palette of their own, and falls back to the violet if that colour is within 35° of the curtain's green. **RL21, a logged departure** from "shift lights stay on the palette": in this dash the colour comes from the model, because the violet is the nitrogen line at 427.8 nm. Lead · Design, 2026-12-22 11:22 UTC: "Yes: the shift border stays nitrogen violet on every brand palette, and follows `palette.shift` only when the driver has set a palette of their own." The beads' rule has the same yes. TJX has said nothing on it.
- A unit test runs the rule over every brand palette, a red, a green and a black custom palette, and random ones.

## 10. Sources

**Physics and observation**
- Whiter, Partamies, Gustavsson, Kauristie, "The altitude of green OI 557.7 nm and blue N2+ 427.8 nm aurora", Ann. Geophys. 41, 1–12 (2023): https://angeo.copernicus.org/articles/41/1/2023/angeo-41-1-2023.html
- Sandahl, Sergienko, Brändström, "Fine structure of optical aurora", JASTP 70, 2275–2292 (2008): https://amisr.com/publications/media/pub-pdfs/2008_Sandahl_10.1016j.jastp.2008.08.016.pdf
- Humberset et al., "Temporal characteristics and energy deposition of pulsating auroral patches", JGR (2016): https://arxiv.org/abs/1612.00592
- Schroeder et al., "Laboratory measurements of the physics of auroral electron acceleration by Alfvén waves", Nat. Commun. 12, 3103 (2021): https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8184961/
- NASA, "THEMIS sees auroras move to the rhythm of Earth's magnetic field" (2016): https://www.nasa.gov/missions/themis/nasas-themis-sees-auroras-move-to-the-rhythm-of-earths-magnetic-field
- Davis, "Auroral rays", Alaska Science Forum (1981): https://www.gi.alaska.edu/alaska-science-forum/auroral-rays
- Atmospheric Optics, "Glowing gases: aurorae": https://www.atoptics.co.uk/blog/glowing-gases-aurorae/
- Wikipedia, "Aurora" (sections Characterisation, Altitude, Forms, Colours, Changes with time): https://en.wikipedia.org/wiki/Aurora
- Bureau of Meteorology, "Characterising the aurora" (forms code, IBC): https://www.sws.bom.gov.au/Educational/1/1/8
- IAGA Resolution 4 (1973), brightness reporting: https://www.iaga-aiga.org/index.php?id=res4-73

**Leads not read in this run (step 1)**
- AFRL Handbook of Geophysics (1985), ch. 9 (Chapman function): https://www.ngdc.noaa.gov/stp/space-weather/online-publications/miscellaneous/afrl_publications/handbook_1985/Chptr09.pdf
- Fang et al. 2010, electron impact ionisation parameterisation (not needed: the ray profile stays labelled MODEL): https://data.ucar.edu/sq/dataset/electron-impact-ionization-a-new-parameterization-for-100-ev-to-1-mev-electrons
- Baranoski et al., simulating auroral dynamics (graphics): http://cuca.cs.uwaterloo.ca/resources/docs/aurora-dynamics.pdf
- Mesoscale auroral curls, GRL 2024: https://agupubs.onlinelibrary.wiley.com/doi/full/10.1029/2023GL107889 (abstract seen on 2026-12-22: waves of about 100 km along the edge of several arcs, thirty times the size of the curls of T3, so the dash does not use them)

**Images:** the twelve Wikimedia Commons pages in §2.

**Repository:** `program/phases/07-cluster-factory/CATALOG.md` (brief, category note, colour law, maths row); `docs/design/TOKENS.md` (warning, shift, go, strobe, budget); `docs/design/families/sci-fi.md`; `crates/fh6-kit/src/optics.rs` (`cie_xyz`, `spectrum_to_linear_srgb`); `crates/fh6-kit/src/anim.rs` and `tokens.rs` (fluidSlosh); `docs/TELEMETRY_USAGE_MATRIX.md`; PR #18 branch `PREBUILD.md` and `tools/asset-forge/src/prebuild/kits.rs`.
~~~~
