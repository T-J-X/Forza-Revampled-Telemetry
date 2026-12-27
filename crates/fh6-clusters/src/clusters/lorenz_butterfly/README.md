# Lorenz Butterfly

Catalog row 60 · `ClusterTheme::LorenzButterfly` (config value `"LorenzButterfly"`) · Abstract category · target `concept` · Fluid / Generative family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/lorenz_butterfly/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/lorenz_butterfly/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/lorenz_butterfly.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/LorenzButterfly_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster LorenzButterfly
cargo test -p fh6-clusters lorenz_butterfly
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters lorenz_butterfly
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster LorenzButterfly --stats
```
`preview-export --cluster` writes `mockups/LorenzButterfly/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-abstract, 2026-12-08)
- Page `07 · LorenzButterfly`: `180be92d-cb84-806f-8009-07ea4d93a5c0`.
- Round 1b boards (3840 × 2160 at x 4200, each holding the 1:1 crop of the computed 4K frame at its true position), ids prefixed `1125b44b-6616-80da-8009-`: off (ρ 0.5) `10e3b31a197d`, cruise (ρ 10) `10e3b3292208`, pull (ρ 20) `10e3b3367571`, stage (ρ 26) `10e3b3454204`, limiter (ρ 28) `10e3b352a51f`, lateral (ρ 28, +0.9 g) `10e3b360acaa`, hood `10e3b36f3247`.
- Full 4K frames, crops, contact sheet and generator: `D:\FH6\dashes\lorenz_butterfly\boards\2026-12-08_round1b\`. Review request: `D:\FH6\orchestrators\reviewers\requests\20261208-1631_LorenzButterfly_board.md`.
- Layout as in `RESEARCH.md`, "Layout that is not the shared skeleton". Board proposals to decide at review: G2 (release kick of 10 units in the eye's unstable plane at ρ_H) and C3 (the upshift catch sets each point 3 units off its eye, not 0.5: computed 60 of 60 settle in their own eye for ρ 10 to 24, and the spiral lasts about 7 units at ρ 10, 27 at ρ 20, 79 at ρ 23).
