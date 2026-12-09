# GT-R Nismo MFD

Catalog row 58 · `ClusterTheme::GtrNismoMfd` (config value `"GtrNismoMfd"`) · Retro category · target `inspired` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/gtr_nismo_mfd/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/gtr_nismo_mfd/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/GtrNismoMfd_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster GtrNismoMfd
cargo test -p fh6-clusters gtr_nismo_mfd
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters gtr_nismo_mfd
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster GtrNismoMfd --stats
```
`preview-export --cluster` writes `mockups/GtrNismoMfd/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-retro, 2026-12-01)
Penpot master file, page `07 · GtrNismoMfd` (`95d2eb36-18b1-804b-8009-07e61e5c0761`), round 1: boards `01_idle` `95d2eb36-18b1-804b-8009-07ec45dff39c`, `02_mid_cruise` `95d2eb36-18b1-804b-8009-07ec45f1afc2`, `03_redline_strobe` `95d2eb36-18b1-804b-8009-07ec45ff406b`, `04_drift_braking` `95d2eb36-18b1-804b-8009-07ec460c0125`, and the editable tach parts `95d2eb36-18b1-804b-8009-07e61ea128da`. The 4K exports, their SVG sources and the real-vs-board sheet are in `D:\FH6\dashes\gtr_nismo_mfd\boards\r1\`; the layout follows `RESEARCH.md` §11.6. Reviews come back in `D:\FH6\orchestrators\reviewers\out\GtrNismoMfd\`.
Round 2 (2026-12-08, from orch-retro's own R1 findings), page y 7300 and below: `01_idle` `0b0f2908-51fb-80d7-8009-10e44712092c`, `02_mid_cruise` `0b0f2908-51fb-80d7-8009-10e4472fcebe`, `03_redline_strobe` `0b0f2908-51fb-80d7-8009-10e447477384`, `04_drift_braking` `0b0f2908-51fb-80d7-8009-10e4476390d9`, standard carbon face option `0b0f2908-51fb-80d7-8009-10e44785725e`; exports in `D:\FH6\dashes\gtr_nismo_mfd\boards\r2\`.
