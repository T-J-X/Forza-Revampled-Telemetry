# Bionic Spaceframe

Catalog row 39 · `ClusterTheme::BionicSpaceframe` (config value `"BionicSpaceframe"`) · Hypercar category · target `inspired` · Race Dash family · cockpit.

Status: **in build** (draft pull request [167](https://github.com/T-J-X/Forza-Revampled-Telemetry/pull/167)): the dash is written, its rendered casting (plate v3) is next, and nothing is on `main` yet. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Penpot
Page `07 · BionicSpaceframe` (`aafb1b1d-d2ca-802d-8009-07f572d0ae3d`) in the master file that `docs/design/PENPOT.md` names. Board v3.2 of 2026-12-22 (`boards\v3.2\` in the dash's folder): board v3, which passed R0 on 2026-12-16, with its lettering, its print and the tyres' light set by measurement:

| Board | ID |
|---|---|
| `v3.2 · 01_idle` | `afac8211-ea1e-801e-8009-22722db1e708` |
| `v3.2 · 02_build_up` | `afac8211-ea1e-801e-8009-22723442364e` |
| `v3.2 · 03_shift` | `afac8211-ea1e-801e-8009-22723a490764` |
| `v3.2 · 04_limiter` | `afac8211-ea1e-801e-8009-22724104c71a` |
| `v3.2 · 04b_limiter_off` | `afac8211-ea1e-801e-8009-22724717768c` |
| `v3.2 · 05_drift_braking` | `afac8211-ea1e-801e-8009-22724e7287b6` |
| `v3.2 · 06_upshift_glint` | `afac8211-ea1e-801e-8009-227254b7a85d` |
| `v3.2 · 07_zen` | `afac8211-ea1e-801e-8009-22725ac11a43` |
| `v3.2 · 08_logo_name` | `afac8211-ea1e-801e-8009-22726099041e` |
| `v3.2 · 09_top_speed` | `4df2bf30-b771-8052-8009-229307a26094` |
| `v3.2 · 10_reverse` | `4df2bf30-b771-8052-8009-22930ef1bc57` |
| `v3.2 · spec` | `afac8211-ea1e-801e-8009-227265ef19da` |

The six boards above them are the first round's (`render v1`). Each v3.2 board shows its state as an image, with the live layer's vectors in a hidden group.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/bionic_spaceframe/`: `mod.rs` (the `Cluster` impl and `make`), `geom.rs`, `hardware.rs`, `motion.rs`, `readouts.rs`, `spec.md` (the brief), this README, `RESEARCH.md`, `HANDOVER.md`, and the thread's rule files (`AGENTS.md`, `SKILLS.md`, `TASK.md`, `HISTORY.md`).
- `assets/clusters/bionic_spaceframe/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/bionic_spaceframe.rs` (the casting).
- `tests/golden/images/BionicSpaceframe_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster BionicSpaceframe
cargo test -p fh6-clusters bionic_spaceframe
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters bionic_spaceframe
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster BionicSpaceframe --stats
```
`preview-export --cluster` writes `mockups/BionicSpaceframe/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
