# IsochromaticLoadPath: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-11-22 · Catalog row and scaffold
Phase 7 setup put the dash in the catalog as row 46 and added its scaffold module, registry entry and per-cluster tooling. Evidence: commit `33dcc78a`.

### 2026-11-28 · Code re-cut
The re-cut grouped the dashes into TJX's nine categories; this dash is Psychedelic, build #50, Fluid / Generative family, cockpit. Its empty recipe `tools/asset-forge/src/recipes/isochromatic_load_path.rs` was registered. Evidence: commit `2d1f114a`.

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote `RESEARCH.md`: the loaded-disc polariscope benchmark, the stress-optic and Flamant maths, a corrected isoclinic sweep, a load-transfer model, white-light colours and four LIBRARY GAP lines. Its Drive references folder lists the source URLs in `SOURCES.md`; no image bytes were saved. Its §8 records that the pre-build pull request (#18) gives this dash no kit, because it draws its figure from the model. Evidence: commit `191968d2`.

### 2026-11-28 · Pre-research corrections swept into the brief
The catalog brief and `spec.md` gained the "Checked by pre-research" paragraph: the m·g sum holds only while no wheel lifts, the sweep turns both quarter-wave plates, slip steps are 0.8 / 1.0. Evidence: commit `f21404ad`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Nothing local to copy: no thread, branch, board, master or render existed for this dash. `D:\FH6\dashes\isochromatic_load_path\` holds `research\` (copies of `README.md`, `RESEARCH.md`, `spec.md`), `renders\goldens-main\` (the four scaffold goldens from `main`), and empty `boards\` and `masters\`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\isochromatic_load_path\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\isochromatic_load_path\research\references\`, and everything else to `D:\FH6\dashes\isochromatic_load_path\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Board r2 (P1) and R0 request
The dash's own chat (`Build IsochromaticLoadPath dash`, started by orch-psychedelic after TJX's 07:47 UTC "thats fine we might aswell spank alot out") drew board r2 against the six open items of r1's review (`D:\FH6\dashes\isochromatic_load_path\boards\R1_review_orch-reviewers\FINDINGS.md`):
- The car is one laser-cut polycarbonate plate (n 1.585, 6 mm, 2.2 mm polished bevel), a Blender 5.3 Cycles board proof on the local lane (`boards\src\r2\plate\`): nose, three-element front wing, tub with halo pylon, sidepods, wishbones, engine cover, rear wing. The plate is toned so its brightest glint is 0.19 relative luminance.
- The fringes are a computed field: I = sin²(πN) of Flamant line loads, N = d1·|cos φ| / r, isoclinic factor for both quarter-wave plates turned by ε = 45° × g_lat ÷ 1.2, fringes under 3 px faded, N capped at 8. The same code on a disc loaded across a diameter reproduces the benchmark.
- Wing numerals cap 21 px at #6F7D8C (4.98:1); 13 domed lens cells in the wing's flap carry build-up, shift and limiter; the cockpit rim round the gear is the steady shift cue; states 01 to 04 drawn.
- Reference photos R1, R2 and R3 fetched to `D:\FH6\dashes\isochromatic_load_path\references\photos\`.
Sheet `boards\r2_sheet.png` posted as P1; R0 request `D:\FH6\orchestrators\reviewers\requests\20261216-0914_IsochromaticLoadPath_board_r2_R0.md`. The Penpot import waits for a writer seat.

### 2026-12-22 · Board r2 on HOLD, board r3 filed for R0
Lead · Design held r2 at 07:40 UTC (`D:\FH6\dashes\isochromatic_load_path\boards\r2_review_orch-reviewers\FINDINGS.md`): the physics was right, but the body read as broken dashes, the tyres were too bright at idle, the flap cells were out, and the logo needed 16 px clear. r3 redraws the dash (`boards\r3\`, sources `boards\src\r3\`):
- One closed lit edge round the whole car, 2.51:1 or better at the glance over 2,627 points in six white-light frames. Inside it only the tub's hoop, two sidepod lines and the rear wing.
- The front wing alone is the tach. It fills from 0 to the puck and more fringes arrive as the revs climb. At the shift the whole wing and the hoop round the gear turn orange and hold. The puck is the limiter strobe (37 x 38 px).
- Tyres are finite-element rubber blocks pressed at the road and held at the blade, replacing r2's Flamant circles. They are drawn in white light and in one colour; Lead · Design chooses.
- Full and compact are one layout inside the 1200 x 540 box.
- One cold read ran on the first r3 (08:56 UTC). It named "an open-wheel racing car seen from above" unprompted; its findings led to the redraw that was filed.
R0 request: `D:\FH6\orchestrators\reviewers\requests\20261222-0947_IsochromaticLoadPath_board_r3_R0.md`. The r2 entry above calls the front wing "three-element"; it had two elements and endplates.

### 2026-12-22 · Board r3.1 filed for R0
Drawn after the r3 verdict (`boards\r3_review_orch-reviewers\FINDINGS.md`: the tyres are white light, five points to draw). `boards\r31\`, sources `boards\src\r31\`:
- The load path: the body outside the hoop is one clear sheet, plane stress, 27,871 elements of 2 px, held along the hoop. Four unit loads (front and rear, along and across) are solved once and blended with the grip forces, so a car at rest is black. The cuts through both blades carry the load and moment that statics asks for, within 1%.
- The puck is black with a thin rim until the limiter. The shift wing shows black fringes, and is the brightest rev picture (0.28 on average at the glance; limiter 0.18, build-up 0.20).
- The compact is its own drawing with its own stress solution: a wider body, 42 px MPH, 46 px numerals, a 580 x 42 px logo; RPM, the half ticks and the sidepod lines are gone.
- The edge is two thin lines with clear material between them, 2.51:1 or better at the glance at all 2,522 points in eight frames.
- Below the numbers asked for: the logo at the glance, 2.4:1 in full and 1.7:1 in the GT-R.

## 2026-12-22 11:17 UTC: board r3.1, R0 PASS (Lead · Design)

- All five points of the r3 verdict are yes, measured by Lead · Design on the frames. The logo stays as it is: a logo needs about 1.8:1 at the glance, 2.5:1 is for scale print.
- Yes to the pale blue wing on the 13 brands near the shift orange, with its test, and to the two thin edge lines.
- Light and print may be coded now; the sheet, its edge and what is seen through it wait for stage 4. Motion, flash rate and colour-vision views come with the build.

### 2026-12-22 20:12 UTC · Main merged, look test back in the card line
TJX in this chat: "merge main and queue the look test again".
- `origin/main` at `0da14945` is merged in (384 commits). Only `TASK.md` conflicted. The three pages are main's fact-checked copies of 2026-12-22 with this chat's results since r3 added: the R0 pass, draft PR 198, the look test.
- Corrected in them, because a newer ruling or `main` says otherwise: the wing's lines may reach 0.50 at idle and in cruise (note to RL18; r3.1 measures p95 0.25 and 0.29 over the lit pixels), a brand gives way below 60 degrees of hue instead of 25 (rule G), the shift's crests never mix in ink, the limiter's three signals and `img::cap_highlights` are on `main`, and the compact layout's code comes after the merge.
- Look test 1 (`D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet\`) waits for the card at normal priority, this time with no limit on the wait. The first try, in line from 10:56 to 14:56 UTC, gave up and never ran. Meshes, light settings and launch command were checked without the card; the script itself has not run in Blender yet.

### 2026-12-22 22:05 UTC · Look test 1 is a no, look test 2 in line
- It ran in 2.5 minutes at 21:44 UTC with merge priority (Lead · Efficiency, 20:41 UTC). All 18 pictures are clean.
- Measured at one exposure (p95 0.20 over the lit pixels, brightest 0.23): front 1.84 to 2.1:1, body 1.65 to 1.8:1, rear 1.67 to 2.0:1 at the glance, and 2.5:1 is needed. An edge gives 0.6 to 0.8 px of light at 0.20; the board draws 1.7 to 2.9.
- Beside the ring photo and TJX's film: not real. A real cut part shows its wall, wide on one side and gone on the other. This edge has the same two lines all round, like a stroke.
- So the sheet becomes a solid with a tilt. A small tracer (`strip.py`) compared 14 cuts on seven sides of a strip: 33 px thick, 12 degrees, 6 px at 45 above and 8 px at 35 below is the only one that keeps 2.5:1 on every side.

### 2026-12-22 23:50 UTC · Look test 2 is a no, look test 3 in design
- It ran in 2.2 minutes at 23:27 UTC, nine clean pictures. Under one exposure (gain 0.19, highlights rolled off, p95 0.20, brightest 0.32) the outline reads 2.27 to 2.41:1 at its weakest point under the three lights and 2.8:1 in the middle; 6 to 7% of it is under 2.5:1.
- Beside TJX's film: a grey tube. The 6 and 8 px cuts are flat, and a tent of even light fills each one with a single value (0.13 to 0.24 all across 11 px). The real ring has a thin bright line, a darker wall with cutter marks and a second line.
- The rule behind it: 2.5:1 at the glance needs about 1.1 px of light at every point of the edge, and the p95 cap of 0.20 allows no line brighter than that. A band of 5.6 px at the cap is always even. Light and shade along the edge cost contrast on the shaded sides.
- Edges were then tried in a preview that lays traced paths round the whole outline (`2026-12-22_look-sheet3`). A small foot under a leaning satin wall gives the second line.
- Sixteen edges compared; against Blender's look test 2 the preview reads 8 to 13% too bright. The one in look test 3 (28 px thick, wall leaning 14 degrees, rim 4 px, foot 3 px, tilt 6) reads 2.37:1 at its weakest and 2.6:1 in the middle under even light, 1.84:1 and 2.5:1 with light from behind left and shade in front (preview figures, not Blender's). In line since 2026-12-23 00:04 UTC, both lights as pictures of their own.

### 2026-12-23 02:26 UTC · Look test 3 is a no, the light is what counts
- It ran in 1.5 minutes at 02:12 UTC. The pictures `even`, `shade` and `shade_clear` have a lit background: the panorama wraps at its pole, and straight down it mixed in half of the row overhead. The lookup, worked out by hand, gives 3.196 where the picture has 3.195, and 0 with the row blackened. The lamp pictures are right.
- The edge band could still be judged with the leaked light cut out: rolled rim, satin wall and foot read as one grey band of 12 px. Dropped.
- Look test 2's own lamps, mixed again with next to no even light and with the board's live colours laid over it, look like polished plastic. Outline at the glance, weakest and middle: even light 2.35 and 2.72:1, lamps with even light at .10 1.71 and 2.07:1, at .05 1.36 and 1.64:1. The last one is my pick, and Lead · Design has the question.
- The plan for a modern look of all dashes (2026-12-22) names the same fault, "the same grey double line round every part", and asks for Plex letters and longer tyres: board r3.2, item 1b in `TASK.md`.
- Look test 4 is in line since 02:16 UTC: the slab with small polished edges, wavy walls, hairlines, a window of two panes, every lamp group apart.
