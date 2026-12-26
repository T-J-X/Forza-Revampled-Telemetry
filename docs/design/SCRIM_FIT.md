# SCRIM_FIT: the OEM dash blocker

The scrim hides the game's own instrument binnacle in cockpit view `[3]`, so two sets of dials never compete. TJX, 2026-12-16: "see i ride in cockpit no steering wheel, i dont wanna see oem but our beatiful clusters": **no factory dial ever shows, on any car, fitted or not, parked or at speed.** What ships is Scrim v3, a forged-carbon blanking plate cut to the car, and three more covers in the same outline for the driver to pick in the OSD (§2b). The dome of Phase 8 (§2) is still a style too. This file is the design spec of all of them.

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

## 2b. The plate (Scrim v3, what ships)
A blanking plate, as a race car closes its dash with, fills the binnacle under the hood lip. TJX chose the carbon (2026-12-15: "dark faded forged carbon", "frosted darkest"); the six-lead panel and Lead · Design settled the rest on 2026-12-16: 100% opaque, filling the binnacle, with the lip's shadow on it. Code: `fh6_core::stencil`, `fh6_core::fit`, `fh6_kit::scrim`.

**Every car has one plate**

| The car | Its plate |
|---|---|
| has its own stencil (`OemGaugeShapes`, at most 8 shapes in 4K px, in the config or the car's profile) | those shapes, plus `OemGaugeMarginPx` (24) |
| calibrated from the OSD | the calibration finds what moves with the revs. From its tallest round dial, `Stencil::binnacle_fill` cuts one plate for the whole set: 1.65 dial heights to each side of the screen's middle (2.45 in a Porsche 911, which has five dials; `stencil::fill_half`), 0.10 below, under an arched lip. Where the dials stand in a dark recess that is much higher than they are, as in an Alpine A110, the calibration also measures how far it reaches up to the cowl (`gauge_learn::recess_over`): the lip goes up to there, and the plate covers the recess and the ring of trim round it |
| calibrated without a round dial, or never fitted | `Stencil::unfitted_board`: one large board with an arched lip over the binnacle of any car. It is sized to the five cars measured on game frames (`MEASURED_CARS`), from the GT-R's high, narrow one to the Skyline's low, wide one |

A plate that would end within 60 px of the screen's bottom edge runs off it with straight sides, so no strip of the cabin shows below or beside a corner.

**Five finishes, one outline.** The dash and the plate stay where they are when the finish changes, and every finish hides the same dials. "ClusterOwn" (the default) leaves the finish to the cluster, black glass for a screen and frosted carbon round a case (§2c, "Its own cover"). The driver can pick one finish for all clusters instead, in the OSD (Fit, Blocker style; `OemDashStyle` in the config).

| Finish | What it looks like |
|---|---|
| "CarbonFrosted", "CarbonGloss" | the lit carbon plate below |
| "CarbonShadow" | the frosted plate, with a soft shadow round it on the cabin: 10 px down, sigma 20, black at 0.62. It lifts the plate off the cabin without a dark halo (TJX, 2026-12-22: "Do one also with shadow that's tamw") |
| "BlackOled" | the outline in plain `#000000`, a screen that is off: no carbon, no edge light |
| "SoftShadow" | no plate, only black that is opaque over the outline and fades out within about 90 px of it (sigma 16), at the same distance all round, the arched lip included. It goes to the kit as one pool (`Pool::Arched`). Below 100% it ends at the outline of a car with a fit (§2c) |

"Dome" and "Off" are in the same row. Below 100% opacity the car's display is only dimmed: every finish is then the same plain black with a soft edge (§2c, "Over a dimmed display"). Off covers nothing.

**It stays on the dials**
- The plate is stored in 4K reference pixels of the screen and drawn in the cluster's local units (`ScrimFit::to_local`), so it stays on the binnacle in the game and follows the cluster in the OSD's live view. The wheel void's pool stays below its lower edge.
- `scrim::pinned` holds it on the factory binnacle when the clamp that keeps a cluster on the screen moves the cluster (a large scale, a low offset).
- `ScrimFit::at_speed` stretches it from where the dials sit parked to where the game's wider view at speed puts them (nothing changes up to 20 mph).
- Dial positions assume the wheel-less cockpit at the default seat. Real captures at TJX's own FOV and seat are still to come.

**The face.** `body.png` holds one repeat of the plate as Cycles rendered it under three positions of the key, one grey render in each colour channel (left -160°, rest -135°, right -110°). The kit mixes two neighbours and lights them (`Relight`), in one fill:
- **Swing:** lateral G over 1.5 g moves the key, on the tokens' `light` spring, the same swing as the dashes' own metal (Lead · Design, 2026-12-22). The flakes that face the key glint, and the glints travel.
- **Pool:** 30% of the light everywhere, the other 70% in one soft pool under the hood lip, upper left at rest, that moves with the key. A clear coat's haze of 0.003 sits in the pool, dithered.
- **Cap:** p95 at most 0.20, sparse glints at most 0.35 (linear), held by the bake (`asset-forge scrim-plate`): the pool never adds up to more than the bake's own light. A cabin darker than the reference (`OemCowlLuma`) takes the plate down with it, a brighter one never lifts it.
- **Thickness:** the plate is a board 4 mm thick, seen from above its top edge: 5 px of its top wall show over the face (`PLATE_WALL`), lit where the pool of light falls in and darker to both ends (0.03 linear at its brightest). Only the solid plate has it.
- **Edges:** a 4 px shadow gap, a 2.5 px machined edge lit from the top left (0.10 linear at its brightest, three times the top wall, so the two read as the corner of a board; its light swings with the face's), the hood lip's shadow (72 px, 0.55 at the lip), and four Dzus fasteners, one in each corner of the plate and all at the same depth, each in its contact shadow. A fastener keeps at least 5 px of carbon to the plate's edge and to what the dash stands on; where there is less, both of that row are hidden under the dash.
- **Without the files** the plate is a flat dark face of the same outline, never the dome.

**The wheel void.** With the wheel deleted, a soft black ellipse of 1800 × 720 (`VoidPoolPct` 82) stands behind the cluster, below the plate; behind a dash with a housing of its own it is at most half as strong.

**Next, each in its own change:** the compact layouts for the dashes and cars §2c leaves outside; a car that fits itself on its first drive.

## 2c. The dash in the binnacle
In the cockpit of a car with a fit, a dash is set into the opening instead of floating over it (the six-lead panel's placement A, 2026-12-16; Lead · Design, 2026-12-22). Where its figures would be too small to read there, and in a car with no fit, it keeps its own size and place, and the plate grows round it. Nothing a dash lights ever stands on bare carbon. Code: `fh6_core::binnacle`, `fh6_kit::scrim::draw_seat`, `fh6_clusters::binnacle` (one row per dash; `place` decides).

**Size and place** (`DashFace::set_into`)
- As large as the opening's width allows, never above its own size, with at least 20 px of carbon to each side, level in the plate and on the screen's centre line.
- Never smaller than its live figures can be read: the row's `least_scale` is the smallest size at which the glance gate (`accessibility.blurGate`) still gives the gear 7:1 and every live figure 4.5:1, measured on the review renders with a 16 px margin round the figure.
- Where the opening is too small for that, the dash's **compact layout** goes in, if it has one (`Row::or_compact`): a second drawing with fewer, larger figures in a box of 1200 × 540 local units round the anchor. `Layout::compact` tells the dash to draw it.
- A dash taller than the plate makes the plate reach down to hold it (`ScrimFit::holding`), with the dash's lowest mark still in the safe zone. It never grows up, where the cowl is.
- No wheel-void pool then: nothing of the dash stands outside the carbon.
- The driver's scale, height and anchor still apply on top.

**A dash that does not go in** (neither layout reads, or the car has no fit)
- It keeps its own size and place, on the same stand as in the opening.
- The plate grows round it (`ScrimFit::holding`): 24 px of plate past the dash's glass or case on every side, room for a fastener in each corner, over the car's dials as before. The lip keeps its height above the screen's bottom unless the dash comes within 30 px of it. So a plate's corners never look out from under a larger dash.
- Only at 100% opacity with a plate finish.
- WindshieldHud, a raised head-up dash, floats over the plate and never stands on it.

**Over a dimmed display** (any finish below 100%, and the dome; TJX, 2026-12-22: "sometimes we just dim the original display or dash cluster in place of mine it might need oiled background / housing with some bevel like carbon or other material or it might flow nice without", where "oiled" is read as OLED)
- The dash keeps its own size and place, and its ground stays under it at full strength, at every opacity: its glass, the glass round its dials, or its own case. A dash that flows well with nothing behind it says so in its row (`Row::bare_when_dimmed`); on the plate it stands on its glass all the same.
- The cover is plain black with a soft edge (the "SoftShadow" pool). In a car with a fit it ends at the plate's outline, so that no smudge lies on a light cowl (Lead · Design, 2026-12-22): sigma 5, half gone 10 px inside the outline and never closer than 14 px to a dial (a small Plate margin), gone 8 px past the outline. Its corners have a radius of at least 120 px, as a binnacle's hood is arched (on the Subaru's cowl the outline's own corners stood out like ears; Lead · Design, 2026-12-23), and its foot goes 72 px further down, over the lower frame of the car's display (the Alpine's light rim). In a car with no fit it keeps the wide soft end. No carbon and no fasteners, whatever the finish. The dome stays the dome. The shadow behind the cluster (`VoidPoolPct`) is then as strong as under a whole plate.
- No numeral or hand of the car can be read beside a dash that is narrower than the car's display. So any strength from 1 to 99% is black (`fh6_core::binnacle::dimmed`, 99.9% at the least), and the setting changes nothing one can see there. The stencil knows the binnacle, not each dial in it, so the whole cover gets that black. On the five measured cars the best lit digit keeps at most 1.34:1 through the glance blur at 70% black, 1.06:1 at 90% (the Subaru's sunlit dial can still be read up close) and 1.03:1 at 95%, where its numerals still stood at 5 of 255 levels between a Porsche's bezels. That is how Windows blends for an SDR screen; in HDR mode, which TJX's LG runs in, it blends in linear light, and 95% black leaves 63 of 255 of white (change panel, 2026-12-23).
- Under a head-up dash the opacity stays the driver's own: nothing stands in front of the display there.

**Its own cover** (`Row::cover`, `own_cover`), drawn while Blocker style is "ClusterOwn". The finish follows the object (Lead · Design, 2026-12-15 to 12-22; TJX, 2026-12-16: "each scrim and dash fit is custom for each dash we make"):

| Cover | Dashes | Why |
|---|---|---|
| "BlackOled": one pane of black glass over the whole binnacle, with no frame, carbon or fasteners | AMG MBUX Superscreen and Supersport (with their slab on too), Tesla ADAS, Vision Spatial Glass, Liquid Glass, GT7 Cockpit Pro, Koenigsegg Gyro, and a dash without a row yet | a screen, or glass that floats: no edge or lighter rectangle shows where the dash ends |
| "BlackOled" | Valkyrie LMP1 | its wheel face is carbon itself, and two carbons side by side fight each other |
| "CarbonFrosted": the bolted plate | Bosch DDU, Bugatti Tourbillon, Retro Cyber, Porsche Analog | a case, or dials in their own bezels, set into the plate |

- Windshield HUD brings "BlackOled" too: its glass floats in front of the cover, and carbon's flakes would shine through it behind the small print.
- It counts at any strength, so nothing changes from black to carbon at 99%.
- The row's help line names what the cluster on screen brings ("This cluster's own: Black OLED").

**What it stands on** (`Stand`), on a carbon finish. The black finishes need nothing: the dash's light stands on `#000000` as on its own glass.
- **A pane of black glass** (off pixels) for a dash without a case: 12 px past its outermost mark, corners of 48 px at its own size (at least 26 on the screen).
- **A pane that follows its dials** for Porsche Analog, and for the Bugatti Tourbillon with its outside frame off: 12 px outside each tube or rim. Round instruments on a tablet look wrong.
- **Its own case** for Bosch DDU, the Bugatti Tourbillon, Valkyrie LMP1 and Retro Cyber (and an AMG MBUX dash with its slab on): a dark gap of 2 px round the outline and a soft shadow below it, on the carbon.
- The pane's ground chamfer is 3 px wide, bright at the top left (0.19 linear) and dark at the bottom right (0.006), with a glint of at most 0.33 on the short stretch that faces the key. It swings with the plate's light.

**Who goes in where.** Scales on the five measured cars, from the plate the calibration gives them (computed, 2026-12-22; the test `who_goes_in_where_is_what_the_spec_says` holds the table). It goes by the rev counter, which in the Subaru and the Skyline is the smaller of the two large dials. A dash marked `-` needs its compact layout there; until it has one, it stands at its own size and the plate grows round it. A `c` marks the scale of a compact layout.

| Dash | Least scale | Alpine | Subaru | Skyline | 992 | GT-R |
|---|---|---|---|---|---|---|
| AMG MBUX Superscreen | 0.76 | 0.92 | 0.89 | 0.83 | 0.83 | - (0.44) |
| AMG MBUX Supersport | 0.78 | 0.80 | - (0.77) | 0.84 | - (0.71) | - (0.38) |
| Bosch DDU | 0.60 | 0.97 | 0.99 | 0.81 | 1.00 | 0.70 |
| Bugatti Tourbillon | 1.00 | 1.00 | 1.00 | - (0.84) | 1.00 | - (0.56) |
| CarPlay Island | 0.72, compact 0.43 | 0.79 | 0.77 | 0.78 | - (0.71), compact 0.87 | - (0.38), compact 0.47 |
| GT7 Cockpit Pro | 0.98 | - (0.87) | - (0.84) | - (0.87) | - (0.78) | - (0.41) |
| Koenigsegg Gyro | 0.82, compact 0.42 | 0.94 | 0.90 | 0.84 c | 0.84 | 0.45 c |
| Liquid Glass | 1.00 | - (0.82) | - (0.79) | - (0.74) | - (0.73) | - (0.39) |
| Porsche Analog | 1.00 | - (0.79) | - (0.76) | - (0.87) | - (0.71) | - (0.38) |
| Retro Cyber | 1.00 | - (0.81) | - (0.78) | - (0.81) | - (0.72) | - (0.39) |
| Tesla ADAS | 0.88 | - (0.80) | - (0.82) | - (0.66) | - (0.85) | - (0.45) |
| Valkyrie LMP1 | 0.42 | 0.83 | 0.80 | 0.83 | 0.74 | - (0.40) |
| Vision Spatial Glass | 0.42 | 0.81 | 0.78 | 0.78 | 0.72 | - (0.39) |

**A new dash** adds its row to `fh6_clusters::binnacle::row` once it has goldens: its bounds, its least scale and its stand, and those of its compact layout once that is drawn. `pane` brings black glass and `cased` carbon; another cover goes in `Row::cover`. Its tests hold the row against the goldens. A dash without a row keeps its own placement, on a pane as large as the view's whole envelope.

## 3. Layering
1. The game frame.
2. **Scrim** (the plate or the dome), alpha × `OemDashOpaquePct`. The soft shadow and the wheel void go to the kit as pools, under everything drawn, so glass refracts them too.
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
- No factory needle or digit visible at 100%, in day and night scenes: through the plate, beside it, or inside a glass dash; in every finish; fitted, calibrated and unfitted; parked and at speed.
- The dome has no visible edge, and neither its feather nor the plate's pool of light bands at 4K (dither on).
- The plate's face holds its cap (p95 at most 0.20, glints at most 0.35), with the key at rest and swung to either side.
- A dash set into the binnacle passes the glance gate at the size it has there, with at least 12 px of black glass past every mark.
- No dash has a lit mark on bare carbon, in any car, set in or not.
- The scrim never overlaps the side mirrors, the A-pillar vents or the centre screen at default scale.
- Hidden within 1 frame with the cluster (menus, pause, stale telemetry, Forza not focused).
- Hood view shows no scrim.
