# PaganiHorologerie: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness ..."): the module was scaffolded with the shared under-construction frame.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"): the dash sits in the Hypercar category, catalog row 8, build #34, family Classic Analog, cockpit, target `recreation`. Its recipe was registered empty.

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` (batch 2: manifests, READMEs, 1:1 sprites) and `e59abb14` (batch 3) made the kit `clous_de_paris_p12`, `rose_guilloche_p24`, `black_anodised_alu` and `polished_steel_matcap` on the pre-build branch `claude/project-thread-ib67x9` (PR #18). `ecc75e5e` (batch 3b, swatch exposure) and `7551d84f` (batch 3c, seamless spun and sunray grain) re-rendered it. It reached `main` with that branch (`796a0c62`, `77339b13`).

### 2026-11-28 · Pre-research
Commit `9925289a` ("Pre-research: PaganiHorologerie") by the thread "Research the upcoming dashes ahead": `RESEARCH.md` names the Utopia as the target, finds the tach on the left and the speedometer on the right in the press photo, finds no source for a black anodised case, and lists three `LIBRARY GAP` lines. Drive references folder with `SOURCES.md` (URLs only).

### 2026-11-28 · Catalog sweep
Commit `f21404ad` added the "Checked by pre-research" line to the brief and to `spec.md`.

### 2026-11-28 · Library done
The coordinator relayed "LIBRARY DONE" at 12:42 UTC ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)). A thread for this dash would go straight from its research to its Penpot board.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. No thread, branch, pull request, board, render or TJX verdict exists for it on this date.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive": `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Local work on the PC: none found, nothing local to copy. `D:\FH6\dashes\pagani_horologerie\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `renders\goldens-main\` (copies of the four scaffold goldens on `main`), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-16 · R1 gate fixes
orch-hypercar's R1 to R12 gate at `182a5b4d` came back NOT READY. The thread fixed the code, docs and evidence items; the plate's recreation gaps stay with Lead · Design. Sprites v5.2 (`cdf3c1f0`, PASS) split the hub from the needle and ring-lit the crown wheel. The needles no longer overshoot. The drum reads its new gear on the first frame. The crown wheels blur round their axis instead of turning into a flat disc. Boards v3.3 and v3.4 on Penpot came first, then the code: cream print, red numerals only from the shift, units in the cone plaques, small row units that shrink before the drum lip, LAT G and LONG G when the game sends no tyre or trip data, a brighter build-up, bold type that passes the 4.5:1 blur gate, and whole neighbour gears on the drum. The direction check ran with a fresh-context cold reviewer and a blind read (seed 7316): the gear was read first and right on every frame, the maker was not named, and the flat grey crescent was its main finding (with Lead · Design).

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\pagani_horologerie\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\pagani_horologerie\research\references\`, and everything else to `D:\FH6\dashes\pagani_horologerie\masters\google-drive\`. On Drive the folder held: `hero_prebuild_pagani_horologerie_black_anodised_alu`, `hero_prebuild_pagani_horologerie_clous_de_paris_p12`, `hero_prebuild_pagani_horologerie_polished_steel_matcap`, `hero_prebuild_pagani_horologerie_rose_guilloche_p24`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-15 · Build thread opened
The thread `Build PaganiHorologerie dash` opened on orch-hypercar's brief (`D:\FH6\orchestrators\orch-hypercar\briefs\PaganiHorologerie.md`, queue row 34), at `DASH-PIPELINE.md` step 4. Branch `claude/laughing-goldwasser-e3ac26` from `main` `b4aa4599`; `origin/claude/orch-hypercar-aefcbe` (`c0b0cf91`, plate v3 and its sprites and recipe) merged in. Board v3's R0 by Lead · Design: PASS (2026-12-15), carrying a lume hub lamp at the shift and a cap on the right dial's knurl specular into the code. Plate v3 still waits for Tools · Asset check. Opened for orch-hypercar: board v3's OIL row and drive-mode label have no telemetry source; `Signals` has no top-gear flag for RL17.

### 2026-12-15 · Board v3.1, plate v3 BACK, non-visual code
orch-hypercar answered: GO for code, with board v3.1 (OIL becomes TORQUE, Nm with kW and lb-ft with hp, 0 at or below 300 rpm; the COMFORT / SPORT label removed, its slot black), the per-car rev scale end and the 150 px drum accepted as departures (logged in `RESEARCH.md`), and RL17 NOT ASSESSED until `Signals` has a flag. Tools · Asset check sent plate v3 BACK (A11/A4: the same 6 px diagonal grooves on the crescent and both faces; A10: port bridge p95 0.50); plate v4 is orch-hypercar's, and this branch leaves the recipe alone. Pipeline stage 4 holds the visual code until plate v4 passes Asset check and Lead · Design's 1:1 look, so the thread wrote the non-visual models with unit tests: `geom.rs`, `scale.rs`, `stages.rs`, `drum.rs`, `porthole.rs`, `readout.rs` and `needles.rs`. The scaffold still draws.
### 2026-12-16 · Gate round 2 NO; Lead · Design R3 ruling; board v3.5
orch-hypercar's gate round 2 at `1023ebf6` was NO (10 must-fixes, `review\r1_regate_1023ebf6\GATE-R1-R12-round2.md`). The biggest was new: `blend()` added the swing keys with `BlendMode::Add`, so the hub and the porthole bridge went see-through when the light swung. Lead · Design ruled all four recreation gaps a fix (clous rings, unfluted crescent, no lit rim, LIFTER over black). The Project Lead stopped work for the night; orch-hypercar gave GO at 08:20 when TJX lifted the usage order (07:47). Board v3.5 (Penpot page 07, rows y 26200 and 28600) came first, with the plate v6 preview painted over plate v5.1, a lit needle core, the plaque raised to 62 px and the drum lip bed; P1 posted. Then the code fixes and plate v6 in the recipe, which this thread now owns.
### 2026-12-16 · Correction: board v3.4 came after the code
The R1-fix entry above lists boards v3.3 and v3.4 before the code. The file times show the R1 code rendered first and board v3.4 drawn after it, recording what the code did (gate round 2, R8). Board v3.5 was drawn and posted before this round's code and plate v6.

### 2026-12-16 · Plate v6.1 pushed; blind read 2216; board v3.6; line 32 ruling
Commit `241bf232` (gate round 2 fixes, R3, board v3.5, plate v6.1) pushed. Review renders on v6.1: GPU 0.28 ms a state, sequence p50 0.296 ms. A fresh blind read (seed 2216, 14 frames with seq 23-26, h1 and h2, one `cold-reviewer` run) read the gear right on every frame and both limiter frames as limiter (RL12 fixed); two zone misses at the 80% line. The squint view showed the needles only tying the screen figures over the silver centre, so board v3.6 gives each needle a soft shadow on the dial, and the code draws it. orch-hypercar ruled (14:22) that closing line 32 (a bespoke ComfyUI asset) cannot be a reported no: plate v6.2 adds an SDXL milling macro (seed 34216, 4096 px) under the crescent's procedural flutes.

### 2026-12-22 · Restart, board v4.0 and v4.1, plate v7 coded
The film-bar order of 2026-12-22 ended the hold: every plate is compared with the film stills and with the real car. Daylight photos of real Utopias showed that board v3.6 was not that binnacle, so board v4.0 was redrawn from measurements: the arc with its carbon brow, warning windows, vertical lines, smooth collars, flat spun centres, the crossbar, a second button. Lead · Design: R0 PASS (07:30 UTC), in the light aluminium; orch-hypercar: yes on the same terms. Commit `cb8f1707` put v4.0 in code and plate v7 in the recipe; `b1a1da69` added the brow's ends and the word pads.

A night close-up of a real speedometer (RM Sotheby's) then showed the dials' angles were still wrong: both sweep 270° from half past seven, the km/h face ends at 370, the numerals are stencil type, two pins stand on the print and the hand is slotted. Fits on four photos agree within a degree. Board v4.1 and commit `7eb8089b` carry that. The plate waits for the graphics card, and its ComfyUI milling macro for the tile fix (`mail\PaganiHorologerie.md`, 10:17 UTC).

### 2026-12-22 · Board v4.1 yes, the car's porthole, board v4.2, plate v7 look tests
Lead · Design at 11:19 UTC: "no objection, R0 PASS stands". orch-hypercar at 11:16: yes, with one fix before the final plate: the porthole has four spokes, one domed cap and nothing over its rim. Three look tests of plate v7 in Blender (no build, `renders\2026-12-22_look-v7`, `-v7b`, `-v7c`) set the metal's level, the turned faces and the collar. Reference 01 showed the machined lines 6 px apart, not 8. The specialist's three pages came in with `main` (`91840043`); two faults they named are answered on board v4.2: the screen in the car's own type and colours (Outfit, cream, yellow-green) and the blank almonds. Commits `9cc15eba` (recipe, porthole, screen) and `94f5a0e9` (limiter style, Face light, a sweep at a gauge motor's pace). Looked for a real mph dial: two US cars found, no numeral readable.

### 2026-12-22 · Four answers from Lead · Design, the red end as print, the limiter hold
Lead · Design at 12:35 UTC: the hand as a fork with a lit blade, yes; "red print at rest at 0.17, and the dim band goes. It follows the live car"; both almonds, blank, with their fine edge line; Outfit for the whole screen. Look test 4 (`renders\2026-12-22_look-v7d`) made the turned faces read as metal, and its last flaws went into the recipe with `d7e1769e`: the collar stands clear of the lines, the brow's rim is one band, the marks on the silver are finer. Board v4.2 has the metal of that test and nine states; `check.py board` says yes, and at the blur gate every zone passes, the red 7 at rest with 4.2:1. In code the red end is print from the live shift point to the end of the scale, lit from the shift on; every part but the tip reads `limiter_held`, with tests at 3, 5 and 8% bounces at 8 Hz in all three limiter styles.

### 2026-12-22 · The milling macro, look test 5 beside the photos, plate v7.8
ComfyUI made the milling macro (seed 40221; `tile-vet`: sound). SDXL's own light fell a little from top to foot, so the recipe now evens it out over 96 px before the relief is cut. Look test 5 (`renders\2026-12-22_look-v7e` holds the test after it) was the first with the macro in the metal. Beside the photos the lines, the turned faces, the collar, the hub and the wheel stand; five parts did not, and each was measured again: the crossbar is 15 px on the car, not 11 (A1, A7); the button has a broad rolled shoulder and no bright ring (A10); the porthole's plate is satin and lighter than the print, its hole with a plain edge (C2, C3, D2); the visor stands far out over the face and shades the metal under it, its weave 3.1 px (A1, A4, A7); the words' pads are smooth satin (A5, A10). The Trip row now reads the app's own trip (`Signals::trip`) instead of the unverified packet distance. The test for the red print asks for a light brighter by more than half (measured 1.70 times, before its glow).

### 2026-12-22 · The first full render, v7.9, and what 3x beside the photos still showed
Look test 6 (`renders\2026-12-22_look-v7f`) was the whole of v7.8. `asset-forge gate` refused its silver centres: 0.65 to 0.84% of them stood in one even tone at the top of the grade. So v7.9 turned them shallower; the crossbar got one soft light, the hub nickel, the porthole's plate a blast. The full render (14:29 UTC, the plate at 512 samples because the lips broke into dots at 64) passed the gate in all three lights. Laid beside the photos at 3x it still had four faults, and each was measured before it was changed:
- Rings on the silver, 6.6 px apart, 5% deep; A8 and A9 have none. The furrows differed in depth by a rule (the golden ratio) that beat against the render's pixels. Now they are all alike and closer than its pixel filter resolves.
- The body read as bright lines on grey. On A4, A5 and A10 the ribs are the light part and the cuts the dark one, at an even rhythm. A cross-section under the plate's own lights showed why: ribs crowned by 0.5 px turn one flank of each toward a lamp. Now they are almost flat, and a deeper line is a wider one.
- LIFTER and SOFT stood on a darker label with a drawn edge. Now the lines run out over 4 px, as A5 shows.
- The blast on the porthole's plate read as leather. Now its grain is half as big.

### 2026-12-22 · Plate v7.10, and how dark the car's lines are
The second full render (14:55 UTC) has the silver right: a fan of light and no rings, as on A8 and A9. Its machined lines were wrong the other way: too faint, and broken into beads. Two causes, both measured. A clean cut in metal this bright throws its light back out after a few bounces and shows no darker than the ribs beside it. And the milling macro was read at two scales, every half px at the height of LIFTER and every 2 px elsewhere. `asset-forge gate` also refused the plate and one hub: the silver was now so smooth that 1.6 to 2.2% of the plate stood in one even tone (limit 0.25%).

So the lines of A4, A5 and A10 were measured one by one at our size. A dark one falls to 0.6 to 0.9 of the mean, the rib beside it rises to 1.1 to 1.4, both take about half the pitch, and no two dark ones are alike. Look tests 7 to 9 (`renders\2026-12-22_look-v7g_lines` to `-v7i_lines`, 36 versions beside the photos) set the new cut: 1.1 to 2.5 px wide, each line its own width, with a floor as dull and dark as the cutter leaves it. Wider or lighter cuts let their walls draw bright lines the car does not have; upright walls with a flat floor lose the lines in two of the three lights. The silver got a fine grain, which breaks its even tone as on A8 and A9, and the hub a lighter, cooler metal. `origin/main` (`cee624a3`) was merged before the final render, so the plate comes from the library that ships.

### 2026-12-22 · Plate v7.11, and the flat tiles in its ribs
The third full render (15:43 UTC) has the car's lines, a lighter hub and no rings. Two things sent it back. `asset-forge gate` refused light key k1: 0.28% of the plate in one even tone (limit 0.25%), half of it on the rev centre, so the silver's grain went from 1 to 1.2 px. And at 3x the ribs showed flat tiles of 2 by 12 px: the recipe read the milling macro in straight steps from sample to sample, so the light jumped at every step. v7.12 reads it on a smooth curve (a cubic B-spline), and the test `the_slope_of_the_relief_never_jumps` keeps it so.

### 2026-12-22 · The lips round the screen and the windows
The 3x look at v7.11 also showed the lips as an even white line all round: 2.5 to 4.9 times between a lip's brightest and darkest 10 degrees, where the car's window has 16 (A4) and the checklist asks 7 (FG7). A light model of the plate's own lamps gave the causes: a rolled edge that starts flat finds a lamp whichever way it faces, the flat land behind the ledge showed the lamp overhead on every side, and a slope of 45 degrees shows the opposite lip's view of it. Look tests 10 and 11 (`renders\2026-12-22_look-v7j_lips` and `-v7k_lips`, 28 lips and 4 outer edges beside A4, A7 and D2) set the new lip: a 2 px polished chamfer that leans 40 to 43 degrees, a steep dark satin wall, a dark ledge 6 px down, and on the screen a second 1 px chamfer. Every version of that shape reached 10 to 18 times in all three lights. The wall and the ledge lost their brushed lines, because their mirror image in the chamfer was a row of dots. The dial's own lip had the same fault in small. Read with Asset check's `lip.py` it had 3.5 to 9.1 times, and A3 has 12 on the two thirds of the dial that the wheel leaves free: the lip's edges turned over a full pixel, past the level, where they mirror the lamp overhead. Now they turn in a third of a pixel; its slopes, the buttons and the outer edge stay as they are. The lips were also grainy, a line of light under a pixel wide at 512 samples, so the final plate takes 1536.

### 2026-12-22 · Code review before the closing review
`rust-review` over the module found no reachable panic, no per-frame allocation and no unguarded division, and two small faults on the screen, both fixed with a test. A G figure that rounds to nothing could read "-0.00". And in a car's known top gear the drum still showed the next gear, which the car does not have; now nothing stands there. A field of the rev state that nothing read is gone.

### 2026-12-22 · Plate v7.12, the final one
The fourth full render (18:01 UTC, 1536 samples) is the plate that ships. `asset-forge gate` takes every file. Beside the photos: no ten-pixel block of the silver centres is flat in any light (on v6.1 it was 101 of 114), the silver falls 3.6 to 4.4 times from its lightest to its darkest twentieth (A8 and A9: 5 to 6), the dials' lips stand at 7.0 to 18.9 times between their brightest and darkest 10 degrees (A3: 12), the lips of the screen and the windows at 9.8 to 19.1 (A4: 16). At 3x the lips have no beads and no steps, and the ribs show streaks and no tiles.

### 2026-12-22 · The code beside the board: light, the last gear, the hand
A first render of the code on the new sprites, laid beside the board, showed four things.
- **The code was brighter than the board.** The board mixes encoded numbers, the kit mixes light, so a glow of 0.18 on the board is 0.05 in the kit. Every soft light, shadow and quiet print now stands at the board's level on its own ground, within 10%, and the test `the_lights_give_the_boards_picture` holds it there.
- **In the car's last gear the band still built up,** though there is no gear left to ask for (RL17). Now nothing builds up there, and only the limiter shows. Board first (state 08), then the code.
- **The smallest live figure read 4.3:1 through the blur gate.** The live figures and the two bars are a step brighter than the print now.
- **The hands lost to the figures at the squint, and at the shift the rev hand read 4.0:1,** because the lit red figure stands beside it. Their light is white and fills the baton now, 7.2 px wide instead of 6.4; the baton itself keeps its 8 px. The rev hand reads 4.3:1 there now (a graphic asks 3:1), and at the squint both hands lead the figures in every state but idle, where the speed hand on 0 is level with them.

### 2026-12-22 · Board v4.4: soft glows, and the torque's unit by its label
Lead · Design's stage 4 (18:39 UTC) had one point on the board. In state 07 the unit of a four-digit torque stood 4 px from the gear's lit line, inside its glow, and that glow was a flat band with a hard edge. Board first (v4.4), then the code:
- "lb-ft" stands on the label's line in every state, so nothing jumps when a fourth digit comes. 11 px of black stay between it and the lit line (10 is the least).
- The glow of the gear's lines, the rev band and the hub lamp fades out softly, on the kit's own `glow`: 0.053 of light at the line's edge, as on the board, and nothing after 12 px. The test `the_lights_give_the_boards_picture` now holds both ends of the falloff.

### 2026-12-22 · Plate v7.13, after both reviews
Lead · Design's stage 4 (18:39 UTC) and Asset check (18:42) passed plate v7.12 except for two small places, and one render answered both lists.
- **The silver centres had grain,** 3 to 5% strong, which reads as leather at 2x. The car's are smooth turned metal (A8, A9, G1). The grain had come in because `asset-forge gate` took the smooth disc of v7.10 for a flat even tone; that was the gate's fault and is corrected in it. Silver, hub and buttons are smooth now. Their fan of light stays: 3.4 to 4.8 times from its darkest to its lightest twentieth.
- **Nearly every machined line ended in a bright dot at LIFTER and SOFT.** Its last 4 px rose to the surface, and that slope caught the light. On A5 and A10 the lines simply stop, so they keep their full depth now and end at the side of the word's smooth pad.

Nothing else on the plate moved. Five sprites that no code has loaded since plate v7 left the branch; they are kept in `renders\2026-12-16_unused_sprites\`.

## 2026-12-22, the film bar: plate v7.13 is taken back for its light

TJX, 19:52 UTC, on another dash's live bench: "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners". The Project Lead laid every built dash beside TJX's film render. This one failed too, and Lead · Design took back the PASS of 19:32.
- **Too light and too even.** At its own size the lit part had a median of 0.119 against the film's 0.034, and 38% of it lay over 0.20 against 7%.
- **The exposure was right and was then undone.** The studio stood at -4.5 stops, as the film skill says, but the grade lifted the picture 9.6 times to reach R0's 0.22 to 0.30 for the body. That level came from daylight photos. A photo's exposure is the photographer's, not the metal's.
- **A flat face under a parallel camera mirrors one spot of the room,** so the whole body had one grey, whatever the lamps did.

What the photos decide stands: shapes, parts, colours, lettering, layout, and board v4.4 with its shift and limiter. Light, exposure and depth come again in plate v8.

### 2026-12-22 · The rev hand rests on the limiter
In a bounce of 8% the white hand swung eight times a second over an area 56 px high, more than the limiter's own light may flash (42 px). Lead · Design allowed it to rest (20:12 UTC): only while the limiter look holds and the throttle is over half. It stands still through bounces of 3, 5 and 8% now, the porthole wheel with it, and it lets go on the frame of a lift, a gear change or the end of the hold. Before, a slow lift at the top was held back for up to three frames; that is gone too.

### 2026-12-22 · Plate v8: the light of the film
Look tests v8a to v8c, each laid beside TJX's film render at the dash's own size, until the answer to "as real?" was yes (Lead · Design 22:59 UTC, the Project Lead 23:09). The shapes are those of v7.13.
- **The exposure went down and stayed down:** -3 stops and no lift afterwards. The lit part has a median of 0.031 now (film 0.034), and 7% of it lies over 0.20 (film 7%). Every light key stays at p95 0.182 or less.
- **The light travels over the body.** A flat face under a parallel camera mirrors one spot of the room, so no lamp could do it. Now the whole binnacle leans to the driver's eye as a very shallow dome, and the body falls off to its outline.
- **The carbon brow** has a crowned face under a softer lacquer. Before, it read as smooth plastic, and its right end looked creased.
- **The glints were cut off in the master,** before the grade could roll them off: 4,400 px stood at one level. The master is 3 stops darker now, and the grade brings it back.
- **The lower light comes from the left.** The band under the dials was as light on the right as on the left (0.157 and 0.146), so the light seemed to come from the front. It is 0.128 on the left and 0.067 on the right now, as Lead · Design asked.
- **Three grades instead of one,** all on the processor from the same masters. The hand and the wheel's bearing are nearly all edge, so their highlights roll off lower (from 0.05 under 0.24), or half of them would light up when a flank meets the key. The porthole's wheel is lit evenly all round, because it turns, and it had come out darker than the plate over it; on C2 and C3 it is lighter, so it is lifted 1.4 stops. The room picture's green, a teal line in the darkest rims, is taken out.

### 2026-12-22 · The hands have two sides
One flat white from edge to edge read as a strip of paper beside this metal. The white end is lacquer with a ridge now: 0.92 on the side that faces the key, 0.42 on the other, 0.86 along the ridge, 0.68 together. The light changes sides as the hand turns. Lead · Design said yes on the board (22:59) and wrote it into RL18: a painted hand counts as print, 0.70 at most over its whole width, so it is never dimmer than its figures. So it does not dim at idle either.

### 2026-12-22 · The outside frame is a choice
TJX, 22:05 UTC, for every dash: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option". The OSD's Housing row takes the milled body away. The dials are the plate's own pixels, cut out at their collars, so nothing on them changes. The screen would have shown a cut edge of milled metal, so it has a small render of its own with a rolled edge. With the frame the dash is closed at the back; without it, it stands on the app's own black, so it draws no ground of its own.

### 2026-12-23 · Board v4.5
Plate v8, the two-sided hands, TJX's own logo, and the dash with and without its outside frame, all ten states each. Nothing moved. Two numbers changed their meaning: the red 7 reads 1.4:1 at rest, not 1.9:1, because the brighter silver of the old plate had shone into its box; and at the squint the hands stand level with the screen's figures, because white lacquer in the film's light is 0.68 and not 0.98.

Lead · Design, 01:23 UTC: yes to both, finished with and without the frame, and no ground of its own. Two small things to do in the code: the speed stands by its ink, because 119 and 214 fall apart into single digits, and one picture of the two dials without the frame beside the film.

### 2026-12-23 · The hands stand right when the dash shows
Since the first-visit change in the kit a dash is updated while its pictures still load, with its time standing still. The hands jumped to their value on the first of those frames only, so after a slow load they would have stood at an old value when the dash showed. They jump on each of those frames now.

### 2026-12-23 · A film settles the start-up and the porthole
"No start-up sweep unless a film of the real car shows it" (the plan for a modern look, MO9). One does: both hands of a real Utopia sweep to the end and back when the ignition comes on, one second each way, half as fast as ours. The same film shows what turns the wheel in the rev counter's porthole: it goes degree for degree against its hand. Our two ratios were our own, and both wheels turned with their hands. To be changed in the code next.
