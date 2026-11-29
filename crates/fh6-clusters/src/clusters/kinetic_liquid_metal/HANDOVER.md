# HANDOVER: Dash · KineticLiquidMetal (catalog row 27, build #7)

Draft: filled in as the thread works. Sections still to come are listed at the end.

The thread resumed on 2026-11-29 after the pause of 28 November. The direction moved on 28 November (08:52) from the mercury-in-glass thermometer to the oil-slick chrome blob, so the thermometer's first build, its end caps and its frozen expectations (written 06:55 UTC on 28 November) are retired: the code was rewritten from the new Penpot boards, and this direction check is the blob's.

## Direction check

### Frozen expectations (written 2026-11-29 08:50 UTC, before any render of the blob build was opened)

Rank order (fh6-hmi-design-rules 3): (1) the gear on the glass boss and the eleven shift beads, (2) the speed digits at the right, (3) the tach thread in its track and its tip, (4) the drop of liquid metal with its oil film, the G figures, slip and the brake column, (5) the track plate, the collar, the etched ticks and numerals, the labels and the logo.

Feature inventory of the benchmark (the real objects in `RESEARCH.md`), each with the tolerance the render must meet:

| # | Feature | Reference | Tolerance |
|---|---|---|---|
| 1 | A star-shaped drop whose point count is the mode the engine drives | Dong et al. (star modes), Ma and Burton (star-shaped Leidenfrost drops) | the review car has no cylinder count, so the virtual-four ladder applies: 3 points at `01_idle` (900 rpm), 9 at `02_mid_cruise` (5200), 13 at `03_redline_strobe` (8680), 11 at `04_drift_braking` (7100), counted on the outline |
| 2 | Liquid metal is a mirror of measured strength, not grey paint | conductor Fresnel, mercury R₀ 0.78 → 1 at grazing | the drop shows light and dark bands of a studio, a bright softbox reflection and dark reflections, never a flat fill; its edge is brighter than its centre on the lit side |
| 3 | An oil film on the metal shows interference colour, pastel by physics | Airy sum on mercury (optics.md §9): R 0.60–0.79 per channel | `probe` on the drop finds hues that vary across it (bands), with low saturation; no saturated rainbow; colour only on the drop and thread |
| 4 | The film drains down the felt gravity (Jeffreys) | h = √(μ s ÷ (ρ g t)) | in `04_drift_braking` the bands run across the drop sideways (felt gravity leans 44°); in `02_mid_cruise` they run mostly top to bottom |
| 5 | The drop leans with the hydrostatic tilt | tan θ = a_lat ÷ (g + a_vert) | `04_drift_braking` (−0.96 g): the drop bulges toward one side visibly; `02_mid_cruise` (0.18 g): nearly symmetric |
| 6 | The metal stays round the glass boss (non-wetting, 140°) | Young–Laplace lip | metal touches the collar on every side in every state; no black gap between drop and collar |
| 7 | The limiter: tension falls, points finger and pinch off satellites | Eaker et al. fingering, Rayleigh–Plateau | `03_redline_strobe` (held from the start): longer, split points and round satellites beyond the crests; drips between the thread's tip and the drop |
| 8 | The tach is a thread of the same metal in a track | the lab instrument's reading at the thread's end | the thread starts at 150° and ends at the rpm's angle within 1°: `02_mid_cruise` at 150 + 240 × 5200 ÷ 8700 = 293.4°; tip rounded |
| 9 | Etched graduations, longer every 1000 rpm, numerals inboard | lab instrument; OIML R 7 | a tick every 500 rpm, numerals 1 to 8 at r 192, upright; from the shift point on, numerals and a hairline in the shift colour |
| 10 | Sessile beads, dark until their thresholds, coalescing at the shift point | sessile Young–Laplace; inertial coalescence | `01_idle`, `02_mid_cruise`: all dark (small, dark); `04_drift_braking`: some lit outside-in; `03_redline_strobe`: one bar in the shift colour |
| 11 | The machined track and collar read as hardware | Blender plate | a blasted dark track with lit bevel edges and a collar with a bright chamfer, visible in the full frame without zoom, under 0.20 luminance |

Key frames of the sequence: the limiter is reached at frame 29 or 30, the strobe runs 30 to 41, the gear changes at 42.

Blur levels: the tool's defaults (glance 960x540 at sigma 1.5, squint at its default), the same at the closing review.

TJX's rejection patterns to check against named crops: (a) it looks nothing like the benchmark (liquid metal, star drops); (b) faint textures on vector shapes, or materials that show only at 2x zoom; (c) one slab with blobs stuck on, or a backing panel; (d) flat modern widgets instead of the "2027 future" bar, or "boring" (TJX's word on the thermometer board, 28 November 08:13); (e) murky or tinted glass on the boss.

### Builds before the direction check

The first build's render was opened after the expectations above were frozen. Two fix rounds followed before the direction check proper, each on measurements, not on a reviewer's answer:

| Build | Seen (1:1 crops, `probe`, preview-export timings) | Changed |
|---|---|---|
| v1 (7e07702) | The drop reads as a toothed cog: deep, regular, hard-edged points; flat top | domed puddle, rounder points, wider smooth union (26 px) for the drop; thread split into its own blob (a8c3ad1) |
| v2 (a8c3ad1) | Points read as soft scallops (hollows filled by the union); in `04_drift_braking` the drop is round (every crest clamped at TIP_MAX, so the lean vanished); radial creases (each piece had its own cross-section); oil film: highlight C 0.009, because the drained film is 0–100 nm; GPU 0.78 ms in `03_redline_strobe`, sequence p99 2.0 ms (budget 0.5 ms) | one shared cross-section (40 px over a 56 px edge) for every piece; valley 118 px, points a third of their pitch wide, idle depth 0.10; the whole drop scaled under TIP_MAX so the lean survives; the film stops draining at 2.25 s (300 nm at the far side, first-order colour; test `a_drained_film_still_shows_first_order_colour_across_the_drop`); the film pass is one disc instead of the blob again |

### Cold look (v3, `02_mid_cruise_cockpit.png`, its mirror `review/dc3_02_cockpit_mirror.png` and the luminance view `review/dc3_cvd/`; written before the notes, spec, board or references were reopened)

1. Below the windscreen, in the black steering-column gap, a cluster about two fifths of the screen wide sits on true black with no frame or panel.
2. The eye goes first to a large white "4" in the middle inside a thin grey ring, then to "118" on the right, then to the dark chrome star round the 4.
3. The star has nine rounded points of dark mirror metal: white highlights on the upper-left points, thin pale-blue edge lines low on the right, a faint pink on the left point.
4. Round it, a grey 240° track with numerals 1 to 8 inboard and ticks; a bright silver thread runs in the track from about 7 o'clock to just past the 5; a short orange mark sits at the track's end beyond 8.
5. Above, eleven small dark grey dots in a gently sagging row.
6. Left: LAT G 0.18 and LONG G +0.08 in white under grey labels, a thin empty vertical bar labelled BRK, a small white PORSCHE wordmark.
7. Right: 118 in large white, MPH in grey under it, SLIP 1° below.
8. Hues: only the orange mark, the pale-blue rim lines and the faint pink; everything else is white, grey and black.
9. The star and the thread look like lit objects (shading and highlights); the digits, labels, dots and the track look flat at this scale.
10. In the luminance view the 4 and 118 stay brightest; the star's highlights come next, beside the 4.

**Premortem.** Likeliest rejection: the middle reads as a chrome knob or cog rather than a liquid, and around it is a plain row of numbers, so TJX's word for the thermometer, "boring", applies again. Against each recorded pattern, on named crops:
- (a) nothing like the benchmark: the star drop is the benchmark's shape, but its points read as a machined knob in the 1:1 crop `review/v3_drops_1to1.png` (02): radial ridges on each point. A finding for the cold reviewer.
- (b) materials only at 2x: the blasted track and collar read as a flat grey arc at full frame (`02_mid_cruise_cockpit.png`); the grain shows only on the crop. A finding.
- (c) one slab with blobs: no slab or backing panel (`review/dc3_02_cockpit_mirror.png`). Not this pattern.
- (d) flat modern widgets: the G figures, slip and speed are plain text on black (`02_mid_cruise_crop.png`); the signature is in the middle only. A risk.
- (e) murky glass: the boss over the gear is clear with a thin ring (`review/v3_drops_1to1.png`). Not this pattern.

## Review panel (direction check, v3 at 4d98cf3)

Six seats started at once on v3; the checker runs once after all six answer. Images the seats made are in `mockups/KineticLiquidMetal/review/panel_dc/`.

### 1. Design director (`hmi-design-director`, Council 3C)

Answers. Closing lines: 22 no (gear cap 120 under speed cap 132; the gear muddies in the 02 squint; at the limiter the drop covers numerals 2 and 7); 26 yes; 27 no (track reads flat grey even at 3x, grain unseen, boss is a black disc with a stroked ring, beads and BRK are vector gradients); 28 no (boss ring p95 0.597 and lip arc p95 0.670 static, over 0.2; ring-down not visible at 1:1; board's fingering and satellites missing); 29 no (literal `Color::WHITE` at mod.rs 822, 946, 1027, 1049, 1095); 31 no (Penpot IDs in README, not in the handover); 42 no; 43 no. V10 no; V15 NOT ASSESSED (no reference packet); V16 no (03 limiter figure poorer than the board; same in both orders); V17 no; V18 no (boss ring a painted outline; boss highlight static 02→04; bead-bar highlight a 3 px hairline with a kink); V19 no (boss is not `OpticalGlass`). AHP1 no (no Drive `references/`); AHP2 NOT ASSESSED; AHP3 yes (3, 9, 13 points; thread end about 294.5° against 293.4°, inside 1° after the rounded tip, not >97% sure); AHP4 no; AHP5 no (MSDF notches in Exo 2 "4" and "9", gear and speed); AHP6, AHP7 NOT ASSESSED (not MBUX, not Retro); AHP8 yes; AHP9 yes; AHP10 no (the before's gear led the speed; now it does not); AHP11 NOT ASSESSED (square emblem needs a GPU render); AHP12 no (radial seams; gear morph over the boss ring at frames 42, 44; bar highlight kink). OOP1 yes; OOP2 yes; OOP3 no; OOP4 no; OOP11 yes. TV1 no; TV2 no (closest: procedural-only "straight factory"; the boss repeats the "disc with thin rims"); TV3 yes; TV4 yes; TV5 yes; TV6 no (modern-flat round the figure; the figure reads as a chrome cog or bottle cap).

Other findings (with its smallest fix): (1) the oil film cannot be seen: chroma 0.002–0.003 on the drop, colour only in the 0–8/255 stretch, because a multiply over a mostly dark mirror tints the dark reflections; apply the film to the lit reflection, or take a higher-index film with a source. (2) The drop reads as a machined crown: a straight radial seam per point; shade from one polar outline r(θ) (the 1024×1 outline RESEARCH plans). (3) Limiter fingering and satellites missing; draw the D ≈ 1.3 outline and the satellites RESEARCH specifies. (4) The drop covers numerals 2 and 7: clamp tips to TIP_MAX − SLIDE_MAX or move the numerals out. (5) Gear smaller than speed; family spec gear 200 / speed 104; make the gear lead or log the departure. (6) The boss has no glass; use `OpticalGlass` or drop the static ring and lip arc. (7) Bead bar a flat vector capsule; draw it as lit metal. (8) Track sprite flat grey; re-render with lit chamfers and a contact line. (9) Exo 2 MSDF notches (shared kit; reported). (10) Family `primary` roles missing (fresnel kicker, slipstream), not logged as a departure. (11) BRK column reads as a progress bar; fill it with the mirror metal. (12) No `docs/handover-shots/cluster-kinetic_liquid_metal-*.png` yet.

### 4. Technical artist (`tech-artist-lead`)

`dash_gates` on v3: 10 passed, 0 failed (142 s). Images prefixed `ta_`.

Answers. Closing lines: 27 no (track an even `#343434` band, no bevel or grain at 3x; the Blender collar is painted over by the black core of radius COLLAR_R + 2 at mod.rs 956-959); 30 yes (order held; the grain is the retired thermometer's cached SDXL grain, reused on purpose); 32 no (grain invisible, collar hidden); 33 no (Drive masters do not match `ASSETS.md`: grain master and neutral grain missing, data/AO under other names, track path differs; retired thermometer masters unlabelled); 41 no (KPR4 plan never updated; no 1:1 vetting note for the SDXL grain); 43 no. V17 no; V18 no (G1, G7, G16/M2 radial creases and wedge facets, M4/L1 plate key frozen while the metal's swings, M5 no bevel highlight, N2 dotted thread edges and a 1 px stair-stepped blue line, E1 unlit bead has no key highlight; S4 yes, M1 yes). KPR1 yes; KPR4 yes; KPR5 yes; KPR6 yes; KPR7 no; KPR8 no (the "bead-blasted aluminium" grain is a field of glass pebbles with baked light); KPR9 no; AHP12 no; OOP3 no (painted lip arc, aliased cool edge line, bar of three flat strokes, plate key static); OOP4 no; OOP7 yes; OOP11 yes. TV1 no; TV2 no (closest: procedural-only "straight factory" and faint textures on vector shapes); TV3 yes; TV4 yes (film barely there); TV5 yes; TV6 no (reads as a pleated black-chrome rotary knob).

Other findings (smallest fix): (1) collar painted over: core radius BOSS_R. (2) Track made with `mat::leather`, not metal: use `mat::anodised` or a blasted metallic with the grain on roughness and bump, re-render. (3) Plate has no G-swing variants: `swing: true` and crossfade by the light's azimuth. (4) SDXL grain is the wrong material: procedural blasted bump, or regenerate without "glass bead" and vet at 1:1. (5) Drive masters and ledger out of step; move retired files to `retired_thermometer/`. (6) Ledger does not name the models that ran. (7) Radial creases survive v2's shared cross-section; cause under 97% sure (per-piece height or normal vs the blended field). (8) Painted lip arc reads as a flat grey band: remove it or make it a dark contact line. (9) Key light possibly counted twice (env strip plus `metal.light`); one render with `metal.light` zero settles it. (10) The film reads only the head-on row of the table, as a screen-space gradient: sample by the normal (kit support; report). (11) Specular aliasing on the thread: filter the env lookup or a roughness floor. (12) Shift bar of three flat strokes: a metal blob or a smooth gradient. (13) Frozen expectation 11 fails and premortem (e) wrongly says the boss is clear: correct the handover. (14) No handover shots yet.

### 2. HMI/UX (`hmi-ux-lead`)

Answers. Closing lines: 22 no (speed cap 132 over gear cap 120; at sigma 3 on 03 the gear falls to 6.4:1 while speed holds 7.8:1; the drop covers numerals 2-8 at the redline); 23 yes (gear 12.3-16.9:1, speed 12.1-13.1:1, lit strip 5.9-6.2:1); 24 yes; 43 no; 44 no. V4 NOT ASSESSED (cold reviewer's answer not yet in the handover); V5 NOT ASSESSED (shift-light answers not recorded); V6 no (labels 2.0:1 at luminance 0.080; thread tip 2.3:1 in 01 and 2.1:1 in 04; slip caution 4.4:1 in 04); V7 yes; V8 yes; V9 no (LONG G digits flagged on the limiter: a decay +0.48 → +0.07, but the map marks digits); V10 no; V11 no (boss rim p95 0.597, lip arc p95 0.670; logo p95 0.71); V12 no (badges: white 26-36% against at most 15%, base hue 0% against at least 80%; slip caution is hue only). OOP5 no; OOP6 NOT ASSESSED (cockpit only); OOP10 yes. DGM1 no; DGM2 no; DGM3 NOT ASSESSED; DGM8 no (slip caution by hue alone); DGM14 no (about 90% sure: no snap on the race_on edge, so after the OSD's dyno frames the first real gear counts as a change: entry slide and a ring kick; a unit test settles it). TV1 no; TV2 yes (closest: the first Liquid Glass render; no pills, boxes or slab); TV3 yes; TV4 yes; TV5 yes (a 13-point star round the gear comes near ChronoMultiverse's crown silhouette; a thumbnail check settles it); TV6 no (flanks are text on black).

Other findings (smallest fix): (1) Exo 2 "4" crack in gear and speed (shared kit; reported). (2) The drop covers the scale numerals at the redline; the `TIP_MAX` test ignores the union margin (≈ k/4) and finger depth: clamp under 178 or move the numerals outboard. (3) The thread's shift stretch is filled while the blend is still Multiply, so it shows as a dull brown square-cut patch: set Normal before it, with `Cap::Round`. (4) No lit tach head; tip 2.1:1 in 04: a bright meniscus highlight at the tip. (5) Labels too dim: raise to about 0.18 (4.6:1), under the static cap. (6) Speed larger than gear. (7) The flanks reach the scrim's feather; the right sits beside the lit infotainment screen (background p95 0.21): pull SPEED_RIGHT and BRAKE_X in about 60 px. (8) 30 Hz highlight shimmer on the drop during the limiter hold; source not verified: drive every drop input from held values. (9) Strobe strip 51 px against 42: halo 28-30 px or no sag on the coalesced bar. (10) Logo bright and static: draw it through `static_ink`. (11) "+0.00" at idle: no sign on zero. (12) Hiding: nothing found. (13) Free roam: nothing found.
