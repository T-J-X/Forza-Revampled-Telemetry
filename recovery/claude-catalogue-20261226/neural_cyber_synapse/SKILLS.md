# NeuralCyberSynapse: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r7 | `fh6-hmi-design-rules`, `driver-glance-and-motion-audit`, `film-grade-hardware`, `blender-hero-assets`; the `penpot` MCP on one writer after the yes | The look tests are Blender renders put together by `board7.py`. They run on the card, never on the CPU, all variants in one hold. Measure the strobe's box as width by height |
| Plates | `film-grade-hardware`, `blender-hero-assets` | One scene and one skin: the tables below. The row to Asset check carries FG1 to FG12 |
| Textures | `kit-and-prebuild-reuse-gate` | No new ComfyUI job: `haze_a` is passed. `soma_membrane_grain` (4096 px, seed 370001) is on main, for the wall if the folds of `mesh.py` do not show |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` and `tree.rs` on the branch; each mover in a file with no `Painter` |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` | Held shift and held limiter; the idle tree and haze under the static cap |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Orchestrator · Sci-Fi runs the panel |

## Blender plan

The recipe for the final plates is written as `cell.rs` and goes into `tools/asset-forge/src/recipes/neural_cyber_synapse/` after R0. Its parts are in `D:\FH6\dashes\neural_cyber_synapse\boards\r7_src\`, folder `port`: `grow.py` (tree, roots, axon), `body.py`, `mesh.py` (one skin through OpenVDB, 0.6 px, about six minutes on the CPU), `scene.py` (seven Cycles passes, about eleven minutes on the card), `plates.py` (grade and cut). From the back to the front:

| Part | Material and finish | Light and edge | Status | Check at 1:1 |
|---|---|---|---|---|
| Haze | out-of-focus tissue, luma only; plate `haze_a`, seed 370111, 4096 px | none | passed on 2026-12-16; the runtime cut is not in git | no square, beam or streak (r7 of 09:08 shows beams beside the body); darker than the idle tree |
| Roots | the body's skin drawn out into five roots that fork and thin into black; the rat cell has five | the body's own thin rim | 09:08 render | each fades out, none ends in a cut |
| Axon | leaves low on the body through a short cone, then keeps one width: no taper, no spines. It splits into the three trace lines | as the roots | 09:08 render | no step where the live lines begin |
| Cell body | hollow clear glass, wall 6 px in `mesh.py`, opening to 15 px at the trunk, slow folds of 48 to 120 px and fine ones of 12 to 26 px; the 09:32 look test is blown thinner | the wall makes its own rim; softboxes that stand low and behind | 09:32 look test: clean edge, dark inside; keep that wall in the full render | rim closed all round, black behind the gear, no broken glints under it |
| Threads in the wall | milk glass, from the flanks up into the trunk: the cell's own fibre bundles | lit from the trunk down | 09:32 look test: two loose threads run close beside the numeral | separate threads, none across the gear |
| Trunk | the body's skin with no join; neck 40 to 50 px, 32 px at the first fork | no ring or step at the neck | 22 px today | not a flask, not a bulb on a wire |
| Branches, side twigs, spines | clear glass over milk glass: 30 branches, 10 blind twigs, 357 branchlets of at most 2.3 px, 89 spines | a thin rim on both sides at rest | 09:08 render | no beads and no breaks at 3x; the branchlets never read as noise at the glance |
| Light guide | the milk-glass core of every fibre, 0.36 of its radius today | gives light only, falls off to its edge | 09:08 render: a wire in a tube; the forks show a dark notch of 5 px | the light fills the fibre and runs through each fork |
| Endings | a small cup on our thin tip, a dark gap of 2 px, and another cell's bulb over it (item 1 of TASK.md) | one round glint, never a square one (Lead · Design, 2026-12-16) | 09:08 render: still the buds of `grow.py` | a synapse, as on the real photo beside it, not a lamp or a flower |

- **Forks, trunk and light.** In `crown()` of `grow.py` set the four lifts to 1.2, 1.4, 1.3 and 0.9 (today 0.55, 0.30, 0.25 and 0.22) and `r_tip` to 2.5 (today 1.75). Tried on a copy on 2026-12-22, not rendered: the first seven forks go from 82 to 140 down to 55 to 97 degrees, no branches cross, the tree keeps its box, and by the 3/2 law the trunk goes from 23 to 32 px. Then widen the top of the body: the first five values of `BODY_L` and `BODY_R` are 11 to 14 px today; let them run from 16 to 25 px. Set `core` in `scene.py` to 0.6.
- **Rest plate.** All still parts in one scene at three times the size, 96 samples, keys at -135, -160 and -110 degrees; every runtime pixel averages nine. The recipe's own curve rolls every key off from 0.12 to a ceiling of 0.33. Check it on each key: glints at most 0.35, p95 at most 0.20.
- **Light plates.** No studio light, only the light of the guides, three groups a pass in red, green and blue (`film-grade-hardware`, step 6): trunk, levels 2 to 5, endings, threads, all branchlets, membrane, strobe piece. Seven of them have a second plate for the white-hot core. Render the odd and the even branches of levels 2 to 5 apart: one more pass, and it is what stops the doubled light below.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Front on the tree | rpm, `idle_rpm`, `shift_rpm` | (rpm - idle) / (0.75 x shift - idle), an equal share for each level; token `ribbon` (0.070 s, ζ 0.9) with the three rules of `instrument-motion`; edge 1 / (1 + e^(x / √2)) | a finished level is its whole light plate; the level in progress is `Shape::Polyline` along each branch, filled with `ImagePaint` of the plate, `BlendMode::Add` | level fill in code, not seen; plates to do |
| Light behind the edge | how many levels the edge has gone on | falls by e^(-levels / 1.1) to a floor of 0.42, 0.62 near the shift (`board7.py`); the real decay length is 255 µm (RESEARCH.md 4) | one factor a plate | board r7 |
| Pulse head | throttle | size 0.6 to 1.0; three soft spots 0, 9 and 18 px behind the edge at 1, 0.5 and 0.22; nothing in front | kit `glow` | in code with a 16 px tail |
| Threads in the body | the front, the shift | 0.30 in build-up, 0.60 near the shift, 1.25 at the shift | their light plate | board r7 |
| Side branchlets | the shift | dark until the shift, then all at once and steady: the whole cell fires | one light plate | board r7 |
| Sixteen endings | revs near the shift | eight pairs, outside inward, 75% to 100% of the shift point; the glow runs 20 px down the branch | the endings' plate, one rectangle an ending | in code for r6 |
| Strobe piece | `on_limiter` | 10 Hz, 3 frames on and 3 off, 1.0 against 0.18, white-hot, 32 px at local (-7, -66); 2 Hz breath with reduced flash | `Strobe::LIMITER` with a `StrobeClock` | board r7; the code strobes all sixteen |
| Limiter picture | `limiter_held` | trunk and level 2 at 0, level 3 at 0.12, level 4 at 0.55, level 5 at 0.60, endings 0.62, membrane 0.8. On at once, off 0.5 s after the last limiter frame, at once on an upshift | light plates | the kit has it (on `main` since 2026-12-22) |
| Gear | gear, the shift | a steady cue at the shift; no pulse on the limiter | `HeroGear` | the code calls the 2 Hz pulse: drop it |
| Upshift | gear change | the front falls with the rpm; the branches it leaves go to 0.55 of their resting level and are back after 100 ms (in the cell 50 to 100 ms) | strokes along them on the rest plate, `BlendMode::Multiply` | the code dims the light by 45% for 150 ms instead |
| Drops | nothing | none (item 1 of TASK.md) | not drawn | twelve 16 px sprites in code: take them out |
| Traces | throttle, brake, steer | 128 points over 4 s; flat while the input is steady | three 4 px lines | in code |
| Highlights | lateral G | the shared virtual light | three keys crossfaded | in code |
| Clutch gap | nothing | none (item 1 of TASK.md) | not drawn | in code, on r6's ring: take it out |

- **Doubled light at the forks.** The kit has no union of strokes. Two branches of one fork overlap for 5 to 32 px when each stroke is 2 x (radius + 9) px wide, and `Add` lights that wedge twice whenever a level begins (computed on `cell7.json`). `board7.py` cuts the light with one mask, so the board does not show it.
- The lean of 2 px (spec.md) and a start-up of five levels at 150 ms each (RESEARCH.md 3) are not in the code and stay out: the first climb of the light with the revs is the start-up (item 1 of TASK.md).

## Reuse

- `tree.rs` on the branch: its type and its tests. The points of r7 replace its arrays; do not write a second tree.
- `common::HeroGear`, `TabularSpeed`, `ShiftLights` (its latch for the pairs, not its strobe), `VirtualLight`, `LogoZone`.
- `fit7.py` puts a state into the GT-R's and the Subaru's binnacle at 1:1.

## Commands

Run each through its lane (shared rules). `--only neuropil_haze_1440` writes the runtime haze on the CPU, without the card.

```
cargo test -p fh6-clusters neural_cyber_synapse
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set neural_cyber_synapse
cargo run --release -p preview-export -- --cluster NeuralCyberSynapse --out D:\FH6\dashes\neural_cyber_synapse\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\NeuralCyberSynapse\held_sequence --frames 45-71
cargo run --release -p visual-review -- diff <limiter lit>.png <limiter dark>.png --delta 12
```

## Gaps

- KIT GAP: no mask and no union of strokes, so a level in progress takes two plates.
- LIBRARY GAP: no glass body with a wall, no lit fibre inside glass, and no round studio light for small beads. The r7 scripts have the first two; put a round or strip light in the recipe for the third.
- LIBRARY GAP: the highlight curve, `img::cap_highlights` (commit `2e3b1a14`), is not on `main`, so the recipe carries its own.
