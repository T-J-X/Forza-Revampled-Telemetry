# Cymatic Resonance Field

Catalog row 28 · `ClusterTheme::CymaticResonanceField` (config value `"CymaticResonanceField"`) · Psychedelic category · target `concept` · Fluid / Generative family · cockpit+hood.

Status: **in work**, stage plates. The dash draws board r1.3; what is left is in [TASK.md](TASK.md), what holds already in [HANDOVER.md](HANDOVER.md). Penpot page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`), six states a view; the board ids are in the handover.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/cymatic_resonance_field/`: `mod.rs` (the `Cluster` impl and `make`), `plate.rs`, `sand.rs`, `flight.rs`, `tint.rs`, `lip.rs`, `pane.rs`, `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/cymatic_resonance_field/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/cymatic_resonance_field.rs` with its folder of the same name.
- `tests/golden/images/CymaticResonanceField_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster CymaticResonanceField
cargo test -p fh6-clusters cymatic_resonance_field
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters cymatic_resonance_field
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster CymaticResonanceField --stats
```
`preview-export --cluster` writes `mockups/CymaticResonanceField/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
