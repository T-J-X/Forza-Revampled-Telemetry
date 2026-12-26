# Aperture Nine

Catalog row 34 · `ClusterTheme::ApertureNine` (config value `"ApertureNine"`) · Liquid Glass category · target `concept` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/aperture_nine/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/aperture_nine/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/aperture_nine.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ApertureNine_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ApertureNine
cargo test -p fh6-clusters aperture_nine
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters aperture_nine
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ApertureNine --stats
```
`preview-export --cluster` writes `mockups/ApertureNine/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (Penpot, drawn ahead by orch-liquid-glass, 2026-12-01)
Master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · ApertureNine` (`98153eeb-49a6-80aa-8009-07f5293aaf18`). Drawn from section 0 of [RESEARCH.md](RESEARCH.md) before this dash's thread starts, refined in rounds with the `fh6-visual-review` checklist and sent to the reviewers' orchestrator; the build thread takes it over at its board step.

| Board | ID |
|---|---|
| v1 · Cockpit · 01 Idle | `aa81ad5d-008b-80e5-8009-07f7bcce9b75` |
| v1 · Cockpit · 02 Mid cruise | `aa81ad5d-008b-80e5-8009-07f7bd3cfea0` |
| v1 · Cockpit · 03 Redline strobe | `aa81ad5d-008b-80e5-8009-07f7bd66667d` |
| v1 · Cockpit · 04 Drift braking | `aa81ad5d-008b-80e5-8009-07f7bd9118e1` |
| v1 · Notes · zones, optics, motion | `aa81ad5d-008b-80e5-8009-07f96a4039b8` |

Board exports (4K frames and 1:1 envelope crops, round v1r3) are on the external drive under `D:\FH6\dashes\aperture_nine\boards\`.
