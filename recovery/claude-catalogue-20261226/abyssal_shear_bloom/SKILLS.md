# AbyssalShearBloom: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r3 | `instrument-motion`, `driver-glance-and-motion-audit`, `fh6-visual-review`; then the `penpot` MCP on one writer | Correct the water in a copy of `gen_r2.py` first (CPU, no lane), then import once |
| Glass and lamp | `film-grade-hardware`, `blender-hero-assets` | One scene for wall, ports and lamp. The table below says what the first set lacks |
| ComfyUI plate | `comfyui-hero-textures`, `kit-and-prebuild-reuse-gate` | The slow patches or the panorama (TASK.md, item 2), never the sparks. Raw material words only; judge the tile at its runtime size, 1024 px, at 1:1 |
| Code | `rust-best-practices`, `instrument-motion` | `flow.rs` holds the rpm map, the light law, the pair and the sparks, with no `Painter` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Flash audit over 21 limiter frames or more; near-black stretch at idle |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-psychedelic |

## Blender plan

Recipe on the branch: Cycles, 256 samples, light power 0.18, knee 0.12 to a ceiling of 0.32, dithered. The water is not rendered, but the glass must know it is there. Layers from below, sizes in 4K px. One blue for every lit part: linear (0, 0.55, 1), the board's `COL_MID`; the recipe has 0.42.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Lamp bowl, radius 12 | dark pigment outside (`enamel`), polished silver inside (`polished`), parabola-like | 8.5 deep, so that its focus sits halfway up, where the light cells are | none | rendered as a saucer 3 deep | the bowl darkens towards its floor |
| Lamp light cells | a small `emissive` body halfway up the bowl | plankton blue, white only in its middle | none | missing: the lens is the emitter, and 77% of the lit sprite is clipped to cyan | a source smaller than the lens, with the bowl visible round it |
| Lamp lens, 24 x 30 | clear biconvex `glass`, IOR 1.5, seated in the dark collar | two window glints and a lit far edge: these are there | none | rendered alone, as an LED cap | it sits in the wall: collar shades the glass, the glass mirrors the collar |
| Wall, air side, 13 x 8 | smoked `glass` [.30, .36, .44], IOR 1.5, fire-polished, a true half-round | four large soft lights at 30 degrees elevation (`Light::soft`, azimuth -90, 0, 90, 180); the light shifts with lateral G | none | too dark: body 0.0037 against 0.008 on the board, broken hairlines for a rim. The top is flat over 5.2 of its 13 px and gives one value; a half-round leaves 1.9 | one unbroken line all round, brighter on the light's side, highlights that fade out |
| Wall, water side | a slot of its own from the crown's top inward, `.set("ior", 1.125)`, which is 1.5 over 1.333 | faint until the water lights it | none | missing: `sweep` gives the whole profile one slot | fainter than the air side while the water is dark |
| Lips of the mouth | the same wall, flared as a glassblower joins tube to bulb | a glint on each lip | none | a sharp corner with a fold | radius 26 on the water side and never under 13, or the outer line crosses itself |
| Four ports: front wheels at (152, -156) and (548, -156), rear wheels at (152, 156) and (548, 156) | a slot through the water side with a ground face and a polished lip | a dark slot with one lit lip | none | settled with r2.1, but drawn neither there nor in the recipe; board r3 gives the form | at rest you can point to each wheel |
| Light in the glass | the same wall over a blue strip in the water | enters on the water side, dies across the 13 px, gathers at lips and ports | none | not usable: the strip itself is in the picture, clipped to (0, 255, 255), with a kink at the mouth | only glass in the picture; blue, not cyan; no pixel clipped |
| Slow patches of the bloom, or the panorama that the glass mirrors (TASK.md, item 2) | none, a mask | none | ComfyUI, 4096 px | to be made. The spark grain of seed 66047 goes: at runtime size 1.1 specks per 1,000 px², 9.5 wide in the median, with upscaler hatching; the board's wall light has 22 bright points per 1,000 px², and these come from the blue noise | the photo's patches beside ours, no hatching, no straight lines |

- The strip needs no library change. It lies wholly inside the water's outline and the glass wholly outside: clear the lit master there with the recipe's own `in_water` and a ramp of one pixel.
- Render wall, ports and lamp in one scene, then cut the lamp out as its own sprite, so that each shades the other.
- The lamp's layers are the lanternfish's: pigment, a parabola-like silver reflector, light cells about halfway up the cup, a biconvex lens ([PLoS One 19(11): e0310976](https://pmc.ncbi.nlm.nih.gov/articles/PMC11560010)). The depth is computed: radius over the square root of 2.
- Numerals, the red zone and the logo are print: the kit draws them.

## Motion plan

No code exists. Every constant is a proposal: from `gen_r2.py`, RESEARCH.md, the design tokens or the paper named.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rpm front | `rpm` with `rpm_rate` | token `ribbon`: 0.070 s, damping 0.9, feed-forward; never past the data; rests on the peak at the limiter. One map to px along the glass: 780 px of channel up to 0.75 of the shift point, 590 px of wall from lip to shift mark, 139 px on to the pole | live; one value for channel, front, both arms, ticks and red zone | proposal; r2.1 uses one map for the light and another for the ticks |
| Front's shape | the front | tip minus 12·(y/58)² px (TASK.md, item 1); the light at the glass then reads 102 rpm low, with r2.1's 34 px 289 low | live | ruled; board r3 draws it |
| Light of the wall layers | throttle and stage | speed 0.35 + 0.65·throttle; layer 22 px; gain 1 + 0.6·stage, + 0.5 at the shift (board); tip and sparks at most 0.50 at idle and in cruise (shared rule). Eases over 0.25 s behind the front (research); ahead of it dark at lamp speed, 25 ms (`RELEASE_TAU`) | live, sparks on top | proposal |
| Sparks | the light under them, thinned by a slow patch map | one flash: 40 ms to its peak, 1/e in 38 ms, dark after 133 ms ([PeerJ 12:e17516](https://europepmc.org/articles/PMC11177854)). Drifts at 1 - (y/58)² of the centre speed. One site fires at most every 0.4 s, under the 3 Hz line. Still in a parked car | live, sites from the blue noise, single sparks of 1 to 3 px, about 1,400 with both arms full, a mover of its own | new, not on the board |
| Slip pair at each port | combined slip per wheel | starts at 0.6, clamped at 1.4 over it; cores 60 px apart, 15 + 6·amount px; light decay 0.10 s, dissipation 5/s. It leaves the port at 450 px/s and coasts 90 px, to where the board draws it. Facing inward, the right core turns clockwise, the left one against it | the computed atlas, one shear field per pair, under the glyphs and kept off them | proposal; the board draws two separate rings |
| Two limiter eddies | `limiter_held` | core 26 px at (560, ±64), so the ring glows at 35 px. The arms run to the pole and turn back along the axis: the upper eddy turns clockwise, the lower one against it. Steady; rise 0.25 s with `LimiterCue` | the computed atlas | on r2.1 without their rings |
| Photophore | `on_limiter`; its glow `limiter_held` | dark until the limiter, also at the shift; then 10 Hz between 100 and 18%, lit on the first frame; glow outside the body steady at 55% | sprite, unlit and lit, covering the light behind it | r2.1 lights it from the build-up on; board r3 corrects it |
| Gear change | `gear` | the new numeral whole on its first frame; the front falls with the rpm and its old tip sheds one eddy pair, gone in about 0.5 s | `HeroGear`, eddies from the computed atlas | proposal, not on the board |
| Spark density | `wheels_in_puddle()` | steps for 0 to 4 wheels | number of sites that may fire | proposal, not on the board |
| Highlight on the glass | `g_lat` | token `light`: 0.150 s, critically damped | cross-fade of the three wall keys | proposal |

At rest nothing moves. After a gap of 0.09 s or more, clear the water and snap the front to the live rpm. Reduced flash: a 2 Hz breath instead of the strobe, no shed eddy, sparks held at their mean light.

## Reuse

- `common::HeroGear`, `common::TabularSpeed`, `common::label::logo_zone`, `common::VirtualLight`, `common::shift::LimiterCue`, `fh6_kit::StrobeClock`, `fh6_kit::Hysteresis`.
- Wall light with the kit as it is: `Painter::fill` with a `Gradient::linear` across the channel (8 stops at most), nested `Shape::Polyline` strokes round the cell, `BlendMode::Add`. `particles::Emitter` does not fit the sparks: it starts them at one point and has no rise.
- `fh6_kit::Fluid` is a Stable Fluids solver with 16 splats a step. It shows its dye only, a dash gets no encoder to step it, and its walls slip, so it makes no shear at the glass (RESEARCH.md 4.5). This dash does not use it (ruling 55).
- `assets/glass/blue_noise_128.png` for the spark sites.
- The formulas in `gen_r2.py` drew the passed board. Port them with the corrections of [AGENTS.md](AGENTS.md), "Who you are", not as they stand.

## Commands

Run each through its lane (shared rules). Once the branch is pushed, `gh-check.sh` runs the tests on GitHub, and with `--forge <folder>` it fetches `asset-forge` from that run, so the plates need no build slot here.

```
cargo test -p asset-forge abyssal_shear_bloom
cargo run --release -p asset-forge -- --masters abyssal_shear_bloom build --set abyssal_shear_bloom
cargo test -p fh6-clusters abyssal_shear_bloom
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p preview-export -- --cluster AbyssalShearBloom --out D:\FH6\dashes\abyssal_shear_bloom\renders\<date>_<label>
```

## Gaps

- The kit has no paint that works out a formula per pixel, so the eddies come from an atlas computed from the formulas, and the light at the walls from strokes and single sparks ([TASK.md](TASK.md), item 4).
- The hero library has no preset for the four soft surround lights.
- Asset check wants a named real photo of each material (A4). None is on file for a glass vessel full of water or for a photophore, and the film stills show no glass. The benchmark photo is a link only.
