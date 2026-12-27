# Neural Cyber Synapse

Catalog row 23 · `ClusterTheme::NeuralCyberSynapse` (config value `"NeuralCyberSynapse"`) · Sci-Fi category · target `concept` · Sci-Fi family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/neural_cyber_synapse/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/neural_cyber_synapse/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/neural_cyber_synapse.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/NeuralCyberSynapse_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster NeuralCyberSynapse
cargo test -p fh6-clusters neural_cyber_synapse
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters neural_cyber_synapse
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster NeuralCyberSynapse --stats
```
`preview-export --cluster` writes `mockups/NeuralCyberSynapse/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (ahead of the build thread, orch-sci-fi, 2026-12-01)
Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · NeuralCyberSynapse`, round 3 (2026-12-09: the round 2 boards edited in place, same ids; exports `r3_*.png`; §11.6), drawn from `RESEARCH.md` §11.5:

| Board | ID |
|---|---|
| 01 idle | `e6c95bd1-6edc-80d6-8009-07eeb4bdf81e` |
| 02 mid cruise | `e6c95bd1-6edc-80d6-8009-07ee51435c99` |
| 03 redline | `e6c95bd1-6edc-80d6-8009-07eeb72830c8` |
| 04 drift + braking | `e6c95bd1-6edc-80d6-8009-07eebaab071f` |

Round 6 (2026-12-16, build chat): the same four board ids now hold the r6 render (the non-mirrored Rall tree, RESEARCH §11.9, Lead · Design PASS) as an image fill, with the r5 vectors kept in a hidden group; boards renamed "· round 6". Sources `boards\r6_src\`.

The 3840 × 2160 exports and the 1:1 crops are in `D:\FH6\dashes\neural_cyber_synapse\boards\`; the reference photos are in `D:\FH6\dashes\neural_cyber_synapse\references\`.
