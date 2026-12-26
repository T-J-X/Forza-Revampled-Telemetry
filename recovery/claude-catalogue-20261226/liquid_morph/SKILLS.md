# LiquidMorph: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Look test for the board | `film-grade-hardware` steps 3 and 6, `blender-hero-assets` | Started straight in Blender (`D:\FH6\orchestrators\tools\BLENDER.md`, "Look tests without a build"), from the script under Reuse. Rules: [optics.md](../../../../../docs/specs/optics.md) sections 2 and 4 |
| Board round 7 | `penpot` MCP on one writer, `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate` | The look test stands on the board; no painted glass. Before R0, run `optical-oled-physics-audit` and the blind glance read of `fh6-visual-review` on it |
| Studio plate | `comfyui-hero-textures` | Only if version 1 comes back from Asset check |
| Masters | `blender-hero-assets`, `film-grade-hardware` (FG1 to FG12) | One recipe run, one request |
| Code | `rust-best-practices`, `instrument-motion` | Maths tests first, from `RESEARCH.md` section 4 |
| Direction check | `fh6-visual-review`, `optical-oled-physics-audit` | Code beside the lens render at 1:1 |
| Verify, closing review | `driver-glance-and-motion-audit`, the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Joining and parting must not flash |

## Blender plan

The live glass is the kit's. Blender makes its light, and the picture it has to match. So that picture may hold only what the kit computes: one surface, the plane it touches, one studio. Three rules:

- **No air under a drop.** The kit's glass touches the plane it shows. Lay ribbon and numerals on a black card inside the glass, 0.1 px above the floor of the drop. Over a gap of air the picture shifts, and every edge steeper than 65 degrees turns into a mirror: the code draws neither. VisionPetals' tests held the domes 6 px above their scale.
- **One height field.** Build the drops as a `Part::mesh` from the formulas of optics.md section 2: the outline by smooth union, then the superellipse edge. Metaballs and remeshed unions give another waist, so the code could never match the render.
- **A bare stone.** `mat::sapphire()` is a coated watch crystal: n 1.77 with a 120 nm film and a blue-violet sheen, close to the colour of our shift. Use `mat::sapphire().set("film_nm", 0.0).set("ior", 1.768)`.

From the ground up:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Ground card | black, no reflection, inside the glass | carries the ribbon, 11 px high at half strength, and the numerals | ribbon and numerals | not made | the middle of a drop is black, not grey |
| Light at the foot of a big drop (caustic) | light gathered by the dome, at rest and leaned 25 degrees each way | brightest at the foot of the drop, gone at the edge | three computed maps exist | computed | moves with the studio light, no hard edge |
| Rail | polished sapphire rod, r 4 | one fine line on the key's side, dark below it | none | painted, round 6 | a rod with one highlight, not a grey stroke |
| Ten beads on the rail | the same sapphire, half-balls of r 17, centred on the rail | a rim on the key's side; no light of their own, so no LED under them (ruling of 2026-12-22) | none | painted, round 6 | one drop with depth, not a grey disc; the ribbon 1.7 times as high in its middle |
| Neck, rail to gear drop | the same rod, r 4 to 12, flaring at both feet | two fine side lines that run on into the rim of the drop | none | round 6: a tube with a kinked collar | no corner at 3x |
| Gear drop | polished dome, r 125; rise 57 px, which gives 1.10 times (TASK.md, item 1); no base | one thin rim from the key strip, one soft window reflection that ends on the drop, clear of the numeral | the numeral lies under it | missing; the first job | numeral enlarged 1.10 times, nothing mirrored on it |
| Speed and power drops | flat top, rounded bevel of 18 px, r 120 and 82 | as the gear drop, brightest on the key's side, gone on the other | their figures lie under the flat part | missing | figures not bent; no even ring |
| Waist between two drops | the same stone, one joined skin | the rim runs on round it | none | round 6: a grey blur | a waist, no crease at its top, no old edge inside |
| Thread at the shift | half-round rod, r 9.32, the same sapphire | a violet light 8 px wide under it | none | round 6: a flat bar | a bright core with 2 to 3 px of dark glass on each side |
| Cut at the limiter | the two round ends of the thread, or of the bare rail in the top gear; never square | a white-hot spark between them, gap and glow inside 42 px | none | not drawn | reads as a thread that broke |
| Studio environment | dark room; strips you can name (one warm, one cool), black round the viewer | soft-edged strips from Blender; the plate behind them at 0.08 to 0.30 | plate version 1, seed 24201 | recipe only | no blown-out windows, no dark column where the plate wraps |

Plate version 1 shows four blown-out white panels, floor wear and a dark column at the wrap: darken it in Blender or redo it. SDXL gave no dark studio in three tries, so the strips stay Blender geometry (`liquid_glass::STUDIO`) and the recipe holds the plate at 0.08. No plate has an Asset check verdict. The glass dome in the film's still `06-white-ceramic-G05692.png` is the look to match: its rim is thin, bright at two sides and gone at the top.

The recipe is written on `origin/claude/orch-abstract-685073` but was never run; its notes still describe another dash's cabin and need a rewrite. The caustic maps come from `sapphire_drop_caustic` in `tools/asset-forge/src/prebuild/luts.rs` on `claude/prebuild-followup-batch-a`: bring that function over too, or they have no recipe to show Asset check.

## Motion plan

Nothing is in code. The numbers are from board round 6, the design tokens and the sums of 2026-12-22 (k is the blend length); all are proposals until the first build.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Blend length of the three drops | braking and driving G | 30 at rest; 30 + 100 per g, up to 60; 30 + 45 per g braking, held at 75 (1 g); `ribbon` spring, 0.070 s, damping 0.9 | `Shape::Blob`, `smooth` | proposal; the stop at 75 is ruled (TASK.md, item 2): at 1.5 g the waist would be 237 px, as wide as the speed drop |
| Joined or apart | the blend length, not the g | join above 49 px, part below 42 px, so that it does not flicker at the touch point: 0.19 and 0.12 g under power, 0.42 and 0.27 g under braking; while joined, k stays at 47.5 or more | kit | proposal |
| Waist opens | the join | no spring: k climbs evenly from 46.77, 0.1 px a ms, so the waist is 39 px after one frame, 67 px after 50 ms, 109 px at k 60 | kit | proposal; the root law is sourced (`RESEARCH.md` section 3), the rate is a guess |
| Waist parts | the part | 120 ms from 25 px: width falls as (1 - t/T) to the power 2/3, k = 46.77 + (width / 30)²; it leaves one small drop, gone in 100 ms | kit, one more `Piece` | proposal; the 120 ms is a guess |
| Ring after a join or a part | the same two events | the outline stretches 3 px along the join, then across it; gear 0.62 s and damping 0.35 (token `fluidSlosh`), speed 0.58 s, power 0.33 s; none with reduced flash | `Outline::Capsule`, 0 to 3 px long | proposal; the 3 px is a guess |
| Lean of the side drops | lateral G | 8 px per g round the gear's centre, on the G spring; numerals fixed | kit | proposal |
| Rev ribbon | rpm with its rate | `ribbon` spring with feed-forward, never past the data | kit | proposal |
| Neck to the gear drop | rpm | radius 4 to 12 px, both feet flared | `Outline::Capsule` with two radii | proposal; see Gaps |
| Small drops | nothing below the shift | clear and still, no stages: they only bend the ribbon that runs behind them | kit | ruled by Lead · Design, 2026-12-22 |
| Thread at the shift | `shift_rpm` | whole on the crossing frame, all ten drops at once; its own capsule, since a longer blend grows past 42 px | kit | proposal |
| Thread breaks after an upshift | rpm under the shift point | about 200 ms, two thirds of it the pinch: each gap thins to two cones, 28 px long, lets go beside both beads and leaves a drop of r 5, gone in 100 ms; each drop it swallowed grows back | `Outline::Capsule` with two radii | proposal; the time is a model, not measured |
| Limiter | `on_limiter` for the cut, `limiter_held` for the rest | 10 Hz, first frame lit; with reduced flash a 2 Hz breath | kit | to be drawn on round 7 |
| Studio light | lateral G | 25 degrees at 1.5 g, 0.150 s, no overshoot | the glass's reflection | proposal |
| Start | the first race start | drops grow in 200 ms by their thickness, beads first, never by opacity (token `materialize`) | `OpticalGlass::materialize` | proposal |
| After a pause | a gap of 0.09 s or more | all springs start at their target | none | proposal |

## Reuse

- `fh6_kit::OpticalGlass` and the kit's `Shape::Blob` for one skin over joined drops; `Piece::dome` and `Profile::magnifier(125.0, 1.10, 1.768)` for the gear.
- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `label` for the logo zone.
- The three `sapphire_caustic_dome` maps and `young_laplace_profile` in the computed folder (AGENTS.md).
- VisionPetals' lens test, `D:\FH6\dashes\vision_petals\archive\scratch-from-c\v31\lens\lens5.py`: take its camera, lights and sampling. Change its gap of air and its voxel remesh.
- VisionPetals' branch: `tools/asset-forge/src/recipes/vision_petals.rs` builds a studio of the same kind that passed Asset check on 2026-12-22.

## Commands

Run each through its lane (shared rules).

```
cargo run --release -p asset-forge -- --masters liquid_morph build --set liquid_morph
cargo test -p fh6-clusters liquid_morph
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p preview-export -- --cluster LiquidMorph --out D:\FH6\dashes\liquid_morph\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\LiquidMorph\sequence --frames 30-41
```

## Gaps

- **KIT GAP:** a `Shape::Blob` has one blend length. The board joins the rail's group (5 px) and the drops' group (30 to 75 px) through the neck, and the kit cannot. Inside the drops' group a neck of r 4 swells to r 12 at rest and to r 40 at 60 px (45 px above the gear drop).
- No ready rig renders clear drops over a lit scale; VisionPetals needs the same one. `swatches` in `hero/demo.rs` lays glass over a striped card, the nearest thing.
- The size of the small drops left by a broken thread is measured on one photo only (0.2 to 0.4 of the big ones, `ref_10a`). The exact height of a flat puddle has no confirmed source: leave it out.
