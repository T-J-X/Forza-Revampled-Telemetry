# HANDOVER: Dash · AmgMbuxSuperscreen (catalog row 4)

Thread "Build AmgMbuxSuperscreen dash" (build #8, Supercar, target `recreation`, Modern Digital 2027 family, cockpit view only), branch `claude/project-thread-aig4a0`, PR #17. The closing review below ran on head 78c2196 (the merge of `origin/main` 977d478 at 11a960e, then the clippy fixes and the speed weight). TJX's last word on the design: "Go to merge" (after design round 11). The six-lead review panel runs after this write-up and is recorded under `## Review panel`; the goldens are written after the panel ("Goldens").

Penpot: master file "FH6 WheelDash v2 — Design System", page `07 · AmgMbuxSuperscreen`. The build follows board v6: `v6 · 01_idle` `05a6efaa-c835-805e-8009-04d738c9b393`, `v6 · 02_mid_cruise` `…04d73baf48af`, `v6 · 03_redline_strobe` `…04d742c03b4a`, `v6 · 04_drift_braking` `…04d74fe853f5`, `v6 · 05_rain_cruise` `…04d75a11373a` (every id starts `05a6efaa-c835-805e-8009-`; each board holds the 4K light prototype of its state, Drive `amg_mbux_superscreen\board_v6\`). Boards v1 to v5 stay on the page, marked superseded (`README.md`).

Findings and yes/no answers only; no scores anywhere in this file.

## Exit criteria
| Criterion (CLUSTER_PROMPT.md) | Met? | Evidence |
|---|---|---|
| Introduction posted, thread not archived | yes | the thread's `DASH AmgMbuxSuperscreen` introduction (28 Nov); the thread stays open |
| `RESEARCH.md` with sources, five-golden notes and the `KPR1`–`KPR5` inventory | no | sources yes (`RESEARCH.md`, every point linked); no five-golden benchmark notes and no reuse inventory (`AHP1`, `KPR1`–`KPR3` under "Review findings"); the departures list and match table still describe v3 (closing line 25) |
| Penpot page with 4 states per view, IDs in README and here | yes | page `07 · AmgMbuxSuperscreen`, board v6 ids above and in `README.md` (five boards: the four review states and rain) |
| A bespoke ComfyUI and a bespoke Blender asset used, `ASSETS.md` rows; before/after pair; masters on Drive | no | `sky.png` (ComfyUI) and `assembly_0.png` (Blender) are used and have rows; the rows carry no master file name, and the v6 Blender masters are not on the Drive ("Assets and masters", closing lines 32 and 33) |
| Module complete, no TODOs, goldens pass | open | module complete (no `todo!`, no stub); the goldens are written and checked on WSL lavapipe by the thread after the panel ("Goldens") |
| 4K renders, 60-frame sequence, product page | yes | `preview-export --cluster AmgMbuxSuperscreen` at the merged head: five states, cockpit composites, crops, `sequence/` (60 frames), `index.html` (in `E:\fh6-scratch\amg-assets\mockups\AmgMbuxSuperscreen\`) |
| Live bench report and GPU time < 0.5 ms | yes | "Live bench"; GPU sequence p99 0.434 ms ("Closing review") |
| Direction check posted and self-reviewed to a go | no, reported | rounds v3 to v5 froze their expectations here, but no direction-check decision with its DC answers was recorded; the v6 design rounds 5 to 11 with the design director and TJX's choices stand in for it ("Direction check", closing line 35) |
| Every closing-review line yes, or reported | no | the nos are listed under "Closing review" with the fix or the reason |
| Visual review V1 to V26 | yes (answered) | "Visual review"; V4, V5, V13 no (one run, reported); V6, V10, V12, V16, V18, V23, V25 no |
| The three quality-bar audits in the handover | yes (answered) | "Review findings" |
| Six-lead review panel before the merge | open | runs next; recorded under `## Review panel` |
| Merged by this thread, MERGED posted | open | after the panel (AGENTS.md rule 16) |
| Draft PR since the first push | yes | PR #17 |

## What was built
The W214 E-Class driver display in its Sporty style, "MBUX 1:1, but better" (TJX, 29 Nov), floating on OLED black with no housing (`housing::default_for` is `Some(false)`; the slab is the driver's option):
- `mod.rs`: the `Cluster` (update, draw, `animating`), the zone table in its header, the readouts (held by `Hysteresis`), the limiter strobe on its own clock, the upshift ring, the road and its painted logo, the scales and widgets.
- `geom.rs`: the zone table as data (`Geom::COCKPIT`), the crescent lunes, the ring perspective, the sky window that leans about the horizon.
- `hardware.rs`: every plate with its procedural fallback.
- `weather.rs`: the Auto wetness from the puddle flags (separate puddles, decay, hysteresis, freeze while packets stop) and the wet-road Fresnel ramp (water n 1.333, `docs/specs/optics.md` [S23]).
- `rain.rs`: the 3D rain field in the car's frame (140 hashed drops, three-frame streaks from the physical rain source).
- `tests.rs` plus the tests in `rain.rs` and `weather.rs`: envelope, collisions, sky window, lunes, weather setting, palette, scale growth, units, the static cap; rain source, parked rain, streak bounds, hostile input, determinism, beads; ford, steady rain, freeze, hysteresis, overrides, the Fresnel ramp.
- Assets: `assets/clusters/amg_mbux_superscreen/` (twelve files, "Assets and masters"), recipe `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs` with `amg_mbux_superscreen/plates.rs`.
- Shared: the `amgMbux` family palette in `data/design_tokens.json` (with its decision-log row), the opt-in `05_rain_cruise` review state ("Shared places touched").

## Telemetry
Matrix row (`docs/TELEMETRY_USAGE_MATRIX.md`): `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `power`, `boost`; `dash_gates` G2/G3 pass on the merged head. Read through `fh6_kit::Signals`: rpm, the limiter, `rpm_rate` (the ring spring's feed-forward), the tokens' shift fraction, gear, speed (and the distance driven from `speed_ms`), throttle, brake, lateral and longitudinal G, the user's speed and power units. Raw: `power_watts`, `boost_psi`; torque is derived exactly, τ = P · 60 / (2π · rpm), with rpm held at least at `idle_rpm`. Read only while rain is on (Auto or the `Weather` setting): `velocity_x` and `velocity_z` (the rain's source), and the four `wheel_in_puddle_*` flags with `timestamp_ms` (Auto wetness). The puddle flags are not covered by the golden packets (all 20 hold 0) and are unverified against the real game ("Real-game check C"); Clear, the default, never reads them into the picture. Finding: the matrix row leaves out `idle_rpm`, `velocity` and `puddle`, because no `dash_gates` scenario turns rain on ("Fixes" in the thread's list).

## History

- First build (v1): a black display unit with a bezel and the gear in the disc, made before its Penpot board. TJS, 2026-11-28 07:07: "i feel this doesnt lock it in properly id can be outside of a slab btw it needs to be what mbux is but better this applies to all mbux"; 07:08: "never ever dont we always make in penpot first then code ?".
- Board v2 (no slab) and its Blender plates: TJS, 07:41: "It looks nothing like how it should".
- Board v3: measured from `w214_sport_full.jpg` and `w214_sport_tunnel.jpg`, imported into Penpot (page "07 · AmgMbuxSuperscreen", boards "v3 · <state>", 07:55), then the v3 plates and code (881a126). TJS, 08:17-08:19: "Okay so its still not 100% the same is it", "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter", "So many ideas you had when researching why am I doing this".
- Board v4: the sky tunnel. The W214's signature parts stay (crescents, side scales, G-Force, Engine data, selector stack); the middle is TJS's idea plus the thread's own: a dusk sky with clouds inside the tunnel that drifts with the distance driven and leans with lateral G, twelve rings that light from the far end towards the driver as the rev counter (the nearest three red, strobing on the limiter), lane dashes, a sunset sky near the shift and a red wash under braking. The six shift segments, the disc and the rpm line on the crescents are gone. Penpot boards "v4 · <state>" (08:40), cloud plates d22a3f5 (SDXL sky, ring ribs, road), code 711db53. TJS on the first v4 render, 08:55: "It's so close to perfect".
- Board v5 (planned, research done; code waits for the 4K library): TJS, 09:07: "The animated clouds should match the ingame weather so also rain would be cool as fuck or that I can turn on" and "And have the logo on the road"; 09:16: "Just don't lose the clouds they look sick and will animate nice" (the mesh-as-limiter idea of 09:16 was withdrawn: "Actually no the portal is fine for that"). Boards "v5 · <state>" are on Drive (five SVGs incl. `05_rain_cruise`), not yet in Penpot. Plan and physics: RESEARCH.md "Round v5".
- Board v6 (29 Nov, this build): TJX on the v4/v5 render and boards: "this looks like the temu version", "the tunnel could be the rev limiter like the road starting to glow etc and justvery clean beating mbux", "just looks so shit mbus 1 to 1 but beter man", "just olock in in penpot". The v6 light prototype (Penpot boards "v6 · <state>"), the light plates computed in asset-forge (16439ff), the Blender tunnel hardware re-rendered on the cloud lane (2f5be78, e00eb87), then design rounds 5 to 11 ("Direction check").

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

### The v6 design rounds (29 and 30 Nov), in place of a recorded direction-check decision
Rounds v3 to v5 froze their expectations above, but no `DIRECTION CHECK` decision with its DC answers was written into this handover at the time (closing line 35, reported). For v6 the direction was set by design rounds 5 to 11 with the design director seat (`hmi-design-director`, hat 3B), each on a new render with a fixed brief, and the cold reader in round 5. Round sheets: `E:\fh6-scratch\amg-assets\rounds\v6_round6_sheet.png` to `v6_round11_sheet.png`. TJX's choices on the record, each quoted as given: "Keep refining" (after round 6), "Crescent depth pass" (after round 7), "Keep refining" (after round 8), "Go to merge" (after round 11). Round 11's answers: the finish at or above the real W214 Sporty, yes; TV1 to TV6, yes. Its three findings that do not block, and what was done:
1. Speed against rpm weight: fixed in 78c2196 (the speed at weight 500, like the rpm, so the larger speed leads).
2. Small black wedges beside the road at the vanishing point: open; confirmed in this review at 3x (`mockups/AmgMbuxSuperscreen/review/closing/vanish_02_3x.png`), reported.
3. A possible 2 px step at the tube's right rim in drift: confirmed in this review (`review/closing/tunnel_04_rightrim_3x.png`); the likely cause is the sky window's radius (`geom.rs` `sky_window`, the near ring's r) against the tube clip's r + 2 (`mod.rs` `clip_tube`); a fix for the thread.
Decision recorded now from those rounds: **go** (TJX's "Go to merge" wins, AGENTS.md rule 12).

## Visual review

### Frozen expectations, closing round (written 2026-11-30 10:48 UTC, before this reviewer opened any closing render at 78c2196)
Copy: `mockups/AmgMbuxSuperscreen/review/closing/frozen_expectations.md`. The cold reviewer's answers had been read (they are quoted below, not judged, in this list). Nothing below was edited afterwards; no tolerance change was logged.

Rank order (the `mod.rs` zone table): (1) the gear (604, 121) cap 112 with the strip under it, and on the limiter the strobing horizon line and strip; (2) the speed (0, −192) cap 62; (3) the tunnel walls lit far to near (the rev counter) and the rpm figure (0, 30) cap 50; (4) the side scales' fills and values, the G dot, the boost needle; (5) crescents, sky, road, road logo, labels, units, ticks.

| # | Feature | Reference | Tolerance |
|---|---|---|---|
| C1 | No housing, every part floats on black | R1, TJS 28 Nov | `stretch`: 0 px not off outside the envelope + 40; corners off; no slab edge |
| C2 | Two red crescents, mirrored lunes with pointed tips | R1 | mirrored within 2 px; lit body hue in the primary's red; tips fade to black |
| C3 | Tunnel walls light far to near with rpm | board v6 | lit share within one ring of 12 × rpm / limiter; the near three hot near the shift point; steady on the limiter |
| C4 | Sky above the horizon only, clouds readable at full frame | board v4/v6, TJS | no sky below the horizon; clouds in all five states, dimmed at most a third in rain |
| C5 | Horizon leans with lateral G | board v4 | 0° at idle; in drift under 8°, its sign with the G dot's side |
| C6 | Road with lane dashes and edge lines; red edges under braking | board v6 | dashes clear of the rpm digits; red edges in `04` only |
| C7 | Road glows from the horizon near the limiter | TJX 29 Nov | glow in `03` only (`02` is under 80% fill) |
| C8 | Side scales: rim, ticks, numerals, live fill, value under each | R1 | both present; fills in `02`, `03`, `04` |
| C9 | G-Force (dish, rings, crosshair, dot) and Engine data (dial, ticks, needle, boost) | R1 | titles above; the dot toward the felt force in `04` |
| C10 | Speed light and slanted, unit under it | R1 | `glance` 4.5:1 on every cockpit composite |
| C11 | Gear with the `M`, bottom right | R1, house rank | `glance` 7:1 on every cockpit composite |
| C12 | Road logo, static, under the cap | board v5 | `static` p95 ≤ 0.2 |
| C13 | Rain (`05`): streaks inside the tube, wet sheen under the horizon, beads | RESEARCH v5 | no streak over the speed or rpm digits; clouds stay |

Key frames: limiter at frame 29 or 30 (or the first frame at the shift point), strobe 30 to 41 (the horizon line and the gear strip only, 3 on / 3 off), gear 3 → 4 at frame 42 with the tunnel ring running out over about 19 frames (320 ms). TJX's rejection patterns: (a) to (g) as above, plus (h) "the temu version" (29 Nov): cheap halftone, slinky rings, grey plastic slabs.

### Cold look, closing round (10:50 UTC, `02_mid_cruise_cockpit.png` at full frame, its 1:1 envelope crop `review/closing/cold_02_cockpit.png`, the mirror `cold_02_mirror.png` and the luminance view `cvd_02_cockpit/…_luminance.png`; the references and board not yet opened this round)
A wide, low cluster sits in the steering-column gap over the dark cockpit. The eye goes first to two large glossy red crescents facing each other, then to "118" at the top of a round window between them, then to a large white "4" at the bottom right with a small grey "M" before it. The round window shows a dusk sky with pink-lit clouds above a level horizon, and below it a grey road running to a vanishing point, flanked by red halftone ring bands; faint red rings continue over the clouds. On the road: "5200", the "52" white and the "00" grey, "rpm" under it, and "PORSCHE" painted in perspective. Left: "G-Force" over a red disc with rings, a crosshair, a hot white dot and a glossy arc highlight; a thin scale 0 to 400 with a white bracket at about 100 and "105 lb-ft" under it. Right: "Engine data" over a dark round dial reading "5.6 psi" with a short red arc and a needle; a scale 0 to 600 with a bracket near 100 and "104 hp" under it. "mph" under the speed is barely visible over the clouds. The crescents, the G-Force lens and the sky read as lit objects; the road, the Engine data dial and the scales read as flat graphics. In the luminance view the white digits lead, then the clouds, then the crescents as mid grey.

Failure first. Likeliest TJX rejection: the crescents (rank 5) out-shout the gear, and the limiter shows no shift light a driver would notice (the cold reader's "no shift light seen"). Rejection patterns, each on a named crop: (a) the real display: the W214's three zones, crescents, scales and widgets are there (`review/closing/real_vs_render.png`), and the reader called the layout "same in its main arrangement"; (b) the crescents' halftone and hot rim read at 1:1 (`crescent_03_3x.png` is the cause view only), the road's asphalt grain shows only at 1:1 and the road reads flat at full frame (finding); (c) no slab: `stretch` 0 px outside the envelope; (d) the sky tunnel is not a flat widget, the Engine data dial is (finding); (e) the only glass, the G-Force lens, is a smoked dome at 12% (`gforce_scale_04_1x.png`); (g) the clouds stay in all five states (`states.png`); (h) the crescents are glossy lenses, not a grille; the ribs carry satin-graphite highlights, not equal white strokes.

### Cold reviewer, closing round (one run by the thread, 30 Nov about 10:50 UTC, seed 3011, logo zone masked at −70,86 140×44 local; A.png = `02_mid_cruise_cockpit` at 78c2196; R1 a real W214 Sporty photo, R2 a real GLC Sport photo at 1400 rpm; packet in `mockups/blind/3011/`)
Answers, quoted short from the thread's record (`review/closing_inputs.md`):
- Q1: "Two large glossy red crescents face each other around a round centre window"; first the crescents, second "118", third the "4". Purpose: "a driver's instrument cluster for a performance car in a sim".
- Q2: "don't know".
- Q3 (blind read against `review/blind_key_3011.txt`): gear 8 of 8 right; speed 8 of 8 within 1 mph (92 for 92.5); the rpm figure read on all 8 (8600 for 8690, 6800 for 6885, 7300 for 7350, 6300 for 6354); shift lights "none seen" on all 8; rpm zone "don't know" on all 8 ("No rpm scale or limiter mark"); it noted the road washed red and a line under the gear at 8600 rpm that "may mean high rpm or the limiter".
- Q4: against R1 and R2, in both orders, "same in its main arrangement". Differences it lists: the real red is a broad band of dotted segments fading into a dotted tunnel; no sky or road picture in the photos; the real gear is a small P R N D stack; a bottom status bar and top warning lights; the real scales run below zero; values inside the scale; the real G-Force disc is dark with red rings.
- Q5 findings, and what was done (by this write-up; code fixes are the thread's):
  1. The road "looks flat and pasted in" next to the red tunnel. Not fixed: confirmed on `cold_02_cockpit.png` (straight trapezoid edges against the walls); reported.
  2. Faint red rings over the clouds "look like an overlay". Not fixed: they are the lit walls' upper third, by board v6; reported.
  3. Speed digits on bright, uneven clouds; "mph" barely visible. Partly: the speed passes 5.7 to 7.4:1 in every state; "mph" measures 2.2 to 2.3:1 (V6); reported.
  4. The dim "00" can read as "52" or "86". Confirmed: the "00" tail at the static cap measures 1.7 to 1.9:1 in the blur gate; reported (a deliberate OLED choice, rpm held by 100).
  5. The crescents are "the largest and brightest shapes" and "show no information I could see". Confirmed (V4, V10); they follow the throttle, rank 5 by design; reported.
  6. No shift light seen; the limiter's red road wash "looks muddy"; the gear line changes from faint red to white. Confirmed: the shift cue is a 94 × 5 px strip under the gear and the 3 px horizon line (`review/closing/blind_strip_frames.png`: lit on frames 32 and 34, the reader's glance_05 and glance_06); reported (V5, V8, closing lines 22 and 23).
  7. glance_08's "4" looks doubled or crossed by a line (frame 42). Confirmed: on frames 42 and 43 the entering "4" crosses the gear strip (`review/closing/upshift.png`); a fix for the thread.
  8. The G-Force disc looks like a glossy button; torque and power markers small; small labels very small; the gear far out at the bottom right. Noted; the gear's place is the real selector stack's, by design.

### Measurements, closing round (30 Nov 10:50 to 11:30 UTC, CPU `visual-review` at `E:\fh6-targets\amg-assets\release\visual-review.exe`, on the renders of 78c2196 made on the RTX 3070 Ti under `gpu-lock`; outputs under `mockups/AmgMbuxSuperscreen/review/closing/`)
- `glance` over `<state>_cockpit.png`, zones in anchor px gear 555,55 100×135, speed −110,−210 230×115, rpm −80,−5 190×75: gear 13.1 / 12.7 / 12.4 / 12.3 / 12.7:1 (idle, cruise, redline, drift, rain), speed 6.4 / 6.3 / 5.7 / 6.3 / 7.4:1, rpm 7.5 / 7.4 / 6.0 / 6.7 / 8.0:1, all yes (`glance/`).
- Other zones (`glance_extra/`, `glance_labels/`): torque value 6.9 / 6.5:1 and power value 6.9 / 6.7:1 (cruise / redline), boost value 6.1 / 4.6:1, yes; the lit gear strip on the limiter 5.4:1 (graphic, 3:1), yes; the horizon line 5.3 / 3.7:1, yes; the G dot 5.7:1, yes. Under the minimum: "mph" 2.3 / 2.2:1, the rpm "00" tail 1.9 / 1.7:1, the "G-Force" title 1.9:1, the scale numerals 1.6:1, "lb-ft" 3.0:1 (all static type at or under the 0.2 cap).
- `flash --frames 30-41`: three areas. Area 1, the horizon line (1470 px, 4K 1718,1773 403×8), 10 Hz, 3 on / 3 off; area 2, the gear strip (564 px, 2477,2024 94×6), 10 Hz, 3 on / 3 off; area 3, 19 px at 1408,1798 (the G dot's edge moving 1 px a frame as it drifts, motion not a strobe, `gdot_limiter.png`), 12 Hz, 3 on / 2 off. Worst 10-degree field 1248 of 21526 px², yes; tallest 6 px against 42, yes; red flashes 28 px. 3 to 6 Hz and the one-second count NOT ASSESSED (12-frame hold).
- `flash --frames 0-59`: the digits counting (data, line 9 not involved: none flash in 30-41), the upshift ring and road wash (once), the crescents' light pipe turning white at the shift point and back after the upshift (once), and the G dot's motion.
- `motion`: idle frames 6 to 9 still (0.02% each), no stalls; spikes at frame 10 (idle to the pull in 3rd: data) and frame 27 (the shift point at 98%: the strobe starts, the road glow runs to the driver, the pipe turns white; intended); frames 42 to 45 the upshift (gear, rpm drop, ring).
- `static` over the five state crops and frames 10 to 59: static p95 0.181, yes; dimmer than the live data, yes. Over the cap: 99 px of the gear's shared stroke (4K 2542,1974), 26 px of an rpm digit stroke, 13 px of the torque digits: strokes every readout shares, not static structure.
- `stretch` on all five states: 0 px not off outside the envelope plus 40 px; the corners off (`probe`, 100% #000000). Every non-black pixel belongs to a part or its glow; the scale fills carry large soft bloom halos (OOP8), and the Engine data face is an opaque near-black disc (#060608 to #16161C) with a hard rim (`stretch_02_mid_cruise.png`).
- `cvd` on `02` and `03`: the limiter reads by brightness (white horizon line, strip and rpm underline, whitened walls) in all four panels; braking by the edge lines' place; no state by hue alone.
- Gear change (`upshift.png`, frames 39 to 50 at 1:1): "3" to 41, "4" from 42, its entry done by 44; the strip crosses the entering "4" on 42 and 43, and is lit red under the new gear on 43 (the ring fill still above 85%).
- Limiter (`limiter_onset.png`): over the shift point from frame 27 (the tokens' shift fraction at 98%, one frame before the key's 99%); the rpm digits hold 8600 through 30 to 41 (no flicker).
- Probe: crescent body OKLCH h 22 (0 to 30°, the primary #E3122E); the sky window's median luminance 0.132 dry and 0.111 in rain (16% dimmer, clouds kept).
- Reference sheets: `real_vs_render.png` (R1, render, R2), coarse in both orders `real_vs_render_coarse_a.png` / `_b.png`; board v6 against the render `board_vs_render.png` and `diff_board/`; before and after `before_after.png`.
- GPU (thread, preview-export at the merged head): 0.383 / 0.397 / 0.428 / 0.414 / 0.412 ms per state; sequence p50 0.406, p99 0.434 ms.

### Feature inventory, measured (closing)
C1 matched (`stretch`). C2 matched: the right crescent is the left plate mirrored (`hardware.rs`), hue h 22 in the primary, tips fade. C3 matched by code (the lit plate revealed to `ring_at(12 · fill − 0.5)`, the hot band from the shift zone); the lit ring count was not counted on the render. C4 matched (`states.png`; rain −16%). C5 matched: level at idle; in drift the right side lower with the dot to the right (5°/g, at most 8°: 4.8° at 0.96 g by code; no protractor run). C6 matched (dashes skip the rpm box; red edges in `04` only, `tunnel_04_1x.png`). C7 matched (road glow from 80% fill; `03` and frames 23 on). C8, C9 matched (`gforce_scale_04_1x.png`, `gear_engine_04_1x.png`). C10, C11 matched (`glance`). C12 matched (`static`, the logo areas at 0.010 to 0.012). C13 matched (`05_rain_cruise_crop.png`; the keep-out boxes in `draw_rain`). Key frames: the shift point at frame 27, not 29 or 30 (the shared shift fraction); strobe 3 on / 3 off; gear at 42.

### Checklist V1 to V26 (closing review)
- V1 yes: this round's expectations were frozen at 10:48 UTC, before this reviewer opened a closing render (the thread had opened them for the GPU run and the cold reviewer's packet).
- V2 yes, with a caveat: the description was written before the board and references were opened this round, but after reading the cold reviewer's answers; each rejection pattern was checked on a named crop.
- V3 yes: one `cold-reviewer` run on the neutral, logo-masked packet (seed 3011); each finding recorded above as fixed, not fixed or reported.
- V4 no (one run, cannot be asked again): "first the crescents, second "118", third the "4"". The crescents lead by size and light; reported.
- V5 no (one run): gear 8 of 8, speed within 1 on 8 of 8, but the rpm zone "don't know" on 8 of 8 and the shift lights "none seen" where frames 32 and 34 show the strip lit (`blind_strip_frames.png`). Reported.
- V6 no: gear (12.3 to 13.1:1) and speed (5.7 to 7.4:1) pass in all five states, and the live values, the lit strip and the horizon line pass; "mph" (2.2 to 2.3:1), the rpm "00" tail (1.7 to 1.9:1) and the static labels (1.6 to 3.0:1) do not.
- V7 yes: in the squint views the limiter (whitened walls, white horizon and strip) differs from cruise and idle (`squint_02_03.png`, `glance/03_redline_strobe_cockpit_squint.png`); the strobe's on and off frames differ in the strip (`blind_strip_frames.png`). There is one stage, not a stepped strip.
- V8 no for the shift cue: gear cap 112, speed 62, rpm 50, values 28 (`Geom`, confirmed on 1:1 crops), all over 17.7 and 40 px; the shift cue is a strip 5 px tall and a 3 px line, under the 40 px a shift symbol needs.
- V9 yes: `flash --frames 30-41` marks no digit (rpm held at 8600 by 100).
- V10 no: in the squint view the crescents (rank 5) outlast the speed (rank 2); the gear lasts (`squint_02_03.png`).
- V11 yes: `static` p95 0.181; the areas over the cap are shared digit strokes.
- V12 no, reported: red is the structure (crescents, walls) on TJX's choice "Red, like the real display" (28 Nov; the `amgMbux` palette, logged in `docs/PROGRESS.md`); the product page's base-hue badge reads "bad" (0%) and red 38 to 47% in every state. Every `cvd` panel keeps each state by brightness or place.
- V13 no (one run): "don't know". Not fully blind (the agent reads AGENTS.md), and the maker's red Sporty layout was not named.
- V14 yes: every closing inventory line has a measured value or a code value beside it and is matched; key frames logged (shift point at 27).
- V15 yes: blurred, R1 and the render show the same three zones and two crescents round a central circle, in both orders (`real_vs_render_coarse_a.png`, `_b.png`); the reader: "same in its main arrangement".
- V16 no for sizes: on `board_vs_render.png` every board v6 zone is in the same place, and the render is clearly richer than the board and the before; but rounds 6 to 11 changed sizes in code without a recorded Penpot pass: the crescents taller and thinner, the rpm figure larger (cap 50), the selector column "5 M 3" reduced to "M", the "Boost" label and the scales' violet bands gone.
- V17 no for two parts: the crescents (glossy lenses with a hot rim), the G-Force lens (smoked dome with an arc highlight), the satin-graphite ribs and the sky read without zoom; the road reads as flat grey at full frame (its asphalt grain only at 1:1) and the Engine data dial as a flat vector disc. One key light only on the Blender parts; the crescents are self-lit and mirrored.
- V18 no: metal and LED-cap checks do not apply; the glass checks apply to the G-Force lens only. L1 no (no highlight moves between `02` and `04`; the light-swing copies were dropped for cost in v6, RESEARCH "Cost"); M7 yes (the crescents' hot rim rolls off, `crescent_03_3x.png`); S4 yes (no fringes at 3x); W1 no for the road and the Engine data dial (V17); W2 yes (`board_vs_render.png`, `before_after.png`).
- V19 NOT ASSESSED: not a glass dash; the only glass is the G-Force lens, a smoked Blender plate by the real display's dark lens.
- V20 yes: `stretch` 0 px outside the envelope plus 40 px in all five states, corners off, no banding steps in the sky shade or the road fade.
- V21 yes: the strobe, the road wash and the pipe change on frame 27, the first frame at the shift point; the gear on 42; digits with the data; the ring fill has no overshoot (feed-forward spring, clamped); no stalls.
- V22 yes: only the horizon line and the gear strip flash, each 3 on / 3 off; the third area is the G dot's edge in motion (explained above). 3 to 6 Hz and the one-second count NOT ASSESSED.
- V23 no: "4" from frame 42 with no blank frame, its entry done in 3 frames, but the strip crosses the entering glyph on 42 and 43 and the cold reader saw it "doubled or crossed by a line"; a fix for the thread.
- V24 yes: each `motion` spike is a data or stage change; no shimmer or popping seen in the sequence crops.
- V25 no: the before (the 23 Nov concept, below) had a slab, a blue bar and a trail panel that "looks nothing like MBUX"; that failure is gone. What the before did better: a rev bar and shift diamonds a glance could read; the blind reader could not give the rpm zone or see a shift light here. Reported.
- V26 NOT ASSESSED at this write-up: the goldens are written on WSL lavapipe by the thread after the panel and checked there ("Goldens").

What the review set could not show (skill section 8): bending of the real game frame (no refractive glass here); a fully blind recognition (V4, V13); the 3 to 6 Hz band and the one-second count; WCAG 2.2's red-flash rule; reduced-flash mode, the show transition and panel brightness (judged from code); the light swing in the sequence (lateral G held); the OSD live view (`preview-export --osd` was not part of this round's inputs: the carousel thumbnail, the options rows and the custom name on the road logo are NOT ASSESSED here).

## Before and after pair
Before: the 23 Nov superscreen concept, the dash as it stood before the 27 Nov rules (`git show a4c3496:docs/handover-shots/cluster-amg_mbux_superscreen-02_mid_cruise.png`, full frame 3840×2160), copied to `docs/handover-shots/cluster-amg_mbux_superscreen-before_02_mid_cruise.png`. No render of this thread's v1 or v2 build was kept (no `mockups/_before/AmgMbuxSuperscreen/`; the v4/v5 build's renders are in `E:\fh6-scratch\amg-assets\mockups\AmgMbuxSuperscreen_before_v4\`). After: `02_mid_cruise.png` at 78c2196, `docs/handover-shots/cluster-amg_mbux_superscreen-after_02_mid_cruise.png`. Sheet of all three: `mockups/AmgMbuxSuperscreen/review/closing/before_after.png`. Crops kept: `docs/handover-shots/cluster-amg_mbux_superscreen-02_mid_cruise_cockpit.png`, `-03_redline_strobe_cockpit.png` (1:1 envelope crops of the cockpit composites), `-04_drift_braking_crop.png`, `-05_rain_cruise_crop.png`.

## Assets and masters
Runtime files in `assets/clusters/amg_mbux_superscreen/`, each with its row in that folder's `ASSETS.md` (written by the recipe):

| File | Generator, seed | Licence | Used for |
|---|---|---|---|
| `sky.png` 2048×448 | ComfyUI SDXL base 1.0 + 4x-UltraSharp, `sdxl_plate.json`, 1536×640, seed 1410, raw-material dusk-sky prompt | CreativeML Open RAIL++-M output; MIT (asset-forge) | the sky in the tunnel, scrolled with speed, leaned with G (bespoke ComfyUI asset) |
| `metal_brushed.png` 1024×1024 | ComfyUI SDXL, seed 1409, raw brushed-aluminium prompt | as above | roughness grain of the Blender ribs (a Blender input, not drawn) |
| `assembly_0.png` 1616×976 | Blender `ASSEMBLY_BPY`, 12 satin-graphite ribs and the road in the prebuild kit's wet asphalt, seed 1408, 160 samples, scale 2 | MIT (asset-forge) | the tunnel hardware below the horizon (bespoke Blender asset) |
| `lens_0.png` 352×352 | Blender `WIDGET_BPY` lens, seed 1408 | MIT | the G-Force lens, drawn at 12% |
| `walls_lit.png`, `walls_dim.png`, `crescent_body.png`, `crescent_pipe.png`, `crescent_hot.png`, `crescent_glow.png`, `road_glow.png`, `gforce_dish.png` | asset-forge `plates.rs`, CPU, deterministic (board v6 light model) | MIT | the light plates, tinted by the palette |
| `prebuild/computed/water_beads.png` | prebuild kit, seed 80002 | MIT | rain beads |

Every plate is drawn at 1 or 2 image px per local px (never scaled up). Masters on the Drive folder `amg_mbux_superscreen\`: `comfyui\fh6_amg_mbux_sky_00001_.png` (the sky's SDXL master), `comfyui\fh6_amg_mbux_metal_00001_.png` (the metal), `comfyui\fh6_amg_mbux_grille_00001_.png` (v2/v3 halftone, no longer used); the v4-era Blender renders in `amg_mbux_superscreen_assembly\` (`assembly_0.png`, `assembly_1.png`, `lens_0.png`, `lens_1.png`, `gauge_0.png`, `gauge_1.png`, `crescents_render.png`, `metal_raw.png`, `sky_raw.png`, `grille_raw.png`) and its copies in `_crescents\`, `_gauge\`, `_lens\`; `runtime_v2\` to `runtime_v4\`; the boards `board_v2*` to `board_v5*` and `board_v6\`; `prebuild\` (`rain_streaks_master.png`, `water_beads_master.png`, `wet_asphalt_2048_master.png` and its normal and roughness masters). Not on the Drive: the v6 Blender renders (`assembly_0.png` with 12 ribs and the wet-asphalt road, `lens_0.png`) at master size, rendered on the cloud lane on 29 Nov; the CPU light plates are their own masters. The `ASSETS.md` table has no master-name column. Both are reported under closing lines 32 and 33. The prebuild's `rain_streaks.png` is not used (the dash draws its streaks as projected lines from the 3D field).

## Changes from the real display and from the brief
`RESEARCH.md` "Deliberate changes" and "How the dash matches each feature" hold the list, but they still describe v3 in four places (closing line 25): the 14-segment strip (now a strip under the gear and the horizon line), the gear in the tunnel's disc (now bottom right with the `M`, the real selector's place), crescents that fill with rpm (now they follow the throttle and heat near the shift point), and the sizes (speed cap 62, rpm cap 50, crescents r 300 × 76 px over ±60°). Dropped parts and their replacements: the telltales, fuel, clock, temperature, battery and assistance icons (not sent) → the dusk sky tunnel and the road (TJS's idea), rain from the puddle flags or the setting, the car's logo painted on the road; oil temperature and pressure → boost; the scales' negative part (no recuperation) → zero at the bottom. From the brief (catalog row 4): the convex gear lens, the 3D trail map and the performance bar are not built; the real display wins (the catalog's own note), and the driven-line map belongs to `AmgMbuxTrackPace`. Red past the 5% budget: TJX's choice (28 Nov).

## Shared places touched
- `data/design_tokens.json`: the `amgMbux` family default palette (`paletteModes.familyDefaults.amgMbux`), with its row in the `docs/PROGRESS.md` decision log (allowed: a design token).
- `docs/TELEMETRY_USAGE_MATRIX.md`: this dash's row only.
- `crates/fh6-clusters/src/review.rs` and `tools/preview-export/src/cluster.rs`: the opt-in `05_rain_cruise` review state, settled on puddle packets, no other dash changes (d740041; LF line endings restored in 49784d9). This is shared code outside the four places a dash may touch; the round v5 notes say it was to go to the coordinator, and no approval is recorded in this handover: the thread confirms it with the coordinator.
- `docs/handover-shots/cluster-amg_mbux_superscreen-*.png` (six files).

## Requests for shared code
- The shift-light glance across the AMG family: the shared `ShiftLights`/`LimiterCue` have no form that suits a Sporty display with no shift light; this dash's 94 × 5 px strip was not seen by the blind reader. A shared "selector strip" sized for a 40 px shift symbol would serve all five AMG dashes.
- A `review.rs` sequence state with lateral G (the light swing) and a longer limiter hold (21 frames) for the 3 to 6 Hz band (`fh6-visual-review` section 8).
- A GPU timer for the host's idle-dimmed frame (OOP9).

## What sibling dashes must know
- **Over-opaque glow.** A faint glow drawn over an opaque pixel of the dash's own (a plate's black, a fill) shows several times too bright, and with that pixel's straight edges: the kit blends linear premultiplied inside the frame, while over the overlay's clear pixels the desktop blends encoded coverage (`bezel::over_clear`). Clear every plate outside its shape (`plates::trim_to_tube`) and let glows fall on transparent pixels.
- **Clips and rotation.** A clip set inside a `rotate_about` is axis-aligned in screen space (it does not lean with the content), and a nested clip drops the parent's corner radius. Clip to the tube before the lean, and keep content inside a leaned shape by geometry (a filled shape, as `draw_assembly` does), not by a second clip.
- The light plates as white with the light in alpha, tinted by the palette at draw time, cost one image fill each and follow a custom palette.
- The road decal in strips, each scaled to the road's width at its depth, gives a keystone the kit's affine cannot.
- Shared AMG notes (type, colour roles, motion timing, menu structure): `RESEARCH.md` "Shared AMG MBUX notes".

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

## Review findings
Each skill was loaded once on 30 Nov and applied by this reviewer to the module and recipe at 78c2196 and the closing renders; findings and yes / no / NOT ASSESSED only. Crops under `mockups/AmgMbuxSuperscreen/review/closing/`.

### kit-and-prebuild-reuse-gate
- `KPR1` no: `RESEARCH.md` has no prebuild section; the kit (`prebuild/manifest.json`: `rain_streaks`, `water_beads`, `wet_asphalt_2048`) was requested by the thread (28 Nov 09:20) and used, but not listed before the board. An order-of-work line, reported.
- `KPR2` no: no kit mapping written before the board; the code uses the kit's `Hysteresis`, `Spring`, `Strobe`, `TickRing`, `ImagePaint`, `logo::draw` and the bloom layer.
- `KPR3` no: no inventory written; the code reuses `common::HeroGear`, `common::gball::felt_force`, `common::bezel::level_alpha`, `common::race` fixed-point text, `housing::shown` and the review harness.
- `KPR4` no: the recipe hand-rolls its bpy (`ASSEMBLY_BPY`, `WIDGET_BPY` as string constants) rather than the hero library's `Scene` / `Part` / `Mat`; the prebuild's wet asphalt is reused.
- `KPR5` no: the bespoke light plates are justified in `RESEARCH.md` "Cost" (one image fill instead of 36 ring quads); the hand-rolled bpy has no written reason.
- `KPR6` yes: every plate has a procedural branch (`hardware.rs`), `dashes_build_and_draw_without_assets` passes in `dash_gates` (workspace gate, 10 passed).
- `KPR7` no: `prebuild/computed/rain_streaks.png` is not used; `hardware::all_loaded` (`hardware.rs:374`) is an unused test helper behind `#[allow(dead_code)]`; the recipe's `CRESCENT` (84 px, 48°) no longer matches `Geom` (76 px, 60°) and survives only to derive the near ring's r 202.
- `KPR8` yes: `sky.png` checked at 1:1 (`kpr_sky_left.png`, `kpr_sky_right.png`): clean clouds, no glyphs, no seam at the wrap; the beads sheet is computed.
- `KPR9` yes for the prompts (raw material only; the negatives exclude text, numbers and logos); no 1:1 note of the raw SDXL tiles was recorded at the time.

### automotive-hardware-parity
- `AHP1` no: no five-golden benchmark notes in `RESEARCH.md`; the Drive folder has no `references\` with `SOURCES.md` (the photos sit in the git-ignored `mockups/references/AmgMbuxSuperscreen/`).
- `AHP2` no: masses and layout match in both orders (`real_vs_render*.png`), but the cold reviewer named no maker ("don't know").
- `AHP3` no: the zone table's unit tests pin the envelope, the lunes and the bands, but `RESEARCH.md`'s match table logs v3 values (crescents r 278, six rings, speed cap 60), not the build's.
- `AHP4` no: the crescents, the G-Force lens and the ribs read as rendered objects; the road reads flat at full frame and the Engine data dial is a flat vector disc (cold reviewer: "flat and pasted in").
- `AHP5` yes: Barlow Semi Condensed, tabular speed and rpm, a 0.10 slant like the real light grotesk; the numerals follow `input.fonts.display`.
- `AHP6` yes: `housing::default_for` `Some(false)` (`housing.rs:31`), red default (`amgMbux`), the dusk clouds in all five states, every dropped slot filled with a data-driven idea (sky tunnel, road glow, rain, road logo).
- `AHP7` NOT ASSESSED: not a Retro dash.
- `AHP8` no: the real Sporty has no shift light; the dash's strip and horizon strobe start on the shared shift point, but the strip lights red under the new gear on frame 43 (stale cue after the upshift).
- `AHP9` yes: no race panels; power, boost and the derived torque are live; no `---` or fakes.
- `AHP10` no: the before's failure is gone; its readable rev bar and shift diamonds have no glance-readable equal here (V25).
- `AHP11` yes for the envelope (`every_part_floats_inside_the_cockpit_envelope`, `stretch`); NOT ASSESSED for 1000+ hp (no state reaches it; by arithmetic four 25 px numerals fit the 97 px between majors) and for a square emblem (only the Porsche wordmark rendered; the road decal's zone is 34 px deep before the perspective squash, so a fine-lettered square emblem needs a render with `--car` of such a brand).
- `AHP12` no: at 3x, black wedges beside the road at the vanishing point (`vanish_02_3x.png`) and a step at the tube's right rim in drift (`tunnel_04_rightrim_3x.png`); the crescents' rims and the G-Force lens are clean.

### optical-oled-physics-audit
- `OOP1` yes: labels, ticks, numerals and units are dimmed by light (`static_ink`, `Color::intensity`); translucent light plates over clear pixels use their level as alpha, which over clear pixels is `over_clear`.
- `OOP2` yes: `stretch` 0 px outside the envelope plus 40 in five states; corners off.
- `OOP3` no: the Blender highlights and the crescents' hot rim roll off smoothly, but no highlight moves between `02` and `04` (the v6 light-swing copies were dropped for cost), and the right crescent mirrors the left's light (self-lit, not one key light).
- `OOP4` NOT ASSESSED: not a glass dash (the smoked G-Force lens is a Blender plate).
- `OOP5` yes: `static` p95 0.181; the logo, ticks and labels under the cap.
- `OOP6` NOT ASSESSED: cockpit view only.
- `OOP7` yes: no dark or pale fringes at 3x on the crescents, the rim or the plates (`crescent_03_3x.png`, `tunnel_04_rightrim_3x.png`).
- `OOP8` no: the bloom layer (`mod.rs` draw, `p.layer(LayerOptions::bloom(), …)`) holds the scale fills and pointers, which are rank 4, and their halos are large soft blobs in `stretch`.
- `OOP9` no: the parked bench gives the dimmed frames' CPU (0.687 / 1.211 ms) but no tool times the dimmed frame's GPU; reported.
- `OOP10` yes: no fuel or race indicators; nothing static over the cap.
- `OOP11` no: `housing::shown` is read and the walls and the dish use `bezel::level_alpha`; the crescents, the road glow, the G dot's halo and the strip's halo use a plain level as alpha, right with the housing off (the default) but not switched to `on_screen` when the driver turns the housing on.

### driver-glance-and-motion-audit
- `DGM1` no: the crescents lead the cold reviewer's five-second test and outlast the speed in the squint view (V4, V10).
- `DGM2` no: gear, speed, rpm and the live values pass; "mph", the rpm "00" and the labels do not, and the shift cue is 5 px tall (V6, V8).
- `DGM3` no: the blind read (V5).
- `DGM4` yes: the strobe starts lit on the frame the shift fraction reaches 1 (frame 27, its clock from 0, `STROBE_LEAD`); the ring fill trails by at most a frame with feed-forward and no overshoot; no stalls.
- `DGM5` no: the "4" is right from frame 42 and done by 44, but the strip crosses it on 42 and 43 (V23).
- `DGM6` yes: only the horizon line and the strip flash, 3 on / 3 off; every readout is held by `Hysteresis` (rpm by 100, torque 4, power 3, boost 0.3 psi, speed 0.6).
- `DGM7` yes: one 10 Hz strobe on its own clock; reduced flash gives `Strobe::breath` (2 Hz) and turns the upshift ring off. The cloud drift, lane dashes and rain move with speed in reduced flash too (data-driven motion; noted).
- `DGM8` yes: `cvd` on `02` and `03`.
- `DGM9` yes: every `motion` change is a data or stage change.
- `DGM10` yes: rain fall speed (Gunn and Kinzer via the AMT preprint), water's index n 1.333 (`docs/specs/optics.md` [S23]) and the wet albedo (Lekner and Dorf) are cited in `RESEARCH.md`.
- `DGM11` no: hostile telemetry passes G5, and the torque guard holds rpm at idle, but `RESEARCH.md` has no sibling-uniqueness section (VisionSpatialGlass also has a rev tunnel, clouds and a horizon: TJX, 30 Nov, "Keep both tunnels"; the four AMG siblings), and no test runs extreme limiters (a 20 000 rpm or an EV car) through the ring and scale maths.
- `DGM12` NOT ASSESSED: cockpit view only; the plates load once in `new()`.
- `DGM13` NOT ASSESSED at this write-up: the goldens are the thread's after the panel (WSL lavapipe).
- `DGM14` no: (1) no resume rule: a gear changed while the dash was hidden fires the tunnel ring and `HeroGear`'s entry on the first visible frame (`mod.rs` update, the `since_upshift` reset), where VisionSpatialGlass resumes as on its first frame after a step of 0.09 s; (2) the strip lit under the new gear on frame 43; (3) gear `10` is not tested: the `M` sits at a fixed x (`draw_m`, right edge at x 558) and a two-digit gear at cap 112 is likely wider than the 92 px left of the gear's centre, so they may touch.
- `DGM15` NOT ASSESSED for the pre-flight charts (not fluid or generative; the rain has its own physics study); progress cadence: the thread's posts are not in this reviewer's inputs.

### design:design-critique (findings only)
1. First look: the crescents draw the eye before the gear; the gear sits far out at the bottom right. Kept: the real display's selector place and TJX's "Go to merge"; reported (V4, V10).
2. What works: the sky tunnel is a signature of its own that the telemetry drives (rev walls, road glow from the horizon, lean, rain); true black between floating pieces; the crescents read as glossy red lenses; the live figures are crisp and tabular; the three zones read as the W214 at a glance.
3. The road reads as a grey trapezoid pasted under the walls, with hard straight edges against the halftone; its asphalt shows only at 1:1.
4. The red rings over the clouds read as an overlay on the sky.
5. The limiter is told by a road wash and a thin line; there is no shift cue at rank 1 size.
6. The rpm "00" in grey reads as a different number at a glance.
7. Two material languages on the sides: a lit red dish (G-Force) against a dark hairline dial (Engine data) — the real display has the same pairing, so kept.
8. The scale pointers' bloom halos are soft white blobs larger than the pointers.
9. Black wedges beside the road at the vanishing point; a rim step in drift (AHP12).
10. Type: one family throughout; the upright `M` beside the upright gear, slanted figures elsewhere, consistent with the design notes.

### design:accessibility-review (contrast, colour, flashing, motion)
- 1.4.3: gear, speed, rpm figure, torque, power and boost values pass in every state. Below 4.5:1 in the blur gate: "mph" 2.2 to 2.3:1, the rpm "00" 1.7 to 1.9:1, titles and scale numerals 1.6 to 1.9:1, units 3.0:1, all static type at the 0.2 cap; the "00" is part of a live readout and is the one that matters.
- 1.4.11: the lit strip 5.4:1, the horizon line 3.7 to 5.3:1, the G dot 5.7:1, the scale fills over black: pass.
- 1.4.1: pass; the limiter reads by brightness, braking by the edge lines' place and the red horizon.
- 2.3.1: pass by the small-area rule (worst field 1248 of 21526 px², 10 Hz, 28 px of red). Reduced flash (code): the 2 Hz breath and no upshift ring.
- Motion no data drives: none; the clouds, dashes and rain all move with speed and stop when parked (rain falls straight down).

### rust-review with rust-skills (module and recipe; not run: cargo tools are the thread's, review by reading; application code)
Clean on the hard rules: no `unwrap`, `expect`, `panic!` or `unsafe` outside tests; no allocation, logging, locking or I/O in `update()` or `draw()` (the one `tracing::warn!` is in `hardware::load`, at startup); fixed arrays for the rain (140 drops), beads and the sky window; every division guarded (`max_rpm.max(1.0)`, ω held at idle, `speed < PARKED`); no wall clock; no A/B/X/Y input. Findings:
1. Literal colours in `draw()` where palette roles exist (closing lines 20 and 29): the lane dashes `srgb8(200, 206, 214)` (`mod.rs:790`, the secondary), the road edges `srgb8(230, 236, 244)` (`mod.rs:832`, the ink), the wet sheen (`:822`), the horizon haze and calm line (`:913`, `:917`), the rain ink (`:973`), the Engine data face (`:1125` to `:1127`), the sky's warm tint (`:669` to `:670`), the bead tint (`hardware.rs:300`). Smallest fix: `pal.secondary` and `pal.roles.ink` for the greys and the ink; the dusk tints as named constants documented as sky light.
2. `animating()` (`mod.rs:616`) leaves out the crescents' throttle ease (`CRESCENT_TAU` 0.25 s), the felt-force poles and the G trail, so between packets on a faster panel they step at packet rate.
3. No resume after a hidden gap (DGM14): the upshift ring and the gear entry replay on show. Port VisionSpatialGlass's `resumes()` (`RESUME_DT` 0.09 s, race edge) into `update`.
4. The gear strip ignores a fresh upshift (`draw_gear_strip`, `mod.rs:1180`): it draws over the entering gear and lights under the new gear while the ring fill falls.
5. `draw_gear_strip`'s window `1.0 - SHIFT_WINDOW - 0.07` (`mod.rs:1183`) hides a second constant inside the expression; name it.
6. The road logo's strip clips (`mod.rs:879`) sit inside the leaned scope, so they stay level while the decal leans (the clip-in-rotate lesson); harmless at today's 4.8° but the strips' seams can step.
7. `hardware::all_loaded` (`hardware.rs:374`) is dead test code behind `#[allow(dead_code)]` with no reason; remove it.
8. The boost readout keeps one `Hysteresis` across a unit change (psi × 10 against bar × 100, `mod.rs:406`), so the first value after a switch can lag one hold.
9. `weather::rain_source` is `#[cfg(test)]` only while the module doc cites it as the source the field follows; the draw uses the particle field, so the test checks a parallel formula. Keep, but say so in the doc.
10. Recipe: hand-rolled bpy strings (KPR4); the `CRESCENT` constant out of step with `Geom` (KPR7); the ledger rows carry no master file name; no master is copied to the Drive by the build.
11. `RESEARCH.md` says 72 rain slots and a flipped-sky mirror; the code has 140 drops and a Fresnel sheen gradient (doc drift).
What is already good: the zone table as data with envelope and collision tests; the weather maths isolated and tested (ford, freeze, hysteresis, overrides); the deterministic hashed rain with no RNG; the plates' procedural fallbacks.

## Live bench
1 Dec 14:30 to 14:35 UTC, at 4b77a70 (the final code), RTX 3070 Ti under the gpu-lock job "live bench x4 4b77a70", 60 s each after a 2 s warm-up, `mock-udp` at 60 Hz; reports `live_bench.md`, `live_bench_scaffold.md`, `live_bench_parked.md`, `live_bench_scaffold_parked.md` in `E:\fh6-scratch\amg-assets\mockups\AmgMbuxSuperscreen\` (git-ignored, so the numbers are copied here).

| Run | Frames | Kit passes / draws | CPU per frame p50 / p99 (ms) | `present` p99 | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|---|
| AmgMbuxSuperscreen, `bmw_m4_cs` | 5528 | 3.0 / 31.7 | 0.776 / 1.282 | 0.450 | 0.837 / 2.556 (met) |
| Scaffold ChronoEventHorizon, `bmw_m4_cs` | 5608 | 3.0 / 11.0 | 0.643 / 1.141 | 0.444 | 0.687 / 1.977 (met) |
| AmgMbuxSuperscreen, `parked` | 3500; 1871 dimmed | 2.5 / 27.3 | 0.659 / 0.858 (dimmed 0.662 / 0.865) | 0.329 | 0.694 / 0.901 |
| Scaffold ChronoEventHorizon, `parked` | 5179; 2770 dimmed | 2.5 / 7.3 | 0.634 / 1.053 (dimmed 0.590 / 0.857) | 0.373 | 0.678 / 1.922 |

The dash's own share: 0.776 − 0.643 = 0.133 ms p50 driving (under 0.3), 0.659 − 0.634 = 0.025 ms parked and 0.662 − 0.590 = 0.072 ms on dimmed frames. The app's p99 is over 1 ms for the scaffold too (1.141 ms): a host matter, reported to the coordinator; no shared code touched. The parked/dimmed GPU time is not measured: `preview-export` has no parked state (OOP9, reported). The first bench (30 Nov, at 78c2196) gave 0.736 / 0.691 ms p50. Cloud spend (`asset-forge cloud spend`, 30 Nov): this dash 3 sessions, 13 min 23 s, $0.199; the shared session "Pre-build 4K assets + AmgMbuxSuperscreen" 52 min 30 s, $0.779; the lane total $11.46 of $50. `asset-forge cloud status` (30 Nov) shows no pod of this thread up.

## Closing review
Walked line by line on 30 Nov at 78c2196, and again on 1 Dec at the final code 4b77a70 after the panel's fixes (9d35805, 4b77a70). Real output on the PC (target on E:, `CARGO_BUILD_JOBS=2`, every cargo command under the gpu-lock build lane, renders and the bench under `gpu.lock`):
```
preview-export --cluster AmgMbuxSuperscreen at 4b77a70 (RTX 3070 Ti, gpu-lock, 1 Dec 14:27 UTC)
  01_idle 0.383 ms GPU · 02_mid_cruise 0.399 · 03_redline_strobe 0.428 · 04_drift_braking 0.420 · 05_rain_cruise 0.420
  sequence: 60 frames, GPU p50 0.406 ms, p99 0.436 ms
cargo test -p fh6-clusters --lib amg_mbux_superscreen at 4b77a70    test result: ok. 24 passed
cargo clippy -p fh6-clusters --all-targets -- -D warnings at 4b77a70  Finished, no warnings
the workspace gate on the head with origin/main merged: see "Merge gate" below
```
On 30 Nov at the merged head 11a960e and 78c2196: `cargo test --workspace` every suite ok (fh6-clusters lib 365, dash_gates 10, golden_images 75 rendering only on the card, review_panel_gate 4, asset-forge 242, fh6-kit 213, fh6-core 123, fh6-osd 69, visual-review 54); `cargo clippy --workspace --all-targets -D warnings` found 5 lints in the recipe and `plates.rs` and 1 in `geom.rs`, fixed in 78c2196, then clean; `cargo fmt --all -- --check` clean.

### Merge gate (rule 16 step 3)
On 40fb1fb4 (origin/main 977d478 already merged; `git rev-list --count HEAD..origin/main` 0), 1 Dec 14:38 to 14:45 UTC, PC, target on E:, builds under the gpu-lock build lane and the test run under `gpu.lock`; the handover commit after it changes no code:
```
cargo check --workspace --all-targets                  Finished dev profile, no warnings
cargo clippy --workspace --all-targets -- -D warnings  Finished dev profile, no warnings
cargo fmt --all -- --check                             ok
cargo test --workspace                                 every suite "test result: ok", 0 failed
  fh6-clusters lib 365 passed, dash_gates 10 passed, golden_images 75 passed (render only on the card),
  review_panel_gate 4 passed, asset-forge 242, fh6-kit 213, fh6-core 123, fh6-osd 69, visual-review 54
goldens (WSL lavapipe, at 4b77a70, the same code)       written once, checked twice, a second write byte-identical
```

### Goldens
Written and checked on lavapipe in WSL on the PC (`docs/goldens.md`), 1 Dec 15:00 UTC, at 4b77a70, under the gpu-lock build lane, with the local Vulkan switch undone before staging: `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`, `test result: ok. 1 passed`; then twice `image goldens: Check on llvmpipe ...`, `test result: ok. 1 passed` each; a second write gave byte-identical PNGs (SHA-256 02 `7296b7ad…`, 03 `e11611ea…`); no `*.actual.png` left. The four PNGs (`tests/golden/images/AmgMbuxSuperscreen_0[1-4]_*.png`) replace main's renders of the old dash and were opened and checked like renders.

| Line | Answer | Evidence |
|---|---|---|
| 1 | yes | the module reads no buttons (code review) |
| 2 | yes | no `todo!` or stub; torque derived from power and rpm; the puddle flags (not in the golden packets) are named under "Telemetry" and in the real-game check |
| 3 | yes | no `unwrap`, `expect`, `panic!` or `unsafe` outside tests; clippy clean |
| 4 | yes | `warm_frames_do_not_allocate` passes (dash_gates 10 passed); the search finds `Box::new` in `make` and `tracing::warn!` in `hardware::load` only |
| 5 | yes | at 4b77a70: 0.383 to 0.428 ms per state, sequence p99 0.436 ms; cockpit is the only view |
| 6 | yes | own share 0.133 ms p50 driving (0.776 − 0.643), 0.025 parked; the host's p99 over 1 ms (scaffold 1.141) reported ("Live bench") |
| 7 | yes | rpm, speed and gear through the kit springs and `HeroGear`; the 60 rpm ring backlash is a deadband on the limiter, not a smoothing; digits held by `Hysteresis` |
| 8 | yes | no draw path of its own while hidden; since 9d35805 a fresh frame or a gap of 90 ms or more snaps the gear, fill and rev (no replay on show) |
| 9 | yes | Rust only; bpy as Rust strings in the recipe |
| 10 | yes | 54 branch commits by TJX <TJX@Ngage.com>, no trailer (`git log --format=%(trailers)` empty); no personal name, user path or e-mail in the branch's files |
| 11 | yes | nothing deployed |
| 12 | yes | no new dependency |
| 13 | yes | the commands above at 4b77a70 and the merge gate below |
| 14 | yes | kit colour throughout; light plates tinted, premultiplied |
| 15 | yes | G5 passes; divisions guarded; strokes at least 1 px (`max(1.0)`) |
| 16 | yes | every plate has a procedural branch; assets load once in `new()`; `dashes_build_and_draw_without_assets` passes |
| 17 | yes | MTSDF text; tabular speed and rpm; since 9d35805 the numerals take `input.fonts.display` (before, the painter's role: panel item 3) |
| 18 | yes | `stretch` 0 px outside the envelope plus 40; no full-canvas fill; finding: the Engine data face is an opaque near-black disc (#060608 to #16161C), a dial face, not a box |
| 19 | yes | no wall clock; state in `&mut self`; the goldens' twice-run is the thread's ("Goldens") |
| 20 | yes | instruments in palette roles; the world's light (sky, lane and edge paint, water, haze, slab) as named constants since 9ad7f60 |
| 21 | yes | the wet-road Fresnel uses water n 1.333 from `docs/specs/optics.md` [S23]; no other optical effect |
| 22 | no | the crescents (rank 5) lead and outlast the speed; the shift cue is not rank 1 in size (V4, V10, V8) |
| 23 | no | gear and speed pass in every cockpit composite; the shift light was not seen by the blind reader (V5) |
| 24 | yes | `every_part_floats_inside_the_cockpit_envelope`; anchor (1920, 1835); cockpit is the only view |
| 25 | yes | `RESEARCH.md` names the W214 Sporty with sources (the dead MBUSA links replaced by the release's live copy); "As shipped (v6 final)" lists every departure, the speed lines and the second-unit box included |
| 26 | yes | separate `Geom` zones; no backing panel; the housing only as the driver's option |
| 27 | no | the crescents, sky, ribs and lens read as rendered at full frame; the road reads flat and the lens is drawn at 12% (V17) |
| 28 | yes | the limiter (strobe of the line and strip, road glow, white pipe) and the upshift ring each have their own behaviour; static under 0.2; no race panels; the real display has no shift light (departure) |
| 29 | yes | the logo zone follows `input.logo`; `housing::default_for` `Some(false)`; red default; the dusk clouds kept; colours from roles or named world-light constants |
| 30 | no, reported | v1 was coded before its board (TJS, 28 Nov 07:08); rounds 6 to 11 changed sizes in code with no recorded Penpot pass (V16) |
| 31 | yes | page and board v6 ids in `README.md` and at the top of this handover; five boards (four states and rain) |
| 32 | no | `sky.png` (ComfyUI) and `assembly_0.png` (Blender) are used, with recipe, seed and licence in `ASSETS.md`, but no master file name column |
| 33 | no | the runtime files are in git; the v6 Blender masters are not on the Drive ("Assets and masters") |
| 34 | yes | every local GPU job under `gpu-lock`; ComfyUI and Blender on the cloud lane; spend above; no pod of this thread up (`cloud status`) |
| 35 | no, reported | no direction-check decision with DC answers was recorded at the time; the v6 rounds and TJX's choices, quoted, stand in ("Direction check") |
| 36 | yes | `index.html` generated by `preview-export` |
| 37 | yes | 5341 frames, receive-to-present 0.774 / 2.840 ms (met), CPU per frame rows ("Live bench"); the sequence shows no flicker (digits held, `motion` no stalls) |
| 38 | yes | findings and yes/no only; measurements against fixed thresholds |
| 39 | no | every line V1 to V26 is answered with evidence; V4, V5, V13 no (one run, reported); V6, V8, V10, V12, V16, V17, V18, V23, V25 no |
| 40 | yes | the panel ran once on 9ad7f60, the checker once over every finding; "Review panel" below; `REVIEW PANEL AmgMbuxSuperscreen` posted before the merge |
| 41 | no, reported | KPR1 to KPR5, KPR7 ("Review findings") |
| 42 | no, reported | AHP1, AHP2, AHP3, AHP4, AHP8, AHP10, AHP12; AHP11 partly NOT ASSESSED |
| 43 | no, reported | OOP3, OOP8, OOP9, OOP11 |
| 44 | no, reported | DGM1, DGM2, DGM3, DGM5, DGM11, DGM14 |

## Review panel (30 Nov, on head 9ad7f60; checker 1 Dec)
Six seats at once, each a fresh project agent with the brief of `fh6-visual-review`'s `references/panel.md`: the design director (`hmi-design-director`, hat 3B), HMI/UX (`hmi-ux-lead`), the research scout (`research-scout-lead`), the technical artist (`tech-artist-lead`), Rust systems (`rust-systems-lead`) and QA (`qa-release-lead`); then the checker (`review-panel-checker`) once over every finding. Each seat's answers are in `mockups/AmgMbuxSuperscreen/review/panel/<seat>.md` and the checker's in `checker.md` (git-ignored; the substance is copied here). The checker stopped on the plan's weekly usage limit and was resumed with the same brief and one added note (the head had moved to 9d35805, judge against the seats' evidence and say where 9d35805 changed it); no seat was rerun or re-briefed. The Rust systems seat reported its own slip: its `cargo test -p fh6-clusters amg_mbux_superscreen` also ran one golden render on the RTX card (nothing written; the checker confirmed the tree clean). Findings and yes/no only.

**The lines each seat answered no or NOT ASSESSED:**
- Design director: 22, 27, 42, 43; V10, V16, V17, V18; AHP1, AHP2, AHP3, AHP4, AHP10, AHP12; OOP3, OOP11; TV1. NOT ASSESSED: V19, AHP7, AHP11, OOP4.
- HMI/UX: 22, 23, 43, 44; V4, V5, V6, V8, V10, V12; DGM1, DGM2, DGM3, DGM14; TV1. NOT ASSESSED: OOP6.
- Research scout: 25, 42, 44; V13, V14, V16; AHP1, AHP2, AHP3, DGM11; TV1. NOT ASSESSED: AHP7, AHP11, DGM15.
- Technical artist: 27, 30, 32, 33, 41, 43; V17, V18; KPR1, KPR4, KPR5, KPR7, KPR8, KPR9; AHP12; OOP3, OOP11; TV1, TV6. NOT ASSESSED: OOP4.
- Rust systems: 5, 6, 17, 41, 43, 44; KPR2, KPR3, KPR5, KPR7, KPR9; OOP9, OOP11; DGM4, DGM6, DGM11, DGM14. NOT ASSESSED: 11, 19, DGM15, TV6.
- QA: 13, 34, 35, 39, 40, 41–44; V21, V25; OOP9; DGM4, DGM11, DGM14. NOT ASSESSED: V26, DGM12, DGM13, DGM15, TV1, TV6.

**Findings, the checker's answer, and what was done** (C = confirmed, P = confirmed in part, N = not confirmed):

| # | Finding (seats) | Checker | Done |
|---|---|---|---|
| 1 | The gear strip dark on limiter frames 27–29 while the horizon line is lit: the N→3 change counted as an upshift (director, Rust, QA) | C | Fixed in 9d35805: the strip holds off only after a shift between forward gears (`strip_hold`); the 9d35805 sequence shows it lit from frame 27 and off over the entering 4 on 42–44 |
| 2 | A rebuild or a show replays the gear entry, the ring and the fill sweep; gear 10 untested (HMI/UX, Rust, QA) | C | Fixed in 9d35805: a fresh frame or a gap of `RESUME_DT` or more snaps the gear (`HeroGear::snap`), the fill and the rev, and starts no ring; the `M` moves left for a two-digit gear. Reported: no test or render of gear 10 |
| 3 | The user's display font never reaches the dash: `draw()` read the painter's role (Rust) | C | Fixed in 9d35805: the numerals take `input.fonts.display` |
| 4 | Plain fades over the optional slab (OOP11): dish, crescents, G and strip halos, lens (director, technical artist, Rust) | C | Dish fixed in 9d35805; crescents' levels, the G dot's halo and trail, the strip's halo and the lens through `bezel::level_alpha` in the commit after it |
| 5 | The crescents lead and outlast the speed in the squint view (director, HMI/UX) | C (the gear is brighter per pixel) | Reported, not changed: the crescents' brightness is TJX's round-7/8 choice ("Crescent depth pass", the director's round 8 brightness targets); lowering them reverses that |
| 6 | The shift cue is a 94×5–6 px strip the blind reader never saw (director, HMI/UX, scout) | C | Reported: the real display has no shift light; the limiter cue is TJX's (rings and road glow, a thin strobing line and strip: "only thin strips flash"); a 40 px shift symbol is not added |
| 7 | The rpm zone cannot be read without the digits; no limiter mark in the tunnel (HMI/UX, director) | C | Reported: a fixed limiter ring is a design change for a Penpot pass |
| 8 | The crescents carry little information (throttle 0.8–1.0) (director) | P | Reported with 5 |
| 9 | "mph" and the rpm "00" under 4.5:1 (HMI/UX) | C | "mph": a deeper and wider pool in 9d35805 (re-measured under "Closing review"); "00": reported, it is a static part held at the cap |
| 10 | The `M` drawn in N and R (HMI/UX) | C | Fixed in 9d35805 |
| 11 | The gear 30–50 px from the game's console at the scrim's edge (HMI/UX) | C (default scrim only) | Reported for the real-game check |
| 12 | The logo zone's Name and Both modes not rendered (HMI/UX) | P | Reported: the code follows the zone; no render with a custom name |
| 13 | Red as structure against `modern-digital.md` (HMI/UX, director) | C | Reported to the coordinator: the family spec needs the AMG exception the catalog already gives |
| 14 | Flat parts: the road, the Engine data disc, the hairline scales, grey ribs; `asphalt_gain` 3.0 (director, technical artist) | C | Reported: a Blender pass (road gain, an Engine data lens) after the merge |
| 15 | The road never converges; black wedges at the vanishing point (director, technical artist) | C; the crosshair through the lens rim N | Reported with 14 |
| 16 | The rings over the sky are a faint overlay, weaker than v4 (director) | C | Reported |
| 17 | The scale fills bloom into blobs (director) | P | Reported |
| 18 | One key light at −115°, nothing moves between 02 and 04, the right crescent mirrored (director, technical artist) | C | Reported with 14 |
| 19 | The G-Force lens a flat grey pill at 12% (technical artist) | C | Reported with 14 |
| 20 | Code before the boards; rounds 6–11 without a Penpot pass (director, scout, technical artist) | C | Reported (line 30, cannot be fixed afterwards) |
| 21 | `RESEARCH.md`: dead MBUSA links, unlinked sources, stale text, the speed lines and second-unit box marked "matched" (scout) | C | Fixed in 9d35805 |
| 22 | The research charts and the W214 reference copy are not in the worktree (scout) | C | Reported: they live in the session's scratch and the Drive folder, not in git |
| 23 | The maker not named by the cold reviewer (director, scout) | C | Reported (V13, one run) |
| 24 | Code values instead of measurements (ring count, lean, the 66° arc) (director, scout) | C | Reported |
| 25 | The five-golden notes and the reuse inventory written only at closing (director, scout, technical artist, Rust) | C | Reported (lines 41, 42) |
| 26 | No extreme-car tests; the sibling note incomplete (scout, Rust, QA) | C | Sibling note fixed in 9d35805; tests reported |
| 27 | A local `smoothstep`; `snap` unused (Rust) | C | Fixed in 9d35805 |
| 28 | Hand-written bpy, not the hero library, no reason given (technical artist, Rust) | C | Reported: the tube's ribs and road are one perspective scene the library's `Part`s do not cover; the reason is now written here |
| 29 | Stale or unused: the recipe's `CRESCENT`, `rain_streaks`, `metal_brushed`, `LIGHTS[1]`, "seven" plates (technical artist, Rust) | C | "Eight" plates fixed in `RESEARCH.md`; the rest reported |
| 30 | `metal_brushed` unvetted and coarse; the sky wrap ghosts two cloud fields (technical artist) | C; Rust's KPR8 yes N | Reported |
| 31 | No 1:1 check of the raw SDXL output recorded (technical artist, Rust) | C | Reported |
| 32 | No master column in `ASSETS.md`; v6 masters not on the Drive; metal 1024 px (technical artist) | C | Reported |
| 33 | Evidence and handover from 78c2196 (Rust, QA, scout, technical artist) | C | Renders and the live bench rerun at the final head; the "Live bench" and "Closing review" sections now cite it |
| 34 | No GPU time for the dimmed state; no parked scaffold run (Rust, QA) | C | Parked scaffold run added; dimmed GPU time reported (preview-export has no parked state) |
| 35 | The matrix row lacks idle_rpm, velocity, puddle, timestamp (Rust, QA) | P | Reported: `dash_gates` G2/G3 pass on the row as it is; no gate scenario turns rain on (a shared test file) |
| 36 | Shared code changed with no recorded approval (`review.rs`, preview-export) (Rust) | C | Reported to the coordinator |
| 37 | The `mod.rs` header out of date (Rust) | C | Fixed in 9d35805 |
| 38 | The logo copied every frame (Rust) | P | Fixed in 9d35805 (compare first) |
| 39 | No test calls `update()` (Rust) | C | Reported |
| 40 | A 19 px G-Force area flashing at 12 Hz (Rust) | N | None: the dot moving, not strobing |
| 41 | Closing lines 34, 35, 40 open (QA) | C | 34: no cloud pod of this thread is up (`asset-forge cloud status`); 35 reported; 40 is this section |
| 42 | `CLUSTER_PROMPT.md:246` says the opposite of `docs/goldens.md` on lavapipe (QA) | C | Reported to the coordinator (a shared file) |
| 43 | "golden_images 75 passed" compared nothing on the card (QA) | C | The dash's goldens are now written and checked on WSL lavapipe ("Goldens") |
| 44 | Summary lines 41–44 no (all) | C | Reported through the items above |
| 45 | The checker's own: the Rust seat's command rendered a golden on the card (checker) | — | Noted above; nothing written |

## Car-aware revs adoption (2026-12-15)

Branch `claude/revs-adopt-11` (the coordinator, relaying TJX's order: the shipped dashes adopt car-aware revs, merged at 8cf4f0a3). The dash's marks now follow `Signals::shift_rpm`, `limiter_rpm`, `on_limiter`, `top_gear` and `no_shift_cue` (the rev-limiter spec, `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`); the form is unchanged (the golden rule: no device the reference lacks).

- The rings are full at `limiter_rpm`; the gear strip lights steady from `sig.shift_rpm` (120 rpm release, off under `no_shift_cue`) instead of a fixed 8% fill window; the horizon line, the strip's strobe, the white-hot tunnel and the rpm underline key on `sig.on_limiter`, not on time past the shift; the hero gear pulses on the limiter itself.
- Form unchanged. Goldens: none rewritten (lavapipe check passes; the changes are under four grey levels).
- Owed (spec 6.x form items, not done): the two-part ring map; the near-ring heat and road glow are not re-anchored to the shift point.
- Shared code in the same pass (commit 374b7f35 and the fmt pass after it): a learned or limiter-only shift point is capped at `0.985 x limiter - 120 rpm` (`fh6_kit::auto_shift_cap`), so a steady shift state always comes before the limiter state; a profile or OSD Manual shift point keeps the driver's number (0.985 clamp only), and the 0.97 fallback is unchanged. `ShiftLights::update_split` shows no stage and no shift lamp under `Signals::no_shift_cue` (RL17) but still strobes on the limiter; `LimiterCue` is not gated by it (the limiter still shows).
- Owed, not done in this pass: the Penpot before/after board (step 2 of the Project Lead's order) and Lead · Design's R0 on the adopted dash; the six-lead review panel did not run on this change. PorscheAnalog's adoption belongs to its rework branch `claude/rework-porsche_analog`.
- The telemetry matrix row is unchanged: the gate probes packet inputs, and the dash reads the same ones (`limiter_rpm`, `shift_rpm` and `on_limiter` come from `max_rpm`, `rpm`, the car's profile and what was learned); `dash_gates` is green.

## Limiter style (2026-12-22)

Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The horizon line and the gear's strip take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished:** it can only be reached by editing `config.json` (the OSD offers Strobe and Breath), and in Steady it differs from the shift point by two thin lines and by colour. The Project Lead split the work on 2026-12-22 (07:14 UTC): this part is the setting only; the limiter's new look comes in part 2, with its board, Lead · Design's R0 and this dash's change panel. This part goes without an R0 only if every held limiter frame in Strobe and Breath equals `main`'s.

## The shift look, and the limiter look through a bounce (2026-12-22)

Branch `claude/limiter-held`. Lead · Design's R0 of the car-aware revs (2026-12-22 11:03 UTC) said no to this dash and gave one fix for both faults: "the rings turn pale and the inner edges of the two crescents light up from the shift point on, steady, together with the line under the gear"; its picture counts as the board (`D:\FH6\orchestrators\reviewers\revs-adopt-r0\review_lead-design\superscreen_shift_now_and_asked.png`).

- **`Drive::pale`** is the one switch: from the shift point on (never in the top gear, RL17) and while the limiter look holds (`Signals::limiter_held`, half a second past the last limiter frame, or until the revs fall more than 10% under the limiter). It drives the pale rings (plate and procedural), the crescents' white light pipes and the strip under the gear. **`Drive::heat`** is full with it, whatever share of the limiter the car's shift point is, and `hot_from` keeps at least two lit rings in the pale zone.
- Only the horizon line and the strip under the gear strobe, on the limiter itself. In Breath and Steady they run on through a bounce (`Signals::limiter_light_on`).
- The rings stay at the peak of the bounce (`Signals::light_rpm`); the rpm figure shows the revs as they are.
- The road's light and the rpm underline hold too, so on a bouncing limiter nothing but the two thin lines changes.
- This partly answers item 4 of `TASK.md`: the shift look now covers 402 x 207 px instead of 96 x 6. The limiter's own look is still two thin lines, and comes with part 2 of the limiter style.

## Limiter look (2026-12-22)

Branch `claude/limiter-look-screen` (PR 242), by the coordinator. Until now the limiter was two thin lines, and Lead · Design's R0 of the car-aware revs asked for a picture of its own for the shift and for the limiter. This section replaces what the two above say about the horizon line and the strip under the gear. What changed in the code is the last entry of `HISTORY.md`.

- **Shift:** the near walls turn pale, the crescents' inner edges and the strip under the gear burn white, steady. The gap between the tube and the crescents stays black. In the top gear nothing says shift.
- **Limiter:** all of that turns the alarm red and holds for half a second after the last limiter frame. The gap fills with red dots, and in one cell a side, at 9 and 3 o'clock, a white light flashes as the driver chose: strobe, breath or steady. The horizon line no longer says anything about the revs, and the gear stands still.
- **What flashes:** the two white cells, a core of 9 x 32 px that fades inside a black bed of 18 x 42 px. Lit against dark they read 9.2:1 at the glance gate, and 2.7:1 against the red dots beside them. No red pixel in or beside them changes.
- **Flash audit, 192 frames at 60 Hz:** 981 px on the held limiter, none of them red, against 2,000 before. In bounces of 3, 5 and 8% it is 2,600, 2,379 and 2,725 px, against 7,054, 6,830 and 7,216. All but the two cells is the rolling figures and the live arcs, as before; in Breath and Steady 9 px are left on the held limiter. The 3% bounce keeps its old no from the height of an rpm figure (50 px against 42), the fall from the limiter its old no from the figures and the arcs.
- **Light of the whole frame:** rest 26.8k, build-up 29.4k, shift 35.9k, limiter 32.6k lit and 31.9k dark. The shift is the brightest.
- **Glance gate:** gear 12.7:1 at the shift and on the limiter (11.4 in the top gear), speed 6.3 to 7.0:1.
- **The gear's sign on the limiter** (RL20): the red strip under it, 9 px high, reads 3.2:1 at the glance gate on black.
- **GPU at 3840x2160**, release build of 80936b3d, whole card, highest of three runs: idle 0.398, cruise 0.429, redline 0.495, drift 0.433, rain 0.431, held shift 0.481, held limiter 0.496 ms. Limit 0.5 ms. In the 60-frame sequence, where every frame is drawn once, p50 is 0.430 and the dearest frames, 28 and 29 at the end of the pull, read 0.499 to 0.501 (0.493 before the panel's fixes). A few runs show single frames of 0.75 to 0.94 ms. They are the PC's, not the dash's: over 15 passes it was six of 900 frames, at another place each time (46, 35 and 37, 34, 22, 48), so another program had the card for a moment (`_times/who.txt`).
- **R0:** the drawing passed on 2026-12-22 at 16:03 UTC with five yes and one term, met here: no red pixel may flash. It is in `D:\FH6\orchestrators\reviewers\limiter-style\board\superscreen\review_lead-design\FINDINGS.md`.
- **Frames:** `D:\FH6\archive\limiter-look\_screen_fixed\AmgMbuxSuperscreen\` (stills, `revs_motion`, `_breath`, `_steady`), before and after as one sheet in `_screen_fixed\_sheet_after_panel.png`. The frames the panel saw are in `limiter-look\AmgMbuxSuperscreen\`.
- **Goldens:** `AmgMbuxSuperscreen_03_redline_strobe`, the one with the limiter in it, changes and is drawn again on lavapipe after Lead · Design's yes to the frames after the change panel. The other pictures are unchanged.

## Change panel: limiter look

Change panel for PR 242 on 46b25fed (the dash's code is the same on 63e4785f), 2026-12-23: three seats once (hmi-design-director, hmi-ux-lead, rust-systems-lead), no separate checker (the Project Lead's rule for a change); orch-supercar opened the evidence of each finding. A fresh reader named the state and the gear right on all eight glance pictures. Answers and findings: `D:\FH6\orchestrators\reviewers\limiter-style\panel\superscreen\ANSWER.md`.

- **Fixed before the merge:** the gap's black ground lay on the crescents' four tips and cut them; it is under them now and ends where the gap closes (row 1), so the red line on the crescents has its glow again (row 2). Every red dot has the light of its own angle and the gap ends without an edge: 5 of 255 at the last dots, 48 before (row 3). A cell is the shared lamp core (`LimiterLamps::draw_core`) instead of a flat block with a notched edge; it is 9 x 32 px with a sigma of 1.3, a little smaller than the panel's 9.2 x 33 and 1.35, because with those six red pixels at each cell's round ends still changed (row 4). The strip under the gear is 9 px high on the limiter: 3.2:1, 2.3:1 before (row 5). The crescents' glow follows the slab, the shift light is never darker than the build-up on a driver's own palette, and the cells start lit when the dash comes back on the limiter (row 6). `RESEARCH.md`, the family page and three comments describe the limiter as it is (row 7).
- **For every strip dash:** `assert_strip_on_the_limiter` tests the top gear's bounce again.
- **Reported, for board v7:** section 2 of the answer, now in `TASK.md`. The question in section 3 (does the walls' heat count as a build-up stage in the top gear, RL17) is Lead · Design's; `main` has it already.
