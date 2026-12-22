# Drift Glass

Catalog row 5 · `ClusterTheme::DriftGlass` (config value `"DriftGlass"`) · Motorsport category · target `concept` · Modern Digital 2027 family · cockpit.

Status: **in progress**: board v8.5, "the car lights its own road", is with the reviewers (2026-12-22, [BOARD.md](BOARD.md)); what comes next stands in [TASK.md](TASK.md). `mod.rs`, `geom.rs` and `hardware.rs` still draw v3, which TJX rejected on 2026-12-09. `drift.rs` (the drift model: β, runs, score, SPIN, path, trace) and `kerb.rs` (the learned kerb) stay; `motion.rs`, `rev.rs` and `smoke.rs` hold v8's logic and are not wired in. Penpot page `07 · DriftGlass` (`0642f537-df59-8061-8008-fdd49305139b`) in the master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/drift_glass/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/drift_glass/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/drift_glass.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/DriftGlass_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster DriftGlass
cargo test -p fh6-clusters drift_glass
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters drift_glass
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster DriftGlass --stats
```
`preview-export --cluster` writes `mockups/DriftGlass/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
