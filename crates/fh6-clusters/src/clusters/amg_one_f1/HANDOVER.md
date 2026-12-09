# HANDOVER: Dash · AmgOneF1 (catalog row 52)

**Thread / branch:** "Build AmgOneF1 dash", `claude/dash-amg_one_f1`, draft pull request #56  **Date:** 2026-11-29 to 2026-12-09  **Result:** not merged, held. TJX held the build of 2026-12-08 for new hardware ("New hardware images we want best of the best"); the wheel bar was rebuilt as v6, and the second review panel (2026-12-09, `ec821a36`) confirmed hardware and recreation gaps on it, so TJX's hold of 2026-12-08 still applies

The Mercedes-AMG ONE's driver display in the Race look of the newest customer cars, under the twelve shift LEDs of the yoke's carbon top bar. Findings and yes/no answers only; there are no scores in this file.

## What was built
- **Research:** [RESEARCH.md](RESEARCH.md): step 1 from the press photos at 6× and the game's ONE cockpit, the five-golden inspection, the reuse gate, "The most modern screen" (2026-12-01), the departures table and sibling uniqueness (2026-12-08), and the measured feature inventory.
- **Boards:** Penpot page `07 · AmgOneF1` (page id `05a6efaa-c835-805e-8009-04e1aeb21e67`). The four state boards the code follows, `AmgOneF1 · v5 after sign-off · <state>`: `01 idle` `75ca64ea-6610-80dd-8009-10ed8c579082`, `02 mid cruise` `75ca64ea-6610-80dd-8009-10ed021ad32b`, `03 redline strobe` `75ca64ea-6610-80dd-8009-10ed8edfdb07`, `04 drift braking` `75ca64ea-6610-80dd-8009-10ed9325ba90`. Before them: the board TJX accepted (v4, `3eee7194-b75b-8003-8009-0652ab82de81`), the board TJX approved for the recode (v3, `93a2be9b-27c0-8018-8009-057ea7442ff1`) and the four state boards of the first pass (`93a2be9b-27c0-8018-8009-04f7a34e9a39`, `…04f7a65d1214`, `…04f7afc782ce`, `…04f7b3ba704b`). PNG exports of v1 to v4 (`board_v1_02.png` to `board_v4_02.png`) and of the four v5 boards (`board_v5_01.png` to `board_v5_04.png`) are in `D:\FH6\dashes\amg_one_f1\boards\`. For the v6 hardware (the wheel bar, the label sizes, the shift row and the glass-edge catch) two more boards, `AmgOneF1 · v6 hardware · <state>`: `02 mid cruise` `75ca64ea-6610-80dd-8009-113fc1d68142` and `03 shift point` `75ca64ea-6610-80dd-8009-113fc5b93c39`, with the note `75ca64ea-6610-80dd-8009-114a52d6372b`; exports `board_v6_02_mid_cruise.png` and `board_v6_03_shift_point.png` in the same folder.
- **Dash:** `mod.rs`, one file (the zone table is in its header):
  - **Rev scale:** a thin ice-blue rail with a white dot every 500 rpm, from x −430 to the limiter at x 400, where a white mark stands; an amber fill from the left (printed at the static level up to idle, glowing above it); a red block over the last thousands; italic numerals from the car's own maximum (every 2000 above 16,000, drawn to 25,000 rpm at most); READY in green while the engine turns, else OFF.
  - **Gear:** Saira Condensed 800 at cap 120 (cap 96 for gear 10) between two blue bracket arcs that carry its neighbours, under an R N D selector row; the shared `HeroGear` entry on a change.
  - **Floor:** a faint navy cast, a teal pool brightest under the gear, a fan and rungs that run with speed, thick smooth red road edges whose far ends bend with lateral G, a blue-teal crest with the speed under it. Everything is clipped to the screen's rounded rect.
  - **Left stack:** torque (derived), boost (engine speed on a car that has shown no boost), and the 0–100 km/h (0–60 mph) time: running, the last run for 30 s, else total G.
  - **Right:** a segmented blue power ring on a round auto-ranging scale (its ends printed under it) with a yellow arrow, the power figure (a narrower cap for four digits) and the unit.
  - **Foot:** brake and throttle bars with 100 / 50 / 0 scales; the logo plate with the logo zone (`LogoZone`: brand, name or both).
  - **Wheel bar:** the Blender plate, v6 (a plain carbon bar whose ends run under the alcantara grips, a twill at fibre colour 0.12 under a narrow overhead strip, 12 lens caps of 40 px at pitch 54, each a frosted lip round a smoked face in a thin black seat) at three key azimuths cross-faded with the virtual light; a procedural bar when the files are missing. The LEDs fill left to right, 4 `go`, 4 `warning`, 4 `shift`, each lit stage lifted to at least 0.42 relative luminance. At the shift point all 12 take `shift` and stay lit, steady (tokens `revStages`); at the limiter (0.99 of the engine's maximum) the row strobes, and only the lenses: 10 Hz on its own clock, lit from the first frame, the halo kept lit through the dark phase (a 2 Hz breath in reduced-flash mode). The lit caps' glint sits on the side the key comes from. A falling pull keeps an LED 120 rpm longer; on an upshift the row goes dark on that frame and stays dark for 0.15 s while the rpm drops into the new gear.
  - **Light and small moments (v6, the plan agreed with the Hypercar orchestrator):** the cover glass's edge catches the category's one light (`VirtualLight`, upper left, swinging with lateral G) as a 1 px lobe at 0.16 that falls to nothing on the far side (the housing's rim does the same when the housing is on); an ignition sweep (when an engine the dash saw standing starts, the row lights left to right in its stage colours in 0.25 s and clears the same way, once; one fade in reduced-flash mode); a downshift's gear enters small (0.92 → 1.0) where an upshift's enters large (1.12 → 1.0); the floor's rungs at 0.14; the static labels at cap 18.
  - **Palette:** AMG red, ice blue, pointer yellow and the F1 shift blue as the factory palette under `AutoBrand`, the driver's palette otherwise. Housing: an OSD option, off by default (`housing::default_for`).
- **Asset recipe:** `tools/asset-forge/src/recipes/amg_one_f1.rs`: a seamless SDXL alcantara tile (no masked seam repaint), then the Blender wheel bar through the hero library (`Part::extrude`, `Part::lathe` for the lens caps and seats, `mat::carbon`, `mat::leather` with the tile, `mat::led_cap`, `mat::matte`) under its own rig at the three key azimuths, with a soft knee that holds the plate under the static cap.
- **Matrix:** the dash's row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Telemetry
- **Read as they are (all covered by the golden packets):** rpm (current, idle, limiter), the shift point from `Signals`, gear, speed, throttle, brake, lateral and total acceleration, power, boost, the race flag and the car ordinal (a change resets the power scale, the boost latch and the timer).
- **Derived, and named as such:** torque = power ÷ angular speed (the packet's own torque field is not covered by the golden packets and is not read); the 0–100 km/h time from speed and the frame time; the power ring's scale end, the smallest round step at or above the highest power this car has shown.
- **Not in the packet, not drawn:** HV battery, ERS, oil and battery temperatures, the drive program, DRS, the status lamps, fuel and lap data. Nothing is synthesised.

## Assets and masters
- **Runtime files (in git, `assets/clusters/amg_one_f1/ASSETS.md`):** `wheel_bar_0.png`, `wheel_bar_1.png`, `wheel_bar_2.png` (1320 × 114, 93 to 101 KB each; `amg_one_f1::bar_scene` and `bar_rig`, Cycles 384 samples, 2 px per 4K px box-filtered to 1:1, key at −135°, −160°, −110°; carbon tow 4 px, fibre colour 0.12; covered-pixel luminance p95 0.142, 0.120, 0.122 and max 0.193 to 0.194 after the knee, 0.272 to 0.282 as rendered; MIT).
- **Bespoke ComfyUI asset:** `amg_one_alcantara_nap.png` (SDXL, seed 52101, a raw-material prompt, 4096², made seamless with `img::make_seamless` only; block means within 1.24×, block contrast within 1.29×, seam score 1.168; rendered into the grips; CreativeML Open RAIL++-M output). Rejected at the 1:1 vet: seed 52016 (a smeared seam patch) and the v5 tile `amg_one_alcantara_grip.png`, seed 52017 (the masked seam repaint redrew the nap as unlike blocks with invented shapes).
- **Masters:** `D:\FH6\dashes\amg_one_f1\masters\hero_amg_one_f1_wheel_bar\beauty_0.png`, `beauty_1.png`, `beauty_2.png` (2640 × 228) and `masters\comfyui\amg_one_alcantara_nap.png` (4096²), written on 2026-12-09; the rejected `amg_one_alcantara_grip.png` is still in `masters\comfyui\` and nothing uses it; the earlier Drive copies and the step-1 reference photos are in `masters\google-drive\` and `research\references\` of the same folder.
- **Where they were built:** the first version on the cloud lane on 2026-11-29 (the run joined pods other threads had started, so the spend log attributes no session to this thread); v2 to v6 on the PC's RTX card under `gpu.lock`, v5 and v6 after Runpod was closed for good on 2026-12-08 (TJX).
- **Prebuild kit:** `carbon_twill_rim` is the same hero material, `mat::carbon`; the bar re-makes it in its own render with a 4 px tow and the fibre's reflectance raised from 0.018 to 0.12 (at 0.018 the weave showed only as relief and read as a basket); `antiglare_matte_grain` is not used (RESEARCH.md section 8, marked superseded; the v6 reuse gate is in RESEARCH.md, `Hardware v6`).

## Direction check
TJX reviewed the builds in this thread, so TJX's own words decide (AGENTS.md rule 12):
- **First build** (the photos' layout drawn flat grey on black): TJX: "okay this looks nothing like the real life version". Finding: the zones matched the photos, the look did not (colour, glow, line shapes, type case). Done: board v3 redrawn from a 6× crop of press photo 22C0211_047 and posted beside the photo and the build. TJX: "Yes, recode it".
- **Render v3.1:** TJX: "Needs changes", then "do research so it looks like the most moder version,Navy screen glow,Smooth thick red edges". Done: a research workflow on the newest customer cars (four search angles, each finding checked again; RESEARCH.md, "The most modern screen"), board v4, recode, render; the navy cast and the thick, smooth red edges are in every build since.
- **Render v4:** TJX: "Yes, finish it".
- After that the thread reviewed itself (rule 12): the cold reviewer and seven review skills once each at `27bb4c33`, the Hypercar orchestrator's findings on `65324e14`, and the design sign-off board's issue 108 on the same render set. "Review findings" below has each.
- **Merged-ready build of 2026-12-08, held:** the panel had reported the wheel bar's hardware and other gaps as "reported, not fixed". TJX (relayed by the coordinator, 2026-12-08): "New hardware images we want best of the best". Done: the wheel bar rebuilt as v6 (new plates, new alcantara master, lens caps after the real cap at 6×), the row's strobe moved to the limiter, the labels enlarged, and the future-look plan (light, ignition sweep, downshift entry) agreed with the Hypercar orchestrator, whose yes is not TJX's; real, board and render sheets posted in the thread.

## Changes from the real display and from the brief
RESEARCH.md, "Departures logged after the design sign-off", holds the table with the reason for each; in short:
1. The screen is 920 × 474 (1.94:1) for the real panel's about 1.75:1, so the wheel bar fits the envelope under it.
2. The gear is cap 120 (the brief's starting layout said 220): the real screen's proportion.
3. The rev fill is a uniform amber bar (the newest-screen research), stays amber at the limiter, and READY is green: the real screen's own behaviour against the Race Dash family spec.
4. The LED lenses are larger than real (40 px at pitch 54 in a 66 px bar) and the row wider, for glance size and the 40 px shift-symbol rule; every lit stage is lifted to 0.42 luminance, so the red stage reads as a light red. The lens is a cap with a frosted lip round a smoked face, after the real cap at 6×; its exact section is our reading of that photo.
5. The lit LED colours (4 green, 4 red, 4 blue, all blue at the shift point) are the game's order and the F1 convention. The real row lit is not seen in any source (searched: AMG 6:29 onboard, carwow, press text), so it cannot be copied from one today.
6. The left stack, the right meter and the bottom bars carry torque, boost, the 0–100 time, power and the pedals in place of the hybrid data, which is not in the packet ("MBUX but better", DESIGN_BAR §2).
7. The bottom status row (outside temperature, lamps, clock) is left out; so is fuel.
8. The red road edges are drawn in every mode, thick and smooth (TJX: "Smooth thick red edges"); on the real car they were seen in Race Plus and Strat 2 frames only.
9. The navy cast over the screen is TJX's "Navy screen glow"; the real ground is near-black with a faint blue cast.
10. The selector row is R N D (the game sends no Park). A white limiter mark on the rail is ours.
11. The housing is a procedural OSD option, off by default; no Blender housing was made.
12. No lap delta line (the brief's starting layout): no lap data outside a race.
13. The row is steady in the shift colour from the shift point (0.97 of the limiter) and strobes only at the limiter (0.99 of the maximum), the tokens' `revStages` rule; the shared `common/tach.rs` still strobes from the shift point, which is reported for a shared ruling (first review panel, finding 2; fixed in this dash on 2026-12-09).
14. The fine rays above the rail and the soft blue-white ground of the newest cars' screen are seen in the sources and not built; the ring's scale auto-ranges (the real meter is the traction-control dial). RESEARCH.md logs each.

## Performance (RTX 3070 Ti Laptop, `preview-export --cluster AmgOneF1`, 3840 × 2160, cockpit: the catalog's only view)
| State | GPU | Draws, instances |
|---|---|---|
| `01_idle` | 0.249 ms | 5, 184 |
| `02_mid_cruise` | 0.268 ms | 6, 188 |
| `03_redline_strobe` | 0.276 ms | 7, 225 |
| `04_drift_braking` | 0.270 ms | 7, 199 |

The v6 build (`77177f1e`), rendered on 2026-12-09. Sequence: 60 frames, GPU p50 0.269 ms, p99 0.278 ms. The parked look is `01_idle` (0.249 ms); the idle dim is the host's, and the bench reports its CPU only (0.610 ms p50 on the dimmed frames, "Live bench"): no tool times the GPU on a dimmed frame (OOP9, reported). The build of 2026-12-08 read 0.230 to 0.256 ms.

## Visual review (closing review, 2026-12-08)
Walked on the render of `88b7766d`; the numbers of V6, V11, V22 and V24 and the answers the review panel changed (V15, V16, V23, V24) are from the final render, made after the panel's fixes. Images and tool output: `mockups/AmgOneF1/review/` (`final_*.png` of the render the panel saw, `panelfix_*.png` of the final one, the glance, squint, stretch, static, flash and motion files) and `D:\FH6\dashes\amg_one_f1\renders\2026-12-08_evidence\final3\measure.txt` (`final2\measure.txt` for the render the panel saw).

**The v6 build, measured again on 2026-12-09** (render of `77177f1e`; tool output in `D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v6_hardware\logs\`: `measure_v6b.txt`, `static_v6b_full.txt`, `flash_v6b_full.txt`, `motion_v6b_full.txt`; images in `mockups/AmgOneF1/review/` and the `vet2\` folder beside the logs). These lines replace the same-numbered lines below; every other line below is the answer of 2026-12-08 on the build before v6, and the second review panel checks them on the v6 build.
- V6 no, reported. `glance` over the four states: gear 7.7, 12.3, 11.5, 11.5:1 (needs 7): yes. Speed 7.0, 7.6, 7.4, 7.2:1 (needs 4.5): yes. Lit LEDs 3.9:1 (03) and 7.1:1 (04) (needs 3): yes; the unlit row is 1.7:1, dark until alert. Torque value 6.0, 5.4, 4.8, 4.9:1 and the power figure 7.3, 6.3, 5.2, 5.7:1 in a zone with ground on each side: yes; the power figure in the sign-off board's tight zone is 8.1, 4.2, 3.4, 3.9:1: no in three states. Rev fill 1.6 (idle, printed), 3.8, 2.8, 3.4:1 (needs 3): no at the limiter, the same figures as the build of 2026-12-08. The static labels, units and the selector row are 1.9 to 2.4:1 (needs 4.5) at cap 18: no. They are printed at 0.19, just under the static cap of 0.20, and blurred text at that level cannot reach 4.5:1; `BoschDdu` and `Gt7HoodPro` report the same. A ruling is needed (raise the cap for small text, or accept it).
- V8 yes: a lens is 40 px across at pitch 54 (34 px before), the 40 px of a shift symbol; the lit row is 634 px wide; the static labels are cap 18.
- V9 yes: the flash map marks the twelve lenses (12 areas of 40 × 40 px, 1,254 to 1,257 px each) and nine small areas, 70 px in all, where a scrolling floor rung crosses a red road edge (see V22); no digit is marked.
- V11 yes: `static` over the four states: static p95 0.081 against live p95 0.927; "at or below 0.2 (p95): yes"; no area is marked over the cap. The plates alone: bar p95 0.150 to 0.157 and max 0.195, grips max 0.098, 0 px over 0.20 (`vet2\plates_stats.txt`). The 0.328 sliver at the bar's top-left corner is gone: the bar's ends now run under the grips.
- V17 yes for the bar and the lenses, no for the grips, reported: at 1:1 (`render_bar_04_1to1.png` in the v6 folder) the weave steps along diagonals, as a twill, and each unlit lens reads as a cap with a pale lip round a smoked face in a seat. The grips still read as a dark matte form at 1:1 (p50 0.021); their nap shows at 3× and 6× (`vet2\`).
- V18: C1 yes now (the painted catchlight along the bar's top edge is removed; the plate's own render carries the light). E1 yes now (the unlit lens has a lip, a face and a seat; `vet2\plate0_lenses_x6.png` beside the real cap, `lens_real_dome_cap.png`). The cover glass's edge catch is the shared `bezel::lit_rim`, a painted lobe by design.
- V21 yes: `motion`: "stalls: 0"; the row takes the shift colour on frame 27 and stays steady; the strobe's first edges fall on frames 31, 34 and 37; the gear changes on frame 42.
- V22 yes for what the tool can show: `flash --frames 30-41`: 15,062 px flash at 10.0 Hz, all inside 634 × 40 px (the row), "3 on / 3 off (50 ms / 50 ms)" in every one of the 12 lens areas; the worst 10-degree field holds 7,782 of 21,526 px²: yes; no taller than the strip (42 px): yes, 40 px. The first v6 render read 46 px, because the lenses' halo blinked with them; now only the lens blinks and its halo stays lit through the dark phase. Red: 70 px in nine areas of 1 to 22 px are counted at 6.7 Hz ("8 on / 1 off"): a floor rung, raised to 0.14 in v6, scrolls across the red road edges once in nine frames (the box at 4K 1721,1793 reads green 0.084 on frames 33 to 38 and 0.10 to 0.115 on the others). It is a moving line, not a blink, and far under the area limit; on 2026-12-08, with fainter rungs, the tool counted 0 px. The 3 to 6 Hz band and the one-second count: NOT ASSESSED by the tool (12 frames).
- V23 yes: `review/v6_shift_27_41_42_43.png`: frame 27 shows "3" under twelve steady blue lenses, frame 41 the same at the limiter, frame 42 shows "4" at once with the row dark, and the row is dark on 43.
- V24 yes: `motion` marks one spike, frame 10 (3.56% changed, 4.3 times its neighbours): the sequence's own jump from idle to the pull. Frame 27 (3.73%), where the row takes the shift colour, is not marked.
- V26 yes: the four goldens were opened after the last write (`goldens\goldens_v6_sheet.png` in the v6 folder): N and 0 mph with 900 rpm and a dark row; 4 and 118 mph; 5 and 152 mph with all twelve lenses blue; 3 and 74 mph with four green lenses and the brake bar red. They differ from the goldens of 2026-12-08 by the v6 work, all intended.
- Not in any still or in the sequence: the ignition sweep and the downshift's small entry. The review sequence has no engine start and no downshift, so both are checked by unit test only (`the_ignition_sweep_runs_once_when_a_standing_engine_starts` and the tests beside it); a request for those frames in `review::sequence_frame` is under "Requests for shared code".


**A. Process**
- V1 yes: `review/closing_freeze.md`, written 2026-12-01 before the closing render was opened (rank order, inventory F1 to F14, key frames). One of its key frames was wrong and is logged, not edited: the row takes the shift colour at frame 27, where it said 29 or 30.
- V2 no, reported (it cannot be done afterwards): the thread wrote no cold description of its own, with the mirror and the luminance view, before it opened its notes for this round. What stands in its place: the cold reviewer's own description of the composite (`review_cold-reviewer.md`), and the design-critique run, which checked TJX's rejection patterns against crops and found pattern (c) on the wheel bar ("a cut-out plate pasted under the screen"); the bar was re-rendered four times after it.
- V3 yes: one cold reviewer, once (2026-12-01, `27bb4c33`); each finding is under "Review findings" with what was done.

**B. Glance and legibility**
- V4 yes, on the build of `27bb4c33`: the cold reviewer named the gear first. No cold read was made of the final build (the reviewer runs once).
- V5 no, and it cannot be fixed afterwards (one run): blind read, seed 5201 (`review/blind_key_5201.txt`): gears 8 of 8, speeds within 1 on every frame, but the rpm zone was wrong on glance_05 ("high" for a mid frame at 78%) and undecided on 03 and 06. Changed since: a white limiter mark, the rail runs to the scale's end, and the fill is printed (not glowing) below idle.
- V6 no, reported. `glance` over the four states: gear 7.8, 12.3, 11.5, 11.5:1 (needs 7): yes. Speed 7.0, 7.6, 7.4, 7.2:1 (needs 4.5): yes. Lit LEDs 4.3:1 (03) and 8.4:1 (04) (needs 3): yes; the unlit row is 1.4:1, dark until alert. Torque value 5.5, 6.2, 5.6, 5.3:1: yes. Power figure 7.3, 6.3, 5.2, 5.7:1 in a zone with ground on each side (120 × 40): yes; in the sign-off board's tight zone (78 × 34) it is 8.1, 4.2, 3.4, 3.9:1 (2.8 before the ring was thinned): no there. Rev fill 3.8 (02), 2.8 (03, the fill covers the whole zone), 3.4 (04) against 3 for a graphic; 1.6 at idle, where it is a printed stub. Throttle fill 6.8:1 (04): yes. No: the brake fill, 2.5:1 in 04 against 3 (1.8 before the fill went from 5 to 8 px after the panel), the static labels (2.7 to 3.6:1) and the selector row (2.1:1). They are static, so the 0.20 cap of line 28 holds them under 4.5:1 at the blur gate; at 1:1 they are opaque ink at 0.19 on a ground of 0.003 to 0.01.
- V7 yes: in the squint views the LED zone is 0.055 (idle, dark), 0.49 over 4 lenses (04) and 0.44 over 12 (03); in the limiter hold the row is all lit for 3 frames and dark for 3 (`review/final_shift_39_48.png`, frames 39 to 41 lit).
- V8 no, reported: the gear is cap 120 (96 for "10"), the speed 56, the stack values 24, the power figure 30 (22 with four digits), the scale numerals 20, the neighbours 22: all over 17.7 px. A single LED lens is 34 px across, under the 40 px of a shift symbol; the lit row is 584 px wide. The lens size is fixed by the 60 px bar and the rendered plates (the real lenses are smaller still). Strokes: rail 2 px, fill 6 px.
- V9 yes: the flash map marks only the twelve lenses (12 areas, each about 42 × 40 px); no digit is marked.

**C. Hierarchy and colour**
- V10 yes: from glance to squint the labels, the selector row and the unlit lenses go first; the gear stays the strongest mass in every state (7.8 to 12.3:1), then the speed, the lit row and the fill. The red edges are still seen in the squint view at idle beside a "0" speed: reported under V12.
- V11 yes: `static` over the four states: static p95 0.074 against live p95 0.927; "at or below 0.2 (p95): yes", and no area is marked over the cap. The p95 hides one small part: the panel's technical artist probed a 2 to 3 px sliver at the bar plate's top-left corner at 0.328 (the bar alone: p95 0.045, max 0.328); it is in the rendered plate and is reported (review panel, findings 7 and 8). A first run on this build marked two rail dots at 0.203 and 0.202 (the 1000 and 7000 rpm dots); the dots got their own level (0.16, `88b7766d`), and the render and this check were made again.
- V12 no, reported. Red also shows off the redline: the road edges (TJX: "Smooth thick red edges") and the scale's red block (the real screen's), both steady and under the static cap; the brake bar is red while braking. The product page's colour badges are over budget: of the coloured pixels in `02`, hue 240 to 270° is 49%, red 16%, teal 16% (the navy cast and the teal floor are TJX's "Navy screen glow" and the real screen's floor). `cvd` sheets of `03` and `04`: the LED stages read by position and count in every panel, and every lit stage is over 3:1 against an unlit lens without colour.

**D. The real display and the board**
- V13 no, and it cannot be fixed afterwards (one run): with the logo masked the cold reviewer's answer to the maker was "Don't know". Changed since: the R N D selector, the rail to the screen's end, the frosted lenses in a twill bar.
- V14 yes: RESEARCH.md, "Feature inventory, measured": F1 to F14, each with the reference value, the measured render value and matched or the logged change.
- V15 no, reported (the thread answered yes; the panel's design director answered no and the checker let the no stand): `review/final_coarse_real_render.png` and `final_coarse_render_real.png` (blur 10, both orders): the same masses in the same places (top rail with the red block at the right, the gear in the middle, the stack left, the round meter with its yellow mark right, the two red edges, the speed at the foot), but not the same light: the real screen's ground is a much brighter blue-white field than the render's navy cast. Also different by logged changes: no status row, and the wheel bar under the screen.
- V16 no, reported (the thread answered yes; the checker confirmed the design director's no): `review/final_real_board_render.png` and `final_boards_renders.png`: each board zone at the same place and size in the render (the boards were drawn from the `Geom` constants), but the screen's content is nearly the board's; only the Blender bar is richer, so the render does not clearly outclass the board.

**E. Materials, light and glass**
- V17 no, reported: at 1:1 in the full frame the bar reads as dark carbon under a thin top-edge catchlight and the lenses as even grey discs; the shoulders read as a dark matte grip, and their suede nap shows only in the 3× macro (`review/final_bar_04_1to1.png`, `final_macro3x_04_bar_left.png`). The plates stay near 0.02 to 0.05 luminance, as static parts on an OLED.
- V18 no, reported, by check of `references/materials.md`: L2 yes (the bar's top band and the lens glints share the upper-left key). C1 no (the top-edge catchlight is painted, not a reflection). C2 yes (`diff` of the carbon between `02` and `04`: mean dE 1.93, 25.6% of pixels over dE 3). E1 no (the unlit lens is frosted and near flush, as on press photo 22C0211_054: a soft highlight, not a sharp one). E2 yes (the lit cap keeps its glint). T3 no at 1:1 (see V17). W3 no for the gloss level: the real bar is gloss carbon in daylight. Added by the panel's technical artist: S1 no (no contact darkening where the bar meets the shoulder) and M7 no (the corner sliver of V11).
- V19 NOT ASSESSED: the dash has no glass.
- V20 yes: `stretch` on the four full frames: "outside the cockpit envelope plus 40 px: 0 px not off (0 faint, 0 lit)"; `probe`: "the frame's corners are off: yes"; the stretched views show the screen's cast and the plates only, with no rectangle edge or speckle.

**F. Motion**
- V21 yes: `motion`: "stalls: 0"; the row takes the shift colour on frame 27, the strobe's edges fall on frames 30, 33, 36 and 39, and the gear changes on frame 42.
- V22 yes for what the tool can show: `flash --frames 30-41`: 15,122 px flash at 10.0 Hz, all inside 590 × 40 px (the row); "3 on / 3 off (50 ms / 50 ms)" in every one of the 12 areas; red flashes 0 px; the worst 10-degree field holds 8,676 of 21,526 px²: yes; no taller than the strip: yes (40 px). The 3 to 6 Hz band and the one-second count: NOT ASSESSED by the tool (12 frames); in code the strobe is 10 Hz on its own clock, and 2 Hz in reduced-flash mode.
- V23 yes, after the panel's fix: `review/panelfix_shift_41_44.png`: frame 41 shows "3" under twelve blue lenses; frame 42 shows "4" at once (entry scale 1.12, settled by frame 47) with the row dark, and the row stays dark on 43 and 44; no blank or doubled gear. On the render the panel saw (`review/final_shift_39_48.png`) the row relit in its stage colours over the new gear on frame 42 and showed six lenses on 43 (finding 1).
- V24 yes: `motion` marks one spike, frame 10 (3.20% changed, 4.8 times its neighbours): the sequence's own jump from idle to the pull (N, 0 mph, 900 rpm, then 3, 38 mph, 2600 rpm). Frame 27, where the row takes the shift colour, is not marked. The strobe edges and the upshift frames are the data's. (This line named frame 27 before the panel; corrected.)

**G. Regressions**
- V25 yes: before (the scaffold, `D:\FH6\dashes\amg_one_f1\renders\2026-12-08_evidence\before\`) against the final render, `docs/handover-shots/cluster-amg_one_f1-before_after.png`: the before's failure (a placeholder with none of the real screen) is gone; it did nothing better.
- V26 yes: the four goldens were opened after the last write (see "Verification output"); they differ from the goldens of `f76c07cf` by the panel's fixes (the row dark on the upshift does not show in a still; the ring's end numerals, the rungs, the pedal fill, the catchlight and the glint do), all intended.

## Review findings (each run once; fixed, or the reason)
Full texts: `D:\FH6\dashes\amg_one_f1\renders\2026-12-08_evidence\review_skill_*.md`, `review_cold-reviewer.md`, `issue108.md`; the sign-off board's seat folders are in `D:\FH6\dashes\amg_one_f1\review\`.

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
- `kit-and-prebuild-reuse-gate`: KPR1 to KPR5 yes. KPR7: polylines over 8 segments (chunked, `c422f8ab`); the RESEARCH inventory named the wrong shared parts (corrected); the housing is not a Blender part (logged); the anti-glare grain is unused (marked superseded). KPR8: square shoulder ends (rounded grips), bevel specks every 32 px (finer bevel, 4 px tow; the panel still found specks about every 16 px along the top bevel, reported). KPR9: the alcantara tile's smeared patch (re-seeded). Shared-code requests are below.
- `automotive-hardware-parity`: AHP1, 5, 6, 8, 9, 10 yes. AHP3: the aspect and the LED row's width (logged). AHP4: no clear coat, flat shoulders, flat lit cap, glossy unlit lens (twill and a top-edge catchlight, shaded rounded shoulders, the dash's own `draw_led` with a glint, frosted lenses). AHP11: the pool outside the envelope (clipped) and four-digit power (a narrower cap and a test). AHP12: gap spill and a diagonal edge (gone with the clip and no bloom).
- `optical-oled-physics-audit`: OOP7, 11 yes; OOP4, 6 NOT ASSESSED (no glass; cockpit only). OOP1, 2, 8: spills, cut glows, bloom tails (fixed by the clip and by drawing the LEDs without bloom). OOP3: near-white glints (frosted lenses, plates at 0.4 light). OOP5, 10: the amber fill static up to idle, and the last 0–100 time held for ever (the fill is printed at the static level below idle; the time shows for 30 s). OOP9: the parked bench (run, below). The colour budget: see V12.
- `driver-glance-and-motion-audit`: DGM5, 7, 8, 10, 12 yes. DGM1: squint order (road level and glows lowered). DGM2: labels under 4.5:1 (the static cap) and small caps (raised). DGM4: the fill overshot after an upshift (reset on a shift). DGM6, 9: arrow jitter (the ring follows the held figure). DGM11: sibling section and extreme-engine tests (added). DGM13: stale goldens (rewritten). DGM14: relight after an upshift (fixed) and gear 10 (cap 96 and a test). It also found the freeze file's key frames wrong: the strobe starts at frame 27, so frames 30 to 32 are an off phase.
- `design:design-critique`: "mph" beside the throttle's "0" (bars moved), the crest touching the digits (speed lowered to y 80), the road tip crossing the bracket in a drift (`ROAD_TIP_MIN_X`, `BEND_MAX 45`), the ring full at cruise (auto-ranging scale), row 3 changing its meaning (reported: it is the timer, or G when no run is on record), the red edges most salient (TJX's call, level lowered).
- `design:accessibility-review`: labels, pedal and scale numerals under 4.5:1 (the static cap), unlit selector boxes and ring segments (outlined boxes, segments at 0.11), the red and blue LED stages against an unlit lens (lifted by `led_ink`), no hysteresis on the shift condition (120 rpm added). A driver-chosen palette: NOT ASSESSED.
- `rust-review`: a car change kept the turbo latch and the timer (reset added), the numeral table was short (to 25, with a test), `light_weights` had no guard (added, with a test), `animating()` missed the bend and the ring (added), a dead field (removed), two recipe nits (done). Left as they are: the dot loop steps a float (bounded by the 25,000 rpm cap), `LaunchTimer` keeps two bools (three real states and a guard), and two recipe nits (`unwrap_or(SWING[0])`, one re-collect).

**Hypercar orchestrator (2026-12-01, on `65324e14`).** 1. LED count "15", flush lenses, staged colours: the count is 12 on press photo 22C0211_054 at 4× and in the game's frames, so 12 stands; the lenses are now frosted and near flush; the stages fill 4 green, 4 red, 4 blue. 2. The slab and the shoulders: re-rendered (twill, coat band, alcantara grips). 3. Neighbour gears twice: fixed. 4. The floor a flat gradient: a fan and rungs over the pool; it stays a glow, not a lit plane. 5. The bevelled logo plate: flat now.

**Design sign-off board (issue 108, 2026-12-01, render set of `65324e14`): `DESIGN SIGN-OFF AmgOneF1: no`, 42 confirmed findings.**
- Fixed in `c422f8ab` to `d05d7fd0` and the commit after it: F1 (equal-luminance LED stages), F2 (edge and wing levels), F5 (limiter mark), F6 (ring scale), F7 (fill glow sigma 5), F8, F9 (edge fade, clip, tip limit), F10 (crest gap), F11 (one READY; the boost label is latched per car), F12, F14 (rail to the scale's end), F15 to F21 and F40 to F42 (RESEARCH.md), F23 to F27 (plates v2 to v5, the top-edge catchlight), F28 (clip), F30 (stack glow removed), F31 (marked superseded), F33 (the row does not relight after an upshift; dark from the upshift frame since the panel), F34 (ring follows the figure), F35, F36 (rendered at the head), F37 (gear 10), F39 (ledger luminance).
- F4 (power figure under 4.5:1 with a full ring): the ring is thinner and wider (inner edge 48 → 56 px); the measured result is in V6.
- Reported, not fixed: F3 (static labels and units under 4.5:1: the 0.20 static cap wins; V6), F29 (colour budget: the navy cast and the teal floor are TJX's "Navy screen glow", so the base hue cannot reach 80% of lit pixels; needs a ruling, reported to the coordinator), F38 (the code keeps a hood scale, but the catalog lists the cockpit only and no hood render exists).
- F13 (TV1, TV6 against the goldens and the real screen) is the board's own re-check. F22 and F32 asked for no change.

## Live bench (2026-12-09, RTX 3070 Ti Laptop, DX12, 120 Hz; `mock-udp` at 60 Hz, `--bench-seconds 60`)
TJX approved the runs in this thread ("Yes, run them now"; "Yes auth all tools" for the close-out's runs). The three runs below are of the v6 build (`77177f1e`, release binaries built from that code), one after another under the local GPU lane, while other threads' builds held the build lane's seats. Reports: `mockups/AmgOneF1/live_bench_AmgOneF1.md`, `live_bench_CarplayIsland.md`, `live_bench_AmgOneF1_parked.md` (copies in `D:\FH6\dashes\amg_one_f1\renders\final_2026-12-09_v6\`).

| Run | Frames | Packets shown | CPU per frame p50 / p99 / max (ms) | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|
| AmgOneF1, `bmw_m4_cs` | 5889 (98.1 fps) | 3238 | 0.702 / 1.141 / 3.521 | 0.713 / 2.150 |
| Scaffold `CarplayIsland`, `bmw_m4_cs` | 5822 (97.0 fps) | 3401 | 0.677 / 1.263 / 3.470 | 0.700 / 2.426 |
| AmgOneF1, `parked` | 3483 (58.1 fps) | 3483 | 0.599 / 1.074 / 1.427 | 0.646 / 1.126 |

- The dash's own share of the CPU p50 is 0.702 − 0.677 = 0.025 ms, under 0.3 ms. Its build step (config, layout, signals, `update`) is 0.006 ms p50 against the scaffold's 0.004, and the whole draw step 0.043 ms p50 against 0.034.
- Parked, the idle-dimmed frames only: 0.610 / 1.025 / 1.308 ms over 1868 frames. The bench has no GPU time for those frames (OOP9, reported).
- Receive to present p99 is under one display frame in all three runs. "Under 1 ms CPU per frame" at p99 is not met in any of the three, the scaffold included (1.263 ms): the PC was running other threads' builds. On the quieter PC of 2026-12-08 the build before v6 read 0.553 / 0.821 ms and the scaffold 0.589 / 0.878 ms, both met; those reports are in `D:\FH6\dashes\amg_one_f1\renders\final_2026-12-08_after_panel\`.

## Before and after pair, handover shots
All from the v6 render (`preview-export --cluster AmgOneF1` of `77177f1e`), in `docs/handover-shots/`:
- `cluster-amg_one_f1-before_after.png`: the scaffold placeholder (before) beside the v6 render (after).
- `cluster-amg_one_f1-real_board_render.png`: the real display (press photo 22C0211_047 at 6×), board v6 02 and the render, side by side (TJX, 2026-11-29: the recreation must match the reference). The board's PNG was exported before its lenses got their lip stroke and the rim-catch note.
- `cluster-amg_one_f1-01_idle.png`, `-02_mid_cruise.png`, `-03_redline_strobe.png`, `-04_drift_braking.png`: the four states, cockpit view (the catalog's only view for this dash).

For the wheel bar, real, board and render at 1:1 and 6× are in `D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v6_hardware\vet2\` (`real_board_render_v6_bar.png`, `plate0_lenses_x6.png`, `plate0_corner_l_x6.png`), with the lens look-dev rounds in `lookdev\lens\`. The full review set of the v6 build (states, 60-frame sequence, `review/` sheets, the bench reports) is in `D:\FH6\dashes\amg_one_f1\renders\final_2026-12-09_v6\`; the sets of the build before v6 are in `renders\final_2026-12-08_after_panel\` and `renders\final_2026-12-08\`, and the first panel's files in `review\panel_closing\`.

## Verification output
Real output. Builds ran under the build lane with the target on the FH6 drive and `CARGO_BUILD_JOBS=2`; the goldens ran on lavapipe in WSL on the PC (`docs/goldens.md`). The block is the v6 code (`77177f1e`); the workspace gate of `AGENTS.md` rule 16 step 3 is under "Merge gate".

```
the v6 code, Windows, rustc 1.100:
cargo fmt --all                                     clean (exit 0)
cargo fmt --all -- --check  (on ec821a36)           exit 0, no output
cargo test -p fh6-clusters --lib amg_one_f1         test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 376 filtered out
cargo test -p asset-forge amg_one_f1                test result: ok. 12 passed; 0 failed
cargo test -p fh6-clusters --test dash_gates        test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 56.84s
cargo clippy -p fh6-clusters --all-targets -- -D warnings      Finished (no warning)
cargo clippy -p asset-forge --all-targets -- -D warnings       Finished (no warning)
asset-forge --masters amg_one_f1 build --set amg_one_f1        wheel_bar_0..2: p95 0.142, 0.120, 0.122; max 0.193, 0.194, 0.194
cargo run --release -p preview-export -- --cluster AmgOneF1
  01_idle                   0.249 ms GPU    5 draws   184 instances
  02_mid_cruise             0.268 ms GPU    6 draws   188 instances
  03_redline_strobe         0.276 ms GPU    7 draws   225 instances
  04_drift_braking          0.270 ms GPU    7 draws   199 instances
  sequence: 60 frames, GPU p50 0.269 ms, p99 0.278 ms

the v6 code + the local-only Vulkan switch (never committed), WSL as root, CARGO_TARGET_DIR on the FH6 drive:
cargo test -p fh6-clusters --test golden_images amg_one_f1 -- --nocapture
  write 1   image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))
            test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out
  check 1   image goldens: Check on llvmpipe (...)   test result: ok. 1 passed; 0 failed
  check 2   image goldens: Check on llvmpipe (...)   test result: ok. 1 passed; 0 failed
  write 2   image goldens: Write on llvmpipe (...)   test result: ok. 1 passed; 0 failed
  sha256 after write 1 = after write 2 (cmp: identical):
  40f9219459e19e70d856089fa663c1c1ddc81c5a938e2f2d0b81886a71417af5  AmgOneF1_01_idle.png
  02c1cb759b11a2f64e64896f723e62fef9fcd2b843b3fbe90c9a04434360cd6e  AmgOneF1_02_mid_cruise.png
  1e572fdba25d7f05eb3d216c535997d46d20f021f99f1bf3bf41eddbb1857fa7  AmgOneF1_03_redline_strobe.png
  ffbb6444883e44a4288ef8cd39cb180d18ea5a4b186eb6e24cbfb5bb8152eb79  AmgOneF1_04_drift_braking.png
  (before the write: c14dc47d… 6e005343… 83a43318… 1741fcf7…, the goldens of 2026-12-08)
```

After the write, no `*.actual.png` was left, `Cargo.toml`, `Cargo.lock` and `crates/fh6-gpu/src/context.rs` were restored (`git status` listed only this dash's files), and the four goldens were opened and looked at (V26 above).

The logs are in `D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v6_hardware\logs\` and `goldens\` (`golden_log.txt`, the hash files); those of the build before v6 are in `renders\2026-12-08_evidence\`.

### Merge gate
Not run yet on the v6 build. The gate of 2026-12-08 passed on `a55c469b` (`renders\2026-12-08_evidence\merge_gate\exit.txt`: fmt, check, clippy, test, dash_gates, review_panel_gate and parity all 0; its golden re-check was cancelled when the merge was held), and that head did not merge. The gate runs again on the merge head after the second review panel; its output is added here by the commit after it.

## Closing review (fixed checklist, CLUSTER_PROMPT.md, 2026-12-08)
The answers below are those of 2026-12-08, on the build before v6. The lines v6 changes are under "Visual review" (the block of 2026-12-09) and the items of `TASK.md`; the checklist is walked once more with the second review panel on the v6 build.

Gate outputs are under "Verification output". A no that could not be fixed is marked "reported": it is in this file, in the thread and with the coordinator.

**A. Hard rules**
1. yes: the module reads no pad state (no `buttons`, no `0xF000`; a search finds none).
2. yes: no `todo!()`, no stub. Torque is derived from power and rpm (the packet's torque field is not covered by the golden packets and is not read); the 0–100 time comes from speed and the frame time; both are named under "Telemetry".
3. yes: no `unwrap()`, `expect()`, `panic!` or `unsafe` outside the tests (a search finds none; clippy with the workspace lints is clean).
4. yes: `format!` and `tracing::warn!` only in `new()` and `load_asset` (asset paths at start-up), `Box::new` only in `make`; `warm_frames_do_not_allocate` passes in `dash_gates`.
5. yes: 0.249, 0.268, 0.276, 0.270 ms on the v6 build; sequence p99 0.278 ms (cockpit, the catalog's only view).
6. yes for the dash's share, no for the p99 target: on the v6 build the dash's share of the CPU p50 is 0.025 ms (0.702 against the scaffold's 0.677 ms). The p99 was 1.141 against the scaffold's 1.263 ms, both over 1 ms on a PC busy with other builds (0.821 against 0.878 ms on 2026-12-08).
7. yes: rpm, speed and gear reach the screen on the frame they arrive; the dash's own holds are display hysteresis (digits by `Hysteresis`, the LED row's 120 rpm fall, 0.15 s after an upshift) and the kit springs on the ring's fill and the road's bend.
8. yes: `draw()` has no path of its own round the host's hide.
9. yes: Rust only; the bpy is Rust strings in the recipe.
10. yes: every commit of the branch is by TJX with no trailer (`git log --format='%an <%ae>' origin/main..HEAD | sort | uniq -c` prints one line, `TJX <TJX@Ngage.com>`; `git log origin/main..HEAD --format=%B` holds no `Co-authored` line), and no tracked file of the dash holds a real name, a personal path or email.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes: the commands and their real output are under "Verification output", with `cargo check` and the workspace gate on the merge head under "Merge gate" (the panel found neither at `f76c07cf`: finding 21).

**B. Rendering laws**
14. yes: premultiplied colours through the kit's paints; glows are pure light; the plates are drawn untinted (the `Color::WHITE.intensity` tint this line named before v6 is no longer in the code).
15. yes: widths and radii are constants of 1 px or more; divisions by rpm and power are guarded; G5 passes in `dash_gates`, and a non-finite light angle shows the rest render (test).
16. yes: the wheel bar has a procedural branch in `draw_bar`; the three plates load once in `new()`.
17. yes: MSDF text from the kit; the speed and the values use tabular figures; the gear and the figures follow `input.fonts.display` when the driver picks a font.
18. no, reported (the thread answered yes; panel finding 18): off pixels outside the screen are transparent black, there is no full-canvas fill, and `stretch` finds 0 px outside the envelope; but the screen itself is an opaque navy gradient over its whole 920 × 474 rounded rect (`draw_floor`), so no pixel of it is off. That cast is TJX's "Navy screen glow" and the real screen's own lit area, so it stays.
19. yes: no wall clock; state in `&mut self`; the goldens pass twice in a row without a rewrite.
20. yes: colours come from palette roles; the four hex values are the dash's factory palette for `AutoBrand` (AMG red, ice blue, pointer yellow, F1 blue), handed to the kit's palette engine, not used in `draw()`.
21. no, reported: the dash has no optical glass. The painted catchlight on the bar's top edge (first panel, finding 11) was removed in v6. The cover glass's edge catch is the shared `common::bezel::lit_rim` (also used by `retro_cyber` and `tesla_adas`), a painted lobe with no entry in `docs/specs/optics.md` (second panel, finding 20).

**C. Design**
22. yes: gear and the lit row first, then the speed, the rev fill, the stack and ring, then labels (V6, V10).
23. yes: gear 7.8 to 12.3:1, speed 7.0 to 7.6:1, lit LEDs 4.3 and 8.4:1 at 100% in the full frame.
24. yes: drawn round (1920, 1835), inside the envelope (0 px outside); the cockpit is the only view the catalog lists. The code also scales for the hood (0.68); the OSD's theme step can put the dash on the hood, and that path has no render and was never reviewed (panel finding 37, reported).
25. yes, after the panel's correction (the research scout answered no: the soft blue ground and the fine rays were neither matched nor logged): RESEARCH.md names the Mercedes-AMG ONE's driver display with its sources; each recognisable feature is matched or a logged change (the measured inventory F1 to F14 and the departures table, which now holds those two, the red zone's position, the row's shift point and the bending road edges).
26. yes: each part is its own zone in the header's table; no backing panel beyond the screen itself (the real display is one lit screen); the housing is off by default.
27. no, reported: the bar's carbon reads as a rendered part in the full frame; the unlit lenses read as even grey discs and the alcantara shoulders as a dark matte grip whose nap shows only at 3× (V17). The ComfyUI tile is used only inside the Blender render. The panel's findings 4 to 9 and 13 are the list for an asset pass.
28. yes, after the panel's fix (finding 1): the row strobes alone (10 Hz, 3 frames on and 3 off), the gear change shows on frame 42 and the row is dark from that frame; the row is dark until the first LED (77.1% of the shift point with the default palette: LED k lights at 0.75 + 0.25 × k ÷ 12); no race panel, so no dead boxes in free roam; static parts at or under 0.20 (V11).
29. yes: palette roles, the driver's font and the logo zone come from the frame input; `housing::default_for` is off; red is the default accent; the slots the game cannot fill carry torque, boost, the launch time, power and the pedals.

**D. Workflow and assets**
30. no, reported: the order held for the first pass (RESEARCH.md, the Penpot page, ComfyUI, Blender). After that, boards v3 and v4 came before their recodes, but the closing-review and sign-off fixes (`c422f8ab` to `d05d7fd0`) were coded before the v5 boards were drawn, and the last plate render (v5) followed code, not a board.
31. yes: Penpot page `07 · AmgOneF1`, four v5 state boards and the four first-pass state boards; ids in `README.md` and above.
32. no, reported (the thread answered yes; panel finding 14): the Blender wheel bar is visibly used; the ComfyUI alcantara tile has its `ASSETS.md` row but is not visibly used: it is inside the Blender shoulders, which render as an even dark grey.
33. yes: the plates are rendered at 2 px per 4K px of the envelope (2640 × 228 masters) and the tile at 4096²; runtime files in git; masters in `D:\FH6\dashes\amg_one_f1\masters\`; `HISTORY.md` and `TASK.md` are current.
34. no, reported: every GPU job queued through `gpu-lock`. The first asset run was on the cloud lane (2026-11-29) and joined pods other threads had started, so the spend log has no session of this thread's and the thread ran no `cloud down` of its own; every later asset job ran on the PC's card (Runpod closed, TJX, 2026-12-08).
35. yes: "Direction check" above: TJX answered each build, and each change TJX listed is done.
36. yes: `mockups/AmgOneF1/index.html`, written by `preview-export`.
37. yes: three 60 s benches of the final build with `mock-udp` streaming and no error (frames, receive-to-present and CPU rows above); the sequence shows no jitter (`motion`: 0 stalls, the one spike explained).
38. yes: no scores anywhere.
39. yes: V1 to V26 above; V2, V5, V6, V8, V12, V13, V15, V16, V17 and V18 are no and reported, V19 NOT ASSESSED.
40. yes: the six-lead review panel ran once, at `f76c07cf`; "Review panel" below names the six reviewers and the checker and has every finding with what was done.

**E. Visual quality bar and reuse**
41. no, reported: the five-golden inspection and KPR1 to KPR5 came before Penpot (2026-11-29); KPR6 to KPR9 were walked only at the closing review, which found the first alcantara tile's seam patch after it had shipped in a plate (re-seeded). The panel: KPR7 was no (ledger text, fixed), KPR8 and KPR9 are no (plate specks and sliver; invented shapes in the re-seeded tile's master that the 1:1 vet missed).
42. no, reported: AHP walked once (`review_skill_ahp.md`): AHP1, 5, 6, 8, 9, 10 yes; AHP3 (aspect, row width) logged; AHP4, 11, 12 fixed since; the 3× macro is `review/final_macro3x_04_bar_left.png`. Open: the materials at glance scale (V17), AHP2 (maker not named with the logo masked), AHP8 (computed thresholds; the relight on the upshift is fixed), AHP11 (the logo zone is 140 × 24, small for a square emblem) and AHP12 (the bar's joinery at 3×).
43. no, reported: OOP walked once (`review_skill_oop.md`): OOP1, 2, 3, 5, 8, 10 fixed since; OOP7, 11 yes; OOP4, 6 NOT ASSESSED; OOP9: parked 0.230 ms GPU (the undimmed `01_idle` render) and 0.549 ms CPU p50 on the dimmed frames. Open: the colour budget (V12), OOP3 (the corner sliver; the glint now follows the key) and OOP9's GPU figure (no tool times the GPU on a dimmed frame).
44. no, reported: DGM walked once (`review_skill_dgm.md`): DGM1, 4, 6, 9, 11, 13, 14 fixed since; DGM5, 7, 8, 10, 12 yes. Open: DGM2 (static labels under 4.5:1, V6), the blind read's rpm zone (V5), DGM11's sibling part (the comparisons with two siblings are missing) and DGM14's OSD-close case (NOT ASSESSED; the upshift case is fixed). No `*.actual.png` is staged; the goldens are lavapipe's.

## Review panel
Two panels have run. The first, on 2026-12-08 at `f76c07cf` (the build before v6), is below; v6 rebuilt what its hardware findings (4 to 9, 12, 13), finding 2 (the row's strobe) and finding 30 (the lens size) named. The second, on 2026-12-09 at `ec821a36` (the v6 build), follows it under "Second panel". It confirmed hardware and recreation gaps, so nothing merged.

The six-lead review panel (AGENTS.md rule 12; `fh6-visual-review`, `references/panel.md`) ran once, on 2026-12-08 at `f76c07cf`, as one workflow (`wf_e4d96f15-35f`): six fresh reviewers in parallel, then the checker. Findings and yes/no only; nobody was run again to change an answer. Full answers: `mockups/AmgOneF1/review/panel_closing/` (`seat_1_design_director.md` to `seat_6_qa.md`, `checker.md`; copied to `D:\FH6\dashes\amg_one_f1\review\panel_closing\`). Line numbers in the findings are those of `f76c07cf`.

**The six reviewers and the checker (answers in short; each file has the evidence)**
- **Design director** (`hmi-design-director`, hat 3B). Closing 22, 26, 29, 31 yes; 27, 28, 42, 43 no. V10 yes; V15, V16, V17, V18 no; V19 NOT ASSESSED. AHP1, 3, 5, 6, 9, 10, 12 yes; AHP2, 4, 8, 11 no; AHP7 NOT ASSESSED. OOP1, 2, 11 yes; OOP3 no; OOP4 NOT ASSESSED. TV2, TV3, TV5 yes; TV1, TV4, TV6 no.
- **HMI/UX reviewer** (`hmi-ux-lead`). Closing 22, 23, 24 yes; 44 no. V4 (on the old build), V7, V9, V10, V11 yes; V5, V6, V8, V12 no. OOP5, OOP10 yes; OOP6 NOT ASSESSED. DGM1, DGM8 yes; DGM2, DGM3, DGM14 no. TV1 to TV5 yes; TV6 no.
- **Research scout** (`research-scout-lead`). Closing 25, 42, 44 no. V13, V14 no; V15, V16 yes. AHP1, 3, 9 yes; AHP2, 8, 11 no; AHP5 NOT ASSESSED. DGM10 yes; DGM11 no; DGM15 NOT ASSESSED. TV2, TV3, TV4 yes; TV1, TV5, TV6 no.
- **Technical artist** (`tech-artist-lead`). Closing 33 yes; 27, 30, 32, 41, 43 no. V17, V18 no. KPR1, 4, 5, 6 yes; KPR7, 8, 9 no. AHP12 no. OOP7, OOP11 yes; OOP3 no; OOP4 NOT ASSESSED. TV2 to TV5 yes; TV1, TV6 no.
- **Rust reviewer** (`rust-systems-lead`). Closing 1 to 12, 14 to 17, 19, 20 yes; 13, 18, 21, 40, 41, 43, 44 no. KPR2, 3, 6, 8, 9 yes; KPR5, 7 no. OOP10, 11 yes; OOP9 no. DGM4, 6, 7, 10, 11, 12 yes; DGM14 no; DGM15 NOT ASSESSED. TV1 to TV5 yes; TV6 no.
- **QA reviewer** (`qa-release-lead`). Closing 5, 35 to 39 yes; 6, 13, 34, 40 to 44 no. V21 to V26 yes. OOP9 no. DGM4, 5, 6, 7, 9, 11, 12, 13 yes; DGM14 no; DGM15 NOT ASSESSED. TV2, TV3, TV4 yes; TV1, TV5, TV6 no.
- **Checker** (`review-panel-checker`). Opened every finding again: 57 grouped findings, 46 confirmed and 11 confirmed in part, none rejected. Yes answers it did not confirm: the design director's AHP12, the Rust reviewer's KPR8 and KPR9 for the alcantara tile, the scout's V15 and V16, and the Rust and QA reviewers' DGM11 for its sibling part. It also did not confirm the design director's TV4 no.

**The findings (the checker's answer, then what was done).** Fixed means fixed in the final build and seen on a crop or in a test; reported means it stands, here, in the thread and with the coordinator.
1. The shift row relit in its stage colours over the new gear on the upshift frame, and a test locked it in (line 28, AHP8, DGM14). Confirmed. **Fixed:** the row is dark from the upshift frame for 0.15 s; the test asserts it; `review/panelfix_shift_41_44.png`. The OSD-close part of DGM14 is NOT ASSESSED: reported.
2. The row strobes from the shift point, so no steady all-blue stage shows. Confirmed (`common/tach.rs` has the same convention). **Reported:** a shared convention; logged as a departure; needs a shared ruling.
3. Lit stage colours washed to salmon and lavender by `led_ink`. Confirmed. **Reported:** the lift to 0.42 is the sign-off board's fix F1 (a red LED otherwise fails 3:1 against an unlit lens); change 4 above.
4. The bar's materials do not read at glance scale (line 27, V17, AHP4, TV1). Confirmed; the lens fix confirmed in part (real unlit lenses are pale grey: keep them grey, add a dark cup ring and a top-edge catchlight). **Reported:** needs an asset pass (new plates).
5. The carbon weave reads as basket or brick, not diagonal twill. Confirmed. **Reported:** the hero library's `mat::carbon` at a 4 px tow; asset pass and a shared request.
6. V18's C1, E1, T3, S1 and M7 are no. Confirmed. **Reported** (V18 lists them).
7. The bar's joinery at 3×: a corner sliver at 0.328, bevel specks, a notch at the bottom left, no contact line (AHP12, KPR8). Confirmed. **Reported:** all in the rendered plates; this file's "specks fixed" is corrected.
8. The static bar's maximum is 0.211 (0.328 at the sliver) with p95 0.045. Confirmed in part (the p95 cap holds). **Reported** (V11).
9. The plates are dimmed twice (`PLATE_LIGHT` 0.4 over a rig at 0.55). Confirmed. **Reported:** kept, the dim plate keeps the lit row's contrast; the ledger now says so; one dimming belongs to the asset pass.
10. The coat band was painted across the lens domes. Confirmed. **Fixed:** a 3 px catchlight along the top edge that ends above the lens cups; `review/panelfix_bar_left_04_x3.png`.
11. The coat band's "reflection" has no entry in `optics.md` (line 21, KPR5). Confirmed. **Fixed in name, reported:** it is called a painted catchlight in the code; line 21 is now no.
12. The lens glint was a fixed offset, not driven by the light; a knife-edge sliver (OOP3). Confirmed. **Fixed in part:** the glint's offset follows the key's direction; the sliver is in the plate (reported).
13. The alcantara master holds SDXL inventions the 1:1 vet missed (KPR8, KPR9). Confirmed. **Reported:** re-seed and vet in the asset pass; the shoulders render too dark for it to show.
14. The ComfyUI asset is not visibly used (line 32). Confirmed. **Reported:** line 32 is now no.
15. The ledger said tow 8 px and "full strength"; the code says 4 px and 0.4 (KPR7). Confirmed. **Fixed** in the recipe's ledger text and `assets/clusters/amg_one_f1/ASSETS.md`.
16. Stale masters folders and an unlisted seam intermediate on D:. Confirmed. **Reported** to the coordinator; the thread deletes nothing.
17. The workflow order (line 30). Confirmed. **Reported** (line 30 says no).
18. The opaque navy screen rect (line 18), answered yes here. Confirmed. **Corrected:** line 18 is now no, reported; the cast is TJX's "Navy screen glow".
19. The live and parked benches came from `d05d7fd0` (line 6). Confirmed. **Fixed:** the three benches ran again on the final build ("Live bench").
20. No GPU figure for the parked or dimmed state (OOP9, line 43). Confirmed. **Reported:** no tool times the GPU on a dimmed frame; shared request.
21. No `cargo check` output and a stale clippy (line 13). Confirmed. **Fixed:** "Verification output" and "Merge gate".
22. The head was 4 behind `origin/main`; the workspace gate had not run. Confirmed. **Fixed:** `origin/main` merged, the gate run on the merge head.
23. V24 named frame 27; the spike is frame 10. Confirmed. **Corrected.**
24. The blind read and the cold reviewer were on the superseded build (V4, V5, DGM3). Confirmed in part. **Corrected:** V4 says so; neither is run again.
25. The maker was not named with the logo masked (V13, AHP2). Confirmed. **Reported.**
26. V15: the masses match, the light does not. Confirmed in part (the director's no stands). **Corrected:** V15 is now no, reported.
27. V16: the render is not clearly richer than the board. Confirmed (the scout's yes not confirmed). **Corrected:** V16 is now no, reported.
28. The glance gate: selector 2.2:1, brake fill 1.8:1, labels 1.9:1 (V6, DGM2). Confirmed. **Fixed in part:** the pedal fills are 8 px for 5 (brake 2.5:1 now). **Reported:** static labels and the selector, held under 4.5:1 by the 0.20 static cap; needs a ruling.
29. The labels that change meaning (boost or engine speed, the timer or G) are unreadable at the gate. Confirmed in part. **Reported.**
30. A lens is 34 px, under 40 px (V8). Confirmed in part. **Reported** (the plates fix the size).
31. The red edges are the most saturated mass at standstill (V12). Confirmed. **Reported:** TJX's "Smooth thick red edges", at a level under the static cap.
32. The depth motif is faint. Confirmed in part (the director's TV4 no not confirmed). **Reported.**
33. TV6 no, from all six seats. Confirmed. **Reported:** the dash recreates a 2022 production screen (target `recreation`); TJX answered the v4 render with "Yes, finish it".
34. TV5 no: the research's own ideas (ignition sweep, downshift tick, engine braking, power curve) were neither built nor logged as dropped. Confirmed in part. **Corrected:** RESEARCH.md logs them as not built, with the reason.
35. The ring's arrow sat on the "0"; a floor line ran into "Power". Confirmed. **Fixed:** the end numerals moved 16 px inward (board v5 first), the rungs narrowed; `review/panelfix_ring_01_x2.png`.
36. The logo zone is 140 × 24; no square-emblem crop (AHP11). Confirmed. **Reported:** a crop with a square emblem was made (`review/panelfix_logo_toyota_x4.png`, the emblem with its wordmark about 24 px tall); the zone's size needs a board.
37. The hood path can be reached and was never reviewed. Confirmed. **Reported** (line 24).
38. Quantisation bands in the navy gradient. Confirmed in part (not settled on the panel). **Reported.**
39. Static maximum 0.927 is live light. Confirmed; nothing to fix.
40. The soft blue ground and the fine ticks were neither matched nor logged (line 25). Confirmed. **Corrected** in RESEARCH.md's departures.
41. F8's level departure not logged; F2 and F11 lacked reference counts (V14). Confirmed. **Corrected** in RESEARCH.md.
42. The RM Sotheby's still (traction-control dial, fuel bar, the red limit's position) contradicted two RESEARCH lines. Confirmed. **Corrected.**
43. The "game frames" are Forza Horizon 5 frames, mislabelled. Confirmed in part. **Corrected.**
44. The newest-screen sources were not kept. Confirmed. **Reported:** one still is kept on D: (`ref_13`); the videos' frames are not.
45. Stale RESEARCH.md passages. Confirmed. **Corrected.**
46. The sibling check is incomplete; the G-tilt overlaps the Superscreen's (DGM11). Confirmed. **Corrected in part:** sibling notes added; the missing comparisons are reported.
47. The LED thresholds are computed, not the hardware's (AHP8). Confirmed. **Reported** (change 5; RESEARCH.md says "Computed").
48. Line 28 said 75%; the first LED lights at 77.1%. Confirmed. **Corrected.**
49. "AMG badge plate" wording in the code. Confirmed. **Fixed:** "logo plate".
50. AHP5, the typeface. Confirmed in part (the italics can be compared and match). No change.
51. The floor's rungs popped at 3.3 to 6.7 Hz where they wrap. Confirmed. **Fixed:** each rung fades out over the last 15% of its run.
52. `LaunchTimer`'s guard used the render frame time. Confirmed in part. **Fixed:** it uses the time since the last speed step, with a test (60 Hz packets at 180 fps).
53. The fit tests assume a 0.62 em digit; one test repeats literals; copied `RESUME_DT` and 745.7; the plates' cross-fade is a weight over the rest plate. Confirmed. **Fixed in part:** the recipe has a test that its frame and lens row are the cluster's; the rest is reported (shared requests).
54. The telemetry matrix's prose not updated. Confirmed. **Fixed in part:** a derived-torque note for this dash; the "Ten dashes" paragraph is the coordinator's.
55. The power ring's scale steps from 400 to 500 during the pull (frame 27). Confirmed. **Reported:** the auto-ranging scale's own step.
56. Closing 34, 41, 42, 43 and 44 are no, as reported. Confirmed. They stand.
57. Line 40: `review_panel_gate` was red until this section existed. Confirmed. **Fixed:** this section; the gate's output is under "Merge gate".

### Second panel (2026-12-09, the v6 build, `ec821a36`)
The project manager approved the run ("yes, run the six-lead panel now: 7 subagents, once, on ec821a36"). One workflow (`wf_fd052edc-d09`): the six reviewers in parallel with the fixed brief of `references/panel.md`, then the checker; nobody was run again. Full answers with their evidence: `D:\FH6\dashes\amg_one_f1\review\panel_v6\` (`1_design_director.md` to `6_qa_release_lead.md`, `7_checker.md`). 52 findings: 41 confirmed, 8 confirmed in part, 3 not confirmed.

**The six reviewers and the checker (the no and NOT ASSESSED answers; every other line of each role was yes)**
- **Design director** (`hmi-design-director`, hat 3B). No: closing 27, 42, 43; V15, V16, V17, V18 (S1, E1, C1, T3, W3); AHP2, AHP4, AHP11, AHP12; OOP2 (banding); TV1, TV6. NOT ASSESSED: V19, AHP7, AHP8, OOP4.
- **HMI/UX lead** (`hmi-ux-lead`). No: closing 22, 43, 44; V5, V6, V10, V12; OOP5; DGM1, DGM2, DGM3; TV1, TV6. NOT ASSESSED: OOP6.
- **Research scout** (`research-scout-lead`). No: closing 25, 42, 44; V13, V14, V15, V16; AHP2, AHP3, AHP8, AHP11; DGM11; TV1, TV6. NOT ASSESSED: AHP5, DGM15.
- **Technical artist** (`tech-artist-lead`). No: closing 27, 30, 32, 33, 41, 43; V17, V18 (C1, E1, S2, W3); KPR8; AHP12; OOP3; TV1, TV6. NOT ASSESSED: OOP4.
- **Rust systems and graphics lead** (`rust-systems-lead`). No: closing 13, 18, 21, 41, 43, 44; KPR7; OOP9; DGM10, DGM11; TV1, TV6. NOT ASSESSED: DGM14, DGM15.
- **QA lead** (`qa-release-lead`). No: closing 13, 34, 39, 40, 41, 42, 43, 44; OOP9; DGM11, DGM14; TV1, TV5, TV6. NOT ASSESSED: DGM15.
- **Checker** (`review-panel-checker`): opened the evidence of every finding and no answer again; its list is below. It corrected four pieces of evidence: the Rust lead's stroke-alignment premise (14), the HMI lead's G-row probe (16), the Rust lead's KPR8 yes (4) and the scout's DGM10 yes (40).

**Findings, the checker's answer, and what was done**

Hardware and recreation, reported, not fixed (these hold the merge under TJX's rule of 2026-12-08; they need a new hardware round, board first):
1. Unlit lenses are even grey discs (`#505053`, p5 0.073 to p95 0.094) with no key-side highlight, lighter than the real lens, whose face is darker than its ring: confirmed.
2. Grips are value-matched to the carbon (`#282829`, median 0.021), with a flat cut end, no contact shadow on the bar, and no alcantara that can be seen at 1:1: confirmed.
3. The carbon has no sharp clear coat (coat roughness 0.34) and reads as a regular high-contrast staircase, where the real weave is dark and low in contrast: confirmed.
4. A stray 1 px bluish line is baked into the bar's lower bevel (4K x 1828 to 1862, y 2071; 0.030 against 0.005 beside it), KPR8: confirmed. The thread's own 1:1 vet missed it.
8. OOP3, the highlights do not agree on one key (the lips catch evenly all round; the lights that show are the top and roll lights at −90°): confirmed in part.
9. AHP3, the real yoke's top bar sweeps up into upright grips; the straight bar with horizontal pads was not logged as a departure: confirmed. Logged now in RESEARCH.md; not built.
10. The lit shift blue is washed toward lavender (`#A8B7FD`, chroma 0.10) because `led_ink` lifts every stage toward white: confirmed in part.
11. No brightness step at the shift point (every stage lifted to the same 0.42): confirmed.
12. The navy cast shows concentric steps when stretched to 24/255, OOP2: confirmed in part (not shown on the panel itself).
13. The cover glass's edge catch does not read at 1:1 (a 1 px column at 0.011): confirmed.
17. The red road edges and the always-lit red block outshine the speed and stay lit at idle; the rank order fails in the squint view: confirmed. The edges are TJX's "Smooth thick red edges".
21. The rev fill's head is hidden under the red block for the last stretch to the limiter; the blind read's rpm zone: confirmed.
23. The rank-1 shift row is the element farthest from the sightline: confirmed in part (position measured, angle estimated).
28. TV6 no, from all six seats: it reads as the 2022 production screen; the v6 additions that show in a still are the 1 px rim and the rungs: confirmed.
29. V15 and V16: the masses match the real screen and the light does not (the real ground is a bright blue-white field with rays and a metal frame); the board and render pair of the handover sheet shows two different states: confirmed.
30. AHP11, the logo zone of 140 × 24 is too small for a square emblem: confirmed.
31. AHP2 and V13, the cold reviewer could not name the maker: confirmed (one run).

Other findings on the build, reported, not fixed (each needs code, and so a new render, goldens and benches; they go into the same round):
15. The logo zone is 0.211 at p95, over the 0.20 static cap (`LOGO_SHARE` 0.45): confirmed.
22. Units and scale labels under 17.7 px (caps 14 to 16) and the labels under 4.5:1: confirmed. The handover's V8 named only `LABEL_CAP` 18.
24. The hood path can be reached through the OSD and has no render or review: confirmed, reported before.
25. 70 px counted as a red flash at 6.7 Hz where the rungs cross the red edges, within the limits: confirmed in part.
26. DGM14, the OSD close: the code snaps on a `race_on` change; no test or render covers it: confirmed in part.
27. The ignition sweep and the downshift entry are in no render: confirmed (shared request for `review::sequence_frame`).
49. Tests that restate constants or assume a 0.62 em advance: confirmed.
50. `LED_HYST_RPM` copies the tokens' 120 where it could read them: confirmed.

Assets and masters, reported, not fixed:
5. The alcantara master is an 8-bit PNG, where CLUSTER_PROMPT asks for 16-bit or EXR: confirmed.
6. The SDXL refiner is not in the recipe's cache key or the ledger: confirmed.
7. The masters folder holds files and folders the ledger does not list: confirmed, reported to the coordinator before (nothing is removed without TJX's yes).

Rulings and shared matters, reported:
18. Closing 18, the navy screen is an opaque fill with no `#000000` inside it (TJX's "Navy screen glow"): confirmed.
19. OOP9, no tool times the GPU on a dimmed frame: confirmed.
20. `lit_rim` has no entry in `docs/specs/optics.md`: confirmed in part (a shared helper, not this dash's new effect).
36. DGM11, the sibling comparisons are open and `AmgMbuxClassic` is missing: confirmed; noted in RESEARCH.md, not done.
41. The sweep's trigger and the 0.99 limiter share are unverified against the real game: confirmed; logged in RESEARCH.md.
51. The bench reports name neither the cluster nor the commit, and the p99 is over 1 ms in all three runs: confirmed (the first is the bench tool's; the second is reported under "Live bench").
52. The nos reported earlier (closing 30, 34, 39, 41, 42, 43): confirmed as reported.

Documents, fixed in the commit that adds this section:
32. RESEARCH.md's departure rows for the lens size, the row width and the shift row were those of the build before v6; `LIMITER_SHARE` 0.99 was unrecorded: confirmed; rewritten.
33. The measured inventory's F10 and F13 predate v6: confirmed in part; both carry the v6 values now (F8 was not proven wrong and stands).
34. RESEARCH.md listed the ignition sweep and the downshift tick as not built: confirmed; corrected.
35. The wrong sibling named for the sky tunnel: confirmed; `AmgMbuxSuperscreen` now.
37. RESEARCH.md §6 describes edge-case behaviour that was never built: confirmed; a note above the table says which rows are built.
38. KPR7, the recorded plan and the code disagreed in the documents (`housing::shown`, the strobe, `Color::WHITE.intensity`): confirmed; the three places are corrected.
39. Blue called the F1 "shift now" colour with no source: confirmed; reworded as our choice.
40. The unit factors had no source: confirmed; RESEARCH.md, "Unit factors".
43. The closing-review section was the walk of 2026-12-08: confirmed; lines 5, 6, 14 and 21 are corrected, and a note at its head says which build the rest answers for.
44. Closing 13, no `cargo check` and no `rustfmt --check` in the v6 block: confirmed; `cargo fmt --all -- --check` was run on `ec821a36` (exit 0, no output) and is in the block now; `cargo check --workspace` belongs to the merge gate, which has not run.
46. `review_panel_gate` passed on the first panel's section alone: confirmed; this section is the second panel's.

Open, not done:
45. No merge gate on v6, and the branch is behind `origin/main` (44 commits at the checker's look): confirmed. The gate runs only when a build passes its panel.
47. `mockups/AmgOneF1/review/` holds glance and squint images of 2026-12-01 beside the v6 files: confirmed; left in place (the folder is not in git, and nothing is removed without TJX's yes).
48. v6 boards exist for states 02 and 03 only: confirmed.

Not confirmed by the checker:
14. Rim strokes straddle the clear edge (Rust lead): `Stroke::rim_px` is inner-aligned, so `level_alpha(level, true)` is right.
16. The G row's leading "0." is a static full-white glyph (HMI lead): the probe measured the boost row; the G row reads 0.00, 0.20, 0.42 and 1.12 g.
42. The RM Sotheby's still's trip block, CHARGE/POWER labels and "P" glyph (scout): the WebP could not be opened.

**REVIEW PANEL AmgOneF1 (second, v6):** 52 findings, 49 confirmed or confirmed in part. 11 document findings fixed; the hardware, recreation and code findings are reported, not fixed. Under TJX's rule of 2026-12-08 that holds the merge: the dash does not merge on this build.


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
- From the review panel: one shared `RESUME_DT` (0.09 is copied in 6 files) and one power-unit constant (745.7 is in 11); a GPU timing for the host's idle-dimmed frame (the live bench reports CPU only); a ruling on the shift row (all lit and steady at the shift point, strobe at the limiter, against `common/tach.rs`, which strobes from the shift point); a ruling on static labels (the 0.20 static cap against 4.5:1 at the glance gate) and on the colour budget (F29); the hero library's `mat::carbon` reads as a basket weave at a 4 px tow; the OSD's theme step offers cockpit-only dashes on the hood; `docs/TELEMETRY_USAGE_MATRIX.md`'s "Ten dashes" paragraph is the coordinator's to update.

- **v6 (2026-12-09):** an engine start and a downshift in `review::sequence_frame`, so an ignition sweep and a downshift entry can be seen and measured (today: unit tests only). `mat::carbon`'s fibre colour of 0.018 shows the weave only as relief at a fine tow (it read as a basket; this recipe sets 0.12). `texture::make_texture`'s masked seam repaint redrew an alcantara nap as unlike blocks with invented shapes (this recipe skips it and keeps `img::make_seamless`). `gpu-lock run -- bash …` resolves a bare `bash` to WSL on this PC and the job fails at once: name Git Bash's full path. `visual-review flash` counts a line that scrolls across a red part as a red flash (70 px here); it reports it small and the audit still answers yes.

## What sibling dashes must know
- A hostile `max_rpm` (`f32::MAX`) turns a "one dot per 500 rpm" loop into thousands of draw items: clamp the drawn scale (here 25,000 rpm) before looping.
- Lit LED stages in palette colours have very different luminance (green 0.75, red 0.31, blue 0.29): lift each to one floor (`led_ink`, 0.42 here), or a lit red LED fails 3:1 against an unlit lens.
- Clip a screen's content to the screen's rect (`p.clip`) and draw LEDs without bloom: glows otherwise leave the envelope.
- A figure inside a lit ring needs clear ground round it, or it blurs into the ring at the glance gate.
- Glance-gate boxes need background on every side: a box drawn tight round a glowing bar measures the glow against itself.
- After an upshift, rpm is still over the shift point for a frame or two: hold the row dark for a moment (here 0.15 s), or it relights over the new gear. "The row can only fall" is not enough: the count is still twelve on the upshift frame.
- A launch guard that divides a speed step by the render frame time trips on a 60 Hz packet seen at 120 fps or more: divide by the time since the last step.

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
- 2026-12-08: goldens (`8d78de20`); research (`aecee4aa`); sign-off patch and assets v5 (`d05d7fd0`); live benches; boards v5; the last code pass, the render, goldens and handover of `f76c07cf`; the six-lead review panel (57 findings); its fixes, the final render, the goldens again, the benches on the final build, the merge.

- 2026-12-08 to 2026-12-09: held for new hardware (TJX: "New hardware images we want best of the best"). v6: reuse gate, boards v6 02 and 03, look-dev on the local card, new alcantara master and wheel-bar plates, the lens cap after two more look-dev rounds, the row steady at the shift point, ignition sweep, downshift entry, glass-edge catch, larger labels; first v6 render failed the flash audit's strip height (46 px) and showed no glass-edge light with the housing off, both fixed; `77177f1e` pushed; goldens on lavapipe (twice, identical), benches, this handover. The second review panel and the merge gate are still to run.
- 2026-12-09: the second review panel on the v6 build (`ec821a36`): 52 findings, 49 confirmed or confirmed in part, among them hardware and recreation gaps (the unlit lenses, the grips, the carbon's coat, a stray line in the plate, the yoke's silhouette, the screen's light). Not merged: TJX's hold of 2026-12-08 applies. The document findings are fixed; the rest waits for the next hardware round.