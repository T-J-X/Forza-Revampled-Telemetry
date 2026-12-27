# Kinetic Liquid Metal

Catalog row 27 · `ClusterTheme::KineticLiquidMetal` (config value `"KineticLiquidMetal"`) · Psychedelic category · target `concept` · Fluid / Generative family · cockpit.

The oil-slick chrome blob: a puddle of liquid metal wearing a film of oil, set round a clear glass boss that holds the gear. The drop answers the engine in star modes (its point count is the mode the firing frequency drives), leans with the felt gravity, fingers and pinches off satellites on the limiter, and its oil film drains by Jeffreys' law so the interference colours band across it down the felt gravity. The tach is a thread of the same metal in a machined 240° track; eleven sessile beads are the shift strip and coalesce into one bar at the shift point. The maths and its sources are in [RESEARCH.md](RESEARCH.md) and `physics.rs`; the zone table is at the top of `mod.rs`.

Status: in progress on its thread (build #7). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order).

## Penpot

Master file "FH6 WheelDash v2 — Design System" (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`), page `07 · KineticLiquidMetal` (`b568ed3f-64cd-806f-8008-fd9c036d02eb`):

| Board | ID |
|---|---|
| Blob · Cockpit · 01 idle | `42d77dd3-2dcc-80ca-8009-04d425dbcb92` |
| Blob · Cockpit · 02 mid cruise | `42d77dd3-2dcc-80ca-8009-04d3dd6eeabe` |
| Blob · Cockpit · 03 redline strobe | `42d77dd3-2dcc-80ca-8009-04d43c3b840c` |
| Blob · Cockpit · 04 drift braking | `42d77dd3-2dcc-80ca-8009-04d507cfe942` |
| Blob · Motion + material notes | `42d77dd3-2dcc-80ca-8009-04d72b0db5b5` |

The boards of the retired mercury-thermometer direction stay on the page, renamed `Retired thermometer · …` and moved below. Board exports are in the Drive folder `kinetic_liquid_metal/boards/blob_v2/`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/kinetic_liquid_metal/`: `mod.rs` (the `Cluster` impl and `make`), `physics.rs` (the models and their tests), `spec.md` (the brief), this README, `RESEARCH.md`, `HANDOVER.md`.
- `assets/clusters/kinetic_liquid_metal/` (with its own `ASSETS.md`): `track.png` (Blender, from a ComfyUI grain), and the pre-built kit in `prebuild/` (the studio environment and the oil-film table are drawn from). Recipe: `tools/asset-forge/src/recipes/kinetic_liquid_metal.rs`.
- `tests/golden/images/KineticLiquidMetal_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Commands
```
cargo run --release -p preview-export -- --cluster KineticLiquidMetal
cargo test -p fh6-clusters kinetic_liquid_metal
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images
cargo run --release -p asset-forge -- --lane cloud --masters kinetic_liquid_metal build --set kinetic_liquid_metal
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster KineticLiquidMetal --stats
```
`preview-export --cluster` writes `mockups/KineticLiquidMetal/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → limiter strobe → gear change) and an `index.html` with GPU and colour-budget badges.
