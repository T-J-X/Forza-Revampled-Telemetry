# Z Nismo Sport

Catalog row 68 · `ClusterTheme::ZNismoSport` (config value `"ZNismoSport"`) · Retro category · target `inspired` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/z_nismo_sport/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/z_nismo_sport/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/z_nismo_sport.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ZNismoSport_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ZNismoSport
cargo test -p fh6-clusters z_nismo_sport
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters z_nismo_sport
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ZNismoSport --stats
```
`preview-export --cluster` writes `mockups/ZNismoSport/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-retro, 2026-12-01)
Penpot master file, page `07 · ZNismoSport` (`e6c95bd1-6edc-80d6-8009-07f56f8a72c2`), round 1: `01_idle` `79212c1a-4bd1-807e-8009-07f6d6dbbf41`, `02_mid_cruise` `79212c1a-4bd1-807e-8009-07f6d6ec3361`, `03_redline_strobe` `79212c1a-4bd1-807e-8009-07f6d6fbc878`, `04_drift_braking` `79212c1a-4bd1-807e-8009-07f6d709f3e1`. The 4K exports, SVG sources and the real-vs-board sheet are in `D:\FH6\dashes\z_nismo_sport\boards\r1\`; the layout follows `RESEARCH.md` §11.7. Reviews come back in `D:\FH6\orchestrators\reviewers\out\ZNismoSport\`.
