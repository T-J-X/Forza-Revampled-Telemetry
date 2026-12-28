# Kinetic Liquid Metal: research

Catalog row 27, build #7, Psychedelic category, target `concept`, Fluid / Generative family, cockpit. Written 2026-11-28 from a web search, as step 1 of `program/phases/07-cluster-factory/CLUSTER_PROMPT.md` asks of every dash whatever its target.

**2026-12-28 · v14 held for correction.** The following checks qualify the evidence for [board v15](TASK.md). No R0, plate approval or visual sign-off. The archived studies below retain earlier ideas, measurements and rejected approaches. Keep the oil film at physical strength and the limiter inside the mercury. No collar, glass boss, separate bead row or ×3.5 gain.

## Board controls

Keep three records separate. [#112](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/112) reviewed November 29 images against `affdf34d`. Those images preceded the slip edit `4d98cf33` and the shared glyph repair. The December 16 v14 board is a four-cell PNG. On December 27 the cloud worker drew registered v14 from `7b2a3ed17bd0dea6d0adc4d1c1d36061eab7819e` on CPU Vulkan (llvmpipe, `--stills --layers --no-timing`). The dash, recipe and controls' runtime assets match the corresponding files at `383fa6c9`. These are earlier control renders.

| Private 3840 × 2160 input | SHA-256 |
|---|---|
| `2026-12-16_v14_board.png` | `d32ac45693b42502cb6feb51ad4b8ba3b3e36e64df6ff7b69fe7f179887a6425` |
| `h1_shift_held.png` | `55f8fd32e0c1276ddb5353d36604bab3da2ee3da7544581636155fb25996bb52` |
| `h2_limiter_held.png` | `158cb9eaed93cc6c6679d413baa62649f001cdb513decec5768701e385fb141e` |

| Pair | Sum of linear Y, shift → cut | Change ≥0.10 in grey | Cruise thread p95 |
|---|---:|---:|---:|
| v14 board | 14,389 → 16,697 (+16.0%) | 585 / 4,700 (12.45%) | 0.826 |
| CPU controls | 20,271 → 22,620 (+11.6%) | 599 / 4,700 (12.74%) | 1.000 |
| Required | Shift brightest, including over build-up | ≥1,175 / 4,700 on this mask and both phases read blind | ≤0.50 throughout |

**Method.** Decode sRGB before computing Y. Use pixel centres and the board centres (888,573), (2544,573), (888,1379), (2544,1379) for cruise, build, shift and cut. Use (1920,1811) on the plain renders. Sum from R84 to R260. Sample the cruise thread at R225–239 with x < −55 and y < −30 relative to centre. For the change count, average 4 × 4 blocks on the global grid, align corresponding blocks and take absolute ΔY where the block centre lies at 84 ≤ R < 176. Keep dark gaps. This fixed mask has no blur. Record any alternative mask separately. The [held poses](../../review.rs) differ in rpm, speed and load. They cannot isolate a flash.

In R84–104, 11,756 of 11,820 native control pixels matched exactly and none changed by 0.10. Even changing every sample centre in a 15 px lip adds at most 544 on this fixed grid, short of the 576 needed. This estimate holds geometry fixed and excludes partial edges. Carry light into the slope at shift. On the cut show that light out and the thread dimmed. Separate the window from other glints before comparing to 0.35.

### Reading the labels

`visual-review glance` on the four plain states and both holds used 960 × 540, σ 1.5 and (Y95 + 0.05) / (Y05 + 0.05). Gear minimum was 12.82:1 (needs 7), speed, slip and two G figures at least 4.68:1 (need 4.5). All 36 label zones (unit, LAT, LONG, G, BRK, SLIP) measured 1.431–1.745:1 against 4.5. All 48 printed digit zones measured 1.660–2.086:1 against 2.5. At 8,700 rpm use a 26 × 32 box at each R192 numeral, angle 150° + 240° × rpm / 8,700. Recheck on cockpit composites. Regional contrast cannot certify a glyph or its rank.

Isolated Titillium Web samples on black at `#787878` tested seven labels including both units, three weights, nine cap sizes (24–54 px) and 16 sampling offsets. None of 3,024 label readings reached 4.5:1 (best 4.325). Black 26 cleared printed digits 1–8 in isolation but its “3” overlaps the round tick by 0.284 px in the 8,700 rpm outline study. Rework the space and stroke together. These SVG samples exclude atlas treatment, neighbouring art and runtime spacing.

## Ring model

**Reference.** [Laroche et al., Fig. 2a](https://arxiv.org/abs/1908.01507) shows a mercury ring driven at 16.4 Hz round a solid core. Keep the inner edge circular. The earlier estimate of nine outer lobes at 0.041 R gives n × fractional amplitude ≈0.369. The proposed five-lobe outline gives 5 × (148 − 127) / (148 + 127) = 0.382. Keep the ≤0.40 limit. The comparison is about silhouette. No direct oil-on-mercury photograph has been verified.

**Source.** [`star_mode`](physics.rs) uses 2.291 mm galinstan dynamics, f = rpm × cylinders / 240, n(n² − 1) = `MODE_K` × f² with `MODE_K` = 120 / 145² and a nearest-frequency choice capped at five. A count outside 1…16 uses c = 225 × `MODE_K` × (rpm / idle)² ≈ 1.284 × (rpm / idle)². An idle below 100 rpm or nonfinite becomes 800 rpm in that fallback. The packet count remains unverified. Treat mercury optics, a 140° contact angle, Lamb decay for these two-dimensional modes and the single-mode selector as modelling assumptions.

**Proposal only.** With q = 84 / 136, multiply each free frequency by √[(1 − q²ⁿ)/(1 + q²ⁿ)] from Laroche Eq. 1. The factors for n = 2…5 are about 0.864, 0.946, 0.979, 0.992. The four-cylinder 2→3 boundary moves from about 2,918 to 2,680 rpm before hysteresis. A 1.52 mm mercury model would also change decay. Keep the existing model pending Psychedelic review and R0.

### Water comparison

**Computed from [Ma & Burton, Fig. 8a, p.14](https://arxiv.org/pdf/1802.06136#page=14).** Free water drops on a 623 K substrate. PDF SHA-256 `b54eee26d48c80c0e4c71b93870118ab6919f8f4f143f92b23e6a507020a601c`. Retain measurements only. The 20 mm bar spans 198.002 source pixels. Trace 720 bearings, recenter by area, subtract the mean of adjacent trough radii from each crest, and fit a local circle over ±16 px of arc (σ 1.35 px). Values are medians over lobes.

| Lobes | Full crest height (mm) | Local cap radius (mm) | n × half-height / mid-radius |
|---:|---:|---:|---:|
| 3 | 2.511 | 2.348 | 0.688 |
| 4 | 3.587 | 3.057 | 0.939 |
| 5 | 4.816 | 3.097 | 1.128 |

Halve full height before comparing to the ring amplitude. The five-lobe edge was weakest. Across lobes, σ 1.0–1.8 and ±12–20 px fits, its cap radius ranged from 1.98 to 3.88 mm. Use these water profiles to study roundness only. The core-bound mercury ring sets the silhouette reference.

## Clearance

- **Mirror.** For the proposed section sin ψ = 1.766u − 0.766 across the metal, a light 38° up gives images at R91.98–95.87 and R113.33–127.65. The R84→114 fade passes only 27–40% of the inner image. Compare R92 at equal exposure. Keep R114 pending review, even where the board subtitle says R112. The current room key is at 40° elevation. Its separate 56° front fill covers the axis. Map radiance 0.748 there is distinct from display Y.
- **Crest release.** Keep the gear fixed. Move the outer form ±16 px. At +4° clockwise from noon, placing the two current mode-five satellites at unretracted R148 crests reaches R180.37 and R181.26 against R176. The first reaches R178.50 even without slide. Rotation alone fails. With radii at 60% and the same gaps, the larger reach is R174.67. Before recoil the ideal projected annulus grows 4.72% instead of 5.94% including the two drops, measured against settled two-lobe idle excluding R84. These are sensitivity calculations. Test the ≤5% area limit again with actual volume transfer, bulge, mode changes and braking. Five releases need a separate fit.
- **Tip and flight.** At 11/12 neck growth, a sampled Titillium Web 600 cap-24 outline overlaps the tip by 4.55 px at 8,000/8,000 and 3.33 px at 9,000/9,000. The free drip crosses both final numerals by over 13 px in the 60 Hz model. At 8,680/8,700 the 6 px glow can reach 1.78 px into the 8,500 tick. With the +4° trial, −16 slide and pure lateral load the flight can end clear of the pool. Check landing and illumination across both signs. A negative gap proves a model conflict. A positive sample cannot prove clearance in motion.

## Housing in the wheel delete

The full cockpit uses the 1440 × 560 envelope at (1200,1515), anchor (1920,1835). The ring sits 24 px above the anchor. [`binnacle::row`](../../binnacle.rs) has no Kinetic-specific fit. Check the black-glass support at least 12 px beyond all marks, the driver's name and badge, and both flanks against the actual no-wheel cockpit. Record least readable scale before requesting a fit. Compact follows the full merge with a separate 1200 × 540 board and R0. Reserve at least 168 units for gear, 84 for speed and 42 for other figures. No compact coordinates have been accepted.

## Master identity

The December 26 identity check found that the [recipe](../../../../../tools/asset-forge/src/recipes/kinetic_liquid_metal.rs) box filter reproduces all 254,016 decoded pixels in [`track.png`](../../../../../assets/clusters/kinetic_liquid_metal/track.png) from the private 2016² `masters/hero_kinetic_liquid_metal_track/beauty_0.png`, SHA-256 `8cb425888e9550910111a3c6505a79f4ae3aba66b313ff402c558a2c1d5d7228`. The same suffix under `masters/google-drive/` (`eb80b46c04d6`) differs at 29,970 pixels. Preserve both. The matching input is below 4096². Resolve the new native master dimensions and update the [asset ledger](../../../../../assets/clusters/kinetic_liquid_metal/ASSETS.md) with actual passes when produced.

The scoped inventory lists AO, data, depth, normal and height passes. It did not establish the exact 4096² `studio_env_master.png`. The 2048² runtime map includes the front fill. The shared prebuild is its fallback. Keep the two distinct. KPR4/5 for v15 require a dedicated room panorama, an open channel with flank hardware and a suitable live ring section. The well and live thread replace the watch-glass rim and bead caps. The room supplies the reflection instead of a caustic decoration. Retain private source identities, creator, permission and unresolved rights. Paper figures are viewing references. Record attribution and CC BY-SA 3.0 terms separately for [Billes-Hg](https://commons.wikimedia.org/wiki/File:Billes-Hg.jpg). No distribution clearance follows from these checks.

## Issue 112

These actions follow the [original findings and checker limits](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/112) under [#290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290). Keep packet 4215. Packet 4115 was discarded. A retired feature stays retired. Recheck its replacement where listed.

| Finding | Disposition or next evidence |
|---|---|
| F1 | Squint-test 120 px gear over 104 speed, then “10” at 86.4. Isolate reflections beside each glyph. |
| F2 | Recheck 03 and frame 55. Include actual numeral corners, satellites, lean, slide, smooth bulge and free drips. |
| F3 | Redesign label spacing. Recheck MPH, BRK and SLIP at 4.5:1 including slip caution above 8°. |
| F4 | Require idle thread tip ≥3:1 and a blind 4,500 rpm reading within one numeral. |
| F5 | Inspect gear “4” and speed “74” at native size and enlarged on the current font path. Keep glyph research inactive. |
| F6 | Recheck the skirt at (2600,1860) and both flanks on a live fit. Default preview alone is inconclusive. |
| F7 | Check stopped circle, four-cylinder idle oval and the 4,200 rpm trefoil. Avoid a warning triangle at idle. |
| F8 | Test the 3 px red-zone arc over short shift-to-cut ranges. Record the board choice. |
| F9 | First tick is 500 rpm. Resolve zero and ×1000 legend, including label spacing above 12,000 rpm. |
| F10 | Zero has no plus. Positive LONG still differs from LAT. Test both signs at ±0.01 directly and the 0.05 hold separately. |
| F11 | Retired bead row. Check the thread's dark-to-build transition. |
| F12 | Retired fused bar and 6 px gap. Check drip glow against the scale. |
| F13 | Probe lit oil chroma at 0.25, 1 and 2.25 s with identical load. Keep saturation ≤60% of lit drop area and zero gain boost. |
| F14 | Smooth polar outline supersedes the fractal study. Show visible crest pinch-off, recoil and return without teeth. |
| F15 | Fused bar retired. Confirm only the mercury tip light strobes. |
| F16 | Replace the shift-coloured flash on the board with the white tip. Compare both phases against steady shift. |
| F17 | Compare equal-scale siblings. Distinguish the oily perimeter from ChronoMultiverse spikes, Faraday cells, Cymatic sand and LiquidMorph's joining clear glass. |
| F18 | The Laroche ring is the benchmark. Thermometer and ferrofluid crown remain retired. |
| F19 | Five v12 research figures and source notes are inventoried. Obtain authorized real references for V15 and AHP2. |
| F20 | Glass boss retired. Keep R84 opaque with a soft roll-off and no painted bezel. |
| F21 | Inspect rounded crests, twin lamp images, seams, plateaus and pinholes on the full section. Reject a knob. |
| F22 | The anodised band still uses one key. Require lip, wall, floor and contact under changing light, ≥7× between brightest and darkest 10° lip sectors. Reprobe (2125,1840), 18 × 60. |
| F23 | Collar persists in the old plate and fallback. Exclude it from new hardware. |
| F24 | Beads and flat bar retired. Inspect the moving drip's edge, falloff and dark phase. |
| F25 | Static ink cap 0.19 is an input. Recheck p95 ≤0.20 across ≥7 states. Assess the pearl separately under shared §7. Exclude live digits. |
| F26 | The stretch now has round ends. Check coverage at 3× for square edges or leaks. |
| F27 | Revisit (2070,1897) through release. The tip drip shares the thread layer. The main drop remains separate. |
| F28 | Probe native codes 1–8 inside the reflection before using a stretch to diagnose banding. |
| F29 | Compare tick positions and rim marks at matched poses. Their cause remains open. |
| F30 | Compare blue slivers with the mapped room stripe and intended rim reflection. Fringe diagnosis remains open. |
| F31 | See master identity. Show the new reflected panorama and Blender hardware at full size. |
| F32 | The 30 Hz symptom in frames 30–41 has no established cause. Trace [raw and held effects](SKILLS.md#limiter-signals) through bounce and release. |
| F33 | Retire the 51 px bar. Measure the actual moving white light including glow against 42 px, plus flash area and cadence. |
| F34 | The changing LONG digits follow telemetry. Check hysteresis independently of flashing. |
| F35 | Shared 25 ms release was within 50 ms. Check exact shift frame, 120 rpm fall band and gear handoff. |
| F36 | Gear width and reconstructed-instance tests exist. Full “10” render and same-instance re-entry remain integration checks. |
| F37 | Keep the matched 2016² input distinct from a future 4K master. Reconcile pass names and missing studio master. |
| F38 | 140° remains an inference. Obtain direct evidence for the actual fluid and substrate. |
| F39 | Drainage source is [Aurégan & Deike §4](https://arxiv.org/pdf/2411.03908). Keep optical substitution, decay and mode choice labelled. |
| F40 | Preserve [spec.md](spec.md). Compare the fitted 240° R232 thread, 120/104 hierarchy, R176 limit and 300 nm drainage floor with the original brief. |
| F41 | The brief omits telltales, fuel, temperatures and odometer. No extra instruments owed. |

## Earlier studies and design history

The following record predates this qualification. The smaller drop superseded the factor 24 and the old mode ladder throughout these studies. See [the current model](#ring-model) and [board task](TASK.md) for the active geometry, assets and light.

**How to read this note (2026-12-08).** The dash is the oil-slick chrome blob. Two earlier directions are kept below as history and are retired: "The benchmark (retired: mercury thermometer)" and "Direction: the Ferrofluid crown (retired)"; the crown belongs to `ChronoMultiverse`. The blob's benchmark, its feature table and its departures are the next section; everything from "The sibling check, and the oil-slick chrome blob" on is the blob's.

## The benchmark: a free star-shaped drop of liquid metal with an oil film

The real objects the visual review compares against (target `concept`, so a real object rather than a real display):
1. **Star-shaped drops.** A drop driven by vibration or levitated over a hot plate breaks its circular outline into n lobes; photographed from above under a stroboscope they stand still as n-pointed stars (Ma and Burton, arXiv 1802.06136, Fig. 1, Leidenfrost drops seen from above; Dong et al., arXiv 1812.10630, mode shapes n 3–11 under one drive).
2. **Liquid metal.** Mercury or galinstan: a bright mirror whose reflectance rises to total at grazing (conductor Fresnel; `docs/specs/optics.md` §3), its puddle about 2 ℓ_c tall (Yim et al., arXiv 2012.10408).
3. **An oil film on that metal.** Thin-film interference on a metal substrate: a pastel sheen whose bands follow the film's thickness (`optics.md` §9; the kit's `oil_on_mercury_film` table, checked below).
4. **The liquid-metal limiter figure.** Oxidation lowers galinstan's tension until the outline fingers (Eaker et al., arXiv 1703.03011, fractal dimension about 1.3) and pinches off satellites (Rayleigh–Plateau).

The five research figures were remade from the v12 renders into `D:\FH6\dashes\kinetic_liquid_metal\research\figures\` with a `SOURCES.md` (2026-12-08). Reference stills of 1, 2 and 4 are owed in `D:\FH6\dashes\kinetic_liquid_metal\research\references\` with a `SOURCES.md` (panel, 2026-11-29); until they are there, the direction check's coarse comparison (V15) is NOT ASSESSED.

| Feature of the real object | Reference value | Render value (v3, 2026-11-29) | State | Render value (v12, 2026-12-08) | State (v12) |
|---|---|---|---|---|---|
| Lobe count is the driven mode | n 3 at idle to 13 at the limiter on the virtual-four ladder | 3, 9, about 13, and 11 on one side only in 04; 3 lobes through the whole pull (frames 10–28) | miss: 04 lean and the pull (fixed in code 2026-12-08, not yet rendered) | 3, 9, 13, 11 in 01–04 (figure 01; the ladder follows the pull, test `the_leading_star_mode_follows_the_review_pull`) | matched |
| Smooth lobes, no seams | a liquid outline has no creases | a radial crease along every point | miss | one polar outline since v4; 1:1 crease check runs in the closing review (TASK 4) | to check |
| Mirror metal, bright edge on the lit side | conductor Fresnel, R₀ 0.78 | mirror bands and a softbox reflection; reads as chrome | matched | the dash's own studio with a front fill (v6); the flat top mirrors it | matched |
| Oil film shows pastel bands | channel spread up to 0.19 across 0–1200 nm | chroma 0.002–0.004 on the drop: not seen | miss | Newton's colours, widest channel spread ≥ 0.45 after the labelled ×3.5 display gain (v7b, figure 02) | matched, with a logged gain |
| Film drains down the felt gravity | bands across the drop in 04, top to bottom in 02 | not seen | miss | thin crown uphill of the throw in 04 (v7b, figure 02) | matched |
| Lean under lateral G | tan θ = a_lat ÷ (g + a_vert) | 04 bulges to one side | matched | 04 leans and slides, `SLIDE_MAX` 16 px (figure 04) | matched |
| Limiter: fingers and satellites | D ≈ 1.3 outline, satellites beyond the crests | soft lobes; satellites inside the union, not seen | miss | fingers compete (n + n+3, 40%), satellites beyond the crests, inside `TIP_MAX` (figure 03) | matched |
| Drips from the thread into the drop | Rayleigh–Plateau pinch | the drip shows at the thread's tip in 03 | matched | the drip pinches off the thread's lit tip in 03 | matched |

Deliberate changes for the blob (each with its reason):
- **The film stops draining at 2.25 s (300 nm at the far side)**, against the catalog's maths row of 900 → 100 nm over 20 s: below about 150 nm a film on a metal shows almost no colour, so a drop at rest would lose its signature. The drop is never truly still in a moving car; the stop stands for the film being renewed by motion.
- **The skin is a smooth union of a body and tapered points**, not the row's metaball field Σ q² ÷ |x − c|² = 1: the star modes need a point count that the engine sets exactly. The v3 panel found this shape creases along each point; the planned replacement is one polar outline r(θ) (TASK 4), which is smooth.
- **Retired in v14 (2026-12-16): the film's display gain.** orch-psychedelic's v6 finding asked for the oil film at its physical strength, so the tint now multiplies the mirror as computed (`film_clamp`, each channel held to 0..1). What follows is the record of the gain v7 to v13 used. The film's chroma was shown ×3.5 (`FILM_CHROMA_GAIN`), a display gain and not physics. Over mercury the oil/air face reflects about 4% against the metal's 78%, so even a drained film moves a channel's reflectance by at most about 0.2 (the physics test). On the lit mirror that reads as a faint cast, and the panel found the film invisible. The gain multiplies the tint's spread about its own luminance and holds each channel to 0..1. It keeps the true order of Newton's colours and where they fall, and only makes them strong enough to read (board `Blob · v7 · limiter fingers + film gain`).
- **The limiter's fingers compete rather than fork.** v6 dented every crest with the doubled harmonic (Eaker et al.'s tip splitting at its first step), which squared the tips into identical teeth: the panel read "a chrome cog". v7 moves 40% of the star's amplitude to a mode three points up, so the fingers grow in three bunches of long ones with stubs between. This is finger competition, as in Saffman–Taylor viscous fingering, where a longer finger shields its neighbours: an analogy, not a measurement of this drop. The total amplitude is unchanged, so the reach and boss-cover bounds hold.
- **v14 (2026-12-16): the bead row is gone; the rev limiter is built into the metal** (REV-LIMITER-SPEC RL1, orch-psychedelic's GO). The thread is the tach. From stage 1 (0.75 × the shift rpm) its lead stretch takes the stage colour as tinted metal. From the shift rpm (steady, released 120 rpm under it) the stretch takes the palette's shift lamp, and the well's lip is lit from inside round the gear (RL20's steady cue at the gear). On `Signals::on_limiter` only the drip pinching off the thread's tip strobes (10 Hz, lit on its first frame, a 40.4 px box with its glow; a 2 Hz breath in reduced-flash mode), the lobes finger, satellites shed and the gear pulses at 2 Hz. The pinch-off and the satellites are the research's own limiter (Rayleigh–Plateau), so nothing foreign is added. What follows is the record of the beads v3 to v13 drew. The shift beads took the palette's shift colours, against the research's silver beads with no colour change. Lit silver beads on a mirror-metal dash cannot be told from unlit ones in peripheral vision, and the shift strip is rank 1. The beads keep their liquid form (sessile beads that grow and coalesce into one bar), and the colour is the strip's universal cue (TASK 11).
- **v14 (2026-12-16): a 2.29 mm puddle and at most five lobes.** The 6.08 mm puddle gave n = 3 at idle and 9 to 13 points through a pull, which read as a cog and came close to ChronoMultiverse's Rosensweig spikes (orch-psychedelic's v6 finding). The same Rayleigh relation for a puddle 0.377 times as wide (c scales as R³) gives n(n² − 1) = 0.005707 f²: a four-cylinder shows n 2 at idle, 3 in a cruise (4,200 rpm), 4 at 6,000 and 5 at its 8,700 rpm limiter. Larger engines reach the cap of 5 sooner; the cap is a legibility and sibling-distance choice, not physics. Lamb's τ for this puddle is n 2 2.8 s, n 3 1.0 s, n 4 0.52 s, n 5 0.32 s. The limiter's fingers now beat one mode up (5 and 6), which gives one long lobe and a stub rather than a toothed ring.
- **v14: the gear sits in a well, not a bezel.** The collar plate redrawn round the boss (v13), the lip's dark arc and the boss's rim stroke read as a chrome bezel (orch-psychedelic's v6 finding). The well is black, opaque to R 84 and clear by R 114, so the metal's inner edge rolls down into it. The plate still carries the collar, under the drop.
- **`SLIDE_MAX` 16 px (0.12 R)** against the research's 0.5 R at −1 g: the drop must keep the gear's boss covered on every side.
- **Inferences, labelled:** the 140° contact angle on glass is a mercury value from a Q&A source, applied to a galinstan drop whose oxidised skin in fact wets glass (an inference that the boss is coated, not sourced); the drop is drawn with mercury's optical constants although it is described as galinstan (galinstan reads a little less white; no galinstan ε was found); Lamb's decay time is the 3D spherical-drop result applied to the 2D azimuthal modes of a puddle; the mode is the one whose frequency is nearest the half-drive, while Dong et al. see n 3–11 at a single 120 Hz drive (the selector is this dash's mapping, not a law).

## The benchmark (retired: mercury thermometer)

A `concept` names one real object that the visual review compares it with. This dash is benchmarked against the **lens-front mercury-in-glass thermometer and the laboratory mercury U-tube manometer**: a sealed borosilicate tube with a thin bright thread of mercury inside, read at its meniscus against etched graduations, the tube's front face moulded into a cylinder lens that magnifies the thread.

What makes that instrument recognisable, and where the dash keeps it:

| Feature of the real instrument | Source | In the dash |
|---|---|---|
| A thin mercury thread in a sealed glass bore; the reading is the end of the thread | US patent 1,819,919 (Palmer, 1931), [patents.google.com/patent/US1819919](https://patents.google.com/patent/US1819919) | The tach is the mercury column in the 240° channel; the tip of its meniscus is the exact rpm |
| The reading face of the tube is formed into a lens "to provide the observer with a magnified image" | US1819919; US patent 1,590,613 (Benedict, 1926) has "a magnifying section disposed directly over the mercury tube", [patents.google.com/patent/US1590613](https://patents.google.com/patent/US1590613) | The channel is a half rod of the kit's optical glass over the thread: it magnifies the thread by real refraction (`docs/specs/optics.md` §4) |
| A colour stripe (white enamel, or red glass) behind the bore, reflected by the mercury so the thread looks coloured | US1819919: "Behind the bore is a color stripe 5 which may be white enamel" | The studio the mercury mirrors carries a stripe in the palette's `primary`: the thread's tint toward `primary` (tokens `materials.liquidMetal.tintMix` 0.18) is that reflection, not paint |
| Etched graduations, longer every tenth, numbered beside the tube | the lab instrument itself; OIML R 7 for clinical thermometers, [oiml.org/en/files/pdf_r/r007-e79.pdf](https://www.oiml.org/en/files/pdf_r/r007-e79.pdf) | A mark every 500 rpm on the glass, longer every 1000, numerals inboard of the channel |
| A convex mercury meniscus (mercury does not wet glass) | Cambridge fluid-properties notes: the contact angle "is greater than 90°" for mercury, so the level is depressed, [www-mdp.eng.cam.ac.uk … node18](https://www-mdp.eng.cam.ac.uk/web/library/enginfo/aerothermal_dvd_only/aero/fprops/propsoffluids/node18.html); 140° is the textbook value for mercury on soda-lime glass, [byjus.com](https://byjus.com/question-answer/mercury-has-an-angle-of-contact-equal-to-140deg-with-soda-lime-glass-a-narrow) | The meniscus is a spherical cap for θc = 140°: 0.466 of the bore radius tall (`physics::meniscus_height`) |
| A spirit-level vial: a curved, part-filled tube whose bubble sits at the highest point | Wikipedia, Spirit level: vials have "a slight upward curve, so that the bubble naturally rests in the center, the highest point", filled "usually [with] a colored spirit or alcohol", [en.wikipedia.org/wiki/Spirit_level](https://en.wikipedia.org/wiki/Spirit_level) | The G vial under the speed: its bubble runs R_v × θ along a vial bent to radius R_v, θ being the hydrostatic tilt |

The brief's other reference, the **Lexus LFA meter**, is the reason the instrument is a liquid drawn live rather than a mechanism: "no conventional rev counter would be able to live with the unloaded V10's ability to go from idle to 9000rpm in 0.6sec", so Lexus drew it on a TFT (evo, "Lexus LFA rev counter – Art of Speed", [evo.co.uk](https://www.evo.co.uk/lexus/lfa/202607/lexus-lfa-rev-counter-art-of-speed)). The dash keeps that idea: the column follows rpm on the tokens' `ribbon` spring with feed-forward, so the thread is never behind the engine. Its look is not copied. Terminator 2 is a register for the material only.

## The physics, with sources (catalog row "Real geometry and maths")

| Model | Equation | Source | Value the tests assert |
|---|---|---|---|---|
| Free surface under acceleration | tan θ = a_H ÷ (a_V + g) | CodeCogs, "Fluid masses subjected to acceleration along an inclined plane", [codecogs.com/page/1443](https://www.codecogs.com/page/1443) (and tan θ = a ÷ g for a purely horizontal acceleration, [codecogs.com/page/1441](https://www.codecogs.com/page/1441)) | 1.0 g → 45.00°, 0.5 g → 26.57° |
| U-tube column | ρSL ÿ + bẏ + 2ρSg y = 0, so ω₀ = √(2g ÷ L) | Orjuela et al., "damped oscillations in U-tubes", eq. 1, [arxiv.org/abs/2402.09866](https://arxiv.org/pdf/2402.09866) | T = 0.62 s (tokens `fluidSlosh`) ⇔ L = g T² ÷ 2π² = 0.191 m |
| Volume of the pool | V = π h² (3r − h) ÷ 3, h = r − d (a spherical cap) | geometry of the sphere | the volume below a tilted surface is unchanged at 0°, 15°, 45° and 70° (lattice count within 3%) |
| Rayleigh–Plateau break-up | fastest mode kR₀ = 0.697, λ_max ≈ 9.02 R₀; unstable only for kR₀ < 1; break-up time ≈ 2.91 √(ρR₀³ ÷ σ) | MIT 18.357 Interfacial Phenomena, lecture 11, eqs. 11.30 to 11.33, [ocw.mit.edu](https://ocw.mit.edu/courses/18-357-interfacial-phenomena-fall-2010/d77da8d5f1bb8b69a62682bc0dbc5845_MIT18_357F10_Lecture11.pdf) | λ = 2π R ÷ 0.697 = 9.01 R; one wavelength of thread per drop gives r_d = (¾ R² λ)^(1/3) = 1.89 R (derived here: the lecture gives λ, and volume conservation gives the radius) |
| Mercury's reflectance | conductor Fresnel with n + ik = √ε (`docs/specs/optics.md` §3, conductors); ε = −18.46 + 13.50 i at 2.27 eV (546 nm) | Smith and Stromberg, J. Opt. Soc. Am. 56, 1539 (1966), as quoted by Arakawa, Inagaki and Williams, "Optical properties of metals by spectroscopic ellipsometry", [osti.gov/servlets/purl/6018359](https://www.osti.gov/servlets/purl/6018359) | n = 1.485, k = 4.546, R₀ = 0.779; the same paper's Drude fit gives R_N = 0.765 ± 0.008 at 2.27 eV |
| Borosilicate glass of the channel, the ampoule, the vial and the test tubes | borosilicate 3.3: n_d = 1.47140, n_F − n_C = 71.4 × 10⁻⁴, so V_d = 66.0; density 2.23 g cm⁻³ | SCHOTT BOROFLOAT 33 technical details, [schott.com](https://www.schott.com/en-gb/products/borofloat/technical-details) (DURAN tubing, also borosilicate 3.3, lists n_d 1.473, [psec.uchicago.edu](https://psec.uchicago.edu/glass/schott_DURAN_datasheet.pdf)) | every glass piece is `Dispersion::from_abbe(1.4714, 66.0)` (`docs/specs/optics.md` §1); R₀ = 3.6% |

**Why vertical, not longitudinal, g.** The shared `common::liquid` tilts its surface by atan(gLat ÷ (1 + |gLong|)). Hydrostatics puts the vertical acceleration in the denominator (CodeCogs above): longitudinal acceleration tilts the surface about the other axis, which a screen-plane pool cannot show. This dash reads the vertical acceleration from the packet (`acceleration_y`, a verified field) and does not use `common::liquid`'s tilt. The handover asks for the shared fix.

**The pool's swing.** The surface's slope is the state of the U-tube column: it reaches the hydrostatic tilt through the column's own under-damped swing (ζ 0.35 from the tokens' `fluidSlosh`), and its ω₀ follows the effective gravity (√(2 g_eff ÷ l)). An upshift knocks it once.

## Deliberate changes

- **No ghost 8s behind the speed.** The brief asks for them; the family spec and the BoschDdu blind read (a ghost "888" read as real digits) say no. The family spec wins (order of authority 3).
- **The G vial shows the hydrostatic tilt, not gLat and gLong separately.** The brief maps gLong to the slug's length; a real vial's bubble does not change length with acceleration. The vial's bubble position is R_v × θ from the same tilt as the pool; longitudinal G is shown as a figure beside it.
- **Surface rumble and suspension ripples are left out.** The decoder does not expose rumble, and suspension travel is not verified against the golden packets (the 97% rule). The surfaces are moved only by verified acceleration and the gear change, so idle is still.
- **The limiter's drops come from a reservoir.** The column's length is the rpm and stays exact, so the drops that pinch off its tip (at 5 Hz, 1.89 × the capillary thread's radius) are drawn from the column's hidden reservoir and return to it when the pool drains after the shift. The mercury is kept in one ledger (`physics::Drips`), so none is made or lost.
- **Mercury, not chrome.** The thread's bands are the studio the metal mirrors, weighted by mercury's own reflectance at each angle across the thread (78% head-on, rising to 100% at grazing), never a flat grey.

## Direction: the Ferrofluid crown (TJX, 2026-11-28; retired, now `ChronoMultiverse`'s)

TJX found the mercury-thermometer reading "not abstract enough" and "boring" (08:13 UTC). Of three abstract directions this dash first took the **Ferrofluid crown** (it later moved to the oil-slick blob; see the sibling check); the other two (an oil-slick chrome blob and a Faraday mandala) become clusters of their own (TJX 08:20: "Let's have all 3 as seperate clusters"). The benchmark for the crown is the Rosensweig, or normal-field, instability: a ferrofluid layer under a vertical magnetic field breaks into a lattice of spikes once the field passes a threshold. The facts below are what the board and the code may draw on; how they are laid out is the Penpot board's job.

| Fact | Source | Values |
|---|---|---|
| The spikes' spacing is set by gravity and surface tension, not by the field: k_c = √(ρg ÷ γ), the inverse capillary length, so λ_c = 2π √(γ ÷ ρg) | Abou, Néron de Surgy and Wesfreid, "Dispersion relation in a ferrofluid layer of any thickness and viscosity in a normal magnetic field", eq. 2, [arxiv.org/abs/physics/9706005](https://ar5iv.labs.arxiv.org/html/physics/9706005); Boyer and Falcon, "Two-dimensional melting of a crystal of ferrofluid spikes", §1, [arxiv.org/abs/0909.3504](https://arxiv.org/pdf/0909.3504) | APG 512A (γ 30.57 mN/m, ρ 1236 kg/m³): λ_c = 9.98 mm, worked here from Gollwitzer et al.'s Table 1; Boyer and Falcon's aqueous fluid: 13.4 mm as stated |
| The linear dispersion relation: ρs² = −ρgk − γk³ + μ₀(μ/μ₀ − 1)² ÷ (1 + μ₀/μ) · H₀² k² | Abou et al., eq. 1 | the field term grows as k², so above threshold a band round k_c grows and the wavenumber stays at k_c |
| Spike height grows as √(B* − 1), B* = B ÷ B_c | Boyer and Falcon §1 ("data can be well fitted by √(B*−1)"), after Gailitis (1977) and Bacri and Salin (1984) | no prefactor given; measured central heights of a single spike run to about 7–15 mm (Gollwitzer et al., Fig. 9, read from the axis) |
| Pattern selection: hexagons at onset, squares above a second threshold | Abou et al., introduction; Boyer and Falcon §1: hexagons for 1 < B* < 1.45, squares above 1.45 | lattice wavelength λ = (√3 ÷ 2)δ for hexagons and λ = δ for squares, δ being the spike-to-spike distance |
| The onset is hysteretic in a wide layer (transcritical), barely so in a small dish | Gollwitzer, Spyropoulos, Papathanasiou, Boudouvis and Richter, New J. Phys. 11, 053016 (2009), §§1, 5, [epub.uni-bayreuth.de](https://epub.uni-bayreuth.de/3966/1/Gollwitzer_2009_New_J._Phys._11_053016.pdf) | ΔB 0.2 mT measured (0.17 mT in a near-infinite layer, Gollwitzer et al. 2007); onset of a single central spike near 16 mT for APG 512A |
| The spike crystal melts when shaken: a spike's rms displacement past 0.14 of the lattice wavelength (Lindemann ratio γ_m = 0.14 ± 0.02, the same for hexagons and squares), through a hexatic-like phase | Boyer and Falcon, pp. 1–3 | d_m = 1.6–2.6 mm rms, rising with B*; no hysteresis in melting |
| The fluid in those experiments | Gollwitzer et al., Table 1 | APG 512A: γ 30.57 mN/m, ρ 1236 kg/m³, η 120 mPa·s, M_S 28.7 kA/m, χ₀ 1.2023, contact angle 10° |

Ideas the research suggests for the telemetry (for the board to pick from, not a layout):
- **rpm as the field.** B* runs from 1 at idle to just past 1.45 at the limiter, so spike height follows √(B* − 1) and the crown snaps from hexagons to squares exactly on the limiter: a real pattern change as the signature moment, with no flashing.
- **The shift point as the onset's hysteresis.** Spikes rise at one field and fall at a slightly lower one, which matches the beads' 120 rpm off-hysteresis.
- **Lateral G and the surface as shaking.** Displacement of the spikes from their lattice sites follows the effective-gravity tilt and the U-tube swing; past 0.14 λ the crystal melts into a disordered field, a physical picture of a slide that the telemetry does drive (verified acceleration only, the 97% rule).
- **Spacing never changes with revs** (λ_c is independent of the field), which keeps the lattice still and readable at a glance: only height and symmetry move.
- **The ferrofluid's own look.** An oil-based colloid of magnetite: a near-black, glossy dielectric surface (a reflectance of a few percent head-on, rising to total at grazing by Fresnel), which shows the studio only on the spikes' flanks: an OLED-black instrument whose light is all reflection. The thread checks the oil's refractive index for `docs/specs/optics.md` before using it.

### The sibling check, and the oil-slick chrome blob

The catalog's sibling check found that `ChronoMultiverse` (build #23) is already a ferrofluid crown: Rosensweig spikes along a crown arc, with the gear as a pole piece. A second crown would look the same at thumbnail size. This thread has asked TJX to move this dash to the second direction, an **oil-slick chrome blob**: a free drop of liquid metal that pulses, stretches and splits, whose skin carries the colours of a thin film. `ChronoMultiverse` keeps the crown, and the facts above are free for its thread. The facts below support the blob. They hold whichever direction TJX picks, and they keep this dash's own maths row (hydrostatics, U-tube, Rayleigh–Plateau).

**The sibling check widened (2026-12-08, v3 panel).** Two more siblings share the mechanism and must stay apart at thumbnail size:
- `FaradayMandala` (row 73, Abstract): a Ø760 dish of a gallium alloy shaken by the firing frequency, answering at f ÷ 2 with a lattice of standing-wave cells (squares, hexagons, a twelve-fold quasi-pattern) seen from above, gear on a chrome post at the centre, the same prebuild studio. It shares the drive (firing frequency, half-frequency response) and the material. What keeps this dash apart: a **single free drop** whose **outline** carries the mode (n lobes), not a dish whose **surface** carries a cell lattice; the **oil film's colour**, which the dish does not have; the drop **leans and slides** with the felt gravity, while the dish's rim is fixed; and on the limiter the drop **fingers and sheds satellites**, which a dish cannot. Neither dash shows the other's figure.
- `CymaticResonanceField` (row 28, Psychedelic): Chladni-type mode figures stepping with rpm under the same 120 rpm hysteresis as this dash's `MODE_BAND`. It shares the stepped ladder. What keeps this dash apart: its figure is a liquid's outline with a film, not nodal lines in a powder or a plate's pattern; and its steps morph as a liquid would (the old crests recede as the new ones grow), not as a switch between figures.
The rule for the board: no cell lattice on the drop's surface, no nodal-line drawing, no fixed dish rim. `ChronoMultiverse` (crown of spikes along an arc, seen from the side) stays apart by being a single drop seen from above.

| Fact | Source | Values |
|---|---|---|
| A drop shaken at frequency Ω answers at Ω ÷ 2 (parametric, a Mathieu resonance) in star-shaped azimuthal modes; Rayleigh's 2D relation ωₙ = √(n(n² − 1)σ ÷ ρR³) (eq. 1); the flattened-puddle form ω²ₙ,ₘ = (n² − 1) k σ J′ₙ(kR) ÷ (ρR² Jₙ(kR)) (eq. 22) | Dong, Liu, Xu, Wang and Wang, "Complete modes of star-shaped oscillating drops", eqs. 1, 15–19, 22, §III, [arxiv.org/abs/1812.10630](https://ar5iv.arxiv.org/html/1812.10630) | water, R 10.8 mm: drive 60 Hz gives n = 4–7; 90 Hz n = 3, 5–9; 120 Hz n = 3–11. k₁ depends only on the drive (0.8, 1.0, 1.4 mm⁻¹) |
| The same star modes appear without a prescribed drive, in Leidenfrost drops (n = 2 to 13 for water), the vapour pressure pulsing at twice the drop's frequency; 2πR = nλ_d | Ma and Burton, "Self-organized oscillations of Leidenfrost drops", introduction, Fig. 1, Table 1, [arxiv.org/abs/1802.06136](https://ar5iv.labs.arxiv.org/html/1802.06136) | which modes appear depends on viscosity |
| Electrocapillarity: γ(V) = γ_pzc − ½ C (V − V_pzc)², valid without reactions; by electrochemical oxidation a gallium alloy's tension falls from about 500 mN/m to near 0 at about 0.8 V, reversibly | Song, Daniels, Kiani, Rashidnadimi and Dickey, "Interfacial tension modulation of liquid metal via electrochemical oxidation", eq. 1 and abstract, [arxiv.org/abs/2102.02383](https://arxiv.org/pdf/2102.02383) | EGaIn 624 mN/m, gallium 708 mN/m in air (water 72); EGaIn in 1 M NaOH ~120 mN/m at 0.5 V; bare-metal capillary length about 3 mm; conventional electrocapillarity alone moves pure Ga only 630 → 540 mN/m; native oxide 1–3 nm |
| Galinstan deformed by electrocapillarity in NaOH at over 120 mm/s, with the Young–Lippmann form γ = γ₀ − ½ C V²_EDL | Gough et al., "Rapid electrocapillary deformation of liquid metal with reversible shape retention", Micro and Nano Systems Letters 3:4 (2015), eq. 1, abstract, [doi.org/10.1186/s40486-015-0017-z](https://link.springer.com/article/10.1186/s40486-015-0017-z) | oxidative spreading 2–3 mm/s; retraction after the bias is removed takes tens of seconds |
| Self-fuelled liquid-metal motors: EGaIn with aluminium in NaOH, driven by an internal galvanic current and hydrogen bubbles | Yao, Sheng and Liu, "Injectable spontaneous generation of tremendous self-fueled liquid metal droplet motors in a moment", [arxiv.org/abs/1504.02851](https://arxiv.org/pdf/1504.02851) | 1 mm droplets at 10–30 mm/s, alive for over half an hour |
| A thin film reflects the colour where its two reflections interfere constructively; with one half-wave phase flip, 2 n d cos θ_t = (m + ½) λ | thin-film interference, [physics.info/thin-films](https://physics.info/thin-films/summary.shtml), [phys.libretexts.org, Thin Films I](https://phys.libretexts.org/Workbench/PhysClips_Light/04%3A_Interference/4.03%3A_Thin_Films_I) | the oil-slick bands run through the orders as the film thins; the colour shifts with the viewing angle through cos θ_t |

Ideas the research suggests for the telemetry (for the board to pick from, not a layout):
- **rpm as the drive.** The blob is shaken by the engine and answers at half its frequency in star modes. The mode number climbs with rpm through the real sequence (n = 3 at idle up to 11 near the limiter), so the outline is a star whose points count up the revs: a figure that is the solution of a named equation, readable as "more points, more revs", with the exact rpm on its own scale.
- **Throttle as the voltage.** Electrocapillarity lowers the tension, so the blob slackens, spreads and its points deepen under throttle, and it pulls back round when you lift, within the measured speeds.
- **The limiter.** At the top the tension nearly vanishes (the oxidation regime) and the drop spreads into fingers or pinches off satellites (Rayleigh–Plateau, this dash's own drop radius of 1.89 R), never a flash.
- **G as the tilt.** The blob slides and leans with the hydrostatic tilt this dash already computes, and a self-fuelled motor's run is the picture of a drift.
- **The oil slick.** A film on the metal shows interference bands whose order follows its thickness; the thickness can follow the blob's stretch, so the colours flow over the skin as it moves and lie still at idle. Colour then comes only from the model, as the Psychedelic category asks.
- No source here gives galinstan's density or viscosity; the thread takes them from a materials datasheet before using them.

| Fact | Source | Values |
|---|---|---|
| Galinstan's bulk properties | Geratherm "Galinstan fluid" safety data sheet §9, [apps.mnc.umn.edu](https://apps.mnc.umn.edu/pub/msds/galinstan_fluid.pdf); Wikipedia, Galinstan, with its cited papers, [en.wikipedia.org/wiki/Galinstan](https://en.wikipedia.org/wiki/Galinstan) | density 6.44 g/cm³; viscosity 2.4 mPa·s at 20 °C; melting point −19 °C; conductivity 3.46 × 10⁶ S/m; surface tension 0.535–0.718 N/m in air, with oxide (by maker); eutectic 68.5 Ga, 21.5 In, 10.0 Sn wt%; above 1 ppm oxygen its skin oxidises to Ga₂O₃, and unlike mercury it then wets glass; "higher reflectivity and lower density than mercury" |
| A large non-wetting drop is flattened by gravity to a puddle about 2 ℓ_c tall, ℓ_c = √(σ ÷ ρg) | Yim, Bouillant, Quéré and Gallaire, "Leidenfrost flows: instabilities and symmetry breakings", §§I, II.B, [arxiv.org/abs/2012.10408](https://arxiv.org/pdf/2012.10408) | H_max ≈ 2 ℓ_c once R > ℓ_c (the θ = 180° case); galinstan ℓ_c ≈ 3 mm from the values above (Song et al. give "~3 mm" for bare liquid metal). A puddle of a few millimetres seen from above is the blob's honest scale: its outline carries the star modes |
| Gravity drainage of a rigid film: ∂h/∂t = −(ρg ÷ 4μ) h² ∂h/∂z, so h = 2√(μz ÷ ρgt) | Mysels (1959) as quoted by Aurégan and Deike, "Drainage and lifetime of thin liquid films", §4 "Drainage", [arxiv.org/abs/2411.03908](https://arxiv.org/pdf/2411.03908) (the paper does not name Jeffreys; the code's h = √(K s ÷ t) absorbs the prefactor 2 and μ ÷ ρg into `JEFFREYS_K`) | mobile films drain differently (their eq. 1, h ∝ z ÷ t); the oil film's thickness, and so its colour order, thins from the drop's crown towards its rim over time and is renewed by motion |

**The kit's film tables, checked.** The pre-build kit (`assets/clusters/kinetic_liquid_metal/prebuild/`, `oil_on_mercury_film`) was checked here against an independent Airy sum at normal incidence (oil n 1.47 on mercury n + ik = 1.485 + 4.546i, `docs/specs/optics.md` §9): at 300 nm red dips (0.60 against 0.69 green and 0.78 blue; the table's 140, 179, 201 of 255 follow the same order), and at 450 nm green dips, as in the table. **What it means for the look:** an oil film on a metal this reflective only tints it. Across 0–1200 nm the largest spread between the red, green and blue reflectances is 0.19 for n 1.47, against 0.36 for a film of n 1.9 and 0.52 for n 2.4. So an oil slick on liquid metal is a pastel sheen, not a saturated rainbow; saturated colour on a metal needs a higher-index film, as in the temper colours of an oxide (gallium's own skin is Ga₂O₃, and its index needs a source before the dash uses it). The board takes this into account when it chooses how much colour the skin carries.

## Real behaviour of the drop, worked through (for the board and the code)

**Sources added.** Mercury beating heart: a mercury drop in an acid electrolyte with an oxidiser; an iron nail almost touching it makes it oscillate, because oxidation near the nail lowers the tension locally while reduction restores it over the whole drop (Wikipedia, [Mercury beating heart](https://en.wikipedia.org/wiki/Mercury_beating_heart); first seen by Volta and Henry in 1800). The gallium version "continuously oscillates between a dull flat puddle and a shiny sphere" for about 30 minutes ([Indiana University chemistry demos](https://www.chem.indiana.edu/faculty-research/faculty-resources/chemistry-demos/demo/the-gallium-beating-heart)). Viscous decay of drop modes, Lamb (1932) §355 as given by Padrino, Funada and Joseph, "Purely irrotational theories for the viscous effects on the oscillations of drops and bubbles", eqs. 2.24, 3.12, 3.16 ([umn.edu](https://dept.aem.umn.edu/people/faculty/joseph/archive/docs/946-sphere-short.pdf)): the decay rate of mode ℓ is (ℓ − 1)(2ℓ + 1)ν ÷ a², so τ = a² ÷ ((ℓ − 1)(2ℓ + 1)ν). The beating-heart pages give no shape counts or beat rates; those come from Dong et al. above.

**The numbers for a galinstan drop** (σ 0.535 N/m, ρ 6440 kg/m³, μ 2.4 mPa·s, so ν = 3.73 × 10⁻⁷ m²/s; worked here):
- The drive. An engine's firing frequency is proportional to rpm. A drop answers at half its drive. For a four-cylinder car the half-frequency is rpm ÷ 60 Hz, 15 Hz at a 900 rpm idle. The packet carried no cylinder count when this was written, so the dash folded that constant into the drop's size. Superseded: the decoder now reads `num_cylinders`, see "The cylinder count arrives" below.
- The size. Setting the n = 3 mode at 15 Hz with Rayleigh's 2D relation gives R = 6.08 mm. That is a puddle (ℓ_c = 2.91 mm, so R ≈ 2 ℓ_c, the same ratio Dong et al. used for water), which is the shape that shows star modes from above.
- The modes. n is the mode whose frequency is nearest the half-drive, so n(n² − 1) = 24 (rpm ÷ idle)². For idle 900 and limiter 8700, n runs 3 → 13: 3 at 900, 4 at 1500, 5 at 2200, 6 at 3000, 8 at 3900, 9 at 4900, 10 at 5900, 11 at 7000, 13 at 8200–8700 (figure `star_modes_study.png` in the project files). A car with a narrower band tops out lower (idle 1000, limiter 7000: n ≈ 11), which is real and fine.
- Frequencies and ring-down: n = 3 at 15 Hz rings for τ = 7.1 s; n = 6 at 44 Hz for 1.5 s; n = 8 at 69 Hz for 0.83 s; n = 10 at 96 Hz for 0.52 s; n = 13 at 143 Hz for 0.31 s.

**What that means on a 60 Hz OLED, and the honest way to show it.**
- The star modes oscillate at 15–143 Hz, faster than the display. A real drop shows them only under a stroboscope, which is how the papers photograph them. The dash draws the drop **stroboscopically, at the phase of its peak**, so the star stands still while the drive is steady. Idle is still, as the house rules ask, and the figure is a true sample of the motion, not a stand-in.
- A change of mode is a real transient: the old mode rings down with its Lamb τ and the new one grows. At high n this takes 0.3–0.8 s, a lively morph. At low n it would take seconds, too slow for a gauge, so the morph is capped (a deliberate change, listed at the end of this section).
- An upshift kicks every mode at once and the drop rings, then settles back to its stroboscopic star. That is the upshift's signature, with no flash.

**Telemetry mapping (verified fields only, the 97% rule):**

| Packet input | Drives | Model |
|---|---|---|
| `current_engine_rpm`, `engine_idle_rpm`, `engine_max_rpm` | the number of star points n, and the exact rpm on the tach | n(n² − 1) = 24 (rpm ÷ idle)², nearest integer, 120 rpm hysteresis on each step |
| `accel` (throttle) | how deep the points are | electrocapillary tension γ(V) = γ₀ − ½CV²; the amplitude grows as the tension falls |
| the limiter (rpm within 1% of max) | fingering and satellites | the tension falls towards zero (the oxidation regime); points pinch off as drops of radius 1.89 × the neck (Rayleigh–Plateau), with volume conserved in one ledger |
| `acceleration_x`, `acceleration_y` (lateral and vertical G) | the drop's lean and slide | tan θ = a_lat ÷ (g + a_vert), reached through the U-tube swing (ζ 0.35) |
| `acceleration_z` (longitudinal G) | the signed G figure, and the film's drainage direction | figure in hundredths; drainage h ∼ √(z ÷ t) runs away from the deceleration |
| `gear` | the numeral, and the ring impulse on a change | all modes kicked once; each decays with its own τ |
| `speed_ms` | the tabular speed | display units, 0.6-unit hysteresis |
| `brake` | the brake column (rank 4) | level ∝ brake |
| `velocity_x`, `velocity_z` | body slip, the figure that turns amber above 8° | atan of the lateral over the forward velocity |

**Edge cases to design for:**
- Engine off or rpm 0: no drive; the drop relaxes to a round puddle (n = 0) and stays still.
- Bad car data: idle ≥ max, or idle 0. Clamp the ratio, keep n between 2 and 13, never divide by zero.
- Neutral and reverse: the void shows N or R. Reverse never drives a negative mode.
- Rev-hanging on the limiter: the satellites accumulate. With volume conserved the main drop shrinks a little, and the satellites rejoin it within 300 ms after the shift. The pool can never empty.
- Rapid shifts (under 100 ms apart): ring impulses add up but are clamped, so the numeral void always stays readable.
- Drift at −1 g lateral: the drop leans 44° and slides about half a radius, clamped at 0.6 R so the glass boss under the gear never uncovers (see "The gear void, made physically honest").
- Hostile telemetry (G5 in the dash gates): non-finite values are rejected by the decoder, and any zero still gets its own guard.
- Menus and pause: the dash hides within a frame. On return the drop starts from rest, not from a stale state.
- A car change: idle and max change, so the mapping is recomputed. The drop re-forms with one ring instead of snapping.

**Deliberate changes, liquid-metal version:**
- The drop is drawn stroboscopically (see above), not at its real 15–143 Hz.
- Mode changes are capped at about 0.25 s, against Lamb's 0.3–7 s, so the gauge stays instant. The real τ is kept for the upshift's ring-down at high n.
- ~~The cylinder count is folded into the drop's size.~~ Superseded by "The cylinder count arrives" below.

## The sheen and the ring-down, computed (research figure 02)

Figure `film_and_ringdown.png` in the project files. Worked here with the Airy sum for a single film on a metal: r = (r₀₁ + r₁₂e^{2iβ}) ÷ (1 + r₀₁r₁₂e^{2iβ}), β = 2π n₁ d cosθ₁ ÷ λ, s and p averaged, the substrate at the kit's mercury constant (n 1.485, k 4.546), CIE 1931 colour matching (Wyman, Sloan and Shirley's 2013 fit) under 6504 K light.

**What the sheen can and cannot be.**
- The native oxide on gallium alloys is 0.5–5 nm thick in air, about 3 nm at steady state (RSC Nanoscale Horizons 2024 review, "Interface of gallium-based liquid metals: oxide skin, wetting, and applications", section 2, [rsc.org](https://pubs.rsc.org/en/content/articlehtml/2024/nh/d4nh00067f); an HRSTEM image there shows 2.2 nm on EGaIn). That is far under the first interference order, so **a real galinstan drop shows no colour from its skin**. It reads as a bright grey mirror, a little less white than mercury.
- Colour needs a film tens to hundreds of nanometres thick: an oil slick on the metal, or a thick anodic oxide. The board's sheen is therefore an oil film, as the direction already says, and its thickness is what drains.
- Brightness minima (photopic Y) head-on, oil n 1.47: 76, 264, 455, 645 nm. Oxide n 1.9 (an assumed value for amorphous Ga₂O₃, not checked against a source here): 56, 202, 349, 495 nm. The metal's phase shift moves the first minimum off the quarter-wave value, which is why these are not evenly spaced from zero.
- Oil stays pastel: Y swings only 0.60–0.78. An oxide film swings 0.44–0.79 and is more saturated. So a pastel oil-slick sheen is the physics, not a styling choice, and any strong saturated band would be wrong.
- At 60° the same minima move to 100, 335, 569, 803 nm (oil). The bands stretch towards thicker film, so at the drop's rim a film shows the colour a thinner film shows head-on. The rim runs one colour lower in the sequence than the centre, which the shader gets for free from cosθ₁. The kit's `oil_on_mercury_film` table (x = thickness, y = cosθ) already holds exactly this.

**Motion notes (timings for the board's "motion + material notes" panel and for the code).**
- Upshift kick. Every mode gets one impulse and rings down with its own Lamb τ for R 6.08 mm: n 3 7.1 s, n 6 1.5 s, n 8 0.83 s, n 10 0.52 s, n 13 0.31 s. Low in the rev range a kick lingers as a slow wobble; near the limiter the drop snaps back almost at once. The amplitude is clamped so the gear void stays readable.
- Mode change while revving. Capped at about 0.25 s (the deliberate change above). The new star grows from the old one's crests, never a cross-fade.
- Limiter. On entry the tension ramps towards zero over about 80 ms, the points finger outward, and necks pinch off at the Rayleigh–Plateau ratio (drop radius 1.89 × neck). On exit the satellites coalesce back within 300 ms, with volume kept in one ledger.
- Lean and slide. The U-tube swing at ζ 0.35 overshoots once by about 30% and settles in about a second, which reads as weight.
- Film drainage. Mysels h ∼ √(z ÷ t): after a brake the thick film runs towards the deceleration side, so the colour bands slide forward and thin out over a few seconds. This is the one slow motion in the dash, and it is ambient: it carries no reading the driver needs.
- Idle. Stroboscopic sampling holds the n = 3 star still. Only the film's slow drainage moves, under the house rule for idle motion.

## The cylinder count arrives (decoder main 60c99c9)

The decoder now reads all 88 FH6 fields, including `num_cylinders` (matrix key `cylinders`). That removes the one fudge in the mapping, and it gives the drop the engine's character for free. Real-game check C still has to confirm the offset and units, so the code keeps a fallback.

**The model, now complete.** A four-stroke engine fires cyl ÷ 2 times per revolution, so the firing frequency is rpm × cyl ÷ 120 Hz, and the drop answers at half of it: f = rpm × cyl ÷ 240 Hz. The drop keeps one fixed, real size (R 6.08 mm, the galinstan puddle above), so with Rayleigh's 2D relation n(n² − 1) = 0.1067 f² (f in Hz). For a four-cylinder at 900 rpm that is 15 Hz and n = 3, the same as before.

**What each engine layout draws** (worked here, nearest mode):

| Engine | Idle → n | Limiter → n |
|---|---|---|
| I3, idle 900, limiter 6500 | 11.2 Hz → 2 (a rocking oval) | 81 Hz → 9 |
| I4, 900 / 8700 | 15.0 Hz → 3 | 145 Hz → 13 |
| flat-6, 950 / 9000 | 23.8 Hz → 4 | 225 Hz → 18 |
| V8 cross-plane, 750 / 7000 | 25.0 Hz → 4 | 233 Hz → 18 |
| V8 flat-plane, 900 / 8500 | 30.0 Hz → 5 | 283 Hz → 20 |
| V10, 1000 / 8700 | 41.7 Hz → 6 | 363 Hz → 24 |
| V12, 900 / 9000 | 45.0 Hz → 6 | 450 Hz → 28, capped at 24 |

A small three-cylinder idles as a slow oval and never gets past nine points. A V12 sits at six points at idle and blooms into a fine crown. The driver can tell the engine from the drop before the car moves, and every one of those shapes is the mode a real drop would pick.

**Design consequences.**
- Legibility cap: n ≤ 24. On a drop about 400 px across that leaves about 50 px per point, which still reads at 2 m. Only V12s above about 7700 rpm hit it. This is a deliberate change.
- Lamb ring-down at the new top: n 18 lasts 0.15 s, n 24 lasts 0.088 s. A high-revving big engine settles almost instantly after an upshift, while a small engine wobbles. That is real, and it fits the car.
- The gear void must stay readable at n 24: its radius stays under the inner radius of the crests (R × (1 − a)), the same rule as before.
- The tach's meniscus is unchanged. It shows the exact rpm whatever n is.

**Edge cases this adds.**
- `num_cylinders` 0: an electric car (no firing) or a missing value. Fall back to the old normalised ladder n(n² − 1) = 24 (rpm ÷ idle)², a "virtual four" at the car's own idle, so an EV still gets a living drop.
- Out-of-range values (over 16, or still unconfirmed before check C): clamp to 1–16. A one-cylinder engine is valid (f = rpm ÷ 240) and gives a calm drop.
- Rotary engines: what FH6 reports for them is unknown until check C. Whatever count it sends, the model holds, because a rotor fires once per rotor revolution.
- A car change mid-session: cyl, idle and max all change together, and the drop re-forms with one ring.

**Code-phase notes.** Add `cylinders` to the KineticLiquidMetal row of `docs/TELEMETRY_USAGE_MATRIX.md` in the same commit as the code that reads it, because the G2 gate fails on a listed input the dash does not read. Unit tests will cover: I4 at 900 → 3; V12 at 9000 → capped 24; cyl 0 → the fallback; cyl 40 → clamped; idle ≥ max → no panic.

## The limiter, frame by frame (research figure 03)

Figure `limiter_study.png` in the project files.

**Source.** Eaker, Hight, O'Regan, Dickey and Daniels, "Oxidation-mediated fingering in liquid metals", arXiv 1703.03011 ([ar5iv](https://ar5iv.labs.arxiv.org/html/1703.03011)). A drop of gallium alloy in electrolyte stays a smooth sessile drop for 0.2 V < E < 0.8 V (their scale, against Ag/AgCl with a 1.5 V offset). Above 0.8 V it spreads and "becomes unstable to undulations along its perimeter" (their Regime B), reaching about 20× its first area. The outline is fractal, D = 1.30 ± 0.05 for every drop volume, "smaller than the value observed in viscous fingering (D = 1.7)". After about 10 s of spreading it contracts again at higher potentials, and pieces that lose electrical contact "bead up into a sphere". The paper gives no finger wavelength and no retraction speed.

**What the dash takes from it.**
- The limiter is the oxidising regime: tension falls towards zero and the star turns into fingers. The finger outline is drawn with a measured target, D ≈ 1.3, not by eye.
- The study outline is r(θ) = R[1 + a cos 13θ + Σₖ k^−(H+½) cos(kθ + φₖ)] for k 14–159, with H 0.55 and fixed random phases (one seed per car, so it never flickers). It is floored softly above the gear void and rescaled so the area stays constant. Box counting on the drawn outline gives D 1.04 for the plain star, 1.15 at 40 ms, 1.25 at 80 ms and 1.24 at pinch-off. That is close to the measured 1.30 at this sampling, and well under viscous fingering's 1.7. So the shape reads as liquid metal, not as paint.
- Timeline (a deliberate compression of the real 10 s): 0 ms star at n 13 (or the car's n), 40 ms points deepen, 80 ms fingers and tip-splitting, 120 ms the 13 longest tips pinch off as satellites of radius 1.89 × the neck. Each tip that leaves shortens by the satellite's volume.
- The drop's area is held constant, against the real 20× spread, so it stays inside its zone and the gear void stays clear at every frame.
- On the shift the satellites coalesce back within 300 ms (they "bead up" while apart, so they are drawn as true circles), and the drop returns to its stroboscopic star.

**Cost note for the code phase.** 146 harmonics × 1024 angle samples is about 150k multiply-adds per frame, under the 0.3 ms CPU budget only if it runs during the limiter alone. The plan: bake r(θ) into a 1024 × 1 texture on the CPU, only while the limiter is active, with 48 harmonics (enough for D ≈ 1.25 at 4K, to be checked with the same box count in a unit test). The shader reads that texture for the outline.

## The gear void, made physically honest

The board punches the gear numeral through the drop as a void with a bright lip. Free liquid will not hold a hole like that, so this works out what keeps one open.

**What real liquid does with a hole.**
- Holes in a layer of liquid have a critical size. Taylor and Michael (1973), "On making holes in a sheet of fluid", J. Fluid Mech. 58 ([cambridge.org](https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/on-making-holes-in-a-sheet-of-fluid/EE136E61382830357E5A9694172166AB)), blew holes in water and mercury layers with air jets: "there exists a critical hole size above which larger holes grow and below which smaller holes heal" (as summarised by Bostwick, Dijksman and Shearer, "Wetting dynamics of a collapsing fluid hole", [arXiv 1512.07826](https://arxiv.org/pdf/1512.07826)). The size is of the order of the layer's depth. My estimate for galinstan on glass, at a 140° contact angle, is a depth of 2ℓ_c sin(θ ÷ 2) = 5.5 mm, close to the drop's own radius. A free hole in this drop would either heal or tear the drop into a ring.
- A ring of liquid is unstable too. Yao and Bowick, "The shrinking instability of toroidal liquid droplets in the Stokes flow regime" ([ar5iv 1011.3437](https://ar5iv.labs.arxiv.org/html/1011.3437)): "the torus shrinks to close its interior hole, eventually becoming a single ball", unless the Rayleigh instability gets there first and splits a thin ring into droplets.

**The honest fix: a glass boss.** The gear sits on a clear, flat-topped glass boss at the centre of the drop. Galinstan under its acid film does not wet glass (θ ≈ 140°, the mercury-on-glass figure already in the sources), so the metal dips down where it meets the boss wall, like mercury in a glass tube. The void is real: it is the boss's footprint, held open by a solid. Nothing about it needs a deliberate change.

**What the lip looks like, and why it is bright** (figure `boss_lip.png`, worked here and drawn to scale). The meniscus follows the Young–Laplace balance dψ/ds = (h − z) ÷ ℓ_c², so h − z = 2ℓ_c sin(ψ/2), where ψ is the surface's slope. Against a vertical wall the surface meets the glass at ψ = θ − 90° = 50°, 2ℓ_c sin 25° = 2.5 mm below the flat top.
- Seen from above, the slope runs from 0 on the flat top to 50° at the boss, so the lip reflects the studio from straight overhead (2ψ = 0°) down to just below the horizon (2ψ = 100°).
- A softbox 30° off vertical and 15° wide lands on the band where ψ is 11–19°. That band is 1.44 mm wide, 23% of the visible roll (ψ 5–50°, 6.2 mm). On a lip about 40 px wide on the 4K canvas that is a highlight line about 9 px wide, set back from the boss.
- The steepest part, right against the boss, mirrors the studio's horizon and floor, which is dark. Reading outwards from the gear, the lip is: the boss edge, a thin dark ring, the bright softbox line, then the mirror top. That order is the board's lip.
- Mercury's reflectance rises from 0.78 head-on towards 1 at grazing (the kit's conductor Fresnel), so the dark ring is a dark reflection, not a dull surface. It turns bright if the studio has light near the horizon.
- Seen through the boss, the glass top shows the OLED black and the gear numeral. The numeral is drawn on the boss itself, so it never moves with the drop. The drop's lean and slide move the metal around the boss, and the lip thins on one side and fattens on the other. That reads as weight, and the numeral stays still for reading.
- Limit: the drop's lean must never uncover the boss on one side (that would happen past about a 0.6 R slide). The slide is clamped there; at −1 g lateral the 44° lean slides it about 0.5 R, so it fits.

## Reference index for the Penpot board session

Look at these before designing, by topic:
- Star-shaped drops and their mode shapes: Dong et al., arXiv 1812.10630 (complete star modes and the half-frequency response); Ma and Burton, arXiv 1802.06136, Fig. 1 (star-shaped Leidenfrost drops seen from above).
- Liquid metal changing shape with voltage: Song, Daniels, Kiani, Rashidnadimi and Dickey, arXiv 2102.02383 (tension falling with oxidation); Micro and Nano Systems Letters 3:4 (2015), doi 10.1186/s40486-015-0017-z (electrocapillary shape change).
- The limiter's fingers: Eaker et al., arXiv 1703.03011 (fractal fingering, D 1.30).
- The beating heart (a drop pulsing between shapes): Wikipedia, "Mercury beating heart"; Indiana University's gallium beating heart demo.
- The edge and lip, and the puddle's height: Yim, Bouillant, Quéré and Gallaire, arXiv 2012.10408; MIT 18.357 lecture 11 (puddles and ℓ_c).
- Thin-film colour on the metal: figure 02 in the project files, and the kit's `oil_on_mercury_film` table.
- Figures from this research: `star_modes_study.png`, `film_and_ringdown.png`, `limiter_study.png`, `boss_lip.png` in the project files under kinetic_liquid_metal/research/.

## The shift strip as real beads (research figure 05)

Figure `beads.png` in the project files. Worked here: sessile galinstan beads on glass at θ 140°, from the axisymmetric Young–Laplace equation integrated from the apex (dφ/ds = 2/b + z/ℓ_c² − sin φ/x), with the volume taken from the profile.

**Shape against size** (equivalent radius → width × height, mm): 0.6 → 1.2 × 1.1; 1.2 → 2.6 × 2.1; 1.8 → 3.9 × 2.8; 2.4 → 5.2 × 3.4; 3.0 → 6.7 × 4.0; 3.6 → 8.4 × 4.4. A small bead is a near-sphere (h/w 0.86, the sphere value at 140° is 0.88). It slumps towards the puddle limit, 2ℓ_c sin(θ/2) = 5.5 mm, once it is larger than ℓ_c (2.9 mm). At 3.6 mm h/w is down to 0.53.

**What the strip takes from it.**
- The 11 beads light in equal steps of radius, not volume. Equal volume steps would leave the first beads looking alike, because beads under ℓ_c stay round. The shape carries the reading: an early lit bead is a small, bright sphere with a point highlight; near the shift point a bead has slumped and mirrors a broad band of the studio. An unlit bead stays as the smallest bead, dark, with no studio in it.
- At the shift point, neighbouring beads touch and coalesce. Inertial coalescence runs on τ = √(ρR³ ÷ σ): 3.5 ms at R 1 mm, 9.8 ms at 2 mm, 18 ms at 3 mm. Under one 60 Hz frame for the strip's beads, so the strip snaps into one chrome bar. That is the shift cue: an unmistakable change of shape, with no flash and no colour change, which fits the dash's no-flash rule.
- After the shift, the bar breaks back into beads by the Rayleigh–Plateau instability, fastest at λ = 9.02 a for a free cylinder of radius a. The bead pitch is set from that, so 11 beads come from a bar 99 a long. This is an approximation: a rivulet lying on a non-wetted surface is not a free cylinder, and its exact break-up wavelength differs somewhat. The pitch keeps the free-cylinder value as a design rule.
- Timings: the coalescence takes one frame; the break-up back into beads is drawn over about 150 ms, ending in the same 11 positions. Rapid shifts never stack: a new shift point while the bar is breaking simply re-merges it.

## Resumed 2026-11-29: what carries over to the oil-slick blob

The thread resumed after the pause of 28 November. The first build on the branch (`a3486a8`) and the Blender end caps (`855fb69`) belong to the retired mercury-thermometer direction. The oil-slick blob keeps this file's physics (hydrostatic tilt, U-tube swing, star modes from the engine's firing frequency, Lamb ring-down, Rayleigh–Plateau satellites, the glass boss, sessile beads, the film's colours) and `physics.rs` with its tests. The channel, ampoule, test tubes and end caps are dropped.

## Five-golden benchmark inspection (DESIGN_BAR §1)

Looked at the shipped goldens `LiquidGlass_02_mid_cruise`, `PorscheAnalog_02_mid_cruise`, `BoschDdu_03_redline_strobe`, `RetroCyber_02_mid_cruise` and `Gt7HoodPro_hood_04_drift_braking` on 2026-11-29, and the Drive `boards/` (the thermometer boards and the grey `blob_geometry` draft of 28 November).
- **LiquidGlass:** the optics carry the look: clear lenses with thin bright rims on black, the gear magnified under a dome, the rev rod lit under the glass. Taken: the gear on a clear glass boss, light only from reflection and lit data, no fills.
- **PorscheAnalog:** Blender hardware at full strength: every bezel reads as machined metal at 1:1. Taken: the dish rim and the boss collar must read as rendered objects, not outlines.
- **BoschDdu:** strict tabular figures and one shift row whose state is unmistakable. Taken: speed in tabular figures, one row of shift beads, with the limiter as the only strobe.
- **RetroCyber:** real period light sources (phosphor, filaments). Taken: the light in this dash comes from a real source too, the studio the metal mirrors and the interference of the oil film, never painted colour.
- **Gt7HoodPro:** a strip that stays dark until its alert threshold, and compact detached pieces. Taken: the beads stay dark until their own thresholds; every element floats on its own.
- **The grey blob draft:** a flat grey star with a separate straight chrome bar. It shows the layout idea (gear in the blob's heart), but it is flat-modern: no film colour, no mirror, and a tach that does not belong to the liquid. The new board replaces it.

## Kit & Prebuild Reuse Gate (KPR1–KPR5, before Penpot)

- `KPR1`: yes. `assets/clusters/kinetic_liquid_metal/prebuild/manifest.json` and `README.md` read; Drive `kinetic_liquid_metal/prebuild/computed/` holds the masters. Used: `liquid_metal_studio_env` (the octahedral environment the metal mirrors, `Environment::Map`), `oil_on_mercury_film` (the film's colour by thickness and cos θ, read on the CPU at load), `mercury_fresnel` (checked against the kit's `Conductor::mercury`, not drawn). Not used: `chrome_matcap`, `mercury_matcap` (the kit's optical metal mirrors the same studio with true normals, which a matcap on a star outline cannot), `liquid_metal_env_band` (for the shared `common::liquid` band shading, which this dash does not use), `chrome_fresnel` and `oil_on_chrome_film` (no chrome part: the tach thread is the same liquid metal).
- `KPR2`: yes. Kit mapping:
  - the blob, the tach thread, the satellites and the drips: one `Shape::Blob` (smooth union, at most `MAX_BLOB_PIECES` 64): a ring `Outline::Arc` round the boss, one tapered `Outline::Capsule` per star point, circles for satellites, an `Outline::Arc` for the thread;
  - the metal: `OpticalGlass::metal(Conductor::mercury())` with `Environment::Map` (fallback `Environment::Studio`), aimed by the G light with `OpticalGlass::aim`; the upshift ring-down as `StandingWaves`;
  - the oil film: a `Gradient` along the felt G, its stops from the film table, drawn with `BlendMode::Multiply` over the metal (`optics.md` §9 with a metal substrate, added there with its source);
  - the boss: `OpticalGlass::new(&Dispersion::from_abbe(1.4714, 66.0))` on a dome `Piece`;
  - the beads: small metal `Shape::Blob` pieces; a capsule bar when they coalesce at the shift point;
  - springs and hysteresis: `anim::Spring` (tokens `ribbon`, `fluidSlosh`), `Hysteresis` for speed, slip and G figures; `StrobeClock` through `common::shift::LimiterCue` for the bead strobe;
  - legibility: a `pool` dimming pad under the speed; the car's logo through `CarLogo` and `common::label::logo_zone`.
- `KPR3`: yes. Reused: `common::hero_gear::HeroGear` (gear swap), `common::speed::TabularSpeed`, `common::label::{logo_zone, micro_label}`, `common::shift::LimiterCue`, `common::VirtualLight`, `review.rs` states and sequence. Not used: `common::liquid` (its tilt law puts longitudinal g under the tilt, see above, and it draws a channel tach this dash no longer has), `housing.rs` (no housing: the real object is a free drop), `glass_plate`, `needle_dial`, `tach.rs` (the tach is the liquid thread itself).
- `KPR4`: planned (checked before the cloud jobs). Blender through the hero library (`Scene`, `Part::ring`, `Part::dome`, `mat::sapphire`/glass, the studio rig): a watch-glass dish rim and the boss collar. ComfyUI through `hero::sdxl`: one raw-material caustic plate for the black under the drop.
- `KPR5`: yes. Departures: the thin film on a metal substrate is added to `docs/specs/optics.md` §9 with its source before use. No new kit primitive is needed.

## The layout for the board (cockpit envelope 1440 × 560 from (1200, 1515), anchor (1920, 1835); local px, y down, origin at the anchor)

The catalog's starting numbers (a 900 × 620 blob, a 260° arc of R 470) do not fit the 560 px envelope, so the board scales the same idea to fit and keeps its order:
- Rank 1: gear on the glass boss at the drop's heart, (0, −24), boss R 84, numeral cap 120; 11 shift beads on a shallow arc above, y ≈ −296, pitch 60.
- Rank 2: tabular speed at the right, (+470, −20), cap 132, unit below.
- Rank 3: the tach, a thread of the same liquid metal in an etched 240° groove round the drop, centre (0, −24), R 232, width 16, open at the bottom; the thread's tip is the rpm; numerals 1–9 inside the groove at R 206; on the limiter its tip drips into the drop.
- Rank 4: the drop, base R 136 at (0, −24), star points from the engine (n 2–24), tips at most R 180; the oil film's bands across it. Left, (−470, −20): longitudinal and lateral G in hundredths, and the brake as a slim liquid column; right under the speed: slip.
- Rank 5: the dish rim (Blender), the groove's etched ticks, labels, the logo at lower left (−470, +170).
