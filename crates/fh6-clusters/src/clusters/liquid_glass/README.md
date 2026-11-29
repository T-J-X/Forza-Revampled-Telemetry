# Liquid Glass

Catalog row 1 · `ClusterTheme::LiquidGlass` (config value `"LiquidGlass"`, the default cockpit theme) · Liquid Glass · cockpit+hood · build #1 · ★ pattern-setter.

Status: **built** on the kit's real-time Liquid Glass optics (the rework after the kit upgrade). See [HANDOVER.md](HANDOVER.md) for renders, numbers, the critique and "my calls", and [spec.md](spec.md) for the brief. Design board: Penpot page `07 · LiquidGlass` in the master file.

## What it is
One body of real glass, smooth-merged from three parts with `Shape::Merge`: a sapphire capsule (a 1240 × 320 squircle, n 5), a domed bubble over the gear that rises out of the crown, and a pendant drop under the centre. The glass lenses everything drawn under it: a dim ComfyUI sapphire environment, the Cycles caustic this exact body throws, the light pipe and its bead. So the rim magnifies and fringes them, and the light, steered by G, steer and yaw, sweeps the rim highlight around the body.

- The gear sits under the bubble, the speed floats on the left, and power and boost sit on the right flank.
- A thin light pipe runs inside the rim from lower-left over the crown to lower-right, ending in a meniscus bead. The bead is a fourth merged part of the glass, so the glass bulges over it as it travels.
- 16 glass pills under the crown are the shift lights.
- The drop holds the caustic G spot.
- Liquid moments, on the slosh spring:
  - An upshift swells the bubble round the new gear and runs two specular streaks down the merged rim.
  - When the streaks meet in the drop, its neck pulses.

## How the module is laid out (the pattern for every cluster)
| Part | Where | Notes |
|---|---|---|
| Zone table per view | `Geom`, `COCKPIT`, `HOOD` in `mod.rs` | every size and position in local 4K px; a unit test keeps the merged body (at full swell and neck) inside `layout.envelope` and checks the pill, gear and bead clearances |
| The body | `Geom::body`, `contour`, `crown`, `normal` | `Blob` parts; the CPU helpers walk the same field the GPU draws (`shape::merge_distance`) |
| Faces | `Faces` | resolved once in `new()`; a user display font replaces the numerals |
| Paths | `Paths` | the light pipe, the two light-run halves and the pill centres, all on the merged outline (`PathRibbon::along`) |
| State | `LiquidGlass` | springs, smoothers, the shared components, and the body's four `Blob` parts for this frame |
| `update` | `impl Cluster` | copies signals, steers the glass light (`GlassPlate::update_signals`), moves the swell, neck and bead; no allocation |
| `draw` | `impl Cluster`, `draw_under`, `draw_metrics`, `draw_spot`, `draw_run` | the under-layer first (what the glass lenses), then one glass layer, then gear, pills, speed, metrics, logo and the light-run |

Shared components it composes (`crate::common`): `GlassPlate` with optics (the light, the materialise ramp), `PathRibbon` (pipe, bead), `ShiftLights` with the pod optics, `LimiterCue`, `HeroGear`, `TabularSpeed`, `dimming_pad`, `legibility_halo`, `logo_zone`.

## Files this cluster owns
- `crates/fh6-clusters/src/clusters/liquid_glass/`
- `tests/golden/images/LiquidGlass_*.png` and `LiquidGlass_hood_*.png`
- `assets/clusters/liquid_glass/` (see its `ASSETS.md`): the Blender caustics `caustic_cockpit.png` / `caustic_hood.png` and the ComfyUI `env_sapphire.png`. Each has a procedural fallback.
- `tools/asset-forge/src/recipes/liquid_glass.rs` and `tools/asset-forge/src/sets/liquid_glass.rs`

## Commands
```
cargo run --release -p asset-forge -- build --set liquid_glass
cargo run --release -p preview-export -- --cluster LiquidGlass
cargo test -p fh6-clusters liquid_glass
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters liquid_glass
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster LiquidGlass --stats
```
