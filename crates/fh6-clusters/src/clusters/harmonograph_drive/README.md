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

## Penpot IDs

Master file "FH6 WheelDash v2 — Design System", page `07 · HarmonographDrive` (`0b0f2908-51fb-80d7-8009-10e63455f5f5`).

| Board | ID |
|---|---|
| r1 · 02 mid cruise (cockpit) | `0b0f2908-51fb-80d7-8009-10e635d102ca` |
| r2 · 02 mid cruise | `6efa5c38-1b31-802b-8009-1acf0fe15250` |
| r2 · 01 idle, N, pen lifted | `6efa5c38-1b31-802b-8009-1acf837eca68` |
| r2 · 05 first gear, build-up | `6efa5c38-1b31-802b-8009-1acf8393f7df` |
| r2 · 03a at shift | `6efa5c38-1b31-802b-8009-1acf83a7d2f6` |
| r2 · 03b limiter on | `6efa5c38-1b31-802b-8009-1acf83bc37a7` |
| r2 · 03c limiter off | `6efa5c38-1b31-802b-8009-1acf83d0441a` |
| r2 · 04 wheelspin +14% | `6efa5c38-1b31-802b-8009-1acf83e52de5` |
| r2 · sheet | `6efa5c38-1b31-802b-8009-1acf83f8f519` |
| r3 · 02 mid cruise | `b4640cf0-2f6a-807d-8009-228141dddaea` |
| r3 · 01 idle, N, pen lifted | `b4640cf0-2f6a-807d-8009-228141fe39b3` |
| r3 · 05 first gear, build-up | `b4640cf0-2f6a-807d-8009-2281421cd6a2` |
| r3 · 03a at shift | `b4640cf0-2f6a-807d-8009-2281423d33ad` |
| r3 · 03b limiter, strobe on | `b4640cf0-2f6a-807d-8009-2281425cd837` |
| r3 · 03c limiter, strobe off | `b4640cf0-2f6a-807d-8009-2281427e95a7` |
| r3 · 04 wheelspin +14% | `b4640cf0-2f6a-807d-8009-228142a25653` |
| r3 · sheet (r3.3) | `b4640cf0-2f6a-807d-8009-228142c23ea5` |
| r3 · compact 01 idle | `b4640cf0-2f6a-807d-8009-22816bed7257` |
| r3 · compact 02 cruise | `b4640cf0-2f6a-807d-8009-22816c15e92b` |
| r3 · compact 05 build-up | `b4640cf0-2f6a-807d-8009-22816c376f8e` |
| r3 · compact 03a shift | `b4640cf0-2f6a-807d-8009-22816c5ae3d8` |
| r3 · compact 03b limiter, strobe on | `b4640cf0-2f6a-807d-8009-22816c7f9e66` |
| r3 · compact 03c limiter, strobe off | `b4640cf0-2f6a-807d-8009-22816ca3aaa0` |
| r3 · compact 04 wheelspin | `b4640cf0-2f6a-807d-8009-22816ccae18d` |

The r2 frames are image fills of the 4K renders in `D:\FH6\dashes\harmonograph_drive\boards\r2\` (generator `boards\gen\hd_board_r2.mjs`). The r3 frames are image fills too, of the renders in `D:\FH6\dashes\harmonograph_drive\boards\r3\final\` (generator `boards\gen\hd_r3.py`, measures `measure_r3.py`, sheet `hd_sheet_r3.py`).
