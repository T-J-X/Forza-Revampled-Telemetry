# Star Sail Origami

Catalog row 43 · `ClusterTheme::StarSailOrigami` (config value `"StarSailOrigami"`) · Apple Vision category · target `concept` · Sci-Fi family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/star_sail_origami/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/star_sail_origami/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/star_sail_origami.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/StarSailOrigami_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster StarSailOrigami
cargo test -p fh6-clusters star_sail_origami
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters star_sail_origami
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster StarSailOrigami --stats
```
`preview-export --cluster` writes `mockups/StarSailOrigami/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-08)
Master file page `07 · StarSailOrigami` (`0b0f2908-51fb-80d7-8009-10e702043b82`), round 1, image boards at 1:1 of each envelope (sources and PNGs in `D:/FH6/dashes/star_sail_origami/boards/R1/`, drawn from RESEARCH.md 11.8.4).
Cockpit: `R1_A_idle_folded` `0b0f2908-51fb-80d7-8009-10e70af4945e`, `R1_B_corner_parallax` `0b0f2908-51fb-80d7-8009-10e70b57dd8d`, `R1_C_shift_glint` `0b0f2908-51fb-80d7-8009-10e711851ab3`, `R1_D_limiter_lock` `0b0f2908-51fb-80d7-8009-10e711f18b07`.
Hood: `R1H_A_idle_folded` `0b0f2908-51fb-80d7-8009-10e717f213f2`, `R1H_B_corner_parallax` `0b0f2908-51fb-80d7-8009-10e71856738d`, `R1H_C_shift_glint` `0b0f2908-51fb-80d7-8009-10e718b5b8a0`, `R1H_D_limiter_lock` `0b0f2908-51fb-80d7-8009-10e71916a769`.
Parallax proof: `R1_parallax_pair.png` (rest, 3° tilt, onion skin). Review request: `D:/FH6/orchestrators/reviewers/requests/20261208-1646_StarSailOrigami_board.md`; findings land in `D:/FH6/orchestrators/reviewers/out/StarSailOrigami/`.
