# DichroicLouvre: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Draft of v1r4 | `fh6-hmi-design-rules`; `visual-review render-svg` (CPU, no lane) | Fins as four-point polygons in the colours below, the comb leaned back 20° |
| Board v1r4 | `penpot` MCP on one writer, `fh6-hmi-design-rules`, `optical-oled-physics-audit` | The draft that passed your own look, then the other frames |
| Fin strip for R0 | `film-grade-hardware`, `blender-hero-assets` | One fin at 0, 22, 45, 67 and 90° from the recipe that later renders the whole sheet, tinted from the colour walk. It lies beside the board as evidence (`GLASS_METHOD.md` point 4: a vector board cannot draw glass honestly) and replaces the kit study |
| ComfyUI | `comfyui-hero-textures` | The studio panorama that the fins mirror, this dash's ComfyUI asset (Lead · Design, 2026-12-22) |
| Blender | `film-grade-hardware`, `blender-hero-assets` | The full fin sheet: edge, lamp and glint in grey, no colour |
| Code | `rust-best-practices`, `instrument-motion`; `docs/specs/optics.md` section 9 | Colour table, fin angles, shift change, gear, speed |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | `glance` on the last build-up frame and the shift frame; `cvd`, since the shift is a change of hue; near-black fins at rest |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-liquid-glass; its three arch siblings beside it |

## The colour walk

Hue at full strength, then its luminance, at four turns of the fin: 8 pairs of 2.35 and 1.46 on 1.52, computed on 2026-12-22 with the kit's colour pipeline (the check in `RESEARCH.md` 4.3, `#90FF3B` and `#E672FF`, comes out). In code the values come from `multilayer_colours`. The level is what the complement needs on the shift frame to be no darker than a build-up at 45%.

| Palette | Stack, side on the face | 0° | 22.5° | 45° | 67.5° | Complement at 0°, its level |
|---|---|---|---|---|---|---|
| Cyan | 700 nm, first order, passed | `#00EEFF` 0.62 | `#00E4FF` 0.54 | `#00B3FF` 0.30 | `#0075FF` 0.14 | `#FF8153` 0.38, 74% |
| Sky | 650 nm, first order, passed | `#00BEFF` 0.34 | `#00A5FF` 0.25 | `#0053FF` 0.09 | `#9100FF` 0.08 | `#FFA841` 0.66, 45% |
| Orange | 450 nm, first order, passed | `#FF9C00` 0.47 | `#FFB200` 0.55 | `#FFE400` 0.69 | `#FFF9AF` 0.70 | `#00CEFF` 0.53, 45% |
| Amber | 430 nm, first order, passed | `#FFC500` 0.62 | `#FFD800` 0.67 | `#FFF75F` 0.74 | `#FFF3C5` 0.72 | `#00AAFF` 0.38, 72% |
| Green | 530 nm, third order, reflected | `#00FF60` 0.57 | `#00FF7F` 0.49 | `#00DFFF` 0.29 | `#A190FF` 0.28 | `#FF72EA` 0.43, 59% |
| Magenta | 520 nm, third order, passed | `#FF81DD` 0.50 | `#FF97D0` 0.58 | `#FFD9A4` 0.75 | `#EAFF92` 0.72 | `#00FF7B` 0.50, 45% |
| Blue | 570 nm, third order, passed | `#949CFF` 0.36 | `#CF7EFF` 0.35 | `#FF83E7` 0.48 | `#FFD3C5` 0.66 | `#FFF935` 0.64, 45% |

## Blender plan

The coating's colour is added live. Blender gives the fins their body: edge, lamp and glint. The rows run from the back to the front.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Studio the fins glint in | a `Rig` of its own, no sky, the panorama at a low `hdri` (the library's rigs use 0.05 to 0.08): five `Light::soft` in a chain, at azimuth and elevation (−128, 40), (−138, 33), (−145, 25), (−151, 16) and (−156, 6), each a fifth of its distance across | one 45° strip on the cone that the leaned blades sweep: a fin meets it between 15 and 37° of turn, a face-on fin misses it by 28° | the ComfyUI panorama | not started | one sharp glint in a soft glow, as in `06-white-ceramic-G05692.png` |
| Casts behind a lit fin, two | light on nothing: the passed colour on one side, the complement on the other | long streaks with soft ends, at most 8% | none | optional | photo 16: yellow 0.25 and violet 0.06 on a ground of 0.04 |
| Axle pins, two per fin, 4 x 3 px | black anodised aluminium, `anodised([0.02, 0.02, 0.022])`, satin | a hair of light on the upper left, under 0.05 | none | proposal, R0 decides | they stand still while the blade narrows; in photo 03 a black clamp holds each fin |
| Lamp behind the blade, 18 x 96 px | a light sheet fixed to the blade, no wider than it | falls 3 to 1 from the outer end (a lamp 112 px behind it, cos⁴ law); photo 03 has 4 to 1 | sheet 2 | not started | black between two lit fins |
| Blade body, 18 x 96 x 2 px | clear low-iron glass, `glass([1.0, 1.0, 1.0]).set("ior", 1.52)`, as a `Part::mesh` for each angle | polished faces, bowed half a pixel (±6°), so that the glint crosses the face and does not fill it at once | sheet 3 | not started | a clear face with one glint; no grain, no frost |
| Ground edges, all four | the same glass at roughness 0.4, neutral grey, no polish | the near edge is lit from inside, at most 0.20 while the fin waits; the far edge stays dark | sheet 1 | not started | photo 12: a grey band, not a white line |
| Coating on the front face | thin-film stack, live | the colour walk above, by the fin's angle | 256-entry table over the angle, computed at load | maths in the kit, table to build | photo 05: saturated on black |
| Line of the complement, 1 px inside the near edge | the reflected half of the same table, live | at the level of the face or above it | none | to build | two hues on a face-on fin at 3x |
| Strobe part, the top 42 px of fin 28 | white, live | no glow outside the box | none | to build | `visual-review diff`: a changed box of 42 px at most |
| Tyre fins, four, 14 x 52 px | the same blade, uncoated | the same sheets at a smaller size | none | flat rounded bars on v1r3 | glass, not bars |

One job renders the three sheets: 46 angles in 2° steps, leaned back 20°, cells of 22 x 106 px at 2x (`Frame::rect(..).scaled(2.0)`). Light the edge in red, the lamp in green and the strip in blue, and split the picture into grey sheets in the recipe (`film-grade-hardware`, step 6): code then tints edge, face and glint each on its own. Render the strip at rest and moved 25° either way along its cone.

## Motion plan

No dash code exists yet, so every constant below is a proposal, taken from the design tokens, `RESEARCH.md`, a dated ruling or the sums of 2026-12-22.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Each fin's angle | rpm against its own threshold | a step is (shift − idle) / 28, 221 rpm on an 800 to 7,000 car. Fin n of 1 to 25 starts n − 1 steps over idle and turns 90° in 4 steps, so fin 25 lands on the shift point; fins 26 to 28 each take a third of shift to limiter | sheet cell by angle, 18 cos θ + 2 sin θ wide, near edge up to 6 px higher | to build |
| The wave | rpm with its rate | one token ribbon spring, 0.070 s at 0.9, with feed-forward; never past the live value. All fins read this one value, with no delay per fin: a ganged louvre turns as one, so the wave is only the thresholds | the shared input of all fins | to build |
| Wave on the limiter | bouncing rpm | rest on the peak while it drops less than 200 rpm for 0.1 s, then sink at 400 rpm/s; fins 26 to 28 read `limiter_held` (the kit's 0.5 s), tested with revs bouncing 3, 5 and 8% at 8 Hz | fin angles | to build |
| Colour walk | each fin's angle | looked up at θ − 6° and θ + 6° for the two long edges, since the blade is bowed: 9° of hue across a cyan fin at 45° (photo 03 shows 38°); no easing of its own | kit gradient between the two | to build |
| Face brightness | throttle | 70 to 100% of the 45% cap, the shift frame excepted (next rows); full at once, 25 ms decay, ends on its target within 1e-4 | kit | to build |
| Glint | the fin's angle and lateral G | the strip moves along its cone by `VirtualLight`: 25° at 1.5 g, critically damped, 0.150 s. That moves the glinting angle by 12.5°, half a fin along the arch. At most 0.20 at idle and in cruise, since a glint is not the live reading (RL18) | sheet 3, cross-faded over its three positions, tinted with the complement | to build |
| Shift change | `shift_rpm` | on the exact frame, at the level of the colour walk, released 120 rpm under it; the same with reduced flash (RL10 and RL14; the 300 ms ramp in `RESEARCH.md` section 6 is older); off with `no_shift_cue` | all panes to the complement | to build |
| Limiter | `on_limiter` | 10 Hz on the top 42 px of fin 28; 2 Hz breath, 40% deep, with reduced flash | kit, `StrobeClock` | to build |
| Gear change | gear | `HeroGear`: 24 px, from 1.12 to 1, 0.168 s at 0.9; the fins roll back only because the revs fall | live text | to build |
| Start-up | the first race start | fins face-on in 0.35 s and back in 0.30 s, never under the live value (token `ignitionSweep`); gear and speed live from the first frame | fin angles | to build |
| Tyre fins | tyre slip angle; body slip until the packet check | the token default spring, up to 30° each way | sprite | waits for the packet check |

## Reuse

- `fh6_kit::optics`: `quarter_wave_stack`, `multilayer_colours`, `stack_effective_index`, `angle_shifted_wavelength`. `Shape::Polygon` with the four leaned corners, or a sheet cell under `Painter::transform`.
- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `StrobeClock`, `LogoZone`, `tyre_slip`. `ShiftLights` only for its latch, not its strip.
- A hanging charm fits this dash: `D:\FH6\orchestrators\reviewers\charm\FIT-LIST.md`, sapphire drop or prism shard.

## Commands

The first needs no lane. After a push, GitHub runs the tests and builds the three tools (shared rules, "Checks run on GitHub"); use its exes for the renders, under `gpu.lock`.

```
%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe render-svg <board>.svg --guide --dash dichroic_louvre
cargo test -p fh6-clusters dichroic_louvre
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters dichroic_louvre build --set dichroic_louvre
cargo run --release -p preview-export -- --cluster DichroicLouvre --out D:\FH6\dashes\dichroic_louvre\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\DichroicLouvre\sequence --frames 30-41
```

## Gaps

- No recipe helper renders a part at many angles into one sheet of sprites. The fins need it, and so would any turning blade. `Part::rotated` turns a part on the screen only.
- `Scene::swing` turns the lights round the view axis: at −160° the key passes 18° beside the leaned blades. Render three scenes with the strip moved along its cone.
- `OpticalGlass` cannot carry a coating. Here the colour is a separate tint; a coated glass paint would do it in one draw.
- The recipe `tools/asset-forge/src/recipes/dichroic_louvre.rs` is a stub.
