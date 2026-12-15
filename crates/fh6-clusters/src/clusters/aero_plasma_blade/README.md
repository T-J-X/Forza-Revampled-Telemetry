# Aero Plasma Blade

Catalog row 25 · `ClusterTheme::AeroPlasmaBlade` (config value `"AeroPlasmaBlade"`) · Sci-Fi category · target `concept` · Sci-Fi family · hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/aero_plasma_blade/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/aero_plasma_blade/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/aero_plasma_blade.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/AeroPlasmaBlade_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AeroPlasmaBlade
cargo test -p fh6-clusters aero_plasma_blade
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters aero_plasma_blade
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AeroPlasmaBlade --stats
```
`preview-export --cluster` writes `mockups/AeroPlasmaBlade/`: the 4 review states at 4K (hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (ahead of the build thread, orch-sci-fi, 2026-12-08)
Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · AeroPlasmaBlade` `d7533802-800c-8041-8009-10e34cd24b70`, round 3 (2026-12-09: edited in place, same ids; exports `r3_*.png`; §11.9, §11.10), drawn from `RESEARCH.md` §11.8:

| Board | ID |
|---|---|
| hood 01 idle | `d7533802-800c-8041-8009-10e3944a15d6` |
| hood 02 mid cruise | `d7533802-800c-8041-8009-10e34d0f5c71` |
| hood 03 redline | `d7533802-800c-8041-8009-10e39a2f11fa` |
| hood 04 drift + braking | `d7533802-800c-8041-8009-10e3a3c45eac` |
| hood 02 over a daylight sky (keyline check) | `d7533802-800c-8041-8009-10e3ab5d2a39` |

The 3840 × 2160 exports and the 1:1 sheet are in `D:\FH6\dashes\aero_plasma_blade\boards\`; the reference photos are in `D:\FH6\dashes\aero_plasma_blade\references\`.
