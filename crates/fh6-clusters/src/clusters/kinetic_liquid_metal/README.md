# Kinetic Liquid Metal

Catalog row 27 · `ClusterTheme::KineticLiquidMetal` (config value `"KineticLiquidMetal"`) · Fluid / Generative · cockpit · build #7 · ★ pattern-setter.

Status: **✅ built** (build #7). It is a physical instrument: a Blender-rendered titanium housing, a glass channel and dome, and mercury, with a live GPU fluid in the pool. Vectors are used only for live data. Penpot page `07 · KineticLiquidMetal` (`b568ed3f-64cd-806f-8008-fd9c036d02eb`). Decisions, measurements and the `common::liquid` review are in [HANDOVER.md](HANDOVER.md); the assets are listed in [`assets/clusters/kinetic_liquid_metal/ASSETS.md`](../../../../../assets/clusters/kinetic_liquid_metal/ASSETS.md).

## Files this cluster owns
- `crates/fh6-clusters/src/clusters/kinetic_liquid_metal/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/kinetic_liquid_metal/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/kinetic_liquid_metal.rs`, if it needs bespoke assets.
- `tests/golden/images/KineticLiquidMetal_*.png` (its goldens).

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the conductor in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster KineticLiquidMetal
cargo test -p fh6-clusters kinetic_liquid_metal
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters kinetic_liquid_metal
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster KineticLiquidMetal --stats
```
`preview-export --cluster` writes `mockups/KineticLiquidMetal/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
