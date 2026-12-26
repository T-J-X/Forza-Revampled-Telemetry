# HyperbolicTiles: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Round 3 sheet | `fh6-hmi-design-rules`, `fh6-visual-review` | The board script and `visual-review` run on the CPU, without a Penpot seat. Edges computed, never drawn by hand |
| Penpot final | `kit-and-prebuild-reuse-gate`, `penpot` MCP on one writer | The script's SVG goes in whole. Pictures for rest, build-up, shift, limiter, 1 g, and gears 1, 4 and 7 |
| Panorama | `comfyui-hero-textures` | The dark studio that the black glass and both rims mirror is this dash's ComfyUI asset; no surface gets a texture for its own sake (Lead · Design, 2026-12-22). The etched grain on the drive stays out: it shows upright folds like cloth and a seam across its middle, and there is no photo yet of satin-etched glass that shows a grain at this size |
| Rims, cuts, faces | `film-grade-hardware`, `blender-hero-assets` | The table below, in one recipe and one turn on the card |
| Code | `rust-best-practices`, `instrument-motion` | The tiling and slide in f64 in their own file with their tests, then the light |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Shimmer at the rim under a slow force, the blind read for "dials", the held limiter |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by Orchestrator · Abstract |

## Blender plan

The tiling moves with every frame, so only the still parts are plates. The cuts get their light from one test ring: a round groove shows the cut in every direction at once. Put all parts in one `Scene` at their true heights, with the four soft lights of `film-grade-hardware` step 3 round them and the panorama behind those, `exposure = -4.5`, a knee to 0.35 and `.scaled(2.0)`. Both rims are `Part::lathe` with one `Profile`, a material slot per band.

| Part, from the glass up | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Two discs of black glass, Ø400 and Ø280 | `mat::piano_black`, polished | 3 px below the land; the rim's shadow on the glass at one side; one faint window reflection near the edge that ends on the disc | none; it mirrors the panorama | board shows an even near-black fill | glass with depth, still black under the cuts |
| Etched fields, every second triangle | the same glass, satin-etched: matte, no gloss | no edge of their own and no window reflection; one step lighter, start at 0.04 (`RESEARCH.md` section 5) | none, unless a photo shows a grain at this size | allowed 2026-12-22; render one 200 px swatch, the kit draws the fields | etched and polished glass tell apart without a line between them |
| Test ring for the cuts, a V at R 100, 24 px wide and 6 deep | the same glass, polished walls | walls tilted 26°, so a V of 128°: from straight above they mirror the key, 38° up. A V of 90° mirrors the horizon and stays black on both sides | none | not made | unrolled with `visual-review unwrap`, each wall has one bright and one dark stretch, opposite each other |
| Poincaré's rim, R 200 to 216 | track `mat::spun` in dark metal, lip and land `mat::polished`, wall `mat::matte` | from the glass out: wall 2 px, land 2, track 8 wide and 3 deep, lip 4. The brief's 8 px cannot hold them: the light on the board is 7 px wide by itself | turning marks round the ring | render again, see Reuse | four tones across the ring, its brightest 10° at least 7 times its darkest, dark opposite the light |
| Lit rim | the rev light in the track, as light under a smoked cover | glow falls on the lip and the outer tiles | none | kit work | light in a groove, not a painted stroke |
| Klein's rim, R 140 to 148 | `mat::brushed`, satin, a different finish from its neighbour | one soft lip, no light track | fine straight brushing | no ring of this size exists | the two rims do not read as a pair of dials |

**How a cut gets its light in the kit.** The normal of an arc points along the radius of its own circle, so a conic gradient round that circle's centre is the light on its wall.

- An edge broader than 1.5 px is two walls side by side. Each wall is a `Shape::Polygon` of 10 points, because `Shape::Arc` has one thickness and cannot taper.
- Each wall of an arc is painted with `Gradient::conic` round the arc's centre. Its 8 stops are read from the test ring; the second wall's are turned by 180°. A V keeps its slope at every width, so one ring serves them all.
- A chord or a diameter has one direction: two `Shape::Line`s that taper, one tone a wall.
- A thinner edge is one `Shape::Arc` or `Shape::Line` in the mean tone of the walls. All of it is opaque.
- First gear has the most: 104 broad edges, so 208 of the kit's 2,048 paints.

**Fields** are `Shape::Polygon` too, 12 points in Poincaré's disc and 3 in Klein's, while their short side is 5 px or more: at most 400 and 153. With the walls that is 7,400 of the kit's 16,384 points, and 13,200 while first fades into second (3,000 positions of the slide searched).

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The plane | `felt_force(g_lat, g_long)` | the token spring `gBall` (0.168 s, damping 0.9), then the slide law of `AGENTS.md`; both discs from one value. No filter of its own: `Signals` already smooths G by 60 ms (`instrument-motion`, section 1) | T(a) on stored corners, after re-centring by half-turns only | proposal |
| The home tile | the same a | its corners are T(a) of the first tile's, so it needs no search. At 1 g it stands 107 px from the middle in Poincaré's disc and 117 px in Klein's | last, lighter fields and lines | proposal |
| Turn under a swinging force | nothing of its own | (cosh t − 1) times the swing, against it | nothing to build; a test holds 73.0° for a quarter swing at 1 g | computed |
| Tiling change | gear change | the new tiling at once, the old one fades in 150 ms; none is stacked | second edge set, at most 150 ms | proposal |
| Edge light | throttle | an opaque tone from 0.08 to 0.19 in luminance, token spring `light` (0.150 s, 1.0). Round 2's 18 to 30% opacity came out at 0.029 to 0.057 | tint | proposal |
| Light on cuts and rims | lateral g | the shared `VirtualLight`: −135°, up to 25° at 1.5 g | cuts: the conic gradient's start angle; rims: blend of the three keys | proposal |
| Rev light in the rim | rpm | token spring `ribbon` (0.070 s, 0.9), never past the data, held at its peak on the limiter's bounce | arc in the track | proposal |
| Lines and fields near the rim | their size on screen | cross-fade into the mean tone before the 9 px and 3 px cuts, 4% wide in Klein's disc, so none pops | opacity, and one ring of the mean tone per disc | cuts from the board; the tone is a proposal |
| Limiter | `on_limiter` for the last segment, `limiter_held` for the dark tiles (0.5 s after the last limiter frame, ended by an upshift; PR 183) | the segment on `Strobe::LIMITER`; 2 Hz breath with reduced flash; no timer of its own | kit | shared rule |
| At idle | nothing | the plane rests centred on the home tile | | rule |

## Reuse

- `common`: `HeroGear`, `TabularSpeed`, `VirtualLight`, `LogoZone`, `gball::felt_force`, and `ribbon::PathRibbon::arch` for the rim (track, fill and bead). Not `TachArc`: it draws a red sector from 92% of the limiter, which makes the rim a dial. The rim keeps its own numerals and ticks (TASK.md, item 1).
- The prebuilt ring `disc_rim_ring_400` (three keys, 416 px) is not fit to use, not even on a board. Its metal lies at R 192 to 200, on the glass and not round it. Its light reaches 1.0 with a p95 of 0.81, against the caps of 0.35 and 0.20, and its brightest 10° are only 2.5 times its darkest (measured 2026-12-22 on the sprites).
- `etched_glass_grain` with its height and normal maps (seed 720001) is on the drive and stays there, see "Skills by step".
- FaradayMandala's branch has the end-segment strobe on a ring and the white-hot band. Its gate was withdrawn on 2026-12-22 over the limiter hold: copy it after that fix.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters hyperbolic_tiles
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters hyperbolic_tiles build --set hyperbolic_tiles
cargo run --release -p preview-export -- --cluster HyperbolicTiles --out D:\FH6\dashes\hyperbolic_tiles\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\HyperbolicTiles\sequence --frames 30-41
```

## Gaps

- `Shape::Arc` has one thickness. Polygons are the way round; a second thickness is a request to the coordinator, only if the polygons cost too much.
- The kit cannot flatten a group of half-transparent strokes before it fades them. Draw opaque.
- `visual-review` has no command for the mean light by ring; `TASK.md`, "While you wait", has the script.
- The 0.25 ms GPU figure is an estimate, made without tile fields. Fields add shapes: measure gear 1 and gear 5 first, the densest ones.
