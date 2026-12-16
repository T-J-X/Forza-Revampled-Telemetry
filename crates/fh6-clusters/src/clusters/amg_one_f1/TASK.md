# AmgOneF1: task

Rule: from 2026-12-01 the dash's own thread (`Build AmgOneF1 dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-09

- STOP from the Project Lead on 2026-12-09, relaying TJX: "i just wanted a simple comfy ui test and blender test. then penpot setup nice for now then everything stop." Stopped here at `84d13d05`: the v7 plan (with TJX's rev-rail pick "A: road is tach" and Orchestrator · Hypercar's order) is written and pushed, and nothing of v7 is started: no board, render, build or panel. The thread holds no lock and has no timer. On RESUME, start with step D.1 of the v7 plan, after the v7 wheel-bar plates (PR #120) pass Tools · Asset check R1.
- TJX held the merge on 2026-12-08: "New hardware images we want best of the best" (relayed by the coordinator; with TJX's rule of that day, a dash with reported hardware or recreation gaps does not merge).
- Branch `claude/dash-amg_one_f1` (pull request #56, a draft) holds the v6 build at `77177f1e`, pushed: new wheel-bar plates and alcantara master, lens caps of 40 px, the row steady at the shift point and strobing at the limiter, ignition sweep, downshift entry, glass-edge catch, labels at cap 18.
- v6 render on the RTX card: GPU 0.249 to 0.276 ms per state, sequence p99 0.278 ms; flash audit yes (40 px); static parts at or under 0.20; goldens written on lavapipe in WSL, checked twice, a second write byte-identical. Live bench: CPU per frame 0.702 ms p50 (scaffold 0.677); p99 1.141 ms (scaffold 1.263) on a PC busy with other builds.
- The second six-lead review panel ran on the v6 build on 2026-12-09 (`ec821a36`): 52 findings, 49 confirmed or confirmed in part, hardware and recreation gaps among them (`HANDOVER.md`, "Second panel"). Not merged: TJX's hold of 2026-12-08 applies. Next: round v7, queued by the project manager on 2026-12-09 ("queue it; don't start v7 now"); the plan is the next section. The thread starts nothing until the project manager says the plates are ready.

## v7 plan (queued 2026-12-09; nothing of it is started)

The project manager's instruction: the plate recipes go to the Hypercar orchestrator and run on the PC's card before this thread resumes; the thread then goes straight to the boards, the code and the re-render. Numbers in brackets are the second panel's findings (`HANDOVER.md`, "Second panel"); seat answers with the evidence images are in `D:\FH6\dashes\amg_one_f1\review\panel_v6\`. Recipe: `tools/asset-forge/src/recipes/amg_one_f1.rs` (line numbers at `4c047e81`). Module: `crates/fh6-clusters/src/clusters/amg_one_f1/mod.rs`.

### TJX on the rev rail (2026-12-09), first in this plan
TJX, on the v6 render: "the rev limiter looks so out of place. it should be built into the aesthetic instead of just dots." TJX then boxed the part meant: the top rev rail with its tick dots and the READY, 1 to 8 scale (not the LED row in the bar). The rail is a flat ruler across the top of the screen, while everything else follows the road's perspective (the red edges, the blue horizon, the grid). Three directions were sketched for TJX the same day:
- A, the road is the tach (the thread's recommendation): the thick red edges fill from the near corners toward the horizon as revs rise and meet at the vanishing point at the limiter; the top rail goes.
- B, a sky arc: the rail bends into a thick ribbon over the gear, parallel to the horizon, with the 1 to 8 scale set along it.
- C, the horizon is the rev bar: the blue horizon fills outward from the centre and turns red at both ends at the limiter.
TJX's pick, the same day: "A: road is tach". So v7 builds A: board first (all four states, with the fill's colour stages along the edges and the meeting point at the limiter), then the code; it replaces B2 (rev fill under the red block) and touches B3 (red at idle); the rev graphic keeps 3:1 at the blur gate, the limiter flash stays inside the flash audit, and RESEARCH.md logs the departure from the real screen's rail with TJX's words. The LED row stays as it is in this plan unless TJX says otherwise.

### A. Plates (wheel bar, three key azimuths; local card through `gpu-lock`, never the cloud lane)
Build: `asset-forge --masters amg_one_f1 build --set amg_one_f1`, then `git checkout -- assets/ASSETS.md assets/assets.json assets/contact-sheet.html assets/forge.lock.json`. The plate covers x −660..660, y 126..240 round the cockpit anchor at 1 px per px; every covered pixel stays at or under 0.20 (the soft knee) and the bar's p95 near 0.15.
1. **Lens: a face darker than its lip, with a key-side highlight** (1, 8). Today `LENS_COLOR` 1.5 and `LENS_ROUGH` 0.3 (lines 118 to 119) give an even grey disc (`#505053`, 0.073 to 0.094). Lower the face's colour to about 0.6 to 0.8 so it sits near the carbon's level under the lip, and its roughness to about 0.1 so the key lays one small glint on the crown, on the upper left (−135°). The hero `led_cap` shader draws an unlit cap at 0.035 + 0.16 × its colour, so 1.5 gives 0.275 before the knee. Real: `D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v6_hardware\lens_real_dome_cap.png` (the face is darker than its ring).
2. **Grips: a value step against the carbon, a rolled inner end, a contact shadow, a nap that shows at 1:1** (2). Today the grips are `#282829` (median 0.021) beside carbon `#303032`, their inner end is a flat vertical cut, and the bar under them shows no darkening (0.310 against 0.314). Roll the end over the bar; add a low grazing light for the nap; raise the key or multiply an AO pass (`Passes.ao` is false, lines 403 to 410) so the 18 px step casts a soft shadow on the bar; repeat the alcantara tile every 1400 to 2000 px (`ALCANTARA_TILE` is 350, line 105: 11.7 texels per pixel average the nap away).
3. **Carbon: a sharp clear coat over a darker, lower-contrast weave** (3). Today `CARBON_ROUGH` 0.34 (line 115) and `CARBON_COLOR` 0.12 (line 114) give bright tows at 0.14 against 0.0075, a staircase with a flat grey top strip. Coat roughness about 0.05 to 0.1 so the roll light mirrors as one sharp band; fibre colour toward 0.06 with colour and roughness variation per tow. Check the tow's diagonal at 6× against press photo 22C0211_054.
4. **No stray line in the lower bevel** (4). Today a 1 px bluish line sits at plate x 568 to 602, y 110 (4K 1828 to 1862, 2071; 0.030 against 0.005 beside it). Find its source (the lower bevel catching the HDRI or the roll light) and remove it.
5. **One key for every highlight** (8). Today the highlights that show come from the top and roll lights at −90° (lines 366 to 385), the key's power is 0.04 (line 365), and the lips catch evenly all round. The glint, the coat band and the grips' rim must agree with the kit's rest key at −135° and swing with the three azimuths.
6. **Yoke: upswept grips, or a logged reason** (9). The real top bar sweeps up at both ends into upright grips beside the screen (`mockups/AmgOneF1/refs/ref_01_official_press_photo_22c0211.jpg`). The envelope is free beside the screen (x 470 to 720, y −320 to 240). This changes the plate's frame and the layout: board first, and the cockpit fit (the scrim dome, the game's own HUD) checked on the composite.
7. **Master and ledger** (5, 6, 7). Write the alcantara master as a 16-bit PNG (`save_png(&tile, &out, true, true)`, line 310); probe the refiner before the graph's fingerprint (lines 266 to 274) and write "refiner: yes" or "no" into the `ASSETS.md` row; list or leave the unlisted files in `masters\` (nothing is removed without TJX's yes).
8. **Vet, KPR8** (4). Vet each plate whole, in 1:1 tiles and 6× strips along all four edges, not in three crops; post real, board and render sheets for the lens, the grip end and the weave.

### B. Code (after the plates; one build, one render, one set of goldens, one bench)
1. **Lit colour** (10, 11): lift a stage's luminance inside its hue instead of mixing toward white in `led_ink` (lines 498 to 512), so the shift blue keeps its chroma (the board's `#3D7DFF`; the render's is `#A8B7FD`); draw the shift stage brighter than the build stages (about 0.55 against 0.42, `LED_MIN_LUMA`, line 305). Re-check the flash audit and the lit row's 3:1.
2. **Rev fill under the red block** (21): draw the fill after the block, or brighten the block where the fill has reached it (lines 1246 to 1254), so the fill's head shows up to the limiter. The rev fill was 2.8:1 at the limiter against 3:1.
3. **Red at idle** (17): keep TJX's "Smooth thick red edges"; lower `ROAD_LEVEL` (line 351) at standstill and raise it with speed, and draw the red block at a lower level below the shift point and at its full level from it. A ruling from TJX is still the last word on the edges.
4. **Logo zone** (15, 30): cap `LOGO_SHARE` (line 373) so the zone is at most 0.19; a zone about 48 px tall for a square emblem, or the emblem at the plate's full height without its wordmark. Board first.
5. **Glass edge** (13): raise `GLASS_RIM` (line 281) toward 0.19 facing the light with a floor of about 0.03 on the far side, or a rendered lip for the screen from the plate round; it must read at 1:1.
6. **Navy cast** (12): a dither or a smoother falloff on the radial cast (lines 1152 to 1157); look at it stretched to 24/255.
7. **Small type** (22): `UNIT_CAP`, `STACK_UNIT_CAP`, `RING_UNIT_CAP`, `BAR_SCALE_CAP` and `PEDAL_LABEL_CAP` (lines 141, 151, 168, 247, 254) to 18, where the layout holds; a dark core or a larger inner radius so the power figure reads 4.5:1 over the lit ring (3.4 to 4.2:1 today).
8. **Rungs over the red edges** (25): stop the rungs short of the edges, so no scrolling line crosses a red part (70 px counted as a red flash today).
9. **The light of the real screen** (28, 29): the real ground is a bright blue-white field with fine rays above the rail and a metal frame. This is the largest gap behind "reads as the 2022 screen". A board first, drawn from the newest-screen sources of RESEARCH.md; it touches TJX's "Navy screen glow", so TJX's words decide.
10. **Tests** (49, 50, 26): read the tokens' off-hysteresis instead of the copied 120; replace tests that restate constants; a test for the OSD close (a `race_on` change snaps the springs).
11. **Hood** (24): keep this cockpit-only dash out of the hood style list (a shared change, to ask the coordinator for), or give it a hood layout.

### C. Boards first (Penpot page `07 · AmgOneF1`)
New v7 boards for all four states (v6 has 02 and 03 only: 48), with the new lens, grip end, weave, yoke, logo zone, glass edge, red levels and the screen's light, in the same states as the review renders (the v6 sheet paired a board with four green LEDs and a render with none: 29). Export each to `D:\FH6\dashes\amg_one_f1\boards\`.

### D. Order when the thread resumes
1. `git fetch origin main` and merge `origin/main` into the branch (it was 44 commits behind on 2026-12-09: 45).
2. Boards (C), then the code (B) against the new plates (A).
3. Build lane: fmt, `cargo check`, the dash's tests, clippy, `dash_gates`. Local GPU lane: `preview-export --cluster AmgOneF1`, then the measurements; regenerate the glance and squint images (the files of 2026-12-01 in `mockups/AmgOneF1/review/` are stale: 47).
4. A short extra sequence, or the shared request, for an engine start and a downshift, so the ignition sweep and the downshift entry can be seen (27).
5. Goldens on lavapipe in WSL (write, check twice, identical), live benches on a quiet PC (the p99 was over 1 ms for the dash and the scaffold alike: 51), handover.
6. The third review panel is run by Orchestrator · Hypercar, not by this thread (BRIEFING Update 15, 2026-12-09): the order is the v7 wheel-bar plates (branch `claude/orch-hypercar-amg-v7`, PR #120), then Tools · Asset check R1, then this thread builds on them, then the orchestrator gates R2 to R12, runs the panel and sends the `## Review panel` section for HANDOVER.md; then rule 16.

### E. Needs a ruling, not a fix
Static labels under 4.5:1 below the 0.20 cap (22); the colour budget and the opaque navy screen (18); no GPU time for a dimmed frame (19); `lit_rim` in `docs/specs/optics.md` (20); sibling comparisons, `AmgMbuxClassic` included (36); the sweep's trigger and the 0.99 limiter share against the real game (41).

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, "AmgOneF1 (crop of 2026-12-01)": the grey slabs and the strip of grey studs under the screen read as placeholder hardware; the teal floor glow is a flat gradient; TJX's earlier verdict was that the first build was "nothing like the real life version". Both visual findings are items 2 and 3 below.

Design sign-off issue: 108 (2026-12-01): `DESIGN SIGN-OFF AmgOneF1: no`. The board re-checks once on the final render.

## What is left, in order

### 1. Push the local work
- Done when: `git rev-list --count origin/claude/dash-amg_one_f1..HEAD` prints 0 and `git status` is clean for the dash's files.
- Done: yes

### 2. Wheel bar reads as real hardware
The plates were rebuilt as v6 on 2026-12-09: a plain bar whose ends run under the grips, a twill that steps along diagonals, 40 px lens caps with a frosted lip round a smoked face, a new alcantara master copied from the material with no seam repaint.
- Done when: a 1:1 crop and a 3× macro of the bar show weave, cup depth and suede relief, and a fresh cold read no longer calls them flat or placeholder.
- Done: no. The second panel (2026-12-09) confirmed: unlit lenses are even grey discs with no key highlight; the grips are value-matched to the carbon with a flat cut end and no contact shadow; the carbon has no sharp clear coat and reads as a staircase; a stray 1 px line sits in the bar's lower bevel; the real yoke's upswept grips are not built. These are the next hardware round.

### 3. Floor glow and screen edge
The floor has a fan and rungs over the teal pool, and everything on the screen is clipped to the screen.
- Done when: `visual-review stretch` shows no screen light outside the screen panel, and a 1:1 crop shows the floor's grid.
- Done: yes

### 4. Cold-reviewer findings of the closing review
- Done when: every finding has a line in the handover with what was done, and the four audit skills' findings from the same run are recorded there too.
- Done: yes ("Review findings" in `HANDOVER.md`)

### 5. Re-render, re-measure, re-golden
- Done when: GPU p99 under 0.5 ms in all four states and the parked/dimmed bench, only the LED row flashes, static parts at or under 0.20, and the goldens pass twice.
- Done: yes for the v6 build (rendered and measured on 2026-12-09; the goldens written again on lavapipe in WSL, checked twice, a second write byte-identical). The parked bench has CPU figures only: no tool times the GPU on a dimmed frame. The benches' CPU p99 was over 1 ms for the dash and the scaffold alike on a busy PC.

### 6. Closing checklist in the handover
- Done when: `HANDOVER.md` has the closing checklist with every line answered yes, no or NOT ASSESSED with evidence.
- Done: yes

### 7. Six-lead review panel
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with the handover naming all six reviewers and the checker.
- Done: yes, twice: at `f76c07cf` (2026-12-08) and on the v6 build at `ec821a36` (2026-12-09); both are in `HANDOVER.md`. The second did not pass the build for a merge.

### 8. Merge by rule 16
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 9. Board exports to the FH6 drive
- Done when: the folder holds a PNG per board named in the branch's `README.md`.
- Done: yes for v1 to v5 and the two v6 boards (`D:\FH6\dashes\amg_one_f1\boards\`); the v6 exports predate the lenses' lip stroke and the rim-catch note on the boards; the four first-pass state boards were not exported.

## Open after the merge (for whoever picks the dash up next)

The numbers in brackets are the review panel's findings in `HANDOVER.md`.

1. **Hardware round v7 for the wheel bar** (second panel, 1 to 4, 8, 9): lenses with a face darker than its ring and a key-side highlight; grips lighter than the carbon, with a rounded end, a contact shadow and a nap that shows at 1:1; a sharp clear coat over a darker, lower-contrast weave; no stray line in the bevel; one key for every highlight; the yoke's upswept grips, or a logged reason. A 16-bit alcantara master and the refiner in the cache key (5, 6).
2. **Static labels at the glance gate** (28, 29). Labels, units and the selector row are 1.9 to 2.4:1 at the blur gate at cap 18, because static parts stay under 0.20 luminance. A ruling is needed: raise the cap for small text, or accept it.
3. **Colour budget** (31). The navy cast and the teal floor (TJX: "Navy screen glow") keep the base hue under 80% of lit pixels and red over 5%. A ruling is needed.
4. **The shift row at the shift point** (2). Fixed in this dash on 2026-12-09: steady at the shift point, a strobe at the limiter (tokens `revStages`). `common/tach.rs` still strobes from the shift point: a shared ruling. The real row lit is not seen in any source (searched: AMG 6:29 onboard, carwow, press text).
5. **LED lens size** (30). Fixed on 2026-12-09: 40 px at pitch 54.
6. **Logo zone** (36). 140 × 24, small for a square emblem. A larger zone needs a board first.
7. **Hood path** (37). The OSD's theme step can put this cockpit-only dash on the hood; that path has no render and no review.
8. **The real screen's light** (26, 40). The newest cars' screen has a brighter blue-white ground and fine rays above the rail; both are logged as not built.
9. **Sibling comparisons** (46). The comparisons with two AMG siblings are missing from RESEARCH.md; the road edges' bend with lateral G overlaps the Superscreen's G-tilt.
10. **Board v5** follows the code for the rungs' width and the pedal fill's height (only the ring's end numerals were moved on the board first).
11. **Design sign-off re-check.** The board checks issue 108 once more on the final render.
12. **Real game.** The LED colours, the thresholds and the red-edge behaviour are this thread's reading; nothing was checked against the real game. The OSD-close case of DGM14 is not assessed.
13. **Second panel's screen findings** (10 to 13, 15, 17, 21, 22, 28 to 30): the lit blue's chroma and a brightness step at the shift point; the navy cast's banding; an edge cue that reads at 1:1; the logo zone's level (0.211) and size; the red block over the rev fill's head and the red edges' level at idle; unit caps under 17.7 px; the screen's light against the real one. Each needs a board first.

## PAUSED by TJX (2026-12-09, about 12:10 UTC)

TJX on the first v7 render (the red road edges climbing into an arch over the gear): "wtf is this", then "give up on this for now move onto next". The dash is paused; nothing more is built until TJX reopens it.

Where it stopped:
- `37a6997c` (pushed) holds v7: the road-is-tach code, its tests (38 pass in `cargo test -p fh6-clusters --lib amg_one_f1`) and the RESEARCH.md entry. Not run on it: clippy, fmt, dash_gates, the workspace gate, goldens.
- Render: `D:\FH6\dashes\amg_one_f1\renders\2026-12-09_v7\` (four states, measurement log). The tach fill fails the 3:1 glance gate (1.8 to 2.7:1); the lens row at rest is 1.6:1.
- TJX rejected the v7 look itself, so on a restart, talk to TJX before tuning anything, starting from TJX's reaction to this render. v6 (`e30e2cb8` and before) is the last build TJX did not reject outright.
- No locks held, no timers, PR #120's plates are merged into this branch.

TJX on why v7 failed (2026-12-10, in this chat): "it kind of looks ridiculous and nothing like any of the other dashes. It almost looks a little bit retro, but isn't. It's lacking a lot of depth and textures that the others have, but also creativity. It's rather basic and kind of not really what we want going on."
A restart is a new design, not a tune of v7 or v6: depth and real textures to the level of the other dashes, and a creative idea of its own. Penpot board first, shown to TJX before any code.
