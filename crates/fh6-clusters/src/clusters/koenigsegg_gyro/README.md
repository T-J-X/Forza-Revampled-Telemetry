# Koenigsegg Gyro

Catalog row 11 · `ClusterTheme::KoenigseggGyro` (config value `"KoenigseggGyro"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/koenigsegg_gyro/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/koenigsegg_gyro/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/koenigsegg_gyro.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/KoenigseggGyro_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster KoenigseggGyro
cargo test -p fh6-clusters koenigsegg_gyro
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters koenigsegg_gyro
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster KoenigseggGyro --stats
```
`preview-export --cluster` writes `mockups/KoenigseggGyro/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Board v2 (orch-hypercar, 2026-12-09)
Drawn offline as SVG (generator `gen2.mjs`) in `D:\FH6\dashes\koenigsegg_gyro\boards\v2\`, with the checks in `check\`. Exported states: variant A (frame clamped to +-4 degrees, W 660) has four states (01 idle, 02 mid cruise, 03 redline strobe, 04 drift braking); variant B (life size, W 464, free turn to +-25 degrees) has two (02 and 04). `spec.md` and `RESEARCH.md` ("Board v2 and its departures") describe it. It is not yet in Penpot.

## Penpot board v1 (drawn ahead by orch-hypercar, 2026-12-01)
Page `07 · KoenigseggGyro` (`aafb1b1d-d2ca-802d-8009-07f32968a772`) in the master file. Board v1 recreates the Jesko SmartCluster from the reference photos (step 1 is in `RESEARCH.md`, "Step 1 completed ahead"). Variant A (recommended: large frame, tilt clamped to ±4°, steering read by the pointer split) has all four states; variant B (life size, frame turns freely to ±25°) has two (02 and 04), for the size decision at the direction check. The v1 generator also wrote B SVGs for 01 and 03, which were never rendered or put on the board.

| Board | ID |
|---|---|
| A, cockpit, 01 idle | `aafb1b1d-d2ca-802d-8009-07f335f12638` |
| A, cockpit, 02 mid cruise | `aafb1b1d-d2ca-802d-8009-07f33f63279e` |
| A, cockpit, 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f34922775b` |
| A, cockpit, 04 drift braking | `aafb1b1d-d2ca-802d-8009-07f357410420` |
| B, cockpit, 02 mid cruise (life size) | `aafb1b1d-d2ca-802d-8009-07f36255e2e3` |
| B, cockpit, 04 drift braking (life size) | `aafb1b1d-d2ca-802d-8009-07f36d4c0e7b` |
| Notes | `aafb1b1d-d2ca-802d-8009-07f36d62c6c7` |

The board's vector source (`gen.mjs`), its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\koenigsegg_gyro\boards\v1\`.
