# AmgMbuxSuperscreen: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: merged at `421334e3` (PR #17, 2026-12-01); the Done rule holds. TJX has not accepted it: the "Design sign-off board" thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: [RESEARCH.md](RESEARCH.md) (v3 to v6 rounds, Shared AMG MBUX notes), [HANDOVER.md](HANDOVER.md) (closing review and six-lead panel), Penpot board v6 (five boards), runtime assets (SDXL sky, Blender tunnel and lens, eight CPU light plates, prebuild rain kit), the module (`mod.rs`, `geom.rs`, `hardware.rs`, `weather.rs`, `rain.rs`, `tests.rs`), four goldens on WSL lavapipe.
- Missing: the v6 Blender masters on Drive, a master-name column in `ASSETS.md`, a Drive `references\SOURCES.md`, board exports in `D:\FH6\dashes\amg_mbux_superscreen\boards\`.
- Thread "Build AmgMbuxSuperscreen dash" is archived (Finished); its branch `claude/project-thread-aig4a0` was deleted by GitHub. A rework runs on a new branch.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at a 4K crop of mid cruise; the design sign-off board's cold review replaces it where they differ). Each finding is an item below (items 1 to 3).
- The road in the window is a flat grey wedge; the logo sits on the road under "rpm".
- The gear sits alone at the bottom right, far from the driver's centre of view.
- The red crescents are strong; the two scales behind them are faint.
- GPU p50 0.404 ms, p99 0.434 ms (inside 0.5 ms).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Make the road a rendered, converging road
The audit, the cold reviewer and the panel (items 14, 15) all read the road as a flat grey trapezoid pasted under the walls, with black wedges beside it at the vanishing point (`vanish_02_3x.png`) and its asphalt visible only at 1:1. Draw it on a Penpot board first, then re-render the Blender road with real gain (`asphalt_gain` is 3.0) and edges that converge to the vanishing point.
- Done when: a 3x crop of the vanishing point shows no black wedge, and a full-frame `02_mid_cruise` crop shows asphalt texture without zoom (V17 yes for the road).
- Done: no

### 2. Move the road logo off the rpm figure
The audit found the car's logo painted on the road directly under "rpm". Place it on the board where it does not touch the rpm figure, and check a square emblem with `--car` of such a brand (AHP11 is NOT ASSESSED for it).
- Done when: the board and a render show the logo clear of the rpm figure and its unit, and a square-emblem render reads without zoom.
- Done: no

### 3. Settle the glance order: gear, speed, then the crescents
The crescents (rank 5) lead the cold reviewer's five-second read and outlast the speed in the squint view (V4, V10, panel item 5); the gear sits far out at the bottom right (audit). The crescents' brightness was TJX's round 7 and 8 choice ("Crescent depth pass"), so propose the change on a Penpot board and keep TJX's words in the handover.
- Done when: a new cold reviewer names the gear or speed first, and in `glance` squint views the crescents fade before the speed.
- Done: no

### 4. A shift cue a driver sees, and a limiter mark in the tunnel
The blind reader saw no shift light on 8 of 8 frames; the cue is a 94 x 5 px strip and a 3 px horizon line (V5, V8, panel items 6 and 7), and the rpm zone cannot be read without the digits. Design a cue at shift-symbol size (40 px) and a fixed limiter mark in the tunnel on a board first; only a thin strip may strobe (DESIGN_BAR §2).
- Done when: a blind read gives the rpm zone and the shift lights right on 8 of 8 frames, and `flash --frames 30-41` still shows only the strip strobing.
- Done: no

### 5. Give the Engine data dial and the G-Force lens a physical finish
The Engine data dial is a flat vector disc (an opaque #060608 to #16161C face with a hard rim) and the G-Force lens a grey pill drawn at 12% (V17, V18, panel items 14 and 19). Render an Engine data lens and the G-Force lens in Blender with the hero library.
- Done when: both read as rendered objects at full frame (V17 yes) and `stretch` shows no hard-edged disc.
- Done: no

### 6. One key light that moves with G
Nothing moves between `02` and `04`; the light-swing copies were dropped for cost, and the right crescent mirrors the left's light (OOP3, V18 L1, panel item 18).
- Done when: highlights move between `02_mid_cruise` and `04_drift_braking`, inside 0.5 ms GPU.
- Done: no

### 7. Make the rings over the sky read as walls, not an overlay
The cold reviewer and the panel (item 16) read the faint red rings over the clouds as an overlay, weaker than v4; the scale fills bloom into soft blobs (OOP8, item 17).
- Done when: the design director seat answers the rings read as part of the tube, and the scale fills carry no halo larger than the pointer.
- Done: no

### 8. Lift "mph" and the rpm "00" over 4.5:1
"mph" measures 2.2 to 2.3:1 and the dim "00" tail 1.7 to 1.9:1 in the blur gate (V6); the cold reviewer found the dim "00" can read as "52" or "86".
- Done when: `glance` measures both at 4.5:1 or more in all five states, with static parts still under the 0.2 cap.
- Done: no

### 9. Tests for gear 10, extreme cars and `update()`
No test or render covers gear 10 next to the `M`, no test runs a 20 000 rpm or EV car through the ring and scale maths, and no test calls `update()` (DGM11, DGM14, panel items 2, 26, 39).
- Done when: unit tests cover gear 10's clearance from the `M`, a 20 000 rpm and an EV car, and an `update()` path, and pass.
- Done: no

### 10. Fix the 2 px step at the tube's right rim and the code findings
The step in drift (`tunnel_04_rightrim_3x.png`, the sky window's radius against the tube clip's r + 2), the road logo's strip clips inside the leaned scope, the boost `Hysteresis` across a unit change, the named constant in `draw_gear_strip`, `RESEARCH.md`'s 72 rain slots against the code's 140 (HANDOVER "rust-review" items 5, 6, 8, 11).
- Done when: a 3x crop of the right rim in drift shows no step and each listed code finding is fixed or answered in the handover.
- Done: no

### 11. Masters, ledger and the recipe's stale parts
Put the v6 Blender masters (`assembly_0.png`, `lens_0.png` at master size) in `D:\FH6\dashes\amg_mbux_superscreen\masters\` and on Drive, add a master-name column to `assets/clusters/amg_mbux_superscreen/ASSETS.md`, record a 1:1 check of the raw SDXL tiles, replace or vet the 1024 px `metal_brushed.png`, and remove or use the stale `CRESCENT` constant and the unused `rain_streaks` (closing lines 32, 33; KPR7, KPR9; panel items 29 to 32).
- Done when: every runtime file has a master name in the ledger and its master on D:, and KPR7 and KPR9 answer yes.
- Done: no

### 12. Penpot catches up with the code
Rounds 6 to 11 changed sizes in code with no board pass (V16, closing line 30): the crescents taller and thinner, the rpm at cap 50, the selector column reduced to `M`, the "Boost" label and the scales' violet bands gone. Bring the board in line, then export every board to `D:\FH6\dashes\amg_mbux_superscreen\boards\`.
- Done when: `board_vs_render.png` shows every zone at the board's size and the exports are on D:.
- Done: no

### 13. Research gaps and references
Write a Drive or D: `references\SOURCES.md` with the W214 and GLC photos (AHP1), open a driving video for gap 1 (how the Sporty display moves), and measure the real scale arc (the scout gives about 100°) instead of code values (AHP3, panel item 24).
- Done when: the references folder holds `SOURCES.md` and the photos, and RESEARCH.md answers gap 1 or says what was looked at.
- Done: no

### 14. Real-game check C for the rain
The puddle flags are not in the golden packets and are unverified (HANDOVER "Real-game check C", nine steps: puddle rate, ford test, snow, byte offsets 132 to 147, slip sign, speed units, packets stop, look at 20, 60 and 120 mph).
- Done when: the nine steps are run on the PC with FH6 and the results are in the handover.
- Done: no

### 15. Rework by the design sign-off board, then a new panel
Run the rework on a `claude/rework-*` branch: a direction check with DC answers recorded (closing line 35 was no), the closing review, the six-lead panel and the merge by AGENTS.md rule 16.
- Done when: `REVIEW PANEL AmgMbuxSuperscreen` and `MERGED` are posted for the rework and the handover quotes TJX's verdict if TJX gives one.
- Done: no
