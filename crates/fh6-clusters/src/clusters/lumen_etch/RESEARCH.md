# LumenEtch: research note

Build #62, catalog row 30, category Liquid Glass, Target `concept`, family Liquid Glass, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here with `python3 -I` and numpy from the stated inputs, with the numbers shown so step 1 can re-run them; **Our reading** is a judgement or proposal of this note, open to the board and the direction check. "Unconfirmed" marks something step 1 must check.

Telemetry is written for the 88-field decoder (main 60c99c9). The glass rule and `docs/specs/optics.md` bind the slab. The web-fetch budget ran out late in this pass; most pages were read in the PC's built-in browser, and the two leads left unread are named in §10.

## 1. The benchmark

**The benchmark is the LED-base edge-lit engraved acrylic plaque**: a clear cast-acrylic panel standing in a slot in a base whose upward-pointing LEDs feed its bottom edge, with the graphic engraved into the rear face so that only the engraving glows. The form is described exactly in US patent 6,481,131, "LED illuminated plaque" (filed 2001, granted 19 November 2002), and it is the light-up award and desk sign sold today on a round LED base with a 70 mm slot (the Cuttle "LED Edge Lit Sign" template is drawn for that base). It is the one object whose whole look is this dash's idea: a clear slab, invisible except at its edges, lit from one edge, drawing only with etched light.

| # | What makes it recognisable | Label and source |
|---|---|---|
| 1 | Clear panel, light entering at the bottom edge from LEDs in the base below, offset toward the front | **Cited**, US 6,481,131 (patent page summary) |
| 2 | The engraving is on the **rear** face, mirrored, and read through the slab; makers say back-engraving "looks way better" | **Cited**, US 6,481,131; Glowforge forum thread "Edge-Lit Acrylic Rocks On" |
| 3 | Only the engraving glows: its rough surfaces "capture and radiate the light", the uncarved face stays unlit | **Cited**, US 6,481,131 |
| 4 | The engraving takes the LED's colour: "the color of the light strip you choose will be reflected in the frosted engraving" | **Cited**, PlaqueMaker product page; also "glow in the color of the LEDs", PLEXIGLAS LED brochure |
| 5 | Light fades with distance from the lit edge; images near the LEDs "tend to shade those above", so makers engrave "shallow at the bottom and deeper as you progress higher" | **Cited**, Glowforge forum thread above. This is the graded etch of §4 done by hand |
| 6 | Engraving density sets brightness: tighter scored lines "make the image darker and bolder", wider ones softer; scored lines "act like light pipes" | **Cited**, Cuttle template notes |
| 7 | Bright spots at each LED near the lit edge; direct contact between LED and edge lights more; a sanded or unpolished entry edge softens the spots | **Cited**, Glowforge forum thread "Looking for tips ... uniform way" |
| 8 | The far (top) edge glows: light the engraving did not use leaves through it | **Computed**, §4.4, 92% of guided light that reaches it exits |
| 9 | Cast acrylic engraves to a stark white frost; extruded acrylic engraves greyer and fainter | **Cited**, Glowforge forum thread "Cast vs Extruded Acrylic in Edge Lit Signs" |
| 10 | Unlit, the sheet is crystal clear; edge-lit sheets are optimised so "the further the light travels" the higher the grade | **Cited**, ACRYLITE LED edge-lit sheet page; PLEXIGLAS LED brochure (grade SM lights 150 mm from one edge, XXL 600 to 1000 mm) |

**Our reading.** What a glance must catch: a slab you cannot see, glowing glyphs that are brighter near the lit edge, a bright thin line along the top edge, and LED hot spots along the bottom. A sign or award never has a frame around the clear area, which matches the brief's "frameless".

**Better target?** Edge-lit exit signs were checked and set aside: the RAB ELX has a clear acrylic panel but screen-printed letters and the LEDs in a top housing (**Cited**, RAB ELX page), so it is not an engraved light guide. The LED plaque stays the benchmark. Real awards sold as "crystal" are often optical glass rather than acrylic (unconfirmed; step 1 checks a maker's datasheet if the board wants "crystal" literally, see §9).

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK: LED-base edge-lit signs, scored-line engraving, several makes | https://cuttle-uploads.imgix.net/156/96d45ab8f5e504944fa291a2ac77915b55e531275dd9b7acfde06935d9ecb0f2.png | [Cuttle LED Edge Lit Sign](https://cuttle.xyz/@bwente/LED-Edge-Lit-Sign-5dtFbRLu5OlQ) |
| 2 | The same template, panel in the round LED base (70 × 16 mm slot) | https://cuttle-uploads.imgix.net/156/8162715059368b7d26bd4d0350c9045498f44249e4cb5c51d2d7fa2600e81419.png | same page |
| 3 | A large edge-lit sign whose top fades (light did not reach the top), deep and shallow engraves side by side | page figures image11, imagea2, image6 | [Glowforge: Edge-Lit Acrylic Rocks On](https://community.glowforge.com/t/edge-lit-acrylic-rocks-on-and-things-i-learned/14246) |
| 4 | Cast (left) against extruded (right) engraving, lit | page figure "Cast vs extruded with LED" | [Glowforge: Cast vs Extruded](https://community.glowforge.com/t/cast-vs-extruded-acrylic-in-edge-lit-signs/7600) |
| 5 | Edge-lit headphone stand: visible LED hot spots at the base | page figure (816 × 612) | [Glowforge: uniform glow](https://community.glowforge.com/t/looking-for-tips-on-how-to-make-edge-lit-acrylic-glow-in-a-uniform-way/2404) |
| 6 | Patent figures: panel, base cavity, upward LEDs, reflector | patent figures 1 to 4 | [US 6,481,131](https://patents.google.com/patent/US6481131) |
| 7 | Commercial engraved clear edge-lit sign, white, red and green strips | product gallery | [PlaqueMaker](https://www.plaquemaker.com/led-edge-lit-acrylic-signs) |
| 8 | Edge-lit sheet glowing evenly from an LED strip (the "no etch" contrast case) | product images | [ACRYLITE LED edge lit](https://www.acrylite.co/led-light-guiding-edge-lit-0e010.html) |
| 9 | Edge-lighting diagrams: LED at the edge, reflective covered edges, one- and two-sided feed | brochure figures | [PLEXIGLAS LED edge lighting (PDF)](https://igepa.ee/wp-content/uploads/2017/06/212-15-PLEXIGLAS-LED-edge-lighting-en.pdf) |
| 10 | Zigzag TIR of a laser beam between the faces of a glass pane (Fig. 2) | page figure | [Wikipedia: Total internal reflection](https://en.wikipedia.org/wiki/Total_internal_reflection) |
| 11 | TIR in a semicircular acrylic block (Fig. 3) | page figure | same page |
| 12 | Edge-lit exit sign: clear panel, printed letters, top housing (what this dash is not) | product photo | [RAB ELX](https://www.rablighting.com/product/ELX) |

Drive `references` folder: https://drive.google.com/drive/folders/14ViEWQ5Aw5EjogepX3-y3emt1fc03YvT (inside `lumen_etch`, folder ID 1c8GwFQn5ydmcQgim_8iEsbY3z_ZCKG2q). It holds `SOURCES.md` with all 12 entries; 2 have direct image URLs, the rest name the page and figure for the PC to fetch. No image bytes were saved from here.

## 3. How the real thing behaves, with motion notes

The real plaque has almost no motion: light in acrylic is instant, and the only events are the LED driver's. The dash's motion is therefore its own, and each timing below is labelled stylised where physics would make it instant.

| State | The benchmark | The dash (brief, checked) |
|---|---|---|
| Start-up | LEDs switch on; the whole etch lights in nanoseconds (**Computed**: light crosses a 0.38 m slab in 1.9 ns, §4.6). A PWM driver may fade in; RGB bases cycle colours | Brief: λ ramps 0 to 600 px over 200 ms, so light "pours in" bottom up. **Stylised**, kept as intentional motion; it is the family's 200 ms materialise, done with light instead of thickness |
| Idle | Static glow, hot spots at the base, bright top edge | Arch LEDs dark below idle; gear and speed at their floor; tyre plan neutral |
| Cruise | n/a | Arch fills outside-in with rpm; nothing else moves |
| Pull to the limiter | n/a | Arch and 17-dot strip fill; throttle deepens the glow (§5) |
| Limiter | n/a | Only the top dot strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode (CATALOG "Flash and telemetry") |
| Gear change | Swapping a panel is the only real "gear change" | Brief: new gear at 70% in the same frame, to 100% bottom up in 50 ms; surplus light runs up the side edges as a 1 px glint at 4000 px/s. Both **stylised** (§4.6) |
| Braking | n/a | Caution tick on the tyre plan's front axle |
| Drift / lateral G | n/a | Face-edge parallax and the light azimuth on the polished edges (`common::VirtualLight`, up to 25° at 1.5 g, optics.md §7) |
| Reverse / neutral | n/a | Etched R or N; arch as usual |
| Shut-down | LEDs off: the etch goes dark at once, the slab vanishes | Host hides in 1 frame (family rule) |

**What stays still:** the slab, its edges at rest and every etched glyph's outline. Only light changes. That is the benchmark's own character and the strongest way to tell this dash from `LiquidGlass` (which ripples and fuses).

## 4. The maths / physics

### 4.1 The material

**Cited:** the refractiveindex.info entry for PMMA (Sultanova, Kasarova and Nikolov, Acta Physica Polonica A 116, 585 to 587, 2009, 20 °C) gives the one-term Sellmeier form $n^2 - 1 = 1.1819\,\lambda^2/(\lambda^2 - 0.011313)$, λ in µm, and lists n = 1.4906 and V_d = 53.18. Cast acrylic data sheets give the nominal n = 1.49 (ASTM D542; Curbell and Interstate data sheets, found by search, not opened: unconfirmed which grade).

**Computed** from that formula: n(589.3 nm) = 1.4905, n_d (587.6 nm) = 1.4906, n_F = 1.4971, n_C = 1.4879, V_d = 53.15; at the kit's channel wavelengths 611, 549 and 464 nm, n = 1.4896, 1.4926, 1.4991. Normal reflectance R0 = 0.0388 (refractiveindex.info's calculator shows 0.038803; Brewster 56.14°). Bulk absorption is negligible at dash scale: acrylic has "excellent transmittance at wavelengths greater than 550 nm" (**Cited**, Bodmer et al. 2014), and the slab is 0.38 m, so κ comes from the etch alone (**Our reading**).

### 4.2 Total internal reflection

θ_c = asin(1/n). **Computed:** n = 1.49 gives 42.155°, which the catalog rounds to 42.16° (correct for its input). For cast acrylic at 589.3 nm, n = 1.4905 gives **42.14°**; at 464 and 611 nm, 41.84° and 42.17°. For comparison, N-BK7 (1.5168) 41.25° and sapphire (1.7682) 34.44°.

Light entering the bottom edge from air refracts into a cone of half-angle θ_c about the edge normal. It then meets the faces (and the side edges) at 90° − θ_c = 47.86° or more, which exceeds θ_c, so **every ray that enters is trapped** by TIR; this holds for any n > √2 = 1.414 (**Computed**). It stays trapped until it meets an etched feature or the far edge. Face reflections keep the ray's angle to the bottom-edge normal, so it meets the top edge within θ_c of its normal and can leave there (§4.4).

### 4.3 Extraction: the guided-flux model

With h the height above the lit edge, Φ(h) the guided flux per unit width and κ(h) the fraction scattered out per pixel by the etch:

$$\frac{d\Phi}{dh} = -\kappa(h)\,\Phi, \qquad B(h) = \kappa(h)\,\Phi(h), \qquad \Phi(h) = \Phi_0\,e^{-\int_0^h \kappa}$$

This is the continuous form of the light-guide-plate design rule: each region must extract a growing share of what is left. McLamb et al. (2019) set equal output per grating patch and derive the patch efficiency from the light remaining after the earlier patches, $I^0_N = I^0_1[1 - (N-1)p]$ with p the share each patch takes (**Cited**, arXiv 1909.12955; the extraction model's printed Eq. 5 drops a sign, restored here). LCD backlights do the same with dot patterns whose density varies with distance from the LED; Kang et al. (2010) reached 89.3% luminance uniformity that way (**Cited**, Wolfram Library abstract). Makers' "deeper as you go up" and "tighter lines are bolder" (§1, rows 5 and 6) are κ(h) set by depth and density.

**Uniform etch** (constant κ = 1/λ): Φ = Φ0 e^(−h/λ) and B = (Φ0/λ) e^(−h/λ). The brief writes I = exp(−h/λ), which is B normalised to its value at the lit edge.

**Graded etch** κ = 1/(L − h) for a slab of height L: Φ = Φ0 (L − h)/L and **B = Φ0/L, the same at every height**. With L = 500 px and Φ0 = 1, B = 0.002 per px everywhere (**Computed**, closed form and a 500,000-step Euler integration: min = max = 0.002000).

**Catalog correction (units).** The row's "B = 0.002 everywhere" is right only with Φ0 = 1: it should read "B = Φ0/L, 0.002 Φ0 per px for L = 500". Also, κ = 1/(L − h) diverges at the top edge, where the last pixel must take everything. A real etch cannot, so the dash caps it: κ = 1/(L + ε − h) gives B = Φ0/(L + ε) everywhere and leaves Φ0 ε/(L + ε) to leave through the top edge. **Computed:** ε = 25 px gives B = 0.001905, κ_max = 0.04 per px and 4.76% escaping the top; ε = 5 gives 0.001980, 0.2 and 0.99%.

### 4.4 Values for the unit tests

| Test | Inputs | Value |
|---|---|---|
| PMMA index | Sellmeier above, 589.3 nm | n = 1.4905 (n_d 1.4906, V_d 53.15, R0 0.0388) |
| Critical angle | n = 1.49 / 1.4905 | 42.155° / 42.14° |
| Trapping | n = 1.4905 | 90° − θ_c = 47.86° > θ_c; any n > 1.4142 |
| Uniform etch, top of slab | L 500, λ 480 / 600 / 640 | I(L) = 0.353 / 0.435 / 0.458; B(0) = 1/λ = 0.00208 / 0.00167 / 0.00156 |
| Uniform etch, light out of the top edge | same | 35.3% / 43.5% / 45.8% of Φ0 reaches the top edge |
| Graded etch | L 500, h 0, 100, 250, 400, 499 | Φ = 1, 0.8, 0.5, 0.2, 0.002; B = 0.002 at all five |
| Capped graded etch | L 500, ε 25 | B = 0.001905; top escape 0.0476 |
| 70% floor | I = 0.7 | reached at h = λ ln(1/0.7): 171.2 / 214.0 / 228.3 px for λ 480 / 600 / 640 |
| Across the gear glyph | cap 210 px | top/bottom = 0.646 / 0.705 / 0.720 for λ 480 / 600 / 640 |
| Top-edge exit | Lambertian LED, unpolarised Fresnel in and out | 92.1% of guided light that reaches the top edge leaves; 96.1% head-on |
| LED mixing distance | LED pitch p | the cones from neighbouring LEDs meet at d = p / (2 tan θ_c) = 0.553 p (5.5 px for 10 px pitch, 22.1 px for 40 px) |

**Our reading on the floor.** With λ = 600, the uniform etch already falls to 70% at 214 px, and across one 210 px gear glyph it loses 30%. So the 70% floor is not a corner case: it is active over most of the slab. The graded etch is the physical way to get even ranks 1 and 2 with no floor at all, which is what real makers do (§1 row 5). Recommended: graded etch (capped, ε 25) inside the gear and speed masks, uniform etch on the arch and tyre plan, so the fade reads where it does no harm.

### 4.5 Throttle and λ

λ = 1/κ is a property of the etch, fixed once engraved, so throttle changing λ (brief: 480 to 640 px) has no real counterpart, and in the energy-honest model a longer λ *dims* the lit edge (B(0) falls 25% from λ 480 to 640) while brightening the top. The physical knob is the LED flux Φ0 (drive current). **Our reading:** keep the brief's normalised I(h) and its λ range as a labelled MODEL, or (recommended) map throttle to Φ0 between 85% and 100% and keep λ fixed at 600, which gives the "glows deeper under load" read without breaking §4.3.

### 4.6 Light speed and the stylised timings

**Computed** on the assumed 55-inch LG C1 (1.2176 m wide, 0.317 mm per 4K px): light in PMMA travels at c/n = 2.01 × 10⁸ m/s, which is 6.3 × 10¹¹ px/s, and crosses the 1200 px slab in 1.9 ns. The brief's 4000 px/s glint is 1.6 × 10⁸ times slower than light, and its 50 ms bottom-up fill is instant in reality. Both are **stylised** and are kept only as stated intentional motion. Physically the side edges stay dark (§4.2: guided rays meet them past θ_c); only light scattered by the etch reaches them, faintly. The physically bright line is the **top edge** (§4.4).

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| 40 arch lines, one LED each | `rpm`, `max_rpm`, `idle_rpm`, `shift_rpm` (`Signals`) | verified | (rpm − idle)/(shift − idle) × 40, outside-in, each LED a soft on/off (no partial line); Hysteresis on the count |
| 17-dot strip (top LED bar) | `shift_fraction` | verified | dots fill outside-in over the last stages; strobe from the shift point |
| Gear glyph | `gear` | verified | glyph swap; R, N, 1 to 10, "10+" above 10 |
| Speed | `speed_ms`, `unit` | verified | tabular, Hysteresis 0.6 |
| Glow depth | `throttle` (accel) | verified | recommended Φ0 85 to 100%; or the brief's λ 480 to 640 px as MODEL (§4.5) |
| Edge parallax, light azimuth | `g_lat`, `g_long` | verified | `VirtualLight` (−135° + 25° clamp(g/1.5)); face-edge offset 6 px ± 2 px per g, spring-smoothed |
| Tyre-plan etch colour, 4 steps | `tyre_temp` (tire_temp_fl … rr) | decoded, offset confirmed at check C | 4 thermal steps on palette roles; the unit is not stated ("Forza titles have sent Fahrenheit", `telemetry.rs`), so the step edges are MODEL until check C. No cheap fallback: if the four read 0 or non-finite, hold the plan neutral |
| Slip outlines (amber, red) | `tyre_slip_ratio`, `tyre_slip` (angle), `tyre_combined_slip` | decoded, offset confirmed at check C | combined slip > 1 amber, > 1.5 red (MODEL thresholds); fallback body slip β = atan2(v_x, v_z) from `velocity` on the rear axle only |
| Front-axle caution tick | `brake` | verified | on above 0.6, eased |
| Show | `race_on` | verified | the light-pour show (§3) |

**What the game cannot send.** The benchmark's own parts with no telemetry behind them, and what replaces each:

1. **The engraved inscription** (the award's title, name, date). Replacement, recommended: **the car is the inscription**: the car's logo or the custom name engraved as one Titillium plaque line, lit by the same bottom bar (logo rule of "The bar"). Second idea: **an engraved record line**: the session's best lap (`race_progress`, decoded, offset confirmed at check C) engraved under the tyre plan, re-engraved by a raster sweep when a new best is set; hidden in free roam where it reads 0.
2. **The RGB colour remote and colour-cycling modes.** Replacement, recommended: the LED colour is the palette's primary, and **the colour temperature of the bar follows load**: throttle moves the bar from 85% to 100% Φ0 only, never the hue (colour budget). Second idea: the bar's hue steps to `warning` only for the last arch LED past the shift point, so the colour change is information.
3. **The power switch and battery** (US 6,481,131 has both). Replacement: none needed; the host's show and hide are the switch.

Decoded now and drawn: tyre temperatures and per-wheel slip (the brief's rank 4). Decoded and not drawn: fuel, lap data beyond idea 1b, torque; the brief has no place for them.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| Max rpm 0 or tiny | Arch and strip hold dark; no divide by zero (the smoother clamps shift_rpm ≥ 1) |
| Idle near max | Arch span (shift − idle) floored at 10% of max, so the 40 lines do not all flick at once |
| 12,000+ rpm engines, 4,500 rpm diesels | The scale follows max rpm; no numerals on the arch, so nothing crowds |
| EVs (single gear, odd rpm) | Gear shows 1 or D as the game sends; the arch still follows rpm/shift |
| Reverse, neutral, gear > 10 | Etched R and N; "10+" above 10 |
| mph and km/h, hp and kW | Unit label etched under the speed; no other change |
| Limiter bounce ~50 rpm a frame | Hysteresis on the lit-LED count and the speed digits |
| Spikes and crashes (huge G) | Parallax and azimuth clamp at 1.5 g; springs carry the rest |
| Airborne | Slip and temps go wild: outlines rate-limited, tick eased |
| Stale or paused stream | The app hides the dash |
| Palette extremes, random palettes | The etch takes the primary at the luminance the model gives; the floor (or the graded etch) keeps rank 1 and 2 over the blur gate; red stays reserved |
| Font swap | Etch masks are MSDF from the chosen atlas; the cut line is drawn from the same SDF, so any font etches |
| Cockpit view only | No hood variant |
| Reduced flash | Strip strobe becomes the 2 Hz breath; the glint and the light pour are dropped (show is a 200 ms fade of Φ0 instead) |
| Colour-only cues | Slip outlines also change weight (2 px amber, 3 px red); temp steps also change etch density (§4 κ), so they read in grey |
| Colour vision | Amber against red separated by weight as above; check with `visual-review` colour-vision views |
| Moiré on WRGB | Etched lines ≥ 3 px with SDF AA (brief); arch line pitch checked at 1:1 |

## 7. Signature moments

**Limiter (only the shift strip strobes).**
1. **Recommended: the brief's strip strobe, with the top edge as the steady cue.** The 17 dots strobe at 10 Hz, 50% duty, starting lit. The top edge of the slab holds a steady 1 px exit line in the shift colour: physically, the light the arch can no longer use leaves through the top edge (§4.4), so "the slab is full" is told by real optics. It is reflected light from an edge, not a flashing area.
2. **Hot spots flare.** On the limiter the bottom bar's LEDs show their individual hot spots (the mixing distance of §4.4 shortened by narrowing each LED's cone), a steady change at the base that real edge-lit signs show when driven hard. Steady, not strobing.

**Gear change.**
1. **Recommended: the brief's light-pour.** The new gear lights at 70% in the same frame and fills bottom up to 100% in 50 ms (stylised, §4.6), the old glyph's LED column going dark at once. The surplus runs out along two etched hairlines; keep the side-edge glint only as a faint, labelled stylised accent, and put the brighter cue on the top edge, which is where real light leaves.
2. **Re-engrave.** A laser raster line sweeps the new glyph top to bottom in 80 ms and the frost appears behind it, the way a CO2 engraver draws it (§1 row 9 for the frost look). Real process, no light-speed issue.
3. **Two etch zones.** The slab carries the old and the new glyph in separate LED zones; one zone dims as the other lights over 60 ms, so nothing moves and only light changes. The calmest option, closest to the benchmark.

## 8. What it needs from the 4K library

**Its kit:** none. `PREBUILD.md` on the PR #18 branch (`origin/claude/project-thread-ib67x9`, read through the GitHub connector) lists LumenEtch under "Dashes with nothing to pre-build" ("procedural only by their briefs"), and no `assets/clusters/lumen_etch/prebuild/manifest.json` exists there.

**Shared parts it can reuse:** `assets/glass/blue_noise_128.png` (the brief's frost tile at ≤ 4%); MSDF atlases for Saira, Saira Condensed and Titillium Web in `assets/fonts/`; the `liquid_glass` studio plate and the kit's analytic studio for the 1 px polished face edges (dark-field, optics.md §7); `common::VirtualLight`; `fh6_kit::Hysteresis`. HyperbolicTiles' computed `etched_glass_grain` (PR #18) is a candidate frost grain to compare against.

**The bespoke-asset rule.** CLUSTER_PROMPT requires at least one ComfyUI and one Blender asset, visibly used; the brief's "Procedural only" does not meet it. The gaps below include the two assets that would.

LIBRARY GAP: PMMA in `docs/specs/optics.md` §1 and `Dispersion::PMMA` in `fh6_kit::optics` (Sultanova 2009 one-term Sellmeier, B 1.1819, C 0.011313 µm²), with a test for n_d 1.4906, V_d 53.2 and R0 0.0388; no size; needed because the kit has only sapphire, N-BK7 and fused silica; kit code.
LIBRARY GAP: a light-guide section in `docs/specs/optics.md` with `optics.rs` functions and tests: TIR trapping, the guided-flux law dΦ/dh = −κΦ, uniform and capped graded etch, top-edge escape and the LED mixing distance (§4.4 values); no size; the rule says an effect is added there before a cluster uses it; kit code.
LIBRARY GAP: laser-engraved cast-acrylic frost micro-texture, 4096² seamless greyscale height plus a scatter-weight channel, for the etch's sparkle and the cut-line roughness at ≤ 4% amplitude; ComfyUI (SDXL, macro photo of CO2-engraved cast acrylic, refiner, seamless) with the normal baked in Blender.
LIBRARY GAP: Blender Cycles reference render of an edge-lit engraved PMMA slab (n 1.4905, rear-face engraving, LED bar in the bottom edge, black studio), 3840 × 1600 master, as the look target that calibrates κ, λ, the hot spots and the top-edge line, and as the Blender asset the closing review checks.
LIBRARY GAP: LED-into-PMMA angular profile, a 256 × 1 computed LUT (Lambertian LED, Fresnel entry, cone 42.14°), for the hot-spot pattern along the lit edge; asset-forge computed map (CPU, exact), like the liquid-metal tables.

## 9. Departures and open questions for the board

1. **A slab, in a family that bans "a slab with blobs".** TJX rejected the first pilot as "a dark slab with blobs". This slab is invisible except for its 1 px edges and its etched light, so it is not a dark slab; the board must prove that at thumbnail size (the category's "tell it apart" line). Ask the lead if in doubt.
2. **"No frost" in the glass rule against an etched-frost dash.** Our reading: the etch is the light source, the family's "light lives under the glass", and the slab between the etch stays clear and follows optics.md. The frost is never a tint over the glass. The lead should confirm this reading.
3. **Material.** The brief says "untinted crystal slab"; the family default is sapphire, the benchmark is cast acrylic. Recommended: PMMA (θ_c 42.14°), the real material of every source here. N-BK7 (41.25°, already in the kit) is the fallback if "crystal" means glass.
4. **Throttle to λ** is not physical (§4.5); recommend throttle to LED flux, or label the brief's mapping MODEL.
5. **The 70% floor** is active over most of the slab with λ 600 (§4.4); recommend the capped graded etch inside ranks 1 and 2 instead.
6. **Side-edge glint at 4000 px/s and the 50 ms fill** are stylised (§4.6); keep them as stated intentional motion and move the bright cue to the top edge.
7. **Assets:** the brief's "Procedural only" against the bespoke-asset rule; §8 proposes the ComfyUI frost and the Blender reference render.
8. **Tyre-temperature steps** need the unit and real ranges from check C before their edges are fixed.
9. **Distinct from siblings:** `LiquidGlass` lenses and fuses drops; `VernierLoupe` magnifies; `SapphireMystery` hides a disc; `ApertureNine` shows an iris through lenses; `DichroicLouvre` colours by thin films; `FibreOpticCorona` is the closest, with light in 96 separate fibres reaching bright tips. LumenEtch is one flat sheet with no lensing, whose light leaves only along its etched graphics and its top edge.

## 10. Sources

**Benchmark and makers**
- US 6,481,131 B2, "LED illuminated plaque" (granted 2002-11-19): https://patents.google.com/patent/US6481131
- Cuttle, "LED Edge Lit Sign" template and notes: https://cuttle.xyz/@bwente/LED-Edge-Lit-Sign-5dtFbRLu5OlQ
- Glowforge forum, "Edge-Lit Acrylic Rocks On (and things I learned)": https://community.glowforge.com/t/edge-lit-acrylic-rocks-on-and-things-i-learned/14246
- Glowforge forum, "Cast vs Extruded Acrylic in Edge Lit Signs": https://community.glowforge.com/t/cast-vs-extruded-acrylic-in-edge-lit-signs/7600
- Glowforge forum, "Looking for tips on how to make edge lit acrylic glow in a uniform way": https://community.glowforge.com/t/looking-for-tips-on-how-to-make-edge-lit-acrylic-glow-in-a-uniform-way/2404
- PlaqueMaker, engraved clear acrylic edge-lit LED signs: https://www.plaquemaker.com/led-edge-lit-acrylic-signs
- RAB Lighting ELX edge-lit exit sign: https://www.rablighting.com/product/ELX
- Epilog Laser sample club, LED-lit acrylic sign (a backlit, painted design, not edge-lit; read and set aside): https://www.epiloglaser.com/en-uk/resources/sample-club/laser-cut-engraved-acrylic-led-sign/

**Material makers**
- ACRYLITE LED light guiding edge lit sheet: https://www.acrylite.co/led-light-guiding-edge-lit-0e010.html
- PLEXIGLAS LED edge lighting brochure (PDF): https://igepa.ee/wp-content/uploads/2017/06/212-15-PLEXIGLAS-LED-edge-lighting-en.pdf
- Cast acrylic data sheets, n 1.49 (found by search, not opened; unconfirmed): https://www.curbellplastics.com/wp-content/uploads/2022/11/Curbell-Plastics-Acrylic-Data-Sheet.pdf, https://www.interstateplastics.com/materialspecs/cast-acrylic-product-info-062718.pdf

**Optics and light-guide papers**
- PMMA refractive index (Sultanova, Kasarova, Nikolov 2009, fit by M. Polyanskiy): https://refractiveindex.info/?shelf=3d&book=plastics&page=pmma
- M. McLamb et al., "Diffraction Gratings for Uniform Light Extraction from Light Guides" (2019): https://arxiv.org/abs/1909.12955
- M.-W. Kang et al., "Dot Pattern Designing on Light Guide Plate of Backlight Module ...", J. Display Technol. 6(5), 166 to 169 (2010): https://library.wolfram.com/infocenter/Articles/8326/
- J.-W. Pan and Y.-W. Hu, "Light-guide plate using periodical and single-sized microstructures ...", Opt. Lett. 37, 3726 (2012), abstract only: https://ir.lib.nycu.edu.tw/handle/11536/16875
- M. Bodmer et al., "Measurement of Optical Attenuation in Acrylic Light Guides ...", JINST 9 P02002 (2014): https://arxiv.org/abs/1310.6454
- Wikipedia, "Total internal reflection" (figures 2 and 3): https://en.wikipedia.org/wiki/Total_internal_reflection

**Leads not read (budget):** US 5,901,266, "Uniform light extraction from light guide, independently of light guide length" (https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5901266), likely the continuous κ = 1/(L − h) law in patent form; Hackaday, edge-lit pendants (https://hackaday.com/2017/07/28/edge-lit-pendants-show-two-layers-are-better-than-one/).

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, category, maths row), `CLUSTER_PROMPT.md`, `docs/specs/optics.md`, `docs/design/families/liquid-glass.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, `PREBUILD.md` on the PR #18 branch.
