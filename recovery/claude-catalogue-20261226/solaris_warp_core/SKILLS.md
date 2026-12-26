# SolarisWarpCore: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| First render | `fh6-visual-review`, `optical-oled-physics-audit` | Evidence for board r6, not a gate: streaks, static p95 and the plasma at idle, beside board r5 at 1:1 |
| Board r6 | `penpot` MCP on one writer, `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate` | Every open change on one board (TASK item 2), the 1200 x 540 layout and the housing section of RESEARCH.md; motion notes as `instrument-motion` line IM1 asks |
| Coils and plasma light | `film-grade-hardware`, `blender-hero-assets` | The table below, all sprites in one job. References 02 and 15 for the form, 11 for brushed metal, then the black titanium still |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs`, `model.rs` on the branch |
| Direction check | `fh6-visual-review`, `optical-oled-physics-audit` | One render of the whole dash beside board r6; plasma brightness, coil rims, arc states |
| Verify | `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter over 21 frames or more; an idle car draws an unchanging picture |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Orchestrator · Sci-Fi runs the panel |

## Blender plan

Recipe `tools/asset-forge/src/recipes/solaris_warp_core.rs` on the branch: Cycles at 192 samples, 4x masters, three light keys, knee 0.12 to ceiling 0.32. The rows run from the back of a column to its front. The rows marked "proposal" need Lead · Design's yes on board r6 first.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Tie rods, two or three a column, behind the hoops | titanium rod, 3 px, dark | one fine glint each, on the lit side | none | ruled on 2026-12-22 (item 2 of TASK.md): goes on board r6, then render | they carry the coils, never cross in front of the plasma and draw no outline round it |
| Hoops, back and front halves | brushed titanium bar, 8 px thick on a 54 px centre line, tilted 10 degrees | today a soft grey ridge along the crown, black below; needs a thin bright top edge and one soft pool, as on the black titanium still | none | v2 passed for metal and light, but it is closed (11 px bar, 6 degrees): render again | opening 10 to 11 px, 116 px wide; the ridge breaks up along the grain and goes to black at the horizon |
| End windings, back and front halves | twelve titanium turns, four high and three deep: centre lines 47, 54 and 61 px, pitch 7 px, bar 6 px | a dark gap of 1 px between the turns, each turn shades the next | none | v2 is three turns in one closed sprite: goes on board r6, then render | the turns can be counted at 3x; 128 px wide; the plasma rises out of the bore |
| End cheeks, above and below each winding | titanium plate, 3 px thick, turned, not brushed | polished outer edge, bright on the lit side, dark on the other | none | proposal, after the end coil in reference 15 | cheek and turns differ in roughness, not only in shape |
| Whole column | all ten coils in one scene at true spacing, 42.2 px | neighbours shade and mirror each other; surround lights on all four sides | none | proposal: today one hoop sprite is repeated eight times | no two hoops carry the same highlight |
| Coils lit by the plasma | the same meshes, lit only by a white rod on the axis | light on the inner faces, falling off with distance, black outside | none | not built; a closed hoop has no inner face to light, so the opening comes first | the inner faces glow beside live plasma and stay dark above its top |
| Back half's cut ends | capped | no bright round bead beside the plasma | none | v2 caps them; two small beads still show | hidden behind the front half |
| Plasma streaks | luma tile, never a picture of plasma | none: it only modulates the live light | `plasma_striation_luma.png`, seed 46024, 4096 px master | built, passed; drawn four times too wide | four or more lengthwise streaks across 40 px on a 3x crop, no cobweb, no hair; blur the hairlines 1 to 2 px if they read as cloth (Asset check, 2026-12-22) |
| Keystone body | titanium wedge, 30 px wide, turned face | polished upper lip, dark face | none | proposal: today a flat kit shape with a drawn outline | a part of the arc; the strobe's box stays at most 42 px |
| Binnacle housing | set on board r6 | no light or shadow on live data | none | not designed | the section "Housing in the wheel delete" of RESEARCH.md |

How to build the column:

- Keep `ring_arc` with `Part::mesh`: `TILT_DEG` 10, `RING_R` 54, `TUBE_R` 4, and a radius argument for the winding's three layers. `Part::rotated` turns in the picture's plane, so it cannot tilt a coil.
- Lights: four `Light::soft` at azimuth -90, 0, 90 and 180, 30 degrees up (film-grade-hardware, step 3), over the recipe's `studio`. Finishes: `mat::brushed(metal::TITANIUM)` for bars and turns, `mat::spun` for the cheeks, `mat::polished` for their edge.
- Cut each column picture into ten strips, one a coil. A hoop is 27 px high and a winding with cheeks 54, so at 42.2 px spacing no strip cuts a neighbour. Each coil keeps its own start-up, flash and plasma light.
- Recipe tests: the opening projects to 2 x 54 x sin 10° - 8 = 10.8 px, the widths to 116 and 128 px.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Plasma height | rpm, `idle_rpm`, `shift_rpm` | (rpm - idle) / (shift - idle); the token ribbon spring; 30 px floor of 380 px | sheath, body and core layers; full width, the top fifth fades | in code with a pointed top: change |
| Plasma width | boost | 40 px x (1 + 0.48968 b)^(-3/2), b = boost over 20 psi (RESEARCH.md 4.2); the token default spring | the same layers; the core brightens 0.45 to 0.70 | in code |
| Plasma lean | lateral G | 18 px at 1.5 g x sin(π z / 380), z up from the lower winding: both windings hold the column on the axis (our reading of RESEARCH.md 11.2); the token default spring | the filament bows inside the coils | in code as a straight lean: change |
| Streaks | distance travelled, boost | wanted w = 64 px a metre x (1 + 1.5 b); drawn step = L (1 - e^(-w/L)), L = 1,200 px/s x dt: 10 px a 60 Hz frame at 30 mph, 17.5 at 88 mph, never 20 (half the 43 px over which the tile resembles itself); still at rest | tile 256 x 1024 px, offset, one slice a column | in code at 1024 px and without the limit: change |
| Coil light | plasma height | opacity (a/√(54² + a²) + c/√(54² + c²)) / 2; a and c are the px of plasma above and below the hoop's plane, negative when it ends before the plane (inverse-square law) | plasma-lit sprite, `BlendMode::Add`, tinted with the palette's primary | not built |
| Arc segments | revs near the shift | outside inward, released 120 rpm lower (the shared token; the 100 in the file's own comment is out of date) | 12 segments, 10 px band | in code |
| Keystone | `on_limiter` only | 10 Hz, 3 frames on and 3 off; 2 Hz with reduced flash | kit shape, small glow | in code |
| Upshift | gear change | the coil rims flash down the ten coils in 50 ms at 60%; off with reduced flash | rim light on the new ellipse, 54 x 9.4 px, its back half behind the plasma | in code as a whole ring over the plasma: change |
| Coil highlights | lateral G | the shared virtual light | three keys crossfaded | in code |
| Tyre cells | tyre temperature | four steps with 2 degrees of hysteresis, crossfade from the token; snaps on a fresh dash | bars, lit level at most 0.20 | snap not committed yet; lit bars at full level: change |
| Pinch, power, torque | boost, power, torque | power smoothed 0.10 s, steps of 5 | tabular digits | in code |
| Start-up | a race start, once; a dash that has shown one race frame has none left (IM10) | five steps of 0.10 s, coils before plasma; gear and speed live from the first frame | levels | in code on every rise of the race flag. The OSD's preview sends flag 0, so closing the OSD replays it and hides the plasma for 0.5 s: change |

## Reuse

- `common::HeroGear` (call it without the limiter pulse), `TabularSpeed`, `VirtualLight`, `LogoZone`.
- `model.rs` on the branch holds the pinch, height and distance maths with tests; do not write them again.
- The kit's `Hysteresis` and springs, and `BlendMode::Add` for the coils' plasma-light pass.
- `Boot` in `retro_cyber/mod.rs`, with its test `boot_runs_only_on_the_first_observed_race_start`: the pattern for a start-up that runs once. It still plays when the OSD first closes in mid-race, so here a race frame on the very first update must spend it too.
- Bugatti's film stills and method for titanium: `D:\FH6\shared\references\film-bar_2026-12-21\`.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters solaris_warp_core
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters solaris_warp_core build --set solaris_warp_core
cargo run --release -p preview-export -- --cluster SolarisWarpCore --out D:\FH6\dashes\solaris_warp_core\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\SolarisWarpCore\held_sequence --frames 45-71
```

## Gaps

- LIBRARY GAP: no part that lights or shades without being seen. `hero/bpy.rs` hides its lights from the camera, but a `Part` has no such switch. The rod on the axis and the hidden half of a column both need it: add it in `tools/asset-forge/src/hero/` and name it in `HANDOVER.md`.
- LIBRARY GAP: no light setup for four sides of a part, and one emission pass for all lamps.
- HOST GAP, found by reading, not by a run (2026-12-22): a dash does not see a normal race start. The app sends a hidden dash no update and builds it on its first visible frame, when the race flag is already up (`render_loop.rs`, `visibility.rs`). A start-up can play there only once `FrameInput` carries a race-start signal. Report it to Orchestrator · Sci-Fi and name it in `HANDOVER.md`.
- The titanium's tone is not proven: Asset check compared the coils with reference 11, which is steel (2026-12-22).
- No photo shows the trap's own plasma. Its [2026 status paper](https://www.cambridge.org/core/product/63C29E5DA8003663254BFAF1D70F21ED/core-reader) has drawings and plots only (read 2026-12-22), and on [GAMMA 10](https://www.jstage.jst.go.jp/article/pfr/1/0/1_0_035/_article), another mirror machine, the light was too faint to film without a puff of gas.
- The tyre temperature is read as Fahrenheit. That is an assumption until a real packet is checked.
