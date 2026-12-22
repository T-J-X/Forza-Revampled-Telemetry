# AmgMbuxClassic: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Added to the catalog and scaffolded
TJX, 2026-11-28: "multi versions of AMG MBUX i love this", "each version i want as close as possible" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The five AMG dashes"). Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") added this dash as one of the 24: catalog row 61, build #38, Supercar category, family Modern Digital 2027, cockpit, target `recreation`, with a scaffold `mod.rs` and an empty recipe.

### 2026-11-28 · Pre-build: no kit
PREBUILD.md on the pre-build branch (PR #18) says AmgMbuxTrackPace and AmgMbuxClassic "wait for their frame grabs"; no kit was made.

### 2026-11-28 · Pre-research
Commit `c840ac0c` ("Pre-research: AmgMbuxClassic, HarmonographDrive, SuminagashiMarble, T50Floodlit, DichroicLouvre, GeodesicWell") by the thread "Research the upcoming dashes ahead": `RESEARCH.md` opens with seven deliberate changes, studies the GT 63 Pro photo R1 at 1:1 (red light needles with no hub, about 260° sweeps, red area 7 to 8), lists frames F1 to F12 for step 1, corrects the brief (fuel, torque and handbrake are decoded; the nine-item legend is the plug-in hybrid's) and lists five `LIBRARY GAP` lines. Drive references folder with `SOURCES.md`.

### 2026-11-28 · Catalog sweep
Commit `f21404ad` added the "Checked by pre-research" line to the brief and to `spec.md`.

### 2026-11-28 · Library done
The coordinator relayed "LIBRARY DONE" at 12:42 UTC ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)).

### 2026-12-01 · Shared AMG notes on main
`AmgMbuxSuperscreen` merged at `421334e3` (catalog marked done in `9ab2155a`), so its `Shared AMG MBUX notes` are on `main` in [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. No thread, branch, pull request, board, render or TJX verdict exists for it on this date.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive": `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Local work on the PC: none found, nothing local to copy. `D:\FH6\dashes\amg_mbux_classic\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `renders\goldens-main\` (copies of the four scaffold goldens on `main`), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\amg_mbux_classic\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\amg_mbux_classic\research\references\`, and everything else to `D:\FH6\dashes\amg_mbux_classic\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 to 2026-12-15 · Boards v3 to v3.3 (orch-supercar)
Orch-supercar drew the board from TJX's twin-gauge reference (`D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp`), "made better": twin round gauges, a centre page with the car's own driven trail (FH6 sends no map), side arcs, a PRNDS strip. Lead · Design's R0 of v3 dropped the dot row (the rev device became the rev counter's red sector) and v3.2's R0 put the sector across the tick zone, hot at the shift point with the needle over it. Board v3.3 passed R0 on 2026-12-15. The pre-research's engine-data page and gear run-out tick are not on it.

### 2026-12-15 · Plates v1 (orch-supercar)
Recipe `6dc53738` on `claude/orch-supercar-a5cb30`. Orch-supercar's 1:1 read did not pass them: grey scratched faces (the SDXL grain), rim lift about 1.05x, `arc_fuel_0` over the static cap.

### 2026-12-16 · This dash's own chat; plates v2 and v3
TJX in the build chat: "work". Worktree `dash-amg-mbux-classic`, branch `claude/dash-amg-mbux-classic`, draft PR 145. Plates v2 (`7713088f`): smooth navy faces graded to the rim (2.5x), the blade at −2 stops; Tools · Asset check BACK (A10 lips clip, A11 face banding). Plates v3 (`4724eab7`): `img::cap_highlights` (peak 0.342) and `img::dither_8bit`; Asset check PASS (Check 2). Then the board v3.3 build replaced the scaffold. `AGENTS.md` "Done means" now follows board v3.3: ±135° sweeps, the rev end rounded from the limiter plus 250 rpm (the board's 8,700 gives 9,000), and no torque or run-out tests (neither is on the board). The shared trail buffer (`fh6_core::trail`) got an allocation-free `node(i)` and `Debug`/`Clone` so the dash can draw it.

### 2026-12-22 · Boards v3.4 and v3.5, R0 PASS
The dials were measured off photos 01 and 02 and drawn again: 261° sweeps, a thin ring, slanted figures at the car's width, light needles over a fan of hairlines. The trail page became the real display's Trip page (Lead · Design, 12-16), fed by the shared trip counter (PR 178). Fuel and tyre temperature moved into the open bottoms of the rings. The limiter got a block of its own just past the red zone, dark until the limiter. Lead · Design (09:38) and orch-supercar (09:41) passed v3.5, full and compact, with small changes for the code: the block in warm white, and the 1 of the fuel gauge a step brighter.

### 2026-12-22 · Plates v4 recipe
`4c7c4ea2`: a dusk landscape from ComfyUI that the glass of both faces mirrors, a thin polished ring, the page's picture and its frame. It compiles and its tests pass on GitHub (run 51026782931). The renders wait in the graphics queue.

### 2026-12-22 · Board v3.5 in code
`bb53a7da` and `0b23131b`: the parts that are light or print, in `geom.rs`, `lights.rs`, `hands.rs`, `page.rs` and `draw.rs`. They replace build 1 and build 2 of board v3.3. Plates v3 left git with the code that loaded them.

### 2026-12-22 · First full check on GitHub
Run 51036380011 (`0b23131b`) found three faults, and a line by line comparison with the board generator a fourth. `33ebfddb`, `db43c947` and `75e58ff8` fix them:
- The face plate's ground ended 0.3 px inside the ring's inner edge. The entry "Plates v4 recipe" above is wrong there: run 51026782931 only built the tool, and this recipe test was red until `33ebfddb`.
- Two fresh builds drew different figures, because a figure's cell came from letters that load during the first frames. It now comes from the font's own file.
- The review trip read 8.6 mi where the board reads 8.7: the page cuts the tenths off as an odometer does, and the shared review value lay just under 8.7. That value is now 14,002 m (it travels with PR 178).
- The 9 beside the limiter's block stood 11 px too far out. `geom::rev_numeral` moves in a figure that would touch the block or the red zone, at any limiter.
- `race_on` joins the dash's row in `docs/TELEMETRY_USAGE_MATRIX.md`: the needles stand in place at once when a race starts or stops, as the motion rules ask.
- The first head that is green on every job is dc9cf791 (run 51046581285).
- The four review states carry no fuel and no tyre temperature, so the gauges showed only their empty look. The dash is now also reviewed in the race states (`review::RACE_PAGE`), which have both: `race_02_mid_cruise` with 73 % fuel and 90 °C, `race_04_drift_braking` with a hot tyre in amber.
- `README.md` lists the approved Penpot boards with their IDs, `spec.md` says what was built against the brief, and the family spec names this dash's rev staging (RL21).

### 2026-12-22 · First render of the code, and three fixes
The first render of the v3.5 code (without plates) was laid over the board in two colours, and its sequences went through the flash audit. Every part stood where the board has it, except:
- **The digital speed read "1 1 8".** Every figure had the cell of the widest one, and a 1 is narrow in this face. The number is now set close, as the board has it, and centred as if it ended in a 0.
- **The 9 beside the limiter's block stood 12 px too far in.** The entry "First full check on GitHub" above is wrong there: the board only moves that figure in its compact layout. All ten now stand on one circle, and only a figure of two digits, or one in a wider font, moves in.
- **A sliver of the red zone flickered beside the needle at the shift point**, because the needle shook with the revs. It now rests on the peak of a bounce in the whole red zone, and only once per climb, so a coast does not stutter.

### 2026-12-22 · Boards v3.6 and v3.7
Lead · Design passed v3.6 with five times yes (R0, 13:07): the unit over the gear with "gear" under it, the open page between two lines, 15 degrees of lean, the speed scale that waits for a standstill, the digital speed set close. The page lines went from 0.36 to 0.18 at their word. An answer of 12:35 had put "mph" over the speed; no. 272 put it back under it, where the car has it.

Then the ring was measured again, this time against the circle of the ticks: the inner edge is the one that stands still, and the ring swells outwards. Boards v3.4 to v3.6 and the first recipe had it the other way round. The dull line on the glass's inner side was wrong too (the bright one is outside), and the small gauges were too wide. v3.7 draws all three as measured. Lead · Design, 14:34: "Yes, build the plate this way: the photo wins", with one point for the plate: the ring's band ends black at 85 degrees.

### 2026-12-22 · Look test 1
On the local lane: nine landscapes and a first ring. The landscape i1 was chosen, dunes under a thin bright horizon. The ring did not pass our own look: stripes where its lamps overlapped, and sides far too dark. The next one stands in a tent of small panels that has no lamp edge.

### 2026-12-22 · A red run after a merge
The merge of `main` at `83503825` left two functions twice in `tools/asset-forge/src/img.rs` (run 51058010839). `312b02a7` takes the file of `main`; green on every job in run 51060231205.

### 2026-12-22 · Board v3.7 in code, and the recipe for it
`bcd7b6db`: the open page's two lines, the lean, "gear" under the gear, the measured gauges, the lit lines that stand still through a bounce (`light_rpm`), and rule F: a car's brand never colours this dash. `c813f7bf`: the recipe makes one still ring in its tent, with the glass's bright line in the same file; the closed page frame and its lights are gone; the landscape runs on between the dials, soft at its ends.

### 2026-12-22 · Look test 2 and plates v4
Eight finishes of the ring in one Blender launch, beside photos 01 and 02. The one with roughness 0.10 on both faces won: one crisp line at the sides with black outside it, and a brightest 10 degrees 7.9 times the darkest. `ff9c1055` holds it; every check on GitHub is green.

`f0b63eb6`: the four plates, built once with that head's own `asset-forge`. All four are inside the recreation limits. Beside the photos the ring's light follows the car round the dial (at 70 degrees 0.53 of the top, the car 0.56; at 100 degrees 0.14, the car 0.15), and the wall of the glass is as bright as the car's. The landscape is a little lighter than on the board, still far under the 0.20 of the page.

### 2026-12-22 · The glass's lower edge
Asset check passed all four plates at 15:13 UTC and named one thing: the glass faded out below, as asked on board v3.4, and left its wall as two stubs at nine and three o'clock. All four dials of photos 01 and 02 show no stubs. From the wall's rounded end one clear edge runs on across the dial, hangs 12 px in the middle, and is lost in the dark there; a line 1 px wide runs on down the rim. `8f22fdce` puts both into the recipe with a test, `b170c3e4` holds the two new faces. Measured beside the car, the step at the edge is 1.4 to 3.1 (the car 1.2 to 3.9). Ring and landscape are byte for byte the same.

The drawing code of v3.7 was rendered for the first time and laid over the board: every part matches. Without the plates its thin lines look too dark, because a half-clear line over nothing shows darker than over a solid dial. That is no fault: judge them once the faces are in.

### 2026-12-22 · The plates in the code
Lead · Design passed plates v4 at 15:38 UTC: ring, landscape and the glass's clear edge, three times yes. Their "soften the lower edge" of board v3.4 falls, "the photos win". `ac0285ee` draws the four plates (`plates.rs`), and over them the needle's red light: the pool on the face, the crescent along the ring and the star. Every plate has a plain drawing for the case that its file is missing.

A Rust review of the module and of that file found one fault: `animating` asked `on_limiter`, but the breath runs on `limiter_held`, so between two packets of a bounce the breath could stand still. It now asks the strobe's own clock.

### 2026-12-22 · The first full render beside the board

- Asset check passed the two faces at 15:52 UTC, so stage 4 is complete. The first render of every state with the plates came at 15:53 from GitHub's program for `ac0285ee` (run 51099202428, SHA256 3b8a9c47...b7037). Posted at 15:57: `D:\FH6\dashes\amg_mbux_classic\renders\2026-12-22_code_v3_7_plates\first_full_render.png`. The cold look is in `review\direction_check_v3_7\COLD_LOOK_first.md`.
- Text, places and sizes match the board. Three things were weaker than on it, all for one reason: the board mixes its opacities in sRGB and the kit in linear light, and `thin` is only right over black. On the bright ring the needle's red was nearly gone (203, 186, 190 where the board has 222, 129, 149, five degrees from the needle). Over the lit glass the fine lines had 0.55 to 0.70 of the board's light. The dark edge round the numerals was a wide faint patch.
- Fix in `draw.rs` and `plates.rs`: `dyed` takes as much of a known ground away as the board does (the ring's two bands and the glass's wall, by angle, measured on the plates), `cover` does the same for a light ink, and each numeral stands on two dark copies set 1.5 px apart. Tried first on the real plates outside the code: the mean error in the red light fell from 19 to 6 of 255 levels at the top of the dial.
- Seen on the render of `63ffc837` (run 51104056607, all green; SHA256 9ab688ad...ec3d9b): five degrees from the needle the ring is 216, 143, 154, and the fine lines have the board's light within a tenth. Posted at 16:15: `renders\2026-12-22_code_63ffc837\three_corrections.png`.
- A second, smaller one of the same kind: at rest the red zone was 45, 1, 3 where the board has 51, 5, 14, so a pure dark red instead of crimson. `over` mixes an ink channel by channel as the board does, and `thin` uses it.
- The direction check found a third one, in the landscape: its darkest levels ended in straight edges, one level high (`visual-review stretch`). The kit multiplies the 8-bit colour by the alpha and stores the product in 8 bits again, so the noise laid before the fade was lost there. `dither_faded` in the recipe lays it after the fade (`ce5b8dce`). `page_land.png` was composed again on the processor: over black it changes by two levels at most, its light stays 0.081 at p95, and ring, faces and masters are byte for byte the same.
- Compare glow outside the ring on the `_cockpit` pictures only. The picture over clear black shows it at less than half its brightness, because there nothing black lies under it.

### 2026-12-22 · The cold reviewer, and three corrections

- A fresh reader got the masked pictures once, at 16:33 UTC. They saw the gear first, the speed second, the red needles third, and said the dash "make[s] me think of a Mercedes-Benz or AMG digital cluster". Of eight blind frames they read every gear and speed right, and the revs in seven: 6,984 rpm was called "just under 7", so middle instead of high. Every word is in `D:\FH6\dashes\amg_mbux_classic\review\direction_check_v3_7\COLD_REVIEWER.md`.
- **The labels were not the car's.** "x1000/min", "mph", "gear" and the gauges' marks stood in a bold narrow face; on photos 01 and 02 they are the scale's own light, wide, leaning letters, nearly as bright as the numerals. Board v3.8 changes only them: Saira 500, 22 and 24 instead of 24 to 26, 0.58 bright. In the glance view they keep 2.5:1 or more on Face light Real; on Dark, at 600, the heaviest Saira the font pack loads, the units have 1.8 to 2.1, before 2.1 to 2.4.
- **The bar under the gear outlived the upshift** by six frames: the revs still stand at the shift point on the first frame of the new gear, and a tail with a time constant of 25 ms still shows on an OLED. `Handover` puts the shift's lights out on the upshift's own frame (spec RL10).
- **A new gear covered the word "gear"** for two frames. It now slides 5 px instead of 24.
- Measured and left as it is: the reader found our fine lines heavier than the car's. Ours are 1.4 to 1.5 px wide ahead of the needle and 1.7 to 2.1 where they are lit; the photos have 1.3 to 1.9 and 1.6 to 2.0. A first measurement, at the wrong scale, had said 2.0 to 2.7 for the photos.

### 2026-12-22 · The mirror floor

- The direction check was posted at 17:05 UTC with the render of `896b99e2`: go. The closing look at the same render, at 3x beside photos 01 and 02, found three small gaps at the foot of the dials. Board v3.9 draws them, `fba3d102` has them in the code.
- **What stands on the car's display shows again under itself.** Measured on photo 01: under the pump and the coolant symbol after a gap of 1 to 2 px, 6 to 8 px deep, from 0.10 to 0.15 of the symbol's own light down to nothing; under the AMG letters after 5 px, from 0.11, gone after 8. `floor_light` and `mirror_logo` in `draw.rs` do the same for the two symbols and the logo. Every logo file has 29 of 1,024 px clear round its ink, so the letters' foot is known from the drawn width alone.
- **TYRE stood 8 px lower than FUEL.** On both photos the two symbols stand at one height.
- **The four short red rules never move and had 0.23**, over the 0.20 for still light. They take the plain brand red, 0.17.
- The check of `fba3d102` was red on one new test, not on the drawing: `Color::luminance()` is the straight colour's, so the light an ink leaves on black is `luminance() * a`. The symbols' image has 0.09 of their light, the logo's 0.12.
- **Tenth gear.** At the size of one figure the corners of a 10 reach 91 px from the dial's middle, and the needle starts at 85. A 10 is set at 150 instead of 170 (board v3.9, state 10): it ends at 81 px, like the N and the 7. `no_gear_reaches_the_needle` holds it.

### 2026-12-22 · An open frame

- **Between the dials nothing opaque lies under the ink, and faint light got lost there.** The kit hands such a pixel on as a colour and its coverage, and the overlay is mixed with what is behind it in sRGB. `thin` turns a board opacity into light for an opaque ground, so on an open pixel it kept about a quarter of it. Measured against board v3.9 in state 2, as sRGB levels, board to render: the logo in the mirror floor 33 to 8, the ends of the page lines 41 to 16, the red rules beside P R N D 156 to 100, the star's halo outside the ring 37 to 8, the sky above TRIP 39 to 32 and 9 to 4.
- The same mistake was in the recipe: `page_land.png` carried the fade as linear light. It carries the board's own opacity now, and its master was written again with it; the landscape itself is unchanged.
- `open` in `draw.rs` gives an ink the board's level where the landscape covers only a share of the pixel; `an_ink_on_an_open_frame_gives_the_boards_light` checks it with the kit's own last step. `land_share` in `geom.rs` says how much the landscape covers at a point, from the same two tables as the recipe. The star's flares and the short red rules now fade evenly to their ends, as on the board.
- **The star is drawn twice**, once under the dial for the open frame and once on it, up to the ring's edge. The board's two blurs need other settings on an open pixel than on a covered one (`STAR_OPEN`, `STAR_COVERED`, a straight mix between them; `the_star_glows_as_on_the_board` holds them within 12 of 255 levels). The first version drew the outer part as light that covers nothing, and a dark line one pixel wide ran along the ring's soft outer edge, 52 levels under the board. On the ring its flares only add light: laid over the white core as dimmed ink, they drew a grey cross into it. Look at a light that crosses an edge pixel by pixel, not only at 3x.
- The largest difference between board and render had been noted before as "the sky" and passed. A difference gets a cause before it gets a pass. What is left has one: the edges of the letters, the logo at 0.18 instead of 0.20, and the ring's lower sides, where the plate and both photos have one thin line and the board a wider grey band.

### 2026-12-22 · The goldens, and a field the merge brought

- The eight goldens were drawn on GitHub for `342eab45` (run 51139380673): rest, cruise, limiter and braking, each without and with race data. Each was looked at 1:1 before it was committed; none of the other 388 pictures changed.
- The check of the same head was red in three jobs (lint, forge, test-rest) for one reason: the merge of `main` had brought `Rig::env`, and the ring's recipe builds its rig by hand. `eff7f2e4` fills it in with `None`; the plates and their masters came out byte for byte the same. The dash's own tests were green. **After a merge of `main`, lint `asset-forge` too before the push**, not only the dash: it takes 90 seconds with `work-build.sh`, and the red check cost 20 minutes.
