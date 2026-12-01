# Sapphire Mystery

Catalog row 37 · `ClusterTheme::SapphireMystery` (config value `"SapphireMystery"`) · Liquid Glass category · target `concept` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/sapphire_mystery/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/sapphire_mystery/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/sapphire_mystery.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/SapphireMystery_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster SapphireMystery
cargo test -p fh6-clusters sapphire_mystery
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters sapphire_mystery
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster SapphireMystery --stats
```
`preview-export --cluster` writes `mockups/SapphireMystery/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (Penpot, drawn ahead by orch-liquid-glass, 2026-12-01)
Master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · SapphireMystery` (`98153eeb-49a6-80aa-8009-07ebec8f3a53`). Drawn from section 0 of [RESEARCH.md](RESEARCH.md) before this dash's thread starts, refined in rounds with the `fh6-visual-review` checklist and sent to the reviewers' orchestrator; the build thread takes it over at its board step.

| Board | ID |
|---|---|
| v1 · Cockpit · 01 Idle | `98153eeb-49a6-80aa-8009-07ebecf9fae4` |
| v1 · Cockpit · 02 Mid cruise | `98153eeb-49a6-80aa-8009-07ebed2660df` |
| v1 · Cockpit · 03 Redline strobe | `98153eeb-49a6-80aa-8009-07ebed4b6c73` |
| v1 · Cockpit · 04 Drift braking | `98153eeb-49a6-80aa-8009-07ebed7444ea` |
| v1 · Notes · zones, optics, motion | `98153eeb-49a6-80aa-8009-07ef545dfd26` |

Board exports (4K frames and 1:1 envelope crops, round v1r4) are on the external drive under `D:\FH6\dashes\sapphire_mystery\boards\`.
