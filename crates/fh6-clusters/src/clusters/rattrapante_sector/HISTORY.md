# RattrapanteSector: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Phase 7 setup scaffolded catalog row 36 with the shared under-construction frame (commit `33dcc78a`).

### 2026-11-28 · Code re-cut: Hypercar, build #61
The re-cut put RattrapanteSector in the Hypercar category (shelf 7), Classic Analog family, `concept`, cockpit and hood (commit `2d1f114a`).

### 2026-11-28 · Pre-build kit
The swatch `spun_titanium_arc_rail` reached `assets/clusters/rattrapante_sector/prebuild/` (commits `f8f65dde`, `e59abb14`, `ecc75e5e`, and `7551d84f`, "prebuild: batch 3c re-render (seamless spun and sunray grain)"), made on the branch `claude/project-thread-ib67x9` (its merge commits `796a0c62` and `77339b13` are in `main`'s history).

### 2026-11-28 · Pre-research written
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md) (commit `017ee1a9`): benchmark the A. Lange & Söhne Double Split; the tip chord and hood arc over their envelopes; 10.8 px per 100 rpm on a 9,000 rpm car; 12 o'clock at the shift rpm; catch-up on the `snap` spring; lens alpha 44 against optics.md; three LIBRARY GAP lines.

### 2026-11-28 · Shift rpm and corrections swept into the brief
Commit `4443b989` ("Docs: shift rpm is Signals.shift_rpm, the light azimuth is -135 degrees (pre-research fixes)") and commit `f21404ad` (the "Checked by pre-research" line) updated the brief and `spec.md`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md` (TJX, 2026-12-01, recorded in that thread: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"). Nothing local to copy: no local work for this dash was found on the PC. No thread, branch, pull request, board, bespoke asset, cloud spend or TJX verdict exists for this dash yet.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\rattrapante_sector\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\rattrapante_sector\research\references\`, and everything else to `D:\FH6\dashes\rattrapante_sector\masters\google-drive\`. On Drive the folder held: `hero_prebuild_rattrapante_sector_spun_titanium_arc_rail`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build thread opened; Blender plates; first dash code
The chat "Build RattrapanteSector dash" built the plate recipe from board v3 (`tools/asset-forge/src/recipes/rattrapante_sector.rs`): plates v1 to v1.4 (flange from glossy to satin enamel at specular 0.05 because v1 and v1.1 read #2B2B2E against the board's near-black; metals toned so the softbox stops clipping the masters; the hand's lume ridge raised), Asset check BACK on the rail crest grade (v1.5 re-grade), and the first dash code (`geom.rs`, `catchup.rs`, `mod.rs`).

### 2026-12-22 · Board v4 in work; the movement redrawn from photos; new catch-up logic
TJX typed "work" in the build chat on 2026-12-16, and the hold of that day ended on 2026-12-22. The bar for hardware is now the film's Blender stills (`D:\FH6\shared\references\film-bar_2026-12-21\`), so the plates are made again for board v4. After the photos of a Patek CHR 29-535 PS and a Lange Double Split the movement got a broad spun ring with 180 teeth of 2 degrees, steel pins in sinks, curved clamp arms with blade springs and a still ruby in the bridge; the gilt wheel is gone. Lead · Design answered rows 125 to 129 (11:36 UTC): yes to all of it, thin-ply carbon on the movement's main plate only, the chapter track plain satin black, and the red sector's tick step by the car. Code: the clamp holds the hand's angle, the shift is judged by the gear that was left, and the rev lights are in `lights.rs` on the kit's held limiter look (`spec.md`, last section).

### 2026-12-22 · Board v4 finished and sent for R0
Composed from Blender test renders of every part, at 4K. What the look at 1:1 changed: every mark got 10 px of air, so the gear went from 210 to 196 and the batons lost 4 px; the hands under the gear stand in the shade of its setting at half their light; one pair of steel pins on the wheel (ruling 273); the double baton in photo 06's proportions, its lume below the gold's edge, because a block that stood above it was mirrored in the bar's end and turned the gold olive; the hands fade out evenly to the eye at the envelope's lower edge, because a fade that is even in light looks like a cut. With no gear to shift to, the limiter lights no amber (RL17). A fresh reader read gear, speed and shift lights right in 8 of 8 glance pictures. Request: `20261222-1509_RattrapanteSector_board_v4_R0.md`.

### 2026-12-22 · Board v4.1: eight corrections, sent for R0 at 15:59 UTC
Orchestrator · Hypercar said yes to v4 with four changes, Lead · Design found three more, and my own look one. In the hood no hand showed at idle: idle now stands at 48.75 degrees, and the scale runs on below it. On the limiter the resting hand covered the limit's numeral: that numeral now stands beside the hand. Speed, unit and badge share one axis. The shift counter has its minus and plus. In the hood its rim touched the 4 of an electric car's scale, which my own check of the gaps had missed because it took the rim for 50 px and not 60: the counter moved 16 px. Settled: both hands rest on the limiter through a bounce while the driver stays on the throttle, and the gold hand stays broad near its tip. No compact layout: with a case of its own the full layout fits all five tight cars. Request: `20261222-1559_RattrapanteSector_board_v4.1_R0.md`. **R0 PASS at 16:00 UTC**, with two terms for the code (the hand fades into opaque shade, the amber frame stays as bright as drawn) and four parts to look at in stage 4: pins, bowl, carbon, clamp arms.

### 2026-12-22 · Look tests before the final plates: carbon, arms, pins, ruby
Two Blender launches and a round on the processor, each beside its photo (`D:\FH6\dashes\rattrapante_sector\renders\2026-12-22_look_test_2\`). Chosen: waved bands of two greys, 8 to 21 px wide, with soft borders and no relief (RM 50-03); the clamp arms' face flat up to a sharp corner, then a bevel in two facets, so that a dark line parts the face from the light on the edge all the way round (photo 12); pins with a low light head in a sink with a dark wall and a light floor (photo 03); the ruby deep in a bowl that is lit on one side. Rejected: blobs (camouflage), a bevel in one facet (it melts into the face on the unlit side), polished sinks (they shatter into spots).

### 2026-12-22 · The final plates, and what the look at 5x changed
All 30 parts rendered once; four came back from my own check. The pins read as soft dimples: a part that is a picture of its own shows what lies under it, so the dark gap round a pin needs a floor of its own in the picture. A steeper wall for the sink then cost it the dark crescent of photo 03, because a wall steeper than 45 degrees mirrors its own light floor; it leans half way now, and the pin's head is flat and light all over. The blue hand turned cyan in its fifth light: the master was cut off at full brightness on a third of its pixels, which the runtime picture hides; it is now exposed two stops lower, and every master was counted for cut-off pixels. The column wheel and the case only needed another grade. The passed board had the blue hand's fault too, and nobody saw it.

### 2026-12-22 · The drawing code read line by line, before stage 4
Three faults that no picture on black shows. The hood view had nothing black behind its print: the app darkens nothing there, so over a white bonnet the gear and the speed were gone. It now stands on a black dial of its own, solid down to its lowest print and faded out in the 40 px under the envelope. The printed numerals stayed in Jost when the driver picks a font of their own; they follow it now, a wide font set smaller so that every gap holds. And a font's digit widths are true only once its glyphs are made (`Fonts::ensure_preloaded`): before that two builds of the dash drew different frames, which a shared gate found. The smallest size the whole dash reads at is measured, not guessed: 0.36.
