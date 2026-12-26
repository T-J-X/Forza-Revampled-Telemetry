# EvaBioSync: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r4 | `fh6-hmi-design-rules`, `driver-glance-and-motion-audit`, `penpot` MCP on one writer | Lamps gone; rest, build-up, shift, limiter on and limiter off as separate pictures. Check with `visual-review` `glance`, `cvd` and `diff` before you ask |
| Culture texture | `comfyui-hero-textures` | Many small flat cells, no pebbles; one 4096 px plate per lock run |
| Foil, gel, capsule | `film-grade-hardware`, `blender-hero-assets` | The table below, six cells first. Reference 19 is the target, the aluminium still is the bar |
| Code | `rust-best-practices`, `instrument-motion` | Model and trace first, with the test values in RESEARCH.md sections 4 and 11.1, except those for SYNC |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` | Held limiter, a slide, a weave in grip, a car at rest |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Orchestrator · Sci-Fi runs the panel |

## Blender plan

Recipe `tools/asset-forge/src/recipes/eva_bio_sync.rs` on the branch: Cycles at 192 samples, 4x masters, three light keys. Render 1 (2026-12-16) failed the chat's own check. The settings for render 2 in `603302e8` only dim the same cell; write the new cell first.

**One patch per wing, not one cell repeated.** Build the 42 cells of a wing from `cells.csv` as one `Part::mesh` in one `Scene`, with `Frame::rect` round the wing. Render both wings: a mirrored plate has its light on the wrong side. **One light plate per wing:** the same scene with `rig.power(0.0)` and every gel glowing. Foil lets no light through, so each cell's light stays in its own well, and the kit can show the cells one by one from that one picture.

Rows run from the bottom layer to the top.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Backing sheet, z 0 | `mat::matte([0.012, 0.012, 0.013])` | the key does not reach it under walls of 38 px; leave `sky` and `sky2` of `Rig::hero` out, they shine straight down the wells | none | in the recipe as `cavity` | an empty cell ends in black |
| Single foil walls | stainless foil: `mat::polished(metal::STEEL)`, roughness 0.30 to 0.40 (proposal), exposure lowered; not the grey 0.42 of the recipe, and not `machined_alu`, whose bead grain foil does not have | z 0 to 38 px. Top edge on the lattice, foot 4 px (root) to 13 px (tip) nearer the gear. The key comes from the upper left and misses the left wing's walls: add the four soft lights of `film-grade-hardware` step 3 | none | to write, in place of `cell_walls` | you can see down into the cell; three wall tones, 3:1 or more |
| Double foil walls | the same foil, two layers: 2 px against 1 px | the top and bottom flats in both wings | none: the dots on reference 19 are spot welds, two on each double wall, and ours stand almost edge-on (under 5 px show) | doubled in the recipe (`NODE_DOUBLE`) | twice as thick as the other four |
| Cut edge of the foil | the same steel at roughness 0.15 (proposal) | a thin bright line that breaks up, brighter where it faces the light; mesh step 0.35 px | none | render 1 failed: 0.29 against the 0.20 cap on all six sides, saw-tooth outer edge | beside reference 19 and `02-natural-aluminium` at the same size |
| Gel, lit | a domed translucent drop with a small nucleus, 44 px across its corners, crown 6 px and rim 10 px under the cut edge (proposal) | brightest at the nucleus, soft falloff, one small glint; a dark line between gel and foil | `cell_nucleus_grain` (4096 px, seed 640001, on main) and the culture plate, multiplied into the light plate in the recipe after it has passed Asset check | render 1 failed: flat white hexagon, clipped | a full well beside an empty one reads without colour |
| Gel light on the foil | the light plate: the cell's own six walls | brightest next to the gel, fading toward the cut edge | none | not built | black in every cell whose gel is off |
| Capsule body and lip | dark anodised body, polished lip, dark ledge below it, black inner wall | the lip reads all round, not on two sides; its brightest part at least 7 times its darkest | none | render 1 failed: lip clipped on two sides | four tones from lip to face at 3x |
| Capsule face | dark, crowned 2 to 4 px toward the middle (proposal) | one soft pool that fades out; a flat face mirrors the edge of a light as one hard line | none | render 1 failed: flat grey with one hard diagonal | the gear stays at 7:1 or better on it |
| Limiter pieces, one a wing | a 36 px core of the gel in the innermost cell, white-hot, cut from the light plate | dark foil in every other state, also at the shift point | none | settled on 2026-12-22 ([AGENTS.md](AGENTS.md)); comes with the gel | a mirrored pair, each at most 42 px with its glow, 4.5:1 or more |
| Round lamps | none | none | none | drop with board r4: delete `lamp()` | not in the runtime folder |
| Culture plate | out-of-focus cell culture, luma only | none | seeds 640101 and 640102, new prompt; about 50 cells across the plate, used at a seventh of its size so that one is about 12 px (proposal) | render 1 failed: one plate reads as pebbles, one has cells 800 px wide and a seam score of 13.4 | no seam when tiled; seen only in the lit gel, never behind the scope, which is plain black |

## Motion plan

No row is built. Values come from RESEARCH.md sections 4 and 11 unless marked "proposal".

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Cells | raw `rpm`, `idle_rpm`, `shift_rpm` | cell k of 41 lights at (k + 1) / 41 of (rpm - idle) / (shift - idle), no spring; the 42nd, beside the gear, is the limiter's (our reading of the ruling of 2026-12-22, to show on r4); released 120 rpm lower: the shared token, not the 100 in RESEARCH.md. While `limiter_held` is set both wings stay full, so an engine that bounces 3 to 8% off its limiter cannot make cells flicker (RL13, note of 2026-12-22). Full level only from the shift zone on (RL18) | a hexagon filled from the light plate (`ImagePaint` with its `uv` and `tint`), `BlendMode::Add` | not built |
| A cell going out | the same | full on its first frame, then decays with a time constant of 25 ms (token `shiftLights`), ends on 0 | level of that hexagon | not built |
| Demand trace | `steer`, `speed_ms` | r = V d / (L + K V^2), L 2.7 m, ratio 14:1; then the car's lag, dy/dt = (r - y) / T with T = 0.0043 V s ([US 9,031,746](https://patents.google.com/patent/US9031746B2/en); start value from an assumed car, fitted on the first capture); then the cap of 1.0 g / V | pale and dashed: a ventilator also draws a pressure that it does not apply, the preview of another mode, as [a grey curve](https://pmc.ncbi.nlm.nih.gov/articles/PMC7417783/) | not built |
| Learned gain | `steer`, `yaw_rate`, slip | eight speed bands; learns above 6 m/s while the mean slip is under 0.3 (proposal); starts from K = 2 degrees per g | nothing of its own | not built; Orchestrator · Sci-Fi decides |
| Answer trace | `yaw_rate`; else `g_lat` over speed, labelled MODEL | raw value on the same scale and zero line, no filter | the solid line, in the answer's colour | not built; yaw rate not yet checked against the game |
| Sweep | `dt` | 630 px in 4 s, 157.5 px/s: about 50 mm/s on a 55-inch panel, one of the monitor's four speeds. 64 samples a second by time, not by frame; blank paper after a step of 0.09 s or more | both lines share one pen and one gap; erase bar 14 px, 2.2% of the width (1.9% on reference 15) | not built |
| Gap shading | answer less demand | under 5% of the cap the two draw as one line; above it the gap fills in caution at 0.10 or brighter | polygon under the lines; measure its cost first | not built |
| SYNC | the gap: answer less demand | 100 x (1 - gap ÷ cap, held 0 to 1), the fallback formula of RESEARCH.md section 5 (proposal, to show on r4); fades in from 3 to 6 m/s; `Hysteresis` of 2 points (proposal) | tabular digits, held steps | not built |
| Brake rims | braking over 0.2 g | faint eight-sided rims grow 160 to 300 px, at most 0.8 a second, behind the cells | kit strokes | not built |
| Upshift | gear change | one ring of cells outward per step, 150 ms in all | cell levels | not built |
| Capsule edge | `rpm` from `shift_rpm` on, unless `no_shift_cue`; `limiter_held` | steady; never strobes; keeps its limiter look for 0.5 s after the last limiter frame (RL13, note of 2026-12-22) | kit stroke | not built |
| Limiter pieces | `on_limiter` only | 10 Hz, 3 frames on and 3 off, lit on the first frame; 2 Hz breath with reduced flash; simply lit in Steady | `StrobeClock` with `Strobe::LIMITER`; no pulse on the gear beside it (RL20) | after board r4 |
| Highlights | lateral G | the shared virtual light | three keys crossfaded, the same weights on both wings | not built |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `common::label::logo_zone`, and the kit's `Hysteresis`, `Strobe` and `StrobeClock`.
- The hexagon shapes in `hero/geom.rs` on the branch (`48f6b614`: `hex_sweep`, `hex_corners`, `Outline::hexagon`), shared with RevueltoCorsa.
- Black out the walls, then add the gel's light with `BlendMode::Add`.
- SimInputTrace's `trace.rs` (in that dash's worktree, not committed on 2026-12-22): read its ring and its breaks before you write ours. Its paper moves; ours stands still and is erased.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters eva_bio_sync
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters eva_bio_sync build --set eva_bio_sync --only cell
cargo run --release -p asset-forge -- --masters eva_bio_sync build --set eva_bio_sync
cargo run --release -p preview-export -- --cluster EvaBioSync --out D:\FH6\dashes\eva_bio_sync\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\EvaBioSync\held_sequence --frames 45-71
```

## Gaps

- The ComfyUI job filled the PC's memory on 2026-12-16. Lead · Efficiency's rule: one 4096 px plate per lock run, or 2048 px and then the 4x upscaler, and free ComfyUI's memory at the end. Since 2026-12-22 `asset-forge` on `main` does the last part (`9353666c`); the branch has it after a merge of `origin/main`.
- The hero library has no pass per lit part, so the gel's light on its walls needs its own scene: the light plate above.
- `common/` has no trace over time. Write ours in the dash's folder and name it in the handover beside SimInputTrace's.
- `limiter_held` is on `main` since 2026-12-22 (PR 183).
