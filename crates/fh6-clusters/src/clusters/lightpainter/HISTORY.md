# Lightpainter: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-11-22 · Catalog row and scaffold
Phase 7 setup put the dash in the catalog as row 41 (a new concept) and added its scaffold module, registry entry and per-cluster tooling. Evidence: commit `33dcc78a`.

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Apple Vision category, build #54, ADAS & HUD family, cockpit and hood, and registered its empty recipe `tools/asset-forge/src/recipes/lightpainter.rs`. Evidence: commit `2d1f114a`.

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote `RESEARCH.md`: the Stelvio long-exposure benchmark, the exposure scale checked against APEX (stops, not EV; +3 unreachable), the pinhole and axle-split maths, the kit's blend and budget limits, how the dash differs from `ArNavWayfinder`, and four LIBRARY GAP lines. It records that PREBUILD.md gives this dash no kit (procedural only by its brief). Evidence: commit `191968d2`.

### 2026-11-28 · Pre-research corrections swept into the brief
The catalog brief and `spec.md` gained the "Checked by pre-research" paragraph. Evidence: commit `f21404ad`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Nothing local to copy: no thread, branch, board, master or render existed for this dash. `D:\FH6\dashes\lightpainter\` holds `research\` (copies of `README.md`, `RESEARCH.md`, `spec.md`), `renders\goldens-main\` (the scaffold goldens from `main`), and empty `boards\` and `masters\`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\lightpainter\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\lightpainter\research\references\`, and everything else to `D:\FH6\dashes\lightpainter\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 · Board R1 reviewed: not a pass
orch-reviewers (seat 1) on R1: the trail read as a path plot (a 3 px line in a 380x170 box), width did not follow speed, static ticks and labels at 0.287 (cap 0.20), the timer under 17.7 px and on the corner mark, flat unlit blades, a 50 px hood squiggle, no axle split. Evidence: `D:\FH6\dashes\lightpainter\boards\R1_review_orch-reviewers\FINDINGS.md`. Lead · Design's rev-limiter survey (`REV-LIMITER-SPEC.md` §7) marked the nine-pod strip as not integrated: "Carry the cue in the stroke and the shutter".

### 2026-12-16 · Build chat started; board R2
The dash's own build chat (worktree branch `claude/dash-lightpainter-049a6f`) drew board R2 as full 4K frames, cockpit A to F and hood A to E (`D:\FH6\dashes\lightpainter\boards\R2\`, notes in `NOTES.md`). The streak is lit light: a lamp pair inside a lit body with a halo, under a Max blend at alpha 160, width = speed (0.28 s × v, 4 to 13 m), six stacked switchbacks on a slope facing a pitch-38° tripod, with the altitude curtain and gear notches. The nine-pod strip is gone: the revs live in the pen head (diffraction star on the build-up, shift violet at 0) and the viewfinder's exposure rail, which ends at the gear; the limiter is the over-range chevron beside the gear only (40 px, 10 Hz, white). Static marks at 0.150. R0 requested at Lead · Design (`reviewers\requests\20261216-0849_Lightpainter_board_R2_R0.md`); P1 posted.

### 2026-12-22 · Restart after the benchmark photo; board R3 passes R0
The dash started again from the long-exposure photo of a pass road: the trail became the road that the car's lamps lit, seen from a camera on a tripod. R3 passed R0 at 07:58 UTC with three changes (shift, last stretch of road, weight of the speed). R3.2 corrected the light between the legs, the brake, the thread at rest and the slip label, and took in rulings 142 (dim amber tail lines) and 143 (brighter where the car was slow). Evidence: `D:\FH6\dashes\lightpainter\boards\R3\`, `D:\FH6\dashes\lightpainter\POSTS.md`.

### 2026-12-22 · Recipe for R3
The SDXL asphalt with a repainted seam was rejected for shards and repeats. Seven plain 1024 px pictures (asphalt, wear, rubble) are laid over 80 m without a joint instead, and Blender builds eight guard stones from the rubble with their relief, their shadows and two iron bars in each gap, after four stones measured on the photo. The files of R2 moved to `D:\FH6\dashes\lightpainter\archive\runtime_R2_2026-12-16\`. Evidence: `tools/asset-forge/src/recipes/lightpainter/`.

### 2026-12-22 · The camera, the light and the road in Rust; the kit's ribbon
`lens.rs` looks round for the most unbroken road (never under 88 m, never faster than 60 degrees a second), `shots.rs` keeps the light of every node, `light.rs` holds the board's sums against its own numbers, `road.rs` lays the places of the road out in the picture. Drawn as polygons the road cost about three times as much as strips do, so the kit gets `Painter::ribbon` (draft PR 278, with the coordinator's yes of 22:09 UTC).

### 2026-12-23 · Guard stones as split masonry
The first Blender render of the guard stones was thrown out: the walls cut from the rubble pictures lay beside their own mirror image, and the relief (35 mm) was too flat for the photo's low light. On the benchmark photo a stone is about 0.35 m long and turns one bright and one dark side to the lamps (contrast 0.41). `masonry.rs` now builds every wall from split stones with a lean, a break and joints up to 0.1 m deep, chosen from 72 tries lit on the processor; the eight walls come to 0.36 to 0.38. The viewfinder's corners follow the round corners of the black glass in all three layouts. Evidence: `D:\FH6\dashes\lightpainter\lookdev\rubble\`, `lookdev\post_guard_stones.png`.

### 2026-12-23 · The road drawn by the dash's own code; a fix in the kit's ribbon
`strips.rs` lays the road's texture in strips and stays free of the painter. Nine of the board's roads come out almost as the board draws them (correlation .96 to .99, mean light within 6 %, nothing dropped, 33 to 65 draw calls). The comparison found four faults: the shift marks were turned by a right angle, the slope folded in very tight bends, the limiter dimmed burnt lines too little, and the kit's ribbon left a hole where its two sides part by more than a right angle (PR 284). Evidence: commits `b48f60ed`, `0dd3acdd`, `33fb1469`, `D:\FH6\dashes\lightpainter\lookdev\post_board_and_code.png`.

### 2026-12-23 · Board R3.4: the scale becomes a lens
The modern-lettering plan (`D:\FH6\orchestrators\reviewers\modern\dashes\lightpainter.md`) called the grey rail with its arrows a video player, not a camera. The exposure scale is now the focus ring of a lens: ribbed grip, lacquered band with the figures `−3 2 1 0`, light in a milled slot, a steel index and a lens lamp that blinks at the limiter. Gear, speed and words are Manrope. At the shift the whole slot burns violet, so the step from the last frame before it is 34,080 px in the cockpit (10,544 before that change). The recipe builds the ring for Blender. Evidence: `D:\FH6\dashes\lightpainter\boards\R3\out34\`, `lookdev\post_focus_ring.png`, commits `aee5fa03` and the one before it.
