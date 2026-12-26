# Harmonograph Drive

Catalog row 48 · `ClusterTheme::HarmonographDrive` (config value `"HarmonographDrive"`) · Psychedelic category · target `concept` · Fluid / Generative family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/harmonograph_drive/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/harmonograph_drive/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/harmonograph_drive.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/HarmonographDrive_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster HarmonographDrive
cargo test -p fh6-clusters harmonograph_drive
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters harmonograph_drive
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster HarmonographDrive --stats
```
`preview-export --cluster` writes `mockups/HarmonographDrive/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot boards drawn ahead (orch-psychedelic)
Page `07 · HarmonographDrive` (id 0b0f2908-51fb-80d7-8009-10e63455f5f5), board "02 · mid cruise (cockpit)" id 0b0f2908-51fb-80d7-8009-10e635d102ca, round 1 (2026-12-08); exports in `D:\FH6\dashes\harmonograph_drive\boards\`, review request `D:\FH6\orchestrators\reviewers\requests\20261208-1645_HarmonographDrive_board.md`. The build thread starts from this board and its findings.
