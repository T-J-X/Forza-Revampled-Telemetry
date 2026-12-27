# Arc Ladder Cascade

Catalog row 44 · `ClusterTheme::ArcLadderCascade` (config value `"ArcLadderCascade"`) · Sci-Fi category · target `concept` · Sci-Fi family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/arc_ladder_cascade/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/arc_ladder_cascade/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/arc_ladder_cascade.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ArcLadderCascade_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ArcLadderCascade
cargo test -p fh6-clusters arc_ladder_cascade
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters arc_ladder_cascade
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ArcLadderCascade --stats
```
`preview-export --cluster` writes `mockups/ArcLadderCascade/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (ahead of the build thread, orch-sci-fi, 2026-12-08)
Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · ArcLadderCascade` `75ca64ea-6610-80dd-8009-10ea332837b6`, round 2 (2026-12-09: edited in place; exports `r2_*.png`), drawn from `RESEARCH.md` §11:

| Board | ID |
|---|---|
| 01 idle | `75ca64ea-6610-80dd-8009-10ea6c42e314` |
| 02 mid cruise | `75ca64ea-6610-80dd-8009-10ea335c64d8` |
| 03 redline | `75ca64ea-6610-80dd-8009-10ea6e952ce7` |
| 04 drift + braking, clutch in | `75ca64ea-6610-80dd-8009-10ea7259c2b8` |
| 05 upshift cascade frame | `75ca64ea-6610-80dd-8009-10ea748a4676` |

The 3840 × 2160 exports and the 1:1 sheet are in `D:\FH6\dashes\arc_ladder_cascade\boards\`; the reference photos are in `D:\FH6\dashes\arc_ladder_cascade\references\`.
