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

Design sign-off issue: [#99](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/99), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF AmgMbuxSuperscreen: no`, 33 confirmed findings on the build of `main` 5fbe5a14.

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

### 16. Fix the design sign-off board's findings (issue #99)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 33 findings. Each is a checklist item on [issue #99](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/99), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (design director, HMI/UX, cold reviewer) In the squint view of all four states the two red crescents are the strongest shapes.
- F2 (design director, HMI/UX, cold reviewer) The limiter cue is a 3 px horizon line (`LIMITER_HORIZON`, `mod.rs:128`) and a 5 px strip under the gear with a 16 px soft glow (`mod.rs:1246-1280`).
- F3 (HMI/UX, cold reviewer) Labels, units, scale numerals and the selector `M` miss the blur gate's 4.5:1.
- F4 (HMI/UX, cold reviewer) The rev-counter walls miss 3:1 below the shift zone: 1.6 to 1.7:1 at idle and 2.2 to 2.3:1 in cruise in the checker's runs (HMI/UX: 1.7 and 2.0:1 at idle, 2.6 and 2.7:1 in cruise).
- F5 (HMI/UX, cold reviewer) The rpm figure's trailing "00" is drawn at 1.6 to 1.7:1 in the checker's runs (HMI/UX: 2.1:1), so 5200 can read as "52" at a glance.
- F6 (HMI/UX, design director, cold reviewer) The rank-1 gear sits at x +604, bottom right (`geom.rs:190`), away from the centre group (`renders\02_mid_cruise_crop.png`).
- F7 (HMI/UX) The braking cue rests on hue alone. In the luminance panels the red road-edge lines look the same in cruise and under braking (`review\seat_ux\brake_cue_cvd.png`), and `BRAKE_EDGE` only sets a colour stop (`mod.rs:898`). No probe with a fixed mask was run.…
- F8 (research scout) The side scales span 66° (150° to 216°, `geom.rs:177-178`), against about 100° on the real display (`RESEARCH.md:38`) and 80° in the v3 build (`RESEARCH.md:58`).
- F9 (research scout) The real display's violet band behind the scales is missing: the render is black there (`renders\02_mid_cruise_crop.png`).
- F10 (research scout, design director) No reference set is stored. `mockups/references/AmgMbuxSuperscreen/` does not exist, and the Drive folder `amg_mbux_superscreen\` has no `references\` and no `SOURCES.md`. For that reason the design director's V15, AHP2 and AHP5 are NOT ASSESSED. The scout…
- F11 (research scout) The five-golden benchmark notes were written at the closing review.
- F12 (research scout) `RESEARCH.md:293` says AmgMbuxSupersport shares no part of this layout.
- F13 (design director) The car's logo painted on the road reads at 1:1 but is faint at glance size (`renders\02_mid_cruise_crop.png`).
- F14 (design director, cold reviewer) The tunnel's lit halftone walls stop dead at the horizon on a grey band.
- F15 (design director, technical artist, cold reviewer) The two widgets use two material languages.
- F16 (design director, technical artist) The G-Force glass is a sprite that only reflects.
- F17 (design director, technical artist) The light does not follow lateral G. The lens glint is in the same place at 0.18 g (state 02) and at -0.96 g (state 04) (`review\seat_checker\gforce_boost_02_04.png`). The recipe has two key-light azimuths and renders only `LIGHTS[0]` (`recipe:49`, `:702`,…
- F18 (technical artist) The tunnel ribs read as even grey hairlines with no catch-light, not as satin graphite (`review\seat_checker\tube_02_3x.png`).
- F19 (technical artist) The SDXL "brushed aluminium" (`assets/clusters/amg_mbux_superscreen/metal_brushed.png`) shows diagonal hair-like strokes with light bands about 200 px wide baked in, against a prompt for horizontal lines (`recipe:88`;…
- F20 (technical artist, cold reviewer) The "mph" legibility pool is a dark oval stain with a visible edge on the clouds (`review\seat_checker\tube_02_3x.png`).
- F21 (design director, HMI/UX, technical artist) Four areas over the 0.2 static cap are pixels of live digits that stay lit in every frame, at 0.927: the gear's stem (99 px, 7x30), an rpm digit (26 px) and two torque digits (7 and 6 px) (`review\static_cockpit.txt`, areas 1 to 4).
- F22 (design director, technical artist) The bloom halos round the side-scale fills step through 4 to 6 contour levels at 1 to 8 of 255 in the stretch view (`review\seat_director\stretch03_rightscale_2x.png`).
- F23 (technical artist) Asphalt grain survives as speckle at levels 1 to 8 of 255 at the bottom of the tube, in the stretch view (`review\seat_artist\stretch_tube_bottom_02.png`).
- F24 (HMI/UX) The steady shift-window strip follows the spring-led ring fill, not raw rpm, so it lights early.
- F25 (HMI/UX) The first strobe on phase lasts 2 frames (on f27 to f28, off f29 to f31, on f32 to f34), then 3 on / 3 off.
- F26 (HMI/UX) There is no gear-10 test or render. `tests.rs` has no `Forward(10)` case, while `mod.rs:1294` reserves the width for it. (Checker C15.)
- F27 (research scout) There is no test for extreme cars (a V12 at 20,000 rpm, an EV with idle 0, a rotary).
- F28 (research scout) `RESEARCH.md:163` gives water's index as n 1.333 with no source.
- F29 (technical artist) The recipe uses hand-written bpy strings (`recipe:106`, `:372`, run at `:710` and `:739`) and `comfy::patch` (`recipe:504`) instead of the hero library; there is no `hero::` call in it.
- F30 (technical artist) The recipe and the runtime are out of step.
- F31 (technical artist) The recipe writes no 4K master. It keeps its outputs in scratch only (`recipe:486`, `:513-515`), and `assets/clusters/amg_mbux_superscreen/ASSETS.md` has no master column (line 5). The Drive does hold the SDXL upscales (`sky_raw` 6144x2560, `metal_raw`…
- F32 (technical artist) `assembly_0.png` depends on files outside git.
- F33 (technical artist) The sky's wrap seam cross-fades two unrelated cloud areas over the first eighth of the width (`recipe:785-801`).

- Done when: every item is ticked on issue #99, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF AmgMbuxSuperscreen: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
