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
