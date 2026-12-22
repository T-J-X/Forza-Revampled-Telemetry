# SCRIM_FIT: the OEM dash blocker

The scrim hides the game's own instrument binnacle in cockpit view `[3]`, so two sets of dials never compete. TJX, 2026-12-16: "see i ride in cockpit no steering wheel, i dont wanna see oem but our beatiful clusters": **no factory dial ever shows, on any car, fitted or not, parked or at speed.** What ships is Scrim v3, a forged-carbon blanking plate cut to the car (§2b). The dome of Phase 8 (§2) is still a style in the config. This file is the design spec of both.

![Annotated fit over the stock cockpit](scrim/scrim-fit-annotated.png)

| Board | What it shows |
|---|---|
| [`scrim/scrim-fit-annotated.png`](scrim/scrim-fit-annotated.png) | Measured geometry over `assets/reference/cockpit_with_wheel.jpg`, scrim at 55% so the factory binnacle stays visible under it |
| [`scrim/scrim-fit-stock-cockpit.png`](scrim/scrim-fit-stock-cockpit.png) | The final look: scrim at 100% and the Liquid Glass hero (mid cruise) at the default anchor |
| [`scrim/scrim-fit-low-seat.png`](scrim/scrim-fit-low-seat.png) | The same scrim and cluster over `target_wide_cockpit_fov.jpg` (low seat, wide FOV) with a −170 px user height offset |

Sources: `docs/design/boards/scrim/*.html` (pure SVG over the reference photo; render command in [BOARDS.md](BOARDS.md)). The reference photos are 1024×576, upscaled ×3.75 to 4K, so measurements are good to about ±8 px.

## 1. What the reference shows (4K coordinates)
Measured on `cockpit_with_wheel.jpg` with a 50 px grid:

| Feature | x | y |
|---|---|---|
| Binnacle cowl, top of the hood | apex 1920 | 1335 |
| Cowl outer sides | 1590 … 2250 | 1420 … 1450 at the shoulders |
| Factory dial cavity | 1690 … 2160 | 1440 … 1655 |
| Factory tach centre / radius | 1925 | 1540, r ≈ 95 |
| Wheel top rim and spokes (stalks at the sides) | 1590 … 2260 (stalks 1430–1600 and 2190–2370) | 1640 … 1760 |
| Wheel hub / column gap (already near-black) | 1700 … 2150 | 1700 … 2100 |
| Cluster anchor (cockpit) | 1920 | 1835 |
| Cluster envelope (scale 1.0) | 1200 … 2640 | 1515 … 2075 |

So the factory gauges sit **above** our cluster (around y 1335–1655) and our cluster sits over the wheel hub and column gap. The scrim must cover both: the factory binnacle above, and a black field behind the cluster.

## 2. The dome
The first scrim, `OemDashStyle` "Dome". A **superellipse** (squircle-dome), not a rectangle, centred on the steering-column line.

| Parameter | Value (4K px, scale 1.0) | Notes |
|---|---|---|
| Centre | anchor + (0, −75) → (1920, 1760) | follows the cluster anchor and scale; stays put when the user height offset moves the cluster (Phase 8: the factory binnacle does not move) |
| Semi-axes a × b | 640 × 470 | top at y 1290 (45 px above the cowl), sides at x 1280 … 2560 |
| Exponent n | 2.6 | between an ellipse (2) and a squircle (4): a domed hood, flat enough at the sides to cover the envelope |
| Core alpha | 255 × `OemDashOpaquePct` | pure `#000000` |
| Coverage | 82% of the cluster envelope lies inside the core | the brief asks for about 80% |
| Feather | 96 px at the top, 120 px at the sides, 140 px at the bottom corners | smoothstep falloff from the core alpha to 0, dithered with blue noise (Phase 6 tile) so the C1 shows no banding |
| Bottom | runs off the bottom of the screen (b reaches y 2230) | there is no bottom edge to see |

Shape test at the envelope: at y 1515 the core half-width is 592 px; at y 1760 it is 640; at y 2075 it is 541. The envelope corners (±720) fall in the feather, which is what keeps the scrim from reading as a box.

**Why a dome:** a real binnacle is a hood. The dome's top edge replaces the cowl lip with a clean arc that reads as part of the car, and its sides fall away before they reach the A-pillar vent (x ≈ 1300–1460) and the centre screen (x ≈ 2540+).

## 2b. The carbon plate (Scrim v3, what ships)
`OemDashStyle` "CarbonFrosted" (the default) or "CarbonGloss". A blanking plate, as a race car closes its dash with, fills the binnacle under the hood lip. TJX chose it (2026-12-15: "dark faded forged carbon", "frosted darkest"); the six-lead panel and Lead · Design settled the rest on 2026-12-16: 100% opaque, filling the binnacle, with the lip's shadow on it. Code: `fh6_core::stencil`, `fh6_core::fit`, `fh6_kit::scrim`.

**What covers the dials**

| The car | What it gets |
|---|---|
| has its own stencil (`OemGaugeShapes`, at most 8 shapes in 4K px, in the config or the car's profile) | the carbon plate over those shapes, plus `OemGaugeMarginPx` (24) |
| calibrated from the OSD | the calibration finds what moves with the revs. From its tallest round dial, `Stencil::binnacle_fill` cuts one plate for the whole set, as wide as the measured binnacles need: 1.65 dial heights to each side of the screen's middle, 0.10 below, under an arched lip |
| calibrated without a round dial, or never fitted | `UNFITTED_COVER`: three soft-edged black rectangles over the whole binnacle, no carbon. They are sized to the five cars measured on game frames (`MEASURED_CARS`), from the GT-R's high, narrow one to the Skyline's low, wide one |

**It stays on the dials**
- `scrim::pinned` holds it on the factory binnacle when the clamp that keeps a cluster on the screen moves the cluster (a large scale, a low offset).
- `ScrimFit::at_speed` stretches it from where the dials sit parked to where the game's wider view at speed puts them (nothing changes up to 20 mph).
- Dial positions assume the wheel-less cockpit at the default seat. Real captures at TJX's own FOV and seat are still to come.

**The face.** `body.png` holds one repeat of the plate as Cycles rendered it under three positions of the key, one grey render in each colour channel (left -160°, rest -135°, right -110°). The kit mixes two neighbours and lights them (`Relight`), in one fill:
- **Swing:** lateral G over 1.5 g moves the key, on the tokens' `light` spring, the same swing as the dashes' own metal (Lead · Design, 2026-12-22). The flakes that face the key glint, and the glints travel.
- **Pool:** 30% of the light everywhere, the other 70% in one soft pool under the hood lip, upper left at rest, that moves with the key. A clear coat's haze of 0.003 sits in the pool, dithered.
- **Cap:** p95 at most 0.20, sparse glints at most 0.35 (linear), held by the bake (`asset-forge scrim-plate`): the pool never adds up to more than the bake's own light. A cabin darker than the reference (`OemCowlLuma`) takes the plate down with it, a brighter one never lifts it.
- **Edges:** a 4 px shadow gap, a 2.5 px machined edge lit from the top left, the hood lip's shadow (72 px, 0.55 at the lip), and four Dzus fasteners, each in its contact shadow.
- **Without the files** the plate is a flat dark face of the same outline, never the dome.

**The wheel void.** With the wheel deleted, a soft black ellipse of 1800 × 720 (`VoidPoolPct` 82) stands behind the cluster, below the plate; behind a dash with a housing of its own it is at most half as strong.

**Next, each in its own change:** the compact layouts for the dashes and cars §2c leaves outside; a car that fits itself on its first drive.

## 2c. The dash in the binnacle
In the cockpit of a car with a fit, a dash is set into the opening instead of floating over it (the six-lead panel's placement A, 2026-12-16; Lead · Design, 2026-12-22). Where its figures would be too small to read there, and in a car with no fit, it keeps its own size and place on black glass of its own. Nothing a dash lights ever stands on bare carbon. Code: `fh6_core::binnacle`, `fh6_kit::scrim::draw_seat`, `fh6_clusters::binnacle` (one row per dash; `place` decides).

**Size and place** (`DashFace::set_into`)
- As large as the opening's width allows, never above its own size, with at least 20 px of carbon to each side, level in the plate and on the screen's centre line.
- Never smaller than its live figures can be read: the row's `least_scale` is the smallest size at which the glance gate (`accessibility.blurGate`) still gives the gear 7:1 and every live figure 4.5:1, measured on the review renders with a 16 px margin round the figure.
- Where the opening is too small for that, the dash's **compact layout** goes in, if it has one (`Row::or_compact`): a second drawing with fewer, larger figures in a box of 1200 × 540 local units round the anchor. `Layout::compact` tells the dash to draw it.
- A dash taller than the plate makes the plate reach down to hold it (`ScrimFit::holding`), with the dash's lowest mark still in the safe zone. It never grows up, where the cowl is.
- No wheel-void pool then: nothing of the dash stands outside the carbon.
- The driver's scale, height and anchor still apply on top.

**A dash that does not go in** (neither layout reads, or the car has no fit)
- It keeps its own size and place, on the same stand as in the carbon, with more room: its pane reaches 28 px past the outermost mark (one that follows dials keeps its 12).
- Black instead of carbon (`ScrimFit::behind`): over the car's dials, opaque to the edge of its plate and soft over 8 px beyond, and behind everything the dash lights. A car with no fit has its whole binnacle in black, as in §2b.
- Why not the carbon: figures are hard to read on it, and a plate's corners looking out from under a larger dash look like a mistake.
- Only at 100% opacity with a carbon finish. Through a thinner plate or the dome the driver wants to see the car's own dials, so the dash stands on nothing there, as before.

**What it stands on** (`Stand`)
- **A pane of black glass** (off pixels) for a dash without a case: 12 px past its outermost mark, corners of 48 px at its own size (at least 26 on the screen).
- **A pane that follows its dials** for Porsche Analog: 12 px outside each of the five tubes. Round instruments on a tablet look wrong.
- **Its own case** for Bosch DDU, Valkyrie LMP1 and Retro Cyber (and an AMG MBUX dash with its slab on): a dark gap of 2 px round the outline and a soft shadow below it, on the carbon.
- The pane's ground chamfer is 3 px wide, bright at the top left (0.19 linear) and dark at the bottom right (0.006), with a glint of at most 0.33 on the short stretch that faces the key. It swings with the plate's light.

**Who goes in where.** Scales on the three measured cars with a roomy binnacle, from their calibrated plates (computed, 2026-12-22). A dash marked `-` needs its compact layout there; until it has one, it stands on black glass at its own size. The Porsche 992's and the GT-R's openings are 766 and 608 px wide: 992 takes Bosch DDU at 0.89, Valkyrie LMP1 at 0.52 and Vision Spatial Glass at 0.50, the GT-R only Bosch DDU at 0.70.

| Dash | Least scale | Alpine | Subaru | Skyline |
|---|---|---|---|---|
| AMG MBUX Superscreen | 0.76 | - (0.74) | 0.94 | 0.85 |
| AMG MBUX Supersport | 0.78 | - (0.75) | 0.81 | 0.86 |
| Bosch DDU | 0.60 | 0.72 | 1.00 | 0.82 |
| GT7 Cockpit Pro | 0.98 | - (0.78) | - (0.89) | - (0.89) |
| Liquid Glass | 1.00 | - (0.66) | - (0.84) | - (0.75) |
| Porsche Analog | 1.00 | - (0.76) | - (0.81) | - (0.89) |
| Retro Cyber | 1.00 | - (0.72) | - (0.82) | - (0.82) |
| Tesla ADAS | 0.88 | - (0.59) | - (0.84) | - (0.68) |
| Valkyrie LMP1 | 0.42 | 0.74 | 0.84 | 0.84 |
| Vision Spatial Glass | 0.42 | 0.70 | 0.83 | 0.80 |

**A new dash** adds its row to `fh6_clusters::binnacle::row` once it has goldens: its bounds, its least scale and its stand, and those of its compact layout once that is drawn. Its tests hold the row against the goldens. A dash without a row keeps its own placement, with black behind the view's whole envelope.

## 3. Layering
1. The game frame.
2. **Scrim** (the plate, the cover or the dome), alpha × `OemDashOpaquePct`. The cover and the wheel void go to the kit as pools, under everything drawn, so glass refracts them too.
3. **Binnacle ambient wash** (optional, the kit's wash, `fh6_kit::scrim::Wash`): a 1–2 px arc along the dome's top edge in the cluster's `primary` at alpha 12–35, brighter at night, like light spilling from the cluster onto the cowl lip. Never a fill.
4. What the dash stands on (§2c): its pane of black glass, or the gap and the shadow round its own case.
5. The cluster (its glass at alpha 28–64 sits over the scrim's black, so glass reads as glass, not as a grey box).
6. The OSD, when open.

## 4. How the cluster sits in it
- The cluster's **optical centre** (the gear) lands at the dome's lower-centre third: anchor (1920, 1835) is 75 px below the dome centre. The rank-1 strip (shift lights) falls in the upper core, well clear of the feather.
- **Safe margins:** keep 40 px between any lit cluster element and the feather's inner edge, so bloom never spills over the feather onto the dash.
- **Wider clusters** (Race Dash, Liquid Glass capsule at 1280 px) use the dome's widest band (y 1700–1850); their ends may sit in the feather, which is intended: the dome fades under the bezel.
- **Hood view `[4]`:** the scrim is forced to 0% (`layout.hood.scrimPct`). The Modern Digital hood cluster carries its own legibility halo (a soft radial dark of alpha ≤ 0.55, never a box).
- **User controls:** scale (0.70–1.40) scales the dome with the cluster; the cluster height offset (±240 px) moves only the cluster, and the dome stays on the binnacle (Phase 8 decision after the fit critique). The configurator's "scrim fit" adds a per-car dome offset (dx, dy), scale (sx, sy) and `OemDashOpaquePct`, saved per car ordinal (Phase 8 decides the storage; the car profile is the natural home).

## 5. Low seat and wide FOV
In the low-seat target view (`target_wide_cockpit_fov.jpg`, `Param.y = −0.045`, `DefaultOffsetFromSteeringWheelY = −0.035`), the factory binnacle drops to about y 1330–1500 and is seen through the upper opening of the wheel. The default dome still covers it; the composite uses a −170 px height offset so the cluster sits in the upper wheel opening. Phase 8 should:
1. capture the real camera at the patched seat height and FOV for 3 reference cars (a sports car, a supercar, an SUV),
2. measure the factory binnacle box in each, and
3. store a per-car or per-class dome offset and scale, defaulting to the values above.

## 6. Acceptance checks
- No factory needle or digit visible at 100%, in day and night scenes: through the plate or the cover, beside it, or inside a glass dash; fitted, calibrated and unfitted; parked and at speed.
- The dome has no visible edge, and neither its feather nor the plate's pool of light bands at 4K (dither on).
- The plate's face holds its cap (p95 at most 0.20, glints at most 0.35), with the key at rest and swung to either side.
- A dash set into the binnacle passes the glance gate at the size it has there, with at least 12 px of black glass past every mark.
- No dash has a lit mark on bare carbon, in any car, set in or not.
- The scrim never overlaps the side mirrors, the A-pillar vents or the centre screen at default scale.
- Hidden within 1 frame with the cluster (menus, pause, stale telemetry, Forza not focused).
- Hood view shows no scrim.
