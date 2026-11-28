# HANDOVER: Dash · AmgMbuxSuperscreen (catalog row 4, build #8)

This handover is written as the dash is built. The sections after the direction check fill in at the closing review.

## History

- First build (v1): a black display unit with a bezel and the gear in the disc, made before its Penpot board. TJS, 2026-11-28 07:07: "i feel this doesnt lock it in properly id can be outside of a slab btw it needs to be what mbux is but better this applies to all mbux"; 07:08: "never ever dont we always make in penpot first then code ?".
- Board v2 (no slab) and its Blender plates: TJS, 07:41: "It looks nothing like how it should".
- Board v3: measured from `w214_sport_full.jpg` and `w214_sport_tunnel.jpg`, imported into Penpot (page "07 · AmgMbuxSuperscreen", boards "v3 · <state>", 07:55), then the v3 plates and code (881a126). TJS, 08:17-08:19: "Okay so its still not 100% the same is it", "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter", "So many ideas you had when researching why am I doing this".
- Board v4 (this build): the sky tunnel. The W214's signature parts stay (crescents, side scales, G-Force, Engine data, selector stack); the middle is TJS's idea plus the thread's own: a dusk sky with clouds inside the tunnel that drifts with the distance driven and leans with lateral G, twelve rings that light from the far end towards the driver as the rev counter (the nearest three red, strobing on the limiter), lane dashes, a sunset sky near the shift and a red wash under braking. The six shift segments, the disc and the rpm line on the crescents are gone. Penpot boards "v4 · <state>" (08:40), cloud plates d22a3f5 (SDXL sky, ring ribs, road), code 711db53. TJS on the first v4 render, 08:55: "It's so close to perfect".
- Board v5 (planned, research done; code waits for the 4K library): TJS, 09:07: "The animated clouds should match the ingame weather so also rain would be cool as fuck or that I can turn on" and "And have the logo on the road"; 09:16: "Just don't lose the clouds they look sick and will animate nice" (the mesh-as-limiter idea of 09:16 was withdrawn: "Actually no the portal is fine for that"). Boards "v5 · <state>" are on Drive (five SVGs incl. `05_rain_cruise`), not yet in Penpot. Plan and physics: RESEARCH.md "Round v5".

## Direction check

### Frozen expectations, round v5 (written 2026-11-28 12:12 UTC, before any v5 render exists)

No v5 render has been made. The v5 board SVGs exist, and the v4 renders were seen. Rows 1, 2, 4, 5, 6, 8 and 10 carry over from round v4 unchanged. Row 3 is restated for the strobe that moved to the horizon line in v4's fixes. Nothing below is edited after this point.

Rank order: (1) the engaged gear, and the ring rev counter's red zone with the horizon strobe on the limiter, (2) the speed, (3) the lit rings below the red zone and the rpm figure, (4) the torque and power scales, G-Force and boost, (5) the sky and its clouds, the rain, the crescents, the road, the road logo and labels.

| # | Feature | Reference | Tolerance |
|---|---|---|---|
| 3 | The rings light back to front with rpm | board v5 | lit count within one ring of round(12 · rpm/limiter) in each state; the nearest three red and steady; on the limiter only the 4 px horizon line strobes, 3 frames on and 3 off |
| 11 | The clouds stay in every weather | TJS 09:16 | the sky plate visible above the horizon in all five states; in `05_rain_cruise` dimmed by a third at most, clouds still read without zoom |
| 12 | Rain streaks fan from the physical source | RESEARCH "Rain from real physics" | in `05_rain_cruise` (96 mph) the fan's source within ±15 px of 47 px above the horizon (312 × 6.5 / 42.9 m/s); every streak inside the tunnel circle; no streak brighter than the speed digits |
| 13 | The wet road mirrors the sky | RESEARCH Fresnel table | in rain the mirrored clouds visible just under the horizon, and the mirror's brightness falling by at least 4x from 5 px to 120 px below the horizon; none in the four dry states |
| 14 | Beads on the near ribs | board v5 | in rain only, below the horizon, none over the rpm or speed digits |
| 15 | The logo on the road | board v5, RESEARCH "Road logo perspective" | centred at y 150 ±6, squash 0.30 to 0.38, the car's own logo (never an AMG or Mercedes mark); `static` p95 under 20%; glossier (higher peak) in rain than dry |
| 16 | No bottom-left logo box | board v5 | nothing drawn in the old logo zone |
| 17 | Housing off by default | `housing::shown` | default config: `stretch` shows no slab edge; with `Housing: {"AmgMbuxSuperscreen": true}` the slab draws, and nothing else moves |
| 18 | The weather setting | RESEARCH "What follows for Auto" | Clear shows no rain at any wetness; Rain shows it at zero wetness; Auto follows wetness with hysteresis (unit tests, not renders) |
| 19 | Rain never flashes | WCAG 2.3.1 | `flash` over a rain sequence lists no flashing area from streaks or beads (motion, not flashing) |

Key frames: as round v4. A rain review sequence is new and needs a review state, so it's a shared change to `review.rs` scenarios: ask the coordinator. Without it, rows 12, 13, 14 and 19 are answered from a dash-local test render and marked as such. TJX's rejection patterns (a) to (f) as below, plus (g): losing or flattening the clouds.

### Frozen expectations, round v4 (written 2026-11-28 08:57 UTC)

Honest note first: the first v4 render (`render_v4_first_states.png`, 08:50) was opened before this list was written, to find a bloom spill through the road (fixed: the rings now draw outside the bloom layer with their own halo). So V1 is answered no for this round too. Nothing below is edited after this point.

Rank order: (1) the engaged gear and the ring rev counter's red zone and limiter strobe, (2) the speed, (3) the lit rings below the red zone and the rpm figure, (4) the torque and power scales, G-Force and boost, (5) the sky, the crescents, the road, labels and the logo.

| # | Feature | Reference | Tolerance |
|---|---|---|---|
| 1 | Three zones with no housing (kept from v3) | `w214_sport_full.jpg` | no rectangle or panel edge in `stretch`; widgets within ±40 px of the tunnel centre's height |
| 2 | Two red crescents, mirrored, pointed tips | same | mirrored within 2 px; hue 350° to 5°; at least half light at idle, full at the limiter |
| 3 | The rings light back to front with rpm | board v4 | lit count within one ring of round(12 · rpm/limiter) in each state; the nearest three red; on the limiter the two nearest strobe 3 on / 3 off and the third holds |
| 4 | The sky through the tunnel, above the horizon only | board v4 | no sky pixel below the horizon line on the road; the clouds read without zoom; the top of the window darker than the horizon |
| 5 | The horizon leans with lateral G | board v4 | 0° within 0.5° in `01_idle`; in `04_drift_braking` the lean is under 8° and its sign matches the G dot's side |
| 6 | The road with lane dashes and edge lines | board v4 | dashes in perspective, none over the rpm digits; the road covers the rings' light |
| 7 | Sunset near the shift, red wash under braking | board v4 | warm veil visible in `03`, none in `01`/`02`; red horizon and road wash in `04` only |
| 8 | Side scales, G-Force, Engine data, selector stack (kept from v3) | `w214_sport_full.jpg` | as the v3 rows 5, 7 and 8 |
| 9 | Speed above a thin line, rpm on the road | board v4 | `glance` yes for speed (4.5:1) in all four states over the cockpit composite |
| 10 | Soft stage, corners off | same | `stretch` smooth fall, corners off, 0 px outside the envelope + 40 |

Key frames: the limiter at frame 29 or 30, the strobe 30 to 41, the gear change at 42. TJX's rejection patterns (a) to (e) as in the v3 list below, plus (f) "not 100% the same": every replaced part must read as a deliberate idea, never a near-miss copy.


### Frozen expectations (written 2026-11-28 08:20 UTC, before the v3 renders were opened; they replace the v1 list of 07:10)

Correction to the heading above: this list was written at about 08:10 UTC, after one container preview of `02_mid_cruise` (1x container plates, opened at 08:07 to check that the plates load) had been looked at. So V1 is answered no for this round. Nothing below was edited after that.

Rank order (fh6-hmi-design-rules 3): (1) the engaged gear bottom right and the shift strip on the limiter, (2) the speed above the speed line, (3) the rpm line up the crescents and the rpm figure on the road, (4) the torque and power scales, the G-Force and boost widgets, (5) the crescents' red body, the tunnel, labels, units, the gear stack's neighbours and the logo.

Feature inventory of the real display, with the tolerance the render must meet:

| # | Feature | Reference | Tolerance |
|---|---|---|---|
| 1 | Three zones: G-Force left, tunnel middle, Engine data right, no housing | `w214_sport_full.jpg` | widgets centred within ±40 px of the tunnel centre's height; no rectangle or panel edge anywhere (stretch) |
| 2 | Two wide red crescents "( )", flat in the middle, pointed tips, always lit | same | mirrored within 2 px; width at 9 o'clock 0.24 to 0.30 of the outer radius; red at every rpm, idle included |
| 3 | A shallow tunnel: thin grey ring lines, the light at the end brightest at the horizon, two red arcs beside it | `w214_sport_tunnel.jpg` | 4 to 6 ring lines, each thin (under 4 px); the light's brightest row at the horizon; a red arc each side rising from the horizon |
| 4 | The road from the horizon to the bottom, edges fading towards the viewer, the rpm and "rpm" on it | same | a trapezoid wider at the bottom; edge lines brightest at the horizon; the rpm inside it |
| 5 | Dark scale bands with a silver rim on the outer edge, ticks inward from the rim, numerals on the band | `w214_sport_full.jpg` | both bands present, rim visibly brighter than the band, numerals between band edge and ticks with no overlap |
| 6 | Light slanted speed above a thin line, unit under it | same | centred within 4 px, light weight, slanted, a thin line under it running towards the crescents |
| 7 | The selector stack bottom right | same (R N D stack) | the engaged gear large with the neighbours in a column beside it and a red `M` |
| 8 | G-Force: red rings, crosshair, dot over a dark lens; Engine data: round gauge with ticks and a centred value | same | two inner rings and a rim, a crosshair, one dot; gauge round with a scale; mixed-case titles above |
| 9 | One saturated red on black; white live values, grey labels | same | crescent front hue 350° to 5°, saturation above 85%; corners off |
| 10 | A soft dark stage behind the display, no hard edge | same (the screen's black glow) | stretch shows a smooth fall with no edge or banding steps |

Key frames of the sequence: the limiter is reached at frame 29 or 30, the strobe runs 30 to 41, the gear changes at 42.

TJX's rejection patterns to check against named crops: (a) it looks nothing like the real car's display; (b) faint textures on vector shapes, or materials that show only at 2x zoom; (c) one slab with blobs stuck on, or a backing panel the real display does not have; (d) flat modern widgets instead of the "2027 future" bar; (e) murky, tinted or frosted glass (only the G-Force lens is glass here: dark smoked glass, like the real lens).


## Real-game check C, this dash's list (written 28 Nov 11:45)

At the PC with FH6 running, with UDP logging on (the packet logger, not the overlay alone):

1. **Puddle flags in rain.** Drive 5 minutes on tarmac in rain, if FH6 has rain (unconfirmed; see RESEARCH "FH6's real weather"). Log `wheel_in_puddle_*` and count separate hits per minute. Auto expects one every 5 to 20 s. If it's rarer, lower the hit threshold or leave Auto off by default.
2. **Ford test, dry day.** Cross one ford slowly and one fast, then splash through 2 to 3 puddles a minute apart. Wetness must stay under 0.35, so no rain shows.
3. **Snow.** Drive the Alpine region and a winter off-road route. Does snow set the puddle flag? If it does, Auto would show rain in snow, which needs a rule.
4. **Byte offsets.** On a capture, confirm the puddle flags at 132 to 147 read 0 or 1 (not garbage), and that the field list adds up (the official page sums to 323 of 324 bytes).
5. **Slip angle sign.** In a left-hand drift, confirm `velocity_x` sign so the rain source slides to the side the car is travelling, not the opposite.
6. **Speed units.** `speed_ms` is m/s (the sky drift and rain timing assume it). Check against the in-game speedo at a steady 60 mph (26.8 m/s).
7. **Tyre temperatures.** Only if the warm-up idea goes ahead: log `TireTemp*` units (°F or °C) cold and after 3 hard laps.
8. **Packets stop.** Pause, rewind and enter a menu while raining. Wetness must freeze, not decay or jump.
9. **Look.** At 20, 60 and 120 mph in rain (or with the setting on Rain), confirm the streak fan, the beads, the wet road mirror and the logo sheen read from the seat, and that nothing flickers.
