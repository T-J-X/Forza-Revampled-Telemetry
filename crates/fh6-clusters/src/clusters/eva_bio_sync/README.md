# EVA Bio-Sync

Catalog row 21 · `ClusterTheme::EvaBioSync` (config value `"EvaBioSync"`) · Sci-Fi category · target `concept` · Sci-Fi family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/eva_bio_sync/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/eva_bio_sync/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/eva_bio_sync.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/EvaBioSync_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster EvaBioSync
cargo test -p fh6-clusters eva_bio_sync
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters eva_bio_sync
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster EvaBioSync --stats
```
`preview-export --cluster` writes `mockups/EvaBioSync/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (ahead of the build thread, orch-sci-fi, 2026-12-08)
Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · EvaBioSync` `75ca64ea-6610-80dd-8009-10e7e5cb5cb0`, round 2 (2026-12-09: edited in place; exports `r2_*.png`), drawn from `RESEARCH.md` §11.5 and `cells.csv`:

| Board | ID |
|---|---|
| 01 idle | `75ca64ea-6610-80dd-8009-10e82adcb209` |
| 02 mid cruise | `75ca64ea-6610-80dd-8009-10e7e6081dc3` |
| 03 redline | `75ca64ea-6610-80dd-8009-10e82d6768b9` |
| 04 drift + braking | `75ca64ea-6610-80dd-8009-10e831c09070` |
| 05 strip at 87% of shift | `75ca64ea-6610-80dd-8009-10e834f0f7cb` |

The 3840 × 2160 exports and the 1:1 sheet are in `D:\FH6\dashes\eva_bio_sync\boards\`; the reference photos and `cells.csv` are under `D:\FH6\dashes\eva_bio_sync\`.
