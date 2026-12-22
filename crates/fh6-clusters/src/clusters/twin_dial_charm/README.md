# Twin Dial Charm

Catalog row 74 · `ClusterTheme::TwinDialCharm` (config value `"TwinDialCharm"`) · Retro category · target `inspired` · Classic Analog family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/twin_dial_charm/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, the rule files `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`, and any private submodules.
- `assets/clusters/twin_dial_charm/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/twin_dial_charm.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/TwinDialCharm_*.png` and `TwinDialCharm_hood_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools, the shared G-force charm) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster TwinDialCharm
cargo test -p fh6-clusters twin_dial_charm
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters twin_dial_charm
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster TwinDialCharm --stats
```
`preview-export --cluster` writes `mockups/TwinDialCharm/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges. Goldens are written and checked on lavapipe only, on GitHub or in WSL ([docs/goldens.md](../../../../../docs/goldens.md)).
