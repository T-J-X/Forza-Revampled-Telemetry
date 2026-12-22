# HANDOVER: Dash · AmgMbuxSupersport (catalog row 49)

**Thread / branch:** "Build AmgMbuxSupersport dash", `claude/project-thread-yw1el9`, draft pull request #21  **Date:** 2026-11-29 to 2026-12-01  **Result:** closing review done, merging by rule 16

The AMG-only Supersport menu of the second-generation MBUX driver display (AMG GT C192, SL R232) in its blue colourway, rebuilt 1:1 from the real screen and taken further with telemetry-driven ideas. Findings and yes/no answers only; there are no scores in this file.

## What was built
- **Research:** [RESEARCH.md](RESEARCH.md): the deliberate changes, what the photos and the owner-video frames show (the tunnel, the mirrored inside-to-outside rev scales, the fire walls, the jets, the outer torque and power arcs, the orange gear with its rolling strip), the five-golden inspection, the kit and prebuild reuse gate, the sibling check and the scale pre-flight across car specs.
- **Board:** Penpot page `07 · AmgMbuxSupersport`, board v4 (4 states and the motion board; IDs in [README.md](README.md)). Its artwork is generated from the same geometry model as `geom.rs`.
- **Dash:** `geom.rs` (the zone table, the measured rev-scale map `RevScale`, torque from power, the wedge-row maths for the halftone) and `mod.rs` (the `Cluster`).
- **Asset recipe:** `tools/asset-forge/src/recipes/amg_mbux_supersport.rs`: an SDXL panorama of layered ridges screened into filled hill silhouettes (the ridge-line sprite was dropped at the closing review: it read as a line trace), then a Blender relief of the tunnel through the hero library (anodised wall panels, raised ribs, polished frame rim, floor with lane rails, the arc rails) at the three key azimuths.
- **Matrix:** the dash's row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Telemetry
- **Read as they are:** rpm (current, idle, limiter), gear, speed, throttle, power, boost (engine page), the race flag, the car ordinal (resets the peaks).
- **Derived:** torque from power when the packet's torque reads 0 (τ = P·60 / (2π·max(rpm, idle, 500)), labelled `MODEL` on the dash); the horizon's roll and lift and the virtual light from the smoothed lateral and longitudinal G; the distance driven (lane dashes) from the speed.
- **Torque field:** the packet's `telemetry.torque` (decoded in 985485a) is not read: it is unverified against the game and its unit is not stated, so the dash always shows the torque derived from power, labelled MODEL.

## Assets and masters
See [ASSETS.md](../../../../../assets/clusters/amg_mbux_supersport/ASSETS.md). Masters on Drive `FH6 WheelDash v2 - 4K Masters\amg_mbux_supersport\`: `hills_raw.png` (6144×2560 SDXL panorama), `hero_amg_mbux_supersport_tunnel\` (beauty_0..2 at 2880×1120, normal, height, depth, AO), `board_v1..v3\`, `prebuild\`, `references\`.

Prebuilt kit: `fire_jet_band` (the jet's glow body) and `horizon_haze` (the glow at the tunnel's end) are used; `fuse_line` and `flame_front_loop` were rejected at 1:1 (RESEARCH.md, KPR5) and `fuse_sparks` is not used (the sparks are two primitives each, cheaper than a sprite atlas and as clean at their 2–4 px size); `blue_perforated_panel` is a master only.

## Direction check (2026-11-30, first build after the perf round, head 95a20ac)

Run as `fh6-visual-review` steps 1 to 6 with the six-lead panel (TJX, 2026-11-29). Expectations frozen first in `mockups/AmgMbuxSupersport/review/expectations_dc.md` (2026-11-29, before the first renders were opened); cold look in `review/dc_cold_look.md`; measurements in `review/dc2/` (before the fixes) and `review/dc2fix/` (after); the cold reviewer's, the design critique's, each seat's and the checker's text in `review/dc2/` (`cold.md`, `critique.md`, `seat_*.md`, `checker.md`).

**Decision: go with changes.** The layout matches the real display in all four reference photos, both ways round, and the cold reviewer named the maker; the misses were light, legibility, OLED care and behaviour, each fixable inside the concept. The fixes below are done; the ones marked "board v5" go on the Penpot board first (TJX: board first, even for small moves).

**DC lines**
- V1 yes: `expectations_dc.md` was written before the first build's renders were opened.
- V2 yes: `dc_cold_look.md`, with the composite, its mirror and the luminance view; each rejection pattern checked against a named crop.
- V3 yes: one `cold-reviewer` run, seed 4921, logo zone masked (`mockups/blind/4921/`); each finding is below with what was done.
- V4 yes: first the speed "118", second the gear "4", third the orange walls (`cold.md` item 1). No shift light by design (deliberate change 8).
- V6 yes after the fixes: gear 9.4–12.1:1, speed 12.5–13.3:1, torque 4.5–5.8:1, power 6.3–6.9:1 over the cockpit composites of all four states (`dc2fix` glance lines). Before: torque 3.4–3.8:1 and power 3.5–4.4:1, no.
- V10 yes: in the squint views the labels go first, then the arcs; gear, speed and walls stay to the end (HMI/UX seat; design director yes, under 97% sure).
- V13 yes, hedged: "don't know. The tunnel with mirrored rev scales and torque and power side bars looks like a Mercedes-AMG-style display, but I am not sure from A.png alone." Not fully blind (section 8 of the skill: subagents read AGENTS.md).
- V14 yes on layout, geometry and colour (research scout's measurements on 1:1 crops): mesh r 195; scale 0→1 52 px, 1→2 52, 2→4 75 (expected 74.3), labels 0 1 2 4 6 9; red from 7,650 rpm; idle wall just inside "1", 02 between 4 and 6, 03 at the 9; gear cap 150. F3, F8, F10 were not measured at this point.
- V15 no before, fixed: the masses matched both ways round, but the light did not (the real floor and frame rim are the brightest masses, the walls dark navy). Now a radial multiply darkens the centre and the top, a cyan rim lights the frame and the floor rises with speed (`dc2fix/ref_sheet_fix.png`).
- V16 no before, fixed in part: every zone sits where board v4 puts it; the render had lost the board's lit rim, bright floor and dark interior, now restored. Richer than the before render (`dc2/before_after.png`).
- V17 no: the tunnel's materials cannot be named at glance scale (smooth blue panels, thin ribs), and the key-light swing barely shows (mean dE 0.45 between 02 and 04). Carried to board v5 with the halftone (below).
- V20 no before, fixed: the speed's bloom left the envelope (9,747 faint px outside it +40 px in 02); the speed is now drawn outside the bloom layer: 0 px in 01, 02 and 03.

**Findings and what was done** (panel items are the checker's numbers in `checker.md`)
- Halftone crawled at 30 Hz on the limiter (6,711 px a side): the dot screen is now fixed in the tunnel and the wall only reveals it. Left: the wall itself moves 2 px with the data's 50 rpm bounce (1,115 px a side at 30 Hz, 5% of a 10-degree field, no strip; the red share is the wall's red tips). Panel 6, checker 59.
- Red gate hidden under the walls on the limiter, and lit a frame early from the wall's 0.5 px slack: the gate, its ticks, its numerals and the unit are drawn over the walls, and its state comes from the rpm with 150 rpm of hysteresis. Panel 4, 5, 37.
- Gear strip: the outgoing gear lay over the new one (f42–f44) and the morph took 13 frames: the neighbours roll in from half way, the roll takes 0.1 s, the strip shows 0.5 s, dimmer. Panel 7; cold reviewer ("2 3 4" read as one number).
- Wall dipped about 460 rpm under the data after the upshift: the wall never passes its target (reset when the spring crosses it). Panel 8.
- Static parts over 0.20 ("mph" and its shelf, `M`, the zero bars, the passed "0"/"1" labels at the mesh, the peak tick): all at the static level now; passed scale marks fade to 0.3 a little behind the wall. Left over the cap: only strokes the live gear and torque value share (explained). Panel 9.
- Torque and power values under 4.5:1: lifted towards white and a touch heavier; 3-digit values ride the fill down to −7°. Arc-top numeral cap 18, "MODEL" cap 12. Panel 10, 11, 36.
- Speed's shadow disc above the tunnel: clipped to the tunnel. Panel 2.
- Black fills over the overlay's clear pixels (top shade, haze): the top shade is a coverage-keeping multiply; the haze, the horizon hairline, the upshift rings and the sparks are pure light (no coverage). Panel 1, 3, checker 58.
- Hard flat top edge: feathered into black over 50 px. Panel 35, cold reviewer.
- Sparks read as decimal points: tapered streaks without a round head. Panel 34, cold reviewer.
- Pause and OSD-close guard was dead code (host caps dt at 0.1 s): the gap is now 0.09 s, as the siblings' `RESUME_DT`. Panel 14.
- Unverified packet torque shown live: the torque is always the model's (labelled MODEL). Panel 19; RESEARCH.md and the matrix say so.
- Peaks kept the old unit: reset on a unit change. Panel 22. Floor ribbon under 1 px: every band is at least one device pixel. Panel 23. Silent load failures: a warning at start-up. Panel 52. `allow`s now carry their reason. Panel 53. Scale numerals follow the user's font. Panel 54.
- Gear "10" against the `M`: the tag moves right for a two-digit gear (not confirmed by a render; panel 15).
- Matrix and gate: `idle_rpm` in the row with a `DASH_SCENARIOS` row that reaches it ("lugging under the idle, power on"); `boost` is not in the row because no gate scenario picks the engine page (the note above the table says so). Panel 21.
- Documentation (RESEARCH.md, README.md, the recipe's comments): palette, status and gaps, sibling table, pre-flight table, reuse records, constants' sources, edge cases, the always-lit real gate and the G-force page logged as deliberate changes. Panel 20, 25, 29, 38, 40–46, 48.

**Carried forward** (each to the closing review)
- Board v5 (Penpot page `07 · AmgMbuxSupersport`, boards `v5 · 01 idle` 545af598-83ec-8012-8009-0652c4b5b9e9, `v5 · 02 mid cruise` …06527b952450, `v5 · 03 redline` …0652d581089b, `v5 · 04 drift braking` …0652ec434f48; export of 03 in `mockups/AmgMbuxSupersport/board/v5_03_redline.png`), then code, done: the dot screen on the tunnel walls and floor as on the real display (panel 31), and the red gate always lit as on the real car, full once the rpm is in it and at 0.8 below (panel 46). Still open for the closing review: materials that can be named and the key swing (V17, panel 30); the hills reading as line traces (panel 33).
- The right arc sits over the game past the scrim's edge in the cockpit composite (panel 16): fit to check in the closing review.
- The base-hue colour badge (panel 13); the G-force page's values (panel 42); the 1:1 vetting of the bespoke outputs (panel 29); Cycles speckle on the swing keys (panel 49); the Drive masters' mixed set (panel 47).
- Cannot be fixed now, reported: the reuse gate ran after boards v1 to v3 (panel 27); 6b1ad61 changed the look without a Penpot pass (panel 28); three merge commits on this branch were authored by Claude before the TJX identity was set (bd4336e, 2515e3c, ca7e36d; panel 24).
- For the coordinator: CLUSTER_PROMPT.md:246 says goldens on the card, against the lavapipe rule (panel 55); the unused prebuild files came from main's e59abb1 (panel 26).

## Performance (RTX card, `preview-export --cluster AmgMbuxSupersport`, 4K, median of the timed frames)
- First build: 1.2 to 1.9 ms GPU per state. After the first round (rect gradients for the tunnel light, one bloom layer): 0.41 to 0.64 ms, sequence p99 0.66 ms.
- Cost per part, measured by switching each part off in turn (redline state, 0.636 ms): the tunnel 0.29 (its light fill 0.068, the crossfade plate about 0.08, the top shade 0.03, the hills 0.027), the bloom layer 0.085 in every state, the four plasma ribbons 0.073, the walls 0.047, the floor 0.05, the halftone dots 0.03; scales, arcs, numerals, horizon and logo near 0.
- Cause: a polygon costs its point count on every pixel of its box, so the 58-point ribbons and 50-point walls were the dear parts, and the full-plate draws paid for empty plate.
- Fix: the ribbons and walls are chains of butt-ended tapered lines (each costs its own small box; round joins were tried first and doubled the bloom, because every draw adds its light to the bloom buffer); the plate draws cover only the relief's extent; the tunnel light skips its transparent centre; the floor has 8 points and its rim is drawn edge by edge; the upshift rings stop where they leave the top clip.
- Now: 01 idle 0.337 ms, 02 mid cruise 0.426, 03 redline 0.458, 04 drift braking 0.442; sequence p50 0.447, p99 0.465 (budget 0.5). The look is unchanged within the golden tolerance (03 against the earlier render: 0.30% of pixels over dE 3, `mockups/AmgMbuxSupersport/review/perf/03b/`).
- After the direction-check fixes (radial multiply in place of the additive tunnel light, the cyan rim, the feathered top, the gate drawn over the walls, the speed outside the bloom layer), on dfa3c0c: 01 idle 0.336 ms, 02 mid cruise 0.428, 03 redline 0.458, 04 drift braking 0.442; sequence p50 0.447, p99 0.464. One earlier run of the same fixes without the feather read 0.330 to 0.358 ms (p99 0.435); a repeat did not reproduce it, so the higher numbers stand.
- With board v5 in code (the two dot screens: about 150 thin bars; the always-lit gate): first 0.367 / 0.465 / 0.487 / 0.473 ms, sequence p99 0.501, over the budget. The floor's glow then became a rect (its gradient is clear outside the floor; the 8-point polygon cost its points on every pixel of the floor's box): 01 idle 0.359 ms, 02 mid cruise 0.453, 03 redline 0.479, 04 drift braking 0.465; sequence p50 0.471, p99 0.485 (budget 0.5).

## Changes from the real display and from the brief
- No bottom band (fuel, range, time, temperatures, telltales, the R N D P stack) and no assistance icons: no telemetry. The space goes to the logo zone.
- No maker's mark: the logo zone shows the car's brand or the driver's custom name.
- No upshift strip (TJS 09:52); the shift cue is the walls in the red gate, which burns steady. Nothing strobes. (Until 2026-12-22; see "Limiter look" below.)
- Speed bolder and larger than the real thin numeral (TJS 09:12).
- `M` tag in the palette's primary, not literal yellow.
- The catalog brief's round rev counter with wings is the first-generation display; the second generation (the target) is the tunnel, so the tunnel wins (CATALOG: "where the frames and this brief disagree, the frames win").
- Added (own ideas): the plasma ribbon, the sparks, the load-lit hills, the g-driven horizon, the upshift light rings, the lane dashes driven by distance.

## Visual review (closing review, 2026-12-01, on 1c48c7d)

Measurements in `mockups/AmgMbuxSupersport/review/closing/measure/` (glance, flash, motion, static, stretch, gear change); the skill reviews in `review/closing/skill_*.md`; the cold reviewer in `review/closing/cold.md`.

- V1 yes: `review/expectations_dc.md`, frozen before the first renders; not edited since.
- V2 yes: `review/dc_cold_look.md` (composite, mirror, luminance view, each rejection pattern on a named crop).
- V3 yes: one `cold-reviewer` run at this review point, seed 5307, logo masked (`mockups/blind/5307/`); its findings are answered below.
- V4 yes: "first the speed 118, second the amber gear 4, third the two glowing orange arcs". No shift light by design (deliberate change 8).
- V5 no, fixed afterwards: gears 8 of 8 and speeds within 1 mph on every frame (`blind_key_5307.txt`), the zone right on the idle, high and mid frames, but on the three limiter frames (28, 42, 30) "high or limiter (I can't tell which)". Cause: with the gate always lit (0.8 at rest), being in it changed too little. Fix: inside the gate the red end now burns with a wide steady glow (`draw_scales`, gate pass). Not re-read (a blind read runs once).
- V6 yes for the data: gear 9.4 to 12.1:1, speed 12.5 to 13.8:1, torque 4.5 to 5.8:1, power 6.3 to 6.9:1 in all four states. No for the static unit legends ("lb ft", "hp" 2.1 to 2.2:1, "x1000/min" 1.5:1, "mph" 3.6:1): they never change, so they are held under the OLED static cap of 0.20 relative luminance; at their size the blur leaves them at about 0.06, and 4.5:1 cannot be reached without breaking the cap. Made larger (24, 22 and 16 px caps) and moved onto black; reported as a trade-off (rank 5 legends; the figures they label all pass).
- V7 yes: in the squint views the walls in the gate (with the burning red end), the walls below it and idle differ plainly; there is no strobe.
- V8 yes: dynamic readouts' caps are speed 74, gear 150, values 28, scale numerals 17.7 and up, arc-top 18; strokes that carry information are at least 1 device pixel (`band` clamps to `device_px`).
- V9 yes: the limiter-hold flash map marks no digit; the power value is placed by its held number (it moved 1 to 2 px a frame before).
- V10 yes: labels and the arcs fade first in the squint view; gear, speed and walls stay to the end (HMI/UX seat at the direction check; unchanged since).
- V11 yes: static p95 0.165; the only areas over 0.20 are strokes the live gear and the live torque value share (269 and 26 px), explained.
- V12 yes: the red gate reads by position and its ticks in every `cvd` panel (DGM8 yes); the colour badge for the base hue is a finding (below).
- V13 no, reported: "don't know" (the direction-check run named Mercedes-AMG, hedged). Not fully blind (skill section 8).
- V14 yes on layout, geometry and colour at the direction check (research scout's 1:1 measurements); F3 (lane lines) is now drawn; F8 and F10 match the Geom table.
- V15 yes: the masses and the light now match (dark interior, lit rim, bright floor front), both orders (`review/dc2fix/ref_sheet_fix.png`).
- V16 yes: board v5 against the render, every zone in place (`review/dc2fix/board_vs_render.png`, `board/v5_03_redline.png`); richer than the before render.
- V17 no, reported: the tunnel's anodised panels and brushed ribs read as panels and lines at glance scale, and the key-light swing is small (design critique TV3, panel 30). A stronger Blender pass is the fix; not done in this thread.
- V18 no, reported: as V17; the materials checks that apply (lit objects, one key light, no faint textures on vectors) are yes except "the material can be named".
- V19 NOT ASSESSED: the dash has no glass.
- V20 yes: 0 px outside the envelope plus 40 px in 01, 02 and 03; no rectangle edge or haze in the stretched views; the corners are off.
- V21 yes: the walls follow the data within one frame and never pass it (reset when the spring crosses the target; the deadband holds them only through limiter dips under 120 rpm inside the gate); `motion`: no stall.
- V22 yes: `flash --frames 30-41`: the 10-degree field and the strip height pass; the only flashing areas are the lane dashes at 6.7 Hz (the distance driven, 79 px each) and 16 px of red; no wall flicker (it was 6,711 px a side at 30 Hz at the direction check).
- V23 yes: frames 41 to 48 at 1:1 (`measure/gear_change_41_48.png`): the 4 is readable on frame 42, no blank or doubled frame, the morph is done by frame 45.
- V24 yes: the one motion spike (frame 10) is the throttle stab at the start of the pull (the ribbon's burst, the walls leaving idle).
- V25 yes: the before's main failure (a scaffold, then a flat blue slab and a 30 Hz jet) is gone; the before did nothing better.
- V26 yes: the four goldens were opened (`review/closing/goldens_sheet.png`) and match the renders; every difference from the scaffold goldens is the dash itself.

What the review set cannot show (skill section 8): the cold reviewer is not fully blind; refraction does not apply; the light swing is judged on 02 against 04 (it is small, V17); the strobe's one-second count does not apply (nothing strobes); reduced flash is judged from the code (the ribbon's travel freezes and the sparks stop).

## Review skills at the closing review (findings once each, `review/closing/skill_*.md`)
- design:design-critique: floor slate grey and no lane lines (fixed: saturated blue, faint lane lines); hills as line traces (fixed: filled silhouettes, the ridge-line sprite dropped); micro-labels under 4.5:1 (V6, reported); materials cannot be named and TV6 "reads as today's AMG display" (V17, reported); the right arc over the game past the scrim (reported, below); the dropped bottom band has no telemetry idea of its own (reported: the logo zone takes it, by TJX's logo rule); "MODEL" missing at idle (fixed: always shown).
- design:accessibility-review: ambient motion with no off switch (fixed: reduced flash freezes the ribbon and stops the sparks); the rest gate near 3:1 (fixed: a thicker bar).
- rust-review with mattpocock-skills:code-review: `Color::WHITE` where a role exists (fixed: `ink`); lines 10 (three merge commits by Claude), 13, 19 and the gate runs NOT ASSESSED there (cargo was barred for the reviewer) and answered under "Closing review" below.
- automotive-hardware-parity: hills as line traces (fixed); the gforce and engine pages have no render (reported); the limiter looks like the high zone (fixed: the burning gate); the gear shadow's ring (fixed: rects).
- optical-oled-physics-audit: the gear-shadow disc's ring (OOP2, OOP7: fixed); OOP9 answered by the parked bench below.
- driver-glance-and-motion-audit: the rest gate 1.7:1 and the M 2.2:1 (DGM2: the gate fixed; the M is a static legend, reported as V6); the walls following the limiter bounce and the power value shimmering (DGM6, DGM7, DGM9: fixed).
- kit-and-prebuild-reuse-gate: the sparks are hand-rolled rather than the kit's emitter (reported: two primitives a spark, 24 at most, no allocation; the emitter's sprite path costs more at this size); no written reason for leaving out `blue_perforated_panel` and `PathRibbon` (reported: the relief is the Blender plate, and the ribbon's bulges are its own shape); orphaned files (fixed: `hills_rim_*` removed with the recipe's output); KPR8 vetting (the Supercar orchestrator's 1:1 pass: the tunnel's beauty_0 has a seam at 12 o'clock under the speed and stair-stepped rib highlights, KPR8 tunnel no, reported; the hills' upscaler halo, yes with a note).

## Findings from the Supercar orchestrator (2026-12-01, on f60900f)
1. "x1000/min" unreadable on the halftone at the redline: fixed (moved onto black below the floor corner).
2. Sparks beside the scale numerals read as punctuation: fixed (they start near the wall and have no round head).
3. The ribbon's tip merges with the wall's glare at the redline: reported (the walls carry the rpm; the gate's burn now marks the limiter).
4. Hills as line traces: fixed.
5. Unit labels under 4.5:1: V6, reported as the OLED static-cap trade-off.
6. The "G-force page" photos are TRACK PACE: RESEARCH.md corrected; the outer panels belong to AmgMbuxTrackPace.
7. KPR8: the tunnel seam and rib highlights reported above; hills yes.

## Live bench (2026-12-01, on 1c48c7d, RTX 3070 Ti Laptop, DX12; `mock-udp` at 60 Hz, `--bench-seconds 60`)
TJX was told first that it draws on the main display. Reports: `mockups/AmgMbuxSupersport/live_bench.md`, `live_bench_parked.md`, `live_bench_scaffold.md`.

| Run | Frames | Receive → present p50 / p99 (ms) | CPU per frame p50 / p99 (ms) |
|---|---|---|---|
| AmgMbuxSupersport, `bmw_m4_cs` | 5203 (86.7 fps) | 1.168 / 3.038 | 1.120 / 1.585 |
| AmgMbuxSupersport, `parked` | 5383 (89.7 fps) | 0.827 / 2.319 | 0.782 / 1.453 (idle-dimmed frames: 0.736 / 1.089) |
| Scaffold `CarplayIsland` (☐ row), `bmw_m4_cs` | 1925 (84.2 fps) | 0.988 / 2.413 | 0.964 / 1.536 |

- The dash's own CPU share: 1.120 − 0.964 = 0.156 ms per frame (p50), under the 0.3 ms limit.
- Receive to present is under one display frame in every run.
- The app's total CPU p99 is over 1 ms in every run, the scaffold's included (1.536 ms): a host regression on the PC as it was (other dash threads' builds and renders running), reported to the coordinator; no shared code was edited for it.
- Parked (OOP9): the idle-dimmed frames cost 0.736 ms CPU p50; the GPU cost of the parked look is the `01_idle` state's (0.355 ms on the card), under 0.5 ms.

## Closing review (fixed checklist, CLUSTER_PROMPT.md, on 2f8a4d6)
Gate outputs on 2f8a4d6 (Windows, `E:/fh6-targets/slot-2-supersport`): `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings` clean; `cargo test -p fh6-clusters -p asset-forge amg_mbux_supersport`: 2 + 10 + 1 passed; `cargo test -p fh6-clusters --test dash_gates`: 10 passed; `rustfmt --check` on the dash's files clean. The workspace gate and the goldens' two checks run again on the merge head (rule 16 step 3).

1. yes: no pad state is read (rust-review, line 1).
2. yes: no placeholder; the torque is the model's from power (the packet's torque is unverified and not read), named in "Telemetry".
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in non-test code.
4. yes: `format!` only in `new()` (asset paths); `warm_frames_do_not_allocate` passes in dash_gates.
5. yes: 0.355 / 0.446 / 0.476 / 0.461 ms, sequence p99 0.482 ms (cockpit, the catalog's only view).
6. yes: dash share 0.156 ms CPU p50 (live bench); the app's p99 over 1 ms also on the scaffold, reported.
7. yes: the walls ride a kit spring with tracking; the only hold is the 120 rpm deadband inside the red gate (display hysteresis like the digits'); rpm, speed and gear reach the screen within one frame.
8. yes: `draw()` has no path of its own around the host's hide.
9. yes: Rust only; bpy is Rust strings in the recipe.
10. no, reported: the dash's commits are TJX's with no trailer, but three merge commits on this branch (bd4336e, 2515e3c, ca7e36d) were authored by Claude before the identity was set; they cannot be rewritten without a force-push. No tracked file holds a real name or a personal path.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes: the gate outputs above (real output in "Verification output" below).
14. yes: premultiplied colours; pure light is alpha 0 (`glow`); multiply masks are opaque greys.
15. yes: every band is at least one device pixel; the G5 gate passes in dash_gates.
16. yes: every asset has a procedural fallback (tunnel, hills, haze); assets load once in `new()`, with a warning when one fails.
17. yes: MSDF text, tabular speed and values; the numerals and the scale figures follow the user's font.
18. yes: off pixels are black; no slab (housing off); 0 px outside the envelope.
19. yes: no wall clock; deterministic sparks (xorshift); the goldens pass twice.
20. yes: palette roles and the primary; `Color::WHITE` replaced by `ink`; the greys are multiply masks.
21. NOT ASSESSED: no glass or optical effect.
22. yes: gear and speed lead in every state; walls third (glance and squint).
23. yes: gear 9.4 to 12.1:1, speed 12.5 to 13.8:1 at 100% in the cockpit composites.
24. yes: drawn round (1920, 1835), inside the envelope (stretch 0 px outside); the cockpit is the only catalog view (the hood fit is a scaled copy).
25. yes: RESEARCH.md names the second-generation MBUX Supersport menu with sources; each recognisable feature matched or logged (changes 1 to 13).
26. yes: separate pieces in the `Geom` table, no backing panel, no housing.
27. no, reported: the tunnel's Blender materials cannot be named at glance scale (V17); the ComfyUI hills are used as filled silhouettes.
28. yes: nothing strobes by design; the limiter is the gate's steady burn; the gear change shows on frame 42; static parts within 0.20.
29. no, reported: palette roles, the user's font and the logo zone come from the frame, `housing::default_for` is off and electric blue is the default; but the dropped bottom band (fuel, range, temperatures, P R N D) has no data-driven idea of its own, only the logo zone (AHP6; TASK item 6).
30. no, reported: the reuse gate ran after boards v1 to v3, and 6b1ad61 changed the look before a board; every later change went to board v5 first.
31. yes: Penpot page `07 · AmgMbuxSupersport`, boards v4 and v5 with 4 states each; IDs in README.md and above.
32. yes: the ComfyUI hills and the Blender tunnel relief are used, each with an ASSETS.md row.
33. yes: the runtime files are in git; the masters are on Drive and on `D:h6dashesmg_mbux_supersport`; the tunnel masters are 2x the 1:1 envelope (2880x1120), which meets "4k" as cluster_prompt.md line 84 defines it for an envelope plate (technical artist, closing panel); a larger re-render stays open with the blender pass (research change 13).
34. yes: every GPU job queued through gpu-lock; cloud spend in `Dash_Toolsoudspend.jsonl` tagged to this thread: one run, $0.164 (2026-11-29 15:17, hills edges, ended by `cloud down`); the first ComfyUI and Blender runs of 2026-11-29 were not tagged with the thread and are not counted here.
35. yes: the direction check was posted with its render, its findings and the decision ("Direction check" above).
36. yes: `mockups/AmgMbuxSupersport/index.html` from preview-export.
37. yes: the live bench above; the sequence shows no jitter (motion: no stall, no unexplained spike).
38. yes: no scores anywhere.
39. yes: V1 to V26 above, with the noes reported.
40. see "Review panel" below (runs on this head).
41. no, reported: the five-golden inspection and KPR1 to KPR9 came after boards v1 to v3; the 1:1 vetting is the orchestrator's (tunnel no: a seam under the speed and stair-stepped rib highlights; hills yes).
42. no, reported: AHP walked (review/closing/skill_ahp.md); materials (AHP4) no, the gforce and engine pages have no render.
43. no, reported: OOP3 and OOP7 as V17 (the tunnel's materials); the rest yes, OOP9 parked: 0.355 ms GPU for the parked look, 0.736 ms CPU p50 on the idle-dimmed frames (the dimmed frame's own GPU time is not measured: the bench reports CPU only).
44. no, reported: V5 (limiter told apart from high), V6 (static legends) and V17; gear "10" is not rendered (F40). The rest yes: physics constants cited (DGM10), the edge transitions, no `*.actual.png` staged, progress posts every 20 to 30 minutes.

## Review panel (closing review, 2026-12-01, on 94417e4 = code of 2f8a4d6)
Six fresh project agents and the checker, once, with the fixed brief of `references/panel.md` (`mockups/AmgMbuxSupersport/review/panel_closing/`: `seat_design.md`, `seat_hmi.md`, `seat_research.md`, `seat_art.md`, `seat_rust.md`, `seat_qa.md`, `checker.md`). A slip before it: the direction check's workflow script was launched again by mistake for a few seconds, stopped at once, and its output was discarded unread; the panel then ran once with the closing brief.

**Answers, by reviewer**
- **Design director** (`hmi-design-director`, hat 3B): lines 22, 26, 28 yes; 27, 29, 31, 42, 43 no; V10, V15 yes; V16, V17, V18 no; V19 NOT ASSESSED; AHP3, 5, 8, 9, 10 yes; AHP1, 2, 4, 6, 12 no; OOP1, 11 yes; OOP2, 3 no; TV2, 4, 5 yes; TV1, 3, 6 no.
- **HMI/UX** (`hmi-ux-lead`): lines 22, 23, 24 yes; 43, 44 no; V4, V7, V8, V9, V10, V11 yes; V5, V6, V12 no; OOP5, OOP10 yes; OOP6 NOT ASSESSED; DGM1, DGM8 yes; DGM2, DGM3, DGM14 no.
- **Research scout** (`research-scout-lead`): V15 yes; V13, V14, V16 no; AHP5, 8, 9 yes; AHP1, 2, 3 no; DGM10 yes; DGM11 no; TV1, 2, 4, 5 yes; TV3, TV6 no.
- **Technical artist** (`tech-artist-lead`): KPR6, KPR9, AHP12, OOP7, OOP11 yes; V17, V18, KPR1, 4, 5, 7, 8, OOP3 no; TV2, 4, 5 yes; TV1, 3, 6 no.
- **Rust systems** (`rust-systems-lead`): lines 1, 3, 4, 5, 6, 8, 9, 12, 14, 15, 16 yes; 2, 7, 10 no; 11 NOT ASSESSED; dash_gates and clippy re-run clean; `review_panel_gate` failed only for the missing "Review panel" section (this section).
- **QA** (`qa-release-lead`): lines 5, 6, 35 to 39 yes; 13, 34, 41 to 44 no; V21 to V25 yes; V26 NOT ASSESSED (goldens of 1c48c7d, not the head); OOP9 no; DGM4 to 7, 9, 11 to 13 yes; DGM14 no; TV2 to 5 yes; TV1, TV6 no.

**The checker's grouped findings (63) and what was done** (numbers are `checker.md`'s list "For Review panel")
- Fixed after the panel, in the next commit: 17 (the gear's lift logged in geom.rs's zone table), 18 (the strip shows 0.3 s and fades in 0.15 s, so it is gone before the limiter hold), 19 (RESEARCH change 1 and the Gt7HoodPro row no longer contradict the code), 22 (the red gate is held under 97% of the limiter, with a test across limiters from 1,500 to 20,000 rpm), 23 (gate hysteresis 100 rpm, so the burn ends on the frame after the upshift), 32 (the strip's offset is 110 px, clear of the scale's "0"), 33 and 34 (the handover's header and torque line), 35 (the overlap with Superscreen's torque and power scales logged), 37 (the arc-top seed logged as RESEARCH change 14), 40 (the dead `view` and `t` fields removed), 49 (line 33: 4K holds by CLUSTER_PROMPT.md line 84), 53 (the wall hold lasts at most 0.1 s), 56 (spark tails start at 1 px), 60 (the cloud spend row in line 34), 62 (lines 29, 43 and 44 answered plainly no with what is reported), 12 in part (board v5 IDs in README.md; the closing review's later moves are not on a board, reported), 5 in part (the speed and gear shadows lighter), 9 in part (the hills back to dark filled mounds).
- Reported, not fixed in this thread: 1, 2, 3, 8, 14 (the tunnel's materials, the flat rim, the wall front's core, duller than board v5, reads as today's display: a new Blender pass and a design step beyond the real screen are needed; TASK items 4 and 14); 6 (near-black banding: a dither in the kit's resolve, shared code); 7 (the straight top cut is the real screen's top edge, feathered); 10 (the hills sprite's sky band, from the recipe's window; with the next ComfyUI pass); 11 (the jets paler than the real fire; brighter than at the direction check); 13 (the bottom band has no telemetry idea; TASK item 6); 15, 16, 26 (cannot be fixed afterwards); 20 (the `M` is static by the spec, TJX drives manual); 21 (both arcs past the scrim's dome: the shared scrim's fit); 24, 25 (the resting gate and the static legends under 3:1 and 4.5:1, held under the OLED static cap: a trade-off); 27 (the base-hue badge and the empty product-page lede are preview-export's, shared); 28, 29, 31, 36 (no hood, OSD, square-emblem, 1000+ hp, gear "10" or centre-page render; the centre page is not in the OSD: shared code); 30 (the OSD dyno drives the same instance; the stale guard covers the pause, a replay after the OSD was not shown); 38 (unverified tags); 39 (unused prebuild files from main's e59abb1, the coordinator's); 41, 42, 43, 45, 46, 47, 48 (recipe and asset notes with the next asset pass; the D: copies are the docs thread's); 44 (the tunnel seam and rib speckle); 50, 51, 52 (handover shots added in the next commit; the bench was on 1c48c7d, whose render cost matches the head's; the scaffold run presented 22.9 s of frames, not 60; the dimmed frame's GPU time is not measured); 54, 55, 57, 63 (a fourth `digits`, no unit test of the state logic, config polled every 0.25 s, synthetic bold: noted for a later clean-up); 58, 59 (the goldens are written again on the merge head and the gate outputs pasted under "Verification output"); 61 (the three merge commits).
- Not confirmed by the checker: 4 (the rim's end is flush on the floor edge).

`REVIEW PANEL AmgMbuxSupersport` was posted in the thread with these counts.

## Before and after pair, handover shots
`docs/handover-shots/cluster-amg_mbux_supersport-before_02_mid_cruise.png` (the scaffold, kept at the start) and `-after_02_mid_cruise.png` (2f8a4d6's code), full frames; the four state crops `-01_idle.png` to `-04_drift_braking.png`.

## Verification output (rule 16 step 3, on the merge head ed3c85c: origin/main merged in eec616d, goldens committed)
- Goldens on lavapipe in WSL (`docs/goldens.md`): "image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))" twice, SHA-256 of the four PNGs identical across the two writes; then "Check on llvmpipe ..." twice, `test result: ok. 1 passed; 0 failed` each time; no `*.actual.png` left; the local Vulkan switch undone before every commit.
- `cargo check --workspace --all-targets`: `Finished dev profile` with no warning or error.
- `cargo test --workspace`: 50 `test result: ok` lines, 0 `FAILED`, 0 panics (includes `dash_gates` 10 passed, `review_panel_gate`, and the dash's 11 unit tests).
- `cargo clippy --workspace --all-targets -- -D warnings`: `Finished dev profile`, no warning.
- `cargo fmt --all -- --check`: exit 0.

## Car-aware revs adoption (2026-12-15)

Branch `claude/revs-adopt-11` (the coordinator, relaying TJX's order: the shipped dashes adopt car-aware revs, merged at 8cf4f0a3). The dash's marks now follow `Signals::shift_rpm`, `limiter_rpm`, `on_limiter`, `top_gear` and `no_shift_cue` (the rev-limiter spec, `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`); the form is unchanged (the golden rule: no device the reference lacks).

- The red gate starts at the car's shift point (`sig.shift_rpm`, RL15; the scale's measured share only when no shift point is known) and releases 120 rpm under it (tokens' hysteresis, was 100); under `no_shift_cue` only the limiter lights it.
- Form unchanged. Goldens rewritten on lavapipe: all four (`AmgMbuxSupersport_01`..`04`: the red gate's start mark moves to 8,439 rpm). Crop pairs: `D:\FH6\dashes\amg_mbux_supersport\review\revs-adopt\`.
- Owed (spec 6.x form items, not done): the cap flare and grey past the limiter. The gear's shift cue came with the limiter look.
- Shared code in the same pass (commit 374b7f35 and the fmt pass after it): a learned or limiter-only shift point is capped at `0.985 x limiter - 120 rpm` (`fh6_kit::auto_shift_cap`), so a steady shift state always comes before the limiter state; a profile or OSD Manual shift point keeps the driver's number (0.985 clamp only), and the 0.97 fallback is unchanged. `ShiftLights::update_split` shows no stage and no shift lamp under `Signals::no_shift_cue` (RL17) but still strobes on the limiter; `LimiterCue` is not gated by it (the limiter still shows).
- Order: the code came first. No Penpot board was drawn before it; Lead · Design's R0 passed on finished frames on 2026-12-22 at 11:03 UTC, and the six-lead panel is the change panel below. PorscheAnalog's adoption belongs to its rework branch `claude/rework-porsche_analog`.
- The telemetry matrix row is unchanged: the gate probes packet inputs, and the dash reads the same ones (`limiter_rpm`, `shift_rpm` and `on_limiter` come from `max_rpm`, `rpm`, the car's profile and what was learned); `dash_gates` is green.

## Limiter look (2026-12-22)

Branch `claude/limiter-look` (PR 222), by the coordinator. Until now the shift and the limiter looked the same, and Lead · Design's R0 of the car-aware revs asked for a picture of its own for each.

- **Shift:** the ring round the gear, the frame's rim and the gear burn white, steady. The white is the AMG family's shift colour, never the car brand's. In the top gear nothing turns white at the shift point; on the limiter the gear does, as in the other gears.
- **Limiter:** both mouths turn red, the slot between the walls and the rim fills with red dots, and one cell a side flashes white-hot at the limiter mark, as the driver chose: strobe, breath or steady. All else holds for 0.5 s after the last limiter frame.
- **Everywhere:** the tips of the fire burn deep orange, never red.
- **R0:** the board passed at 13:58 UTC ("five times yes"), the frames from the code at 14:34 UTC ("Three times yes"). Both are in `D:\FH6\orchestrators\reviewers\limiter-style\board\supersport_review_lead-design\FINDINGS.md`.
- **Flash audit, 192 frames at 60 Hz:** on the held limiter only the two cells flash, 29 x 35 px each, glow included. Lit against dark they read 5.3:1 and 5.4:1 at the glance gate. In Breath and Steady nothing flashes. In the bounces the fire moves with the revs, as before.
- **Light of the whole frame:** rest 46.2k, build-up 53.3k, shift 67.3k, limiter 64.7k lit and 63.3k dark. The shift is the brightest.
- **Glance gate:** gear 16.6:1, speed 12.6:1, torque 5.5:1, power 5.6:1. No part that stands still is over 0.20.
- **Frames:** `D:\FH6\archive\limiter-look\AmgMbuxSupersport\` (stills, `revs_motion`, `_breath`, `_steady`), audits beside it in `_audit\`.
- **Goldens:** all four are drawn again, with Lead · Design's yes. In rest, cruise and drift only the tips of the fire change, from red to orange; the limiter picture shows the new look.
- **Left for board v6:** a label close under the shift point, the upshift rings in the shift colour, and the scale past the limiter.
