# Solaris Warp Core

Catalog row 24 · `ClusterTheme::SolarisWarpCore` (config value `"SolarisWarpCore"`) · Sci-Fi category · target `concept` · Sci-Fi family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/solaris_warp_core/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/solaris_warp_core/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/solaris_warp_core.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/SolarisWarpCore_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster SolarisWarpCore
cargo test -p fh6-clusters solaris_warp_core
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters solaris_warp_core
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster SolarisWarpCore --stats
```
`preview-export --cluster` writes `mockups/SolarisWarpCore/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (ahead of the build thread, orch-sci-fi, 2026-12-01)
Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · SolarisWarpCore` `e6c95bd1-6edc-80d6-8009-07f05392ce4c`, round 5 (2026-12-16: edited in place after Lead · Design's pod-strip ruling; the strip is gone, the arc is the rev counter with a keystone strobe; exports `r5_*.png`), drawn from `RESEARCH.md` §11:

| Board | ID |
|---|---|
| 01 idle | `e6c95bd1-6edc-80d6-8009-07f0a604cf51` |
| 02 mid cruise | `e6c95bd1-6edc-80d6-8009-07f053d58913` |
| 03 redline = limiter on-frame | `e6c95bd1-6edc-80d6-8009-07f0a9f0d228` |
| 04 drift + braking | `e6c95bd1-6edc-80d6-8009-07f0ade96d22` |
| 05 build-up (arc fills outside-in) | `e48fa74d-3e3f-80df-8009-1afa1fd58d51` |
| 06 shift (arc closed, keystone dark) | `e48fa74d-3e3f-80df-8009-1afa201c2131` |
| 07 limiter off-frame (keystone ember) | `e48fa74d-3e3f-80df-8009-1afa205a4d22` |

The 3840 × 2160 exports and the 1:1 crops are in `D:\FH6\dashes\solaris_warp_core\boards\`; the reference photos are in `D:\FH6\dashes\solaris_warp_core\references\`.
