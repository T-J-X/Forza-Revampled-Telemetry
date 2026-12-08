# HANDOVER: Dash · AmgOneF1 (catalog row 52)

**Thread / branch:** "Build AmgOneF1 dash", `claude/dash-amg_one_f1`, draft pull request #56  **Date:** 2026-11-29 to 2026-12-08  **Result:** closing review done, merging by rule 16

The Mercedes-AMG ONE's driver display in the Race look of the newest customer cars, under the twelve shift LEDs of the yoke's carbon top bar. Findings and yes/no answers only; there are no scores in this file.

## What was built
- **Research:** [RESEARCH.md](RESEARCH.md): step 1 from the press photos at 6× and the game's ONE cockpit, the five-golden inspection, the reuse gate, "The most modern screen" (2026-12-01), the departures table and sibling uniqueness (2026-12-08), and the measured feature inventory.
- **Boards:** Penpot page `07 · AmgOneF1` (page id `05a6efaa-c835-805e-8009-04e1aeb21e67`). The four state boards the code follows, `AmgOneF1 · v5 after sign-off · <state>`: `01 idle` `75ca64ea-6610-80dd-8009-10ed8c579082`, `02 mid cruise` `75ca64ea-6610-80dd-8009-10ed021ad32b`, `03 redline strobe` `75ca64ea-6610-80dd-8009-10ed8edfdb07`, `04 drift braking` `75ca64ea-6610-80dd-8009-10ed9325ba90`. Before them: the board TJX accepted (v4, `3eee7194-b75b-8003-8009-0652ab82de81`), the board TJX approved for the recode (v3, `93a2be9b-27c0-8018-8009-057ea7442ff1`) and the four state boards of the first pass (`93a2be9b-27c0-8018-8009-04f7a34e9a39`, `…04f7a65d1214`, `…04f7afc782ce`, `…04f7b3ba704b`). PNG exports of v1 to v4 (`board_v1_02.png` to `board_v4_02.png`) and of the four v5 boards (`board_v5_01.png` to `board_v5_04.png`) are in `D:\FH6\dashes\amg_one_f1\boards\`.
- **Dash:** `mod.rs`, one file (the zone table is in its header):
  - **Rev scale:** a thin ice-blue rail with a white dot every 500 rpm, from x −430 to the limiter at x 400, where a white mark stands; an amber fill from the left (printed at the static level up to idle, glowing above it); a red block over the last thousands; italic numerals from the car's own maximum (every 2000 above 16,000, drawn to 25,000 rpm at most); READY in green while the engine turns, else OFF.
  - **Gear:** Saira Condensed 800 at cap 120 (cap 96 for gear 10) between two blue bracket arcs that carry its neighbours, under an R N D selector row; the shared `HeroGear` entry on a change.
  - **Floor:** a faint navy cast, a teal pool brightest under the gear, a fan and rungs that run with speed, thick smooth red road edges whose far ends bend with lateral G, a blue-teal crest with the speed under it. Everything is clipped to the screen's rounded rect.
  - **Left stack:** torque (derived), boost (engine speed on a car that has shown no boost), and the 0–100 km/h (0–60 mph) time: running, the last run for 30 s, else total G.
  - **Right:** a segmented blue power ring on a round auto-ranging scale (its ends printed under it) with a yellow arrow, the power figure (a narrower cap for four digits) and the unit.
  - **Foot:** brake and throttle bars with 100 / 50 / 0 scales; the badge plate with the logo zone (`LogoZone`: brand, name or both).
  - **Wheel bar:** the Blender plate (carbon bar, 12 frosted near-flush lenses in black cups, alcantara shoulders with rounded grips) at three key azimuths cross-faded with the virtual light, plus a coat band that follows the light; a procedural bar when the files are missing. The LEDs fill left to right, 4 `go`, 4 `warning`, 4 `shift`, each lit stage lifted to at least 0.42 relative luminance; at the shift point all 12 take `shift` and only the row strobes (10 Hz on its own clock, lit from the first frame; a 2 Hz breath in reduced-flash mode). A falling pull keeps an LED 120 rpm longer; for 0.15 s after an upshift the row can only fall.
  - **Palette:** AMG red, ice blue, pointer yellow and the F1 shift blue as the factory palette under `AutoBrand`, the driver's palette otherwise. Housing: an OSD option, off by default (`housing::default_for`).
- **Asset recipe:** `tools/asset-forge/src/recipes/amg_one_f1.rs`: a seamless SDXL alcantara tile, then the Blender wheel bar through the hero library at the three key azimuths.
- **Matrix:** the dash's row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Telemetry
- **Read as they are (all covered by the golden packets):** rpm (current, idle, limiter), the shift point from `Signals`, gear, speed, throttle, brake, lateral and total acceleration, power, boost, the race flag and the car ordinal (a change resets the power scale, the boost latch and the timer).
- **Derived, and named as such:** torque = power ÷ angular speed (the packet's own torque field is not covered by the golden packets and is not read); the 0–100 km/h time from speed and the frame time; the power ring's scale end, the smallest round step at or above the highest power this car has shown.
- **Not in the packet, not drawn:** HV battery, ERS, oil and battery temperatures, the drive program, DRS, the status lamps, fuel and lap data. Nothing is synthesised.

## Assets and masters
- **Runtime files (in git, `assets/clusters/amg_one_f1/ASSETS.md`):** `wheel_bar_0.png`, `wheel_bar_1.png`, `wheel_bar_2.png` (1320 × 114, 84 to 86 KB each; `amg_one_f1::bar_scene`, Cycles 384 samples, 2 px per 4K px box-filtered to 1:1, key at −135°, −160°, −110°; carbon tow 4 px; covered-pixel luminance p95 0.112, 0.114, 0.111; MIT).
- **Bespoke ComfyUI asset:** `amg_one_alcantara_grip.png` (SDXL, seed 52017, seamless 4096², rendered into the shoulders; CreativeML Open RAIL++-M output). Seed 52016's tile was rejected at the 1:1 vet (a smeared seam patch).
- **Masters:** `D:\FH6\dashes\amg_one_f1\masters\hero_amg_one_f1_wheel_bar\beauty_0.png`, `beauty_1.png`, `beauty_2.png` (2640 × 228) and `masters\comfyui\amg_one_alcantara_grip.png` (4096²), written on 2026-12-08; the earlier Drive copies and the step-1 reference photos are in `masters\google-drive\` and `research\references\` of the same folder.
- **Where they were built:** the first version on the cloud lane on 2026-11-29 (the run joined pods other threads had started, so the spend log attributes no session to this thread); v2 to v5 on the PC's RTX card under `gpu.lock`, v5 after Runpod was closed for good on 2026-12-08 (TJX).
- **Prebuild kit:** `carbon_twill_rim` gives the bar's carbon finish (re-made in the same render with a finer tow); `antiglare_matte_grain` is not used (RESEARCH.md section 8, marked superseded).

## Direction check
TJX reviewed the builds in this thread, so TJX's own words decide (AGENTS.md rule 12):
- **First build** (the photos' layout drawn flat grey on black): TJX: "okay this looks nothing like the real life version". Finding: the zones matched the photos, the look did not (colour, glow, line shapes, type case). Done: board v3 redrawn from a 6× crop of press photo 22C0211_047 and posted beside the photo and the build. TJX: "Yes, recode it".
- **Render v3.1:** TJX: "Needs changes", then "do research so it looks like the most moder version,Navy screen glow,Smooth thick red edges". Done: a research workflow on the newest customer cars (four search angles, each finding checked again; RESEARCH.md, "The most modern screen"), board v4, recode, render; the navy cast and the thick, smooth red edges are in every build since.
- **Render v4:** TJX: "Yes, finish it".
- After that the thread reviewed itself (rule 12): the cold reviewer and seven review skills once each at `27bb4c33`, the Hypercar orchestrator's findings on `65324e14`, and the design sign-off board's issue 108 on the same render set. "Review findings" below has each.

## Changes from the real display and from the brief
RESEARCH.md, "Departures logged after the design sign-off", holds the table with the reason for each; in short:
1. The screen is 920 × 474 (1.94:1) for the real panel's about 1.75:1, so the wheel bar fits the envelope under it.
2. The gear is cap 120 (the brief's starting layout said 220): the real screen's proportion.
3. The rev fill is a uniform amber bar (the newest-screen research), stays amber at the limiter, and READY is green: the real screen's own behaviour against the Race Dash family spec.
4. The LED lenses are larger than real (r 17 in a 60 px bar) and the row wider, for glance size; every lit stage is lifted to 0.42 luminance, so the red stage reads as a light red.
5. The lit LED colours (4 green, 4 red, 4 blue, all blue at the shift point) are the game's order and the F1 convention: our reading, no source shows the real colours.
6. The left stack, the right meter and the bottom bars carry torque, boost, the 0–100 time, power and the pedals in place of the hybrid data, which is not in the packet ("MBUX but better", DESIGN_BAR §2).
7. The bottom status row (outside temperature, lamps, clock) is left out; so is fuel.
8. The red road edges are drawn in every mode, thick and smooth (TJX: "Smooth thick red edges"); on the real car they were seen in Race Plus and Strat 2 frames only.
9. The navy cast over the screen is TJX's "Navy screen glow"; the real ground is near-black with a faint blue cast.
10. The selector row is R N D (the game sends no Park). A white limiter mark on the rail is ours.
11. The housing is a procedural OSD option, off by default; no Blender housing was made.
12. No lap delta line (the brief's starting layout): no lap data outside a race.

## Performance (RTX 3070 Ti Laptop, `preview-export --cluster AmgOneF1`, 3840 × 2160, cockpit: the catalog's only view)
| State | GPU | Draws, instances |
|---|---|---|
| `01_idle` | 0.230 ms | 6, 184 |
| `02_mid_cruise` | 0.250 ms | 7, 188 |
| `03_redline_strobe` | 0.258 ms | 7, 225 |
| `04_drift_braking` | 0.253 ms | 7, 199 |

Sequence: 60 frames, GPU p50 0.251 ms, p99 0.257 ms. The parked look is `01_idle` (0.230 ms); the idle dim is the host's, and the bench reports its CPU only (0.686 ms p50 on the dimmed frames, "Live bench").

## Visual review (closing review, 2026-12-08, on the final render)
Images and tool output: `mockups/AmgOneF1/review/` (`final_*.png`, the glance, squint, stretch, static, flash and motion files) and `E:\fh6-scratch\amg_one_f1\final2\measure.txt`.

**A. Process**
- V1 yes: `review/closing_freeze.md`, written 2026-12-01 before the closing render was opened (rank order, inventory F1 to F14, key frames). One of its key frames was wrong and is logged, not edited: the row takes the shift colour at frame 27, where it said 29 or 30.
- V2 no, reported (it cannot be done afterwards): the thread wrote no cold description of its own, with the mirror and the luminance view, before it opened its notes for this round. What stands in its place: the cold reviewer's own description of the composite (`review_cold-reviewer.md`), and the design-critique run, which checked TJX's rejection patterns against crops and found pattern (c) on the wheel bar ("a cut-out plate pasted under the screen"); the bar was re-rendered four times after it.
- V3 yes: one cold reviewer, once (2026-12-01, `27bb4c33`); each finding is under "Review findings" with what was done.

**B. Glance and legibility**
- V4 yes: the cold reviewer named the gear first.
- V5 no, and it cannot be fixed afterwards (one run): blind read, seed 5201 (`review/blind_key_5201.txt`): gears 8 of 8, speeds within 1 on every frame, but the rpm zone was wrong on glance_05 ("high" for a mid frame at 78%) and undecided on 03 and 06. Changed since: a white limiter mark, the rail runs to the scale's end, and the fill is printed (not glowing) below idle.
- V6 no, reported. `glance` over the four states: gear 7.8, 12.3, 11.5, 11.5:1 (needs 7): yes. Speed 7.0, 7.6, 7.4, 7.2:1 (needs 4.5): yes. Lit LEDs 4.1:1 (03) and 8.4:1 (04) (needs 3): yes; the unlit row is 1.6:1, dark until alert. Torque value 5.5, 6.2, 5.6, 5.3:1: yes. Power figure 7.3, 6.3, 5.2, 5.7:1 in a zone with ground on each side (120 × 40): yes; in the sign-off board's tight zone (78 × 34) it is 8.1, 4.2, 3.4, 3.9:1 (2.8 before the ring was thinned): no there. Rev fill 3.8 (02), 2.8 (03, the fill covers the whole zone), 3.4 (04) against 3 for a graphic. No: the static labels (2.7 to 3.6:1) and the selector row (2.1:1). They are static, so the 0.20 cap of line 28 holds them under 4.5:1 at the blur gate; at 1:1 they are opaque ink at 0.19 on a ground of 0.003 to 0.01.
- V7 yes: in the squint views the LED zone is 0.055 (idle, dark), 0.49 over 4 lenses (04) and 0.44 over 12 (03); in the limiter hold the row is all lit for 3 frames and dark for 3 (`review/final_shift_39_48.png`, frames 39 to 41 lit).
- V8 no, reported: the gear is cap 120 (96 for "10"), the speed 56, the stack values 24, the power figure 30 (22 with four digits), the scale numerals 20, the neighbours 22: all over 17.7 px. A single LED lens is 34 px across, under the 40 px of a shift symbol; the lit row is 584 px wide. The lens size is fixed by the 60 px bar and the rendered plates (the real lenses are smaller still). Strokes: rail 2 px, fill 6 px.
- V9 yes: the flash map marks only the twelve lenses (12 areas, each about 42 × 40 px); no digit is marked.

**C. Hierarchy and colour**
- V10 yes: from glance to squint the labels, the selector row and the unlit lenses go first; the gear stays the strongest mass in every state (7.8 to 12.3:1), then the speed, the lit row and the fill. The red edges are still seen in the squint view at idle beside a "0" speed: reported under V12.
- V11 yes: `static` over the four states: static p95 0.073 against live p95 0.927; "at or below 0.2 (p95): yes", and no area is marked over the cap. A first run on this build marked two rail dots at 0.203 and 0.202 (the 1000 and 7000 rpm dots); the dots got their own level (0.16, `88b7766d`), and the render and this check were made again.
- V12 no, reported. Red also shows off the redline: the road edges (TJX: "Smooth thick red edges") and the scale's red block (the real screen's), both steady and under the static cap; the brake bar is red while braking. The product page's colour badges are over budget: of the coloured pixels in `02`, hue 240 to 270° is 49%, red 16%, teal 16% (the navy cast and the teal floor are TJX's "Navy screen glow" and the real screen's floor). `cvd` sheets of `03` and `04`: the LED stages read by position and count in every panel, and every lit stage is over 3:1 against an unlit lens without colour.

**D. The real display and the board**
- V13 no, and it cannot be fixed afterwards (one run): with the logo masked the cold reviewer's answer to the maker was "Don't know". Changed since: the R N D selector, the rail to the screen's end, the frosted lenses in a twill bar.
- V14 yes: RESEARCH.md, "Feature inventory, measured": F1 to F14, each with the reference value, the measured render value and matched or the logged change.
- V15 yes: `review/final_coarse_real_render.png` and `final_coarse_render_real.png` (blur 10, both orders): the same masses in the same places (top rail with the red block at the right, the gear in the middle, the stack left, the round meter with its yellow mark right, the two red edges, the speed at the foot). Different by logged changes: no status row, and the wheel bar under the screen.
- V16 yes: `review/final_real_board_render.png` and `final_boards_renders.png`: each board zone at the same place and size in the render (the boards were drawn from the `Geom` constants); the render adds the Blender bar, the glows and the floor's fan, which the board and the scaffold render do not have.

**E. Materials, light and glass**
- V17 no, reported: at 1:1 in the full frame the bar reads as dark carbon under a coat band and the lenses as frosted lenses; the shoulders read as a dark matte grip, and their suede nap shows only in the 3× macro (`review/final_bar_04_1to1.png`, `final_macro3x_04_bar_left.png`). The plates stay near 0.02 to 0.05 luminance, as static parts on an OLED.
- V18 no, reported, by check of `references/materials.md`: L2 yes (the bar's top band and the lens glints share the upper-left key). C1 no (the coat band is a soft band, not a sharp reflection). C2 yes (`diff` of the carbon between `02` and `04`: mean dE 1.93, 25.6% of pixels over dE 3). E1 no (the unlit lens is frosted and near flush, as on press photo 22C0211_054: a soft highlight, not a sharp one). E2 yes (the lit cap keeps its glint). T3 no at 1:1 (see V17). W3 no for the gloss level: the real bar is gloss carbon in daylight.
- V19 NOT ASSESSED: the dash has no glass.
- V20 yes: `stretch` on the four full frames: "outside the cockpit envelope plus 40 px: 0 px not off (0 faint, 0 lit)"; `probe`: "the frame's corners are off: yes"; the stretched views show the screen's cast and the plates only, with no rectangle edge or speckle.

**F. Motion**
- V21 yes: `motion`: "stalls: 0"; the row takes the shift colour on frame 27, the strobe's edges fall on frames 30, 33, 36 and 39, and the gear changes on frame 42.
- V22 yes for what the tool can show: `flash --frames 30-41`: 15,122 px flash at 10.0 Hz, all inside 590 × 40 px (the row); "3 on / 3 off (50 ms / 50 ms)" in every one of the 12 areas; red flashes 0 px; the worst 10-degree field holds 8,676 of 21,526 px²: yes; no taller than the strip: yes (40 px). The 3 to 6 Hz band and the one-second count: NOT ASSESSED by the tool (12 frames); in code the strobe is 10 Hz on its own clock, and 2 Hz in reduced-flash mode.
- V23 yes: `review/final_shift_39_48.png`: frame 42 shows "4" at once (entry scale 1.12, settled by frame 47), no blank or doubled gear; the row shows its stages on frame 42, six lenses on 43 and is dark from 44.
- V24 yes: one spike, frame 27 (3.15% changed): the row's lit lenses all take the shift colour there. The strobe edges and the upshift frames are the data's.

**G. Regressions**
- V25 yes: before (the scaffold, `E:\fh6-scratch\amg_one_f1\before\`) against the final render, `docs/handover-shots/cluster-amg_one_f1-before_after.png`: the before's failure (a placeholder with none of the real screen) is gone; it did nothing better.
- V26 yes: the four goldens were opened after the last write (see "Verification output"); they differ from the goldens of `8d78de20` by the changes of `d05d7fd0` and the commits after it (ring, rail, LEDs, plates), all intended.

## Review findings (each run once; fixed, or the reason)
Full texts: `E:\fh6-scratch\amg_one_f1\review_skill_*.md`, `review_cold-reviewer.md`, `issue108.md`; the sign-off board's seat folders are in `D:\FH6\dashes\amg_one_f1\review\`.

**Cold reviewer (2026-12-01, at `27bb4c33`).** Its first two things: the gear, then the red curves. Maker: "Don't know". Findings and what was done:
- Glow past the screen's edge: fixed (everything is clipped to the screen; `stretch` 0 px outside).
- Red curves heavier than the data: level lowered to 0.15 with a fade at the top; their width is TJX's call.
- Neighbour gears twice: fixed (R N D in the selector row, neighbours only on the arcs).
- Red block always lit, and no limiter mark: the block is the real screen's; a white limiter mark was added.
- Bar and LEDs did not match (flat tile, flat wings): plates re-rendered four times (v2 to v5).
- Left stack looked frozen: the review telemetry holds torque and boost steady; row 3 now runs the timer.
- Third label unreadable, small dim labels, the hp unit, the thin brake bar: caps raised (labels 14, values 24, pedal labels 12), opaque ink at 0.19; static labels still sit under 4.5:1 at the glance gate because of the 0.20 static cap (V6 below).
- Sparse bottom band: the bars moved to ±140..300, with the badge plate between.

**Seven review skills (2026-12-01, at `27bb4c33`).**
- `kit-and-prebuild-reuse-gate`: KPR1 to KPR5 yes. KPR7: polylines over 8 segments (chunked, `c422f8ab`); the RESEARCH inventory named the wrong shared parts (corrected); the housing is not a Blender part (logged); the anti-glare grain is unused (marked superseded). KPR8: square shoulder ends (rounded grips), bevel specks every 32 px (finer bevel, 4 px tow). KPR9: the alcantara tile's smeared patch (re-seeded). Shared-code requests are below.
- `automotive-hardware-parity`: AHP1, 5, 6, 8, 9, 10 yes. AHP3: the aspect and the LED row's width (logged). AHP4: no clear coat, flat shoulders, flat lit cap, glossy unlit lens (twill and a coat band, shaded rounded shoulders, the dash's own `draw_led` with a glint, frosted lenses). AHP11: the pool outside the envelope (clipped) and four-digit power (a narrower cap and a test). AHP12: gap spill and a diagonal edge (gone with the clip and no bloom).
- `optical-oled-physics-audit`: OOP7, 11 yes; OOP4, 6 NOT ASSESSED (no glass; cockpit only). OOP1, 2, 8: spills, cut glows, bloom tails (fixed by the clip and by drawing the LEDs without bloom). OOP3: near-white glints (frosted lenses, plates at 0.4 light). OOP5, 10: the amber fill static up to idle, and the last 0–100 time held for ever (the fill is printed at the static level below idle; the time shows for 30 s). OOP9: the parked bench (run, below). The colour budget: see V12.
- `driver-glance-and-motion-audit`: DGM5, 7, 8, 10, 12 yes. DGM1: squint order (road level and glows lowered). DGM2: labels under 4.5:1 (the static cap) and small caps (raised). DGM4: the fill overshot after an upshift (reset on a shift). DGM6, 9: arrow jitter (the ring follows the held figure). DGM11: sibling section and extreme-engine tests (added). DGM13: stale goldens (rewritten). DGM14: relight after an upshift (fixed) and gear 10 (cap 96 and a test). It also found the freeze file's key frames wrong: the strobe starts at frame 27, so frames 30 to 32 are an off phase.
- `design:design-critique`: "mph" beside the throttle's "0" (bars moved), the crest touching the digits (speed lowered to y 80), the road tip crossing the bracket in a drift (`ROAD_TIP_MIN_X`, `BEND_MAX 45`), the ring full at cruise (auto-ranging scale), row 3 changing its meaning (reported: it is the timer, or G when no run is on record), the red edges most salient (TJX's call, level lowered).
- `design:accessibility-review`: labels, pedal and scale numerals under 4.5:1 (the static cap), unlit selector boxes and ring segments (outlined boxes, segments at 0.11), the red and blue LED stages against an unlit lens (lifted by `led_ink`), no hysteresis on the shift condition (120 rpm added). A driver-chosen palette: NOT ASSESSED.
- `rust-review`: a car change kept the turbo latch and the timer (reset added), the numeral table was short (to 25, with a test), `light_weights` had no guard (added, with a test), `animating()` missed the bend and the ring (added), a dead field (removed), two recipe nits (done). Left as they are: the dot loop steps a float (bounded by the 25,000 rpm cap), `LaunchTimer` keeps two bools (three real states and a guard), and two recipe nits (`unwrap_or(SWING[0])`, one re-collect).

**Hypercar orchestrator (2026-12-01, on `65324e14`).** 1. LED count "15", flush lenses, staged colours: the count is 12 on press photo 22C0211_054 at 4× and in the game's frames, so 12 stands; the lenses are now frosted and near flush; the stages fill 4 green, 4 red, 4 blue. 2. The slab and the shoulders: re-rendered (twill, coat band, alcantara grips). 3. Neighbour gears twice: fixed. 4. The floor a flat gradient: a fan and rungs over the pool; it stays a glow, not a lit plane. 5. The bevelled logo plate: flat now.

**Design sign-off board (issue 108, 2026-12-01, render set of `65324e14`): `DESIGN SIGN-OFF AmgOneF1: no`, 42 confirmed findings.**
- Fixed in `c422f8ab` to `d05d7fd0` and the commit after it: F1 (equal-luminance LED stages), F2 (edge and wing levels), F5 (limiter mark), F6 (ring scale), F7 (fill glow sigma 5), F8, F9 (edge fade, clip, tip limit), F10 (crest gap), F11 (one READY; the boost label is latched per car), F12, F14 (rail to the scale's end), F15 to F21 and F40 to F42 (RESEARCH.md), F23 to F27 (plates v2 to v5, the coat band), F28 (clip), F30 (stack glow removed), F31 (marked superseded), F33 (row only falls after an upshift), F34 (ring follows the figure), F35, F36 (rendered at the head), F37 (gear 10), F39 (ledger luminance).
- F4 (power figure under 4.5:1 with a full ring): the ring is thinner and wider (inner edge 48 → 56 px); the measured result is in V6.
- Reported, not fixed: F3 (static labels and units under 4.5:1: the 0.20 static cap wins; V6), F29 (colour budget: the navy cast and the teal floor are TJX's "Navy screen glow", so the base hue cannot reach 80% of lit pixels; needs a ruling, reported to the coordinator), F38 (the code keeps a hood scale, but the catalog lists the cockpit only and no hood render exists).
- F13 (TV1, TV6 against the goldens and the real screen) is the board's own re-check. F22 and F32 asked for no change.

## Live bench (2026-12-08, RTX 3070 Ti Laptop, DX12, 120 Hz; `mock-udp` at 60 Hz, `--bench-seconds 60`)
TJX approved the runs in this thread ("Yes, run them now"). The PC was running other threads' builds. Reports: `mockups/AmgOneF1/live_bench_AmgOneF1.md`, `live_bench_CarplayIsland.md`, `live_bench_AmgOneF1_parked.md`.

| Run | Frames | Packets shown | CPU per frame p50 / p99 / max (ms) | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|
| AmgOneF1, `bmw_m4_cs` | 5468 (91.1 fps) | 3450 | 0.716 / 1.296 / 5.566 | 0.741 / 2.373 |
| Scaffold `CarplayIsland`, `bmw_m4_cs` | 5498 (91.6 fps) | 3472 | 0.778 / 1.492 / 1.963 | 0.818 / 2.717 |
| AmgOneF1, `parked` | 3457 (57.6 fps) | 3457 | 0.681 / 1.271 / 1.555 | 0.723 / 1.321 |

- The dash's own share of the CPU p50 is 0.716 − 0.778 = −0.06 ms: no measurable cost, under 0.3 ms.
- Parked, the idle-dimmed frames only: 0.686 / 1.321 / 1.555 ms over 1823 frames.
- The app's p99 is over 1 ms on the scaffold too: a host figure under load, reported to the coordinator; no shared code was edited.
- The benches ran on the build of `d05d7fd0`; the commit after it changes the ring's radii, the numeral table and three guards, nothing a frame's cost depends on.

## Before and after pair, handover shots
All from the final render (`preview-export --cluster AmgOneF1` on the merge head with the dots' level of `88b7766d`), in `docs/handover-shots/`:
- `cluster-amg_one_f1-before_after.png`: the scaffold placeholder (before) beside the final render (after).
- `cluster-amg_one_f1-real_board_render.png`: the real display (the reference of RESEARCH.md), the board and the render, side by side (TJX, 2026-11-29: the recreation must match the reference).
- `cluster-amg_one_f1-01_idle.png`, `-02_mid_cruise.png`, `-03_redline_strobe.png`, `-04_drift_braking.png`: the four states, cockpit view (the catalog's only view for this dash).

The full review set (states, 60-frame sequence, `review/` sheets, the bench logs) is in `D:\FH6\dashes\amg_one_f1\renders\final_2026-12-08\`.

## Verification output
Real output, with the head each command ran on. Builds ran under the build lane with the target on the FH6 drive; the goldens ran on lavapipe in WSL on the PC (`docs/goldens.md`). The workspace gate of `AGENTS.md` rule 16 step 3 runs on the merge head and its output is added under "Merge gate" below.

```
head 1dd979b6 (merge of origin/main) + the dots' level of 88b7766d, Windows, rustc 1.100:
cargo test -p fh6-clusters --lib amg_one_f1         running 25 tests
                                                    test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 376 filtered out
cargo test -p fh6-clusters --test dash_gates        running 10 tests
                                                    test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 52.40s
rustfmt --edition 2021 --check mod.rs recipe        clean (exit 0), at 88b7766d
cargo run --release -p preview-export -- --cluster AmgOneF1
  01_idle                   0.230 ms GPU    6 draws   184 instances
  02_mid_cruise             0.250 ms GPU    7 draws   188 instances
  03_redline_strobe         0.258 ms GPU    7 draws   225 instances
  04_drift_braking          0.253 ms GPU    7 draws   199 instances
  sequence: 60 frames, GPU p50 0.251 ms, p99 0.257 ms

head 0da3a6de (before the merge of origin/main), Windows:
cargo test -p asset-forge amg_one_f1                running 6 tests
                                                    test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 246 filtered out
cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings
                                                    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6m 46s (no warning)

head 88b7766d + the local-only Vulkan switch (never committed), WSL as root, CARGO_TARGET_DIR on the FH6 drive (cold build, 137 crates compiled):
cargo test -p fh6-clusters --test golden_images amg_one_f1 -- --nocapture
  write 1   image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))
            test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out; finished in 7.05s
  check 1   image goldens: Check on llvmpipe (...)   test result: ok. 1 passed; 0 failed; finished in 5.72s
  check 2   image goldens: Check on llvmpipe (...)   test result: ok. 1 passed; 0 failed; finished in 5.11s
  write 2   image goldens: Write on llvmpipe (...)   test result: ok. 1 passed; 0 failed; finished in 4.23s
  sha256 after write 1 = after write 2 (cmp: identical):
  4bdbe5af1b49be41e4359ffd746c024330da5d4f86a4c2fe507de1ed0e46746c  AmgOneF1_01_idle.png
  01783c1fffeb8be950d786d14cddc4073a458d36e058be0682cee7be96cc3802  AmgOneF1_02_mid_cruise.png
  bafd96e7e179862deb8e1566c26dbc2784ce94a07c165a5309dcb71b833935ae  AmgOneF1_03_redline_strobe.png
  85e8383db4a4f490c63e77a1b6cd38e3f8b3d578b7b924b53cc828e18b9d857c  AmgOneF1_04_drift_braking.png
  (before the write: 4e2f3735… bd690989… 6650e9b9… 340a0ddb…, the goldens of 8d78de20)
```

After the write, no `*.actual.png` was left, `Cargo.toml` and `crates/fh6-gpu/src/context.rs` were restored (`git status` lists only this dash's files), and the four goldens were opened and looked at: each shows its state as the card's render does (N and 0 mph with 900 rpm; 4 and 118 mph; 5 and 152 mph with all twelve lenses blue; 3 and 74 mph with four green lenses and the brake bar).

The logs are in `E:\fh6-scratch\amg_one_f1\final\`, `final2\` and `golden_log.txt`.

## Closing review (fixed checklist, CLUSTER_PROMPT.md, 2026-12-08)
Gate outputs are under "Verification output". A no that could not be fixed is marked "reported": it is in this file, in the thread and with the coordinator.

**A. Hard rules**
1. yes: the module reads no pad state (no `buttons`, no `0xF000`; a search finds none).
2. yes: no `todo!()`, no stub. Torque is derived from power and rpm (the packet's torque field is not covered by the golden packets and is not read); the 0–100 time comes from speed and the frame time; both are named under "Telemetry".
3. yes: no `unwrap()`, `expect()`, `panic!` or `unsafe` outside the tests (a search finds none; clippy with the workspace lints is clean).
4. yes: `format!` and `tracing::warn!` only in `new()` and `load_asset` (asset paths at start-up), `Box::new` only in `make`; `warm_frames_do_not_allocate` passes in `dash_gates`.
5. yes: 0.230, 0.250, 0.258, 0.253 ms; sequence p99 0.257 ms (cockpit, the catalog's only view).
6. yes: the dash's share of the CPU p50 is −0.06 ms (0.716 against the scaffold's 0.778 ms); p99 1.296 against 1.492 ms. The app's p99 is over 1 ms on the scaffold too: reported to the coordinator, no shared code edited.
7. yes: rpm, speed and gear reach the screen on the frame they arrive; the dash's own holds are display hysteresis (digits by `Hysteresis`, the LED row's 120 rpm fall, 0.15 s after an upshift) and the kit springs on the ring's fill and the road's bend.
8. yes: `draw()` has no path of its own round the host's hide.
9. yes: Rust only; the bpy is Rust strings in the recipe.
10. yes: every commit of the branch is by TJX with no trailer (`git log --format='%an <%ae>' origin/main..HEAD | sort | uniq -c` prints one line, `TJX <TJX@Ngage.com>`; `git log origin/main..HEAD --format=%B` holds no `Co-authored` line), and no tracked file of the dash holds a real name, a personal path or email.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes: the commands and their real output are under "Verification output".

**B. Rendering laws**
14. yes: premultiplied colours through the kit's paints; glows are pure light; the plate tint is an opaque multiply (`Color::WHITE.intensity`).
15. yes: widths and radii are constants of 1 px or more; divisions by rpm and power are guarded; G5 passes in `dash_gates`, and a non-finite light angle shows the rest render (test).
16. yes: the wheel bar has a procedural branch in `draw_bar`; the three plates load once in `new()`.
17. yes: MSDF text from the kit; the speed and the values use tabular figures; the gear and the figures follow `input.fonts.display` when the driver picks a font.
18. yes: off pixels are transparent black; the navy cast is clipped to the screen's rounded rect (the real screen's own lit area), there is no full-canvas fill, and `stretch` finds 0 px outside the envelope.
19. yes: no wall clock; state in `&mut self`; the goldens pass twice in a row without a rewrite.
20. yes: colours come from palette roles; the four hex values are the dash's factory palette for `AutoBrand` (AMG red, ice blue, pointer yellow, F1 blue), handed to the kit's palette engine, not used in `draw()`.
21. NOT ASSESSED: no glass or optical effect.

**C. Design**
22. yes: gear and the lit row first, then the speed, the rev fill, the stack and ring, then labels (V6, V10).
23. yes: gear 7.8 to 12.3:1, speed 7.0 to 7.6:1, lit LEDs 4.1 and 8.4:1 at 100% in the full frame.
24. yes: drawn round (1920, 1835), inside the envelope (0 px outside); the cockpit is the only view the catalog lists. The code also scales for the hood (0.68), which has no render and is not a listed view.
25. yes: RESEARCH.md names the Mercedes-AMG ONE's driver display with its sources; each recognisable feature is matched or a logged change (the measured inventory F1 to F14 and the departures table).
26. yes: each part is its own zone in the header's table; no backing panel beyond the screen itself (the real display is one lit screen); the housing is off by default.
27. no, reported: the bar's carbon and the lenses read as rendered parts in the full frame; the alcantara shoulders read as a dark matte grip, and their nap shows only at 3× (V17). The ComfyUI tile is used only inside the Blender render.
28. yes: the row strobes alone (10 Hz, 3 frames on and 3 off) and the gear change shows on frame 42; the row is dark until the first rev stage (75% of the shift point with the default palette); no race panel, so no dead boxes in free roam; static parts at or under 0.20 (V11).
29. yes: palette roles, the driver's font and the logo zone come from the frame input; `housing::default_for` is off; red is the default accent; the slots the game cannot fill carry torque, boost, the launch time, power and the pedals.

**D. Workflow and assets**
30. no, reported: the order held for the first pass (RESEARCH.md, the Penpot page, ComfyUI, Blender). After that, boards v3 and v4 came before their recodes, but the closing-review and sign-off fixes (`c422f8ab` to `d05d7fd0`) were coded before the v5 boards were drawn, and the last plate render (v5) followed code, not a board.
31. yes: Penpot page `07 · AmgOneF1`, four v5 state boards and the four first-pass state boards; ids in `README.md` and above.
32. yes: the ComfyUI alcantara tile (in the shoulders) and the Blender wheel bar, each with its `ASSETS.md` row.
33. yes: the plates are rendered at 2 px per 4K px of the envelope (2640 × 228 masters) and the tile at 4096²; runtime files in git; masters in `D:\FH6\dashes\amg_one_f1\masters\`; `HISTORY.md` and `TASK.md` are current.
34. no, reported: every GPU job queued through `gpu-lock`. The first asset run was on the cloud lane (2026-11-29) and joined pods other threads had started, so the spend log has no session of this thread's and the thread ran no `cloud down` of its own; every later asset job ran on the PC's card (Runpod closed, TJX, 2026-12-08).
35. yes: "Direction check" above: TJX answered each build, and each change TJX listed is done.
36. yes: `mockups/AmgOneF1/index.html`, written by `preview-export`.
37. yes: three 60 s benches with `mock-udp` streaming and no error (frames, receive-to-present and CPU rows above); the sequence shows no jitter (`motion`: 0 stalls, the one spike explained).
38. yes: no scores anywhere.
39. yes: V1 to V26 above; V2, V5, V6, V8, V12, V13, V17 and V18 are no and reported, V19 NOT ASSESSED.
40. see "Review panel" below.

**E. Visual quality bar and reuse**
41. no, reported: the five-golden inspection and KPR1 to KPR5 came before Penpot (2026-11-29); KPR6 to KPR9 were walked only at the closing review, which found the first alcantara tile's seam patch after it had shipped in a plate (re-seeded).
42. no, reported: AHP walked once (`review_skill_ahp.md`): AHP1, 5, 6, 8, 9, 10 yes; AHP3 (aspect, row width) logged; AHP4, 11, 12 fixed since; the 3× macro is `review/final_macro3x_04_bar_left.png`. Open: the materials at glance scale (V17).
43. no, reported: OOP walked once (`review_skill_oop.md`): OOP1, 2, 3, 5, 8, 10 fixed since; OOP7, 11 yes; OOP4, 6 NOT ASSESSED; OOP9: parked 0.230 ms GPU and 0.686 ms CPU p50 on the dimmed frames. Open: the colour budget (V12).
44. no, reported: DGM walked once (`review_skill_dgm.md`): DGM1, 4, 6, 9, 11, 13, 14 fixed since; DGM5, 7, 8, 10, 12 yes. Open: DGM2 (static labels under 4.5:1, V6) and the blind read's rpm zone (V5). No `*.actual.png` is staged; the goldens are lavapipe's.

## Shared places touched
- `crates/fh6-clusters/src/housing.rs`: `AmgOneF1` in the default-off arm of `housing::default_for` (DESIGN_BAR §2).
- `docs/TELEMETRY_USAGE_MATRIX.md`: the dash's own row.
- `tests/golden/images/AmgOneF1_*.png`: the dash's goldens.

## Requests for shared code
- `load_asset`, `light_weights` and the recipes' luminance helpers are copied between dashes (KPR9): one shared copy in `common/` and in `tools/asset-forge/src/hero/`.
- A shared 0–100 launch timer in `common/` (this dash's `LaunchTimer` and its hold are private).
- `visual-review flash` sees only the 12-frame limiter hold, so it cannot count WCAG's one-second window or the 3 to 6 Hz band (it prints NOT ASSESSED for both).
- The kit's font pack has no italic Saira; the scale's italics are the kit's synthetic slant (`TextStyle::slant`).
- `tools/asset-forge/src/main.rs` still documents the cloud lane and the Drive masters folder as the default; Runpod is closed.

## What sibling dashes must know
- A hostile `max_rpm` (`f32::MAX`) turns a "one dot per 500 rpm" loop into thousands of draw items: clamp the drawn scale (here 25,000 rpm) before looping.
- Lit LED stages in palette colours have very different luminance (green 0.75, red 0.31, blue 0.29): lift each to one floor (`led_ink`, 0.42 here), or a lit red LED fails 3:1 against an unlit lens.
- Clip a screen's content to the screen's rect (`p.clip`) and draw LEDs without bloom: glows otherwise leave the envelope.
- A figure inside a lit ring needs clear ground round it, or it blurs into the ring at the glance gate.
- Glance-gate boxes need background on every side: a box drawn tight round a glowing bar measures the glow against itself.
- After an upshift, rpm is still over the shift point for a frame or two: let the row only fall for a moment, or it relights over the new gear.

## My calls
- The rev scale draws to 25,000 rpm at most; numerals exist to 25.
- The power ring's scale end is the smallest round step at or above the highest power this car has shown, from a value seen on two frames in a row above 10 kW.
- Every lit LED stage is lifted to at least 0.42 relative luminance.
- READY / OFF follows rpm > 1. The last 0–100 time shows for 30 s, then the row returns to G.
- The boost row's label is latched per car once boost is seen, and reset on a car change.
- The red road edges and the navy cast stay as TJX asked, at levels under the static cap.

## Work log
- 2026-11-29: step 1 research, five-golden inspection, KPR1 to KPR5 (`09c0f3a4`); recipe and first renders; first build rejected; board v3; recode (`a010c064`); logo zone (`69778354`).
- 2026-11-30: v3.1 render (`1d5de849`, `f6501b66`); TJX: needs changes.
- 2026-12-01: newest-screen research, board v4, recode (`d4007818`); TJX: "Yes, finish it"; G5 cap (`4ad90618`); first goldens (`20707721`); closing-review run (cold reviewer and seven skills); fixes and assets v2 to v4 (`c422f8ab`, `3a29a988`, `eb8b7388`, `57dbcfef`, `9f536f78`, `b1d00da4`); design sign-off: no (issue 108).
- 2026-12-08: goldens (`8d78de20`); research (`aecee4aa`); sign-off patch and assets v5 (`d05d7fd0`); live benches; boards v5; the last code pass, the final render, goldens, this handover, the review panel and the merge.
