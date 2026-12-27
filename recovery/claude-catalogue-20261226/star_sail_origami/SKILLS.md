# StarSailOrigami: skills, Blender plan and motion plan

What to load at each step still ahead, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| The folded sail | `comfyui-hero-textures`, `blender-hero-assets`, `film-grade-hardware`, `fh6-visual-review` | the panorama, the cloth and the fold steps in Cycles; judged beside `ref_07` at 1:1 by the three terms in [AGENTS.md](AGENTS.md) |
| Board R3.2 | `kit-and-prebuild-reuse-gate`, `fh6-visual-review`, the `penpot` MCP on one writer | cockpit, hood and compact in one round, with mast, tip fitting, jewel seat and the new lock |
| The small hardware | `blender-hero-assets`, `film-grade-hardware` | mast, tip fitting and jewel in one scene; answer FG1 to FG12 |
| Code | `rust-best-practices`, `instrument-motion` | the steps folded to the live rpm, glass without breaks, the MPH label, the logo zone; answer IM1 to IM12 |
| Render 3, verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | held limiter over 21 frames or more, top gear, a slow sweep, the parallax pair, repeated view switches |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | run by orch-apple-vision |

## Blender plan

The parts from back to front. The sail is rendered at each fold step, and the kit folds the steps to the live rpm. The small hardware is rendered once, as sprites.

| Part | Material and finish | Light and edge | Texture, builder | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Panorama that the film and the capsule mirror | a dim sunlit Earth below, black space, a soft key card above | card at least 23° wide, no sharp edge | ComfyUI plate; world light of the Cycles scene, and `Environment::Map` for the capsule | approved 2026-12-22, not made | nothing in it that shows twice in a fade |
| Mast, one under each wing | carbon composite tube, dark satin, as on ACS3 | half round, one soft line along its top, at most 0.10 | `Part::extrude` with a bevel of half its width, `mat::carbon` | approved 2026-12-22; a 1 px hairline in code | a tube that carries the ticks |
| Scale and red zone | drawn light, on the mast | none | none | in code | at most 0.20 |
| Sail film, 24 steps a wing | aluminised film, bright side on every panel: a Miura sheet never turns its back to the driver | a mirror; long tension folds from mast to tip, short crinkle only inside them; peak 0.35 through the knee, p95 0.20 at rest | `CLOTH_BPY` on the CPU, laid on the folded sheet as one `Part::mesh`; `mat::polished(metal::ALUMINIUM)`, roughness 0.05 to start; `Scene::swing` | CPU stand-in 13 (2026-12-22 10:00 UTC): long folds from mast and tip cross the creases, p95 .153 to .185; no Cycles render yet | the three terms; p95 at least 4 times p5 inside a lit panel |
| Ridges: the middle zigzag, even columns in the upper row, odd ones in the lower | the same film bent round; 7.5 µm on IKAROS, so no thickness shows | a bright lip of 1 to 2 px, only on folds that can glint | a small bend radius in the mesh | the stand-in lights the middle ridge on every panel | a ridge and a valley can be told apart |
| Valleys: the other column creases | two panels meeting | no lip: each panel mirrors the other and darkens towards the crease | the same bend radius | as above | as above |
| Shadow of the raised folds on the lower row | none, it is the key's shadow | soft edge, follows the light | from the render | to check in Cycles | there at idle, gone from 90% of the span |
| Rims | cut edge of the film: a line of light, never a wall | 1 px, lit towards the key, dark on the other side; steady white on the limiter | kit `Shape::Polyline` | flat 1 px grey, 3 px white on the limiter | the edge has a lit and a dark side |
| Tip fitting, one per wing | machined aluminium spreader bar, two short ties to the rim's corners | polished edge, its lit side 7 times its dark one (FG7), at most 0.10 | `Part::extrude` with `mat::machined_alu`, ties `mat::polished`; sprite at twice its size | approved 2026-12-22; a 2 px white marker in code | it looks like the part that pulls the sail |
| Capsule | clear sapphire, no frost | thin rim lit by the panorama; the sail bends inside it | `OpticalGlass`; today `Environment::Studio` | steps in the numeral: `Piece::dome` slopes all the way to the middle, so the surface breaks along the diagonals. Try `Piece::section` with a bevel no wider than the corner radius (82 px, hood 62); the middle is then flat and no longer magnifies | smooth numeral edges at 3x |
| Speed chip | the same sapphire, flatter | as the capsule | as the capsule, bevel no wider than its corner radius | in code, with the same dome | MPH whole and clear of the bottom edge |
| Apex jewel | clear stone in a dark seat (proposal) | dark at rest with one small glint; white-hot only on the limiter | `Part::dome` with `mat::jewel`, neutral and with no glow; its collar is the seat | a flat outlined diamond in code | reads as a stone at rest, box at most 42 px when lit |

**The steps.** 24 steps equal in fold angle are 3.5° apart, 11 below 85% of the span and 13 above it. The chat's recipe has 32: change it to 24 ([TASK.md](TASK.md), item 1). The tip moves up to 66 px between two of them, so the picture is never faded as a whole. The light on a panel depends on γ and the fold angle only, so the same pictures serve cockpit, hood and compact layout: the hood starts at 81.1°, and its lower row is shaded 65, 44, 30 and 15% where the table below says 69, 52, 35 and 18%. Two wings and three lights make 144 small renders, at most 1280 x 342 px each at twice the flat size.

## Motion plan

Constants are from `mod.rs` on the branch; spring names are the tokens in `data/design_tokens.json`. The sheet has one degree of freedom, so one fold angle a frame drives every row that names it.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Sail span and fold angle | rpm with its rate | `ribbon` spring (0.070 s, ζ 0.9) with feed-forward; angle from the Miura inverse; on the limiter the sail is held flat | panel corners from `miura.rs` | in code; to add from `instrument-motion`: no feed-forward for 0.15 s after a gear change, never past the data, and a snap to the data when a frame takes 0.09 s or more |
| Picture of the sail | fold angle | the two nearest steps, weighted by their distance in angle | both un-folded to the flat sheet; each panel a `Shape::Polygon` with `ImagePaint`, folded to the live rpm by `Painter::transform` with `Affine` `[S/S₀, ±(V − V₀·L/a)/S₀, 0, L/a, x, y]`, where S₀ and V₀ are the flat values | missing: an upright print of fixed size |
| Panel tone, glints, self-shadow | fold angle, light | in the render; dark below 85% of the span, silver above it | nothing painted on top | the table below is the check |
| Light direction | lateral G | `light` spring (0.150 s, critically damped), up to 25° either way | glass: `VirtualLight`. Sail: fade between its sets at −160°, −135° and −110° | glass in code, sail missing |
| Lock | `limiter_held` | flat on the exact frame, mean 0.10, facets at most a third of the folded sail's contrast | the flat step, toned down; rims white | a plain tone in code, with the kit's hold since `27440b62` |
| Tip fitting | sail span | bolted to the outermost crease: the same value, no spring of its own | sprite, with a kit shadow on the mast | for R3.2 |
| Tilt of the layers | felt G | `light` spring, at most 3° at 1.5 g; depths 90, 120 and 140 px | parallax offset per layer | in code |
| Column creases | rpm below the shift point | lit one by one from the tips; 120 rpm hysteresis | kit strokes | in code |
| Shift look | `shift_rpm`, live | exact frame, steady, no spring | creases, ridge, bevel ring | in code |
| Apex jewel | `on_limiter` | 10 Hz strobe; 2 Hz breath with reduced flash | kit | in code; long flash audit owed |
| G meter spot | lateral and longitudinal G | `g_ball` springs; five trail dots, one every 0.1 s | kit | in code |
| Capsule's lower rim | boost | level = psi / 25 | kit | in code |
| First appearance | dash shown | materialise in at most 0.2 s, then the sail unfolds over 0.30 s | glass rim, then span | in code; it replays after every pause, and should run once |
| Gear change | gear | digit swaps on the exact frame, no pulse | `HeroGear` | in code |

**The fold in numbers.** Cockpit, computed on 2026-12-22 from the constants on the branch: root 40, idle 240, full 680, side 70 px, γ 60°, light at rest. The three middle columns give the angle between the half vector and the nearest normal on the fold; under about 6° a fold glints. The middle ridge is near on odd panels of the right wing and even ones of the left, counted from 0 at the root.

| Span | Fold angle | Panel, px | Ridge height, px | Middle ridge, near and far panels | Upper column creases | Lower column creases | Lit lower panels in shadow |
|---|---|---|---|---|---|---|---|
| 0% | 80.7° | 16.7 x 36.4 | 59.8 | 12° and 22° | 38° | 68° | 69% |
| 25% | 74.5° | 25.8 x 38.6 | 58.4 | 8° and 23° | 36° | 67° | 52% |
| 50% | 66.5° | 35.0 x 42.5 | 55.6 | 4° and 25° | 33° | 64° | 35% |
| 75% | 53.5° | 44.2 x 50.2 | 48.8 | 0° and 25° | 25° | 58° | 18% |
| 90% | 38.0° | 49.7 x 59.2 | 37.4 | 4° and 25° | 13° | 48° | 0% |
| 97% | 22.4° | 52.2 x 66.1 | 23.1 | 6° and 24° | 6° | 37° | 0% |
| 100% | 0° | 53.3 x 70.0 | 0 | no fold | no fold | no fold | 0% |

## Reuse

- On the branch: `miura.rs` (fold maths with tests), and `CLOTH_BPY` in the recipe (grid 180, 70 frames, seed 700206).
- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `gball`, `LogoZone`; kit `OpticalGlass`, `Piece::section`, `Affine`, `Hysteresis`, `StrobeClock`.
- Fonts: Saira 600 for the gear, Saira 300 for the speed, Chakra Petch 500 for labels.

## Commands

Run each through its lane (shared rules). The cloth simulation is CPU only and may run outside `gpu.lock` on Lead · Efficiency's terms: `blender -b -t 4`, one run at a time, memory commit under 72 GB, each run logged in `STATUS.md`. Every Cycles render queues for the lock, a small one too.

```
cargo test -p fh6-clusters star_sail_origami
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami
cargo run --release -p preview-export -- --cluster StarSailOrigami --out D:\FH6\dashes\star_sail_origami\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\StarSailOrigami\held_sequence --frames 45-71
```

## Gaps

- No cloth or crumpled-film builder in the hero library, and none that folds a flat sheet or un-folds a rendered one: all three live in this recipe only.
- The kit cannot relight a normal map, so each light direction needs its own renders.
- No aluminium entry in the kit's optics table (asked on 2026-12-09, no answer recorded). With the sail rendered in Cycles, this dash no longer needs it.
