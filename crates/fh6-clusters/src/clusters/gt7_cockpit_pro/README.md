# GT7 Cockpit Pro

Catalog row 55 · `ClusterTheme::Gt7CockpitPro` (config value `"Gt7CockpitPro"`) · Motorsport category · target `inspired` · Modern Digital 2027 family · cockpit.

Status: **built** (build #22, catalog row 55): the cockpit meter of `mod.rs`, its Blender plate `assets/clusters/gt7_cockpit_pro/plate_0..2.png` and four goldens; the closing review and the six-lead panel are in `HANDOVER.md`. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/gt7_cockpit_pro/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/gt7_cockpit_pro/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/Gt7CockpitPro_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster Gt7CockpitPro
cargo test -p fh6-clusters gt7_cockpit_pro
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters gt7_cockpit_pro
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster Gt7CockpitPro --stats
```
`preview-export --cluster` writes `mockups/Gt7CockpitPro/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-motorsport, 2026-12-01)
Penpot page `07 · Gt7CockpitPro` `89e7ff4a-05a5-8099-8009-07fe88071c93`, round 10 (2026-12-08; arch gate passed in all four states; exports `r10_01`, `r10_02`, `r9_03`, `r9_04`). The pod's frosted Liquid Glass over forged carbon (TJX, 2026-12-09) and the alert LEDs' red cores came after round 10 and are on no board export (`HANDOVER.md`): 01 idle `75ca64ea-6610-80dd-8009-1143cda633a9`, 02 mid cruise `89e7ff4a-05a5-8099-8009-07fe88290636`, 03 redline strobe (on phase) `89e7ff4a-05a5-8099-8009-08003061ffd2`, 04 drift braking `89e7ff4a-05a5-8099-8009-0800307ff851`. Each board is the 1440 x 560 cockpit envelope at 4K scale. Exports and the comparison sheet with GT7 and `Gt7HoodPro`: `D:\FH6\dashes\gt7_cockpit_pro\boards\`. Spec and reasons: `RESEARCH.md` §11.4 (the board moved the pod and readout 33 px down and narrowed the tile to 100 x 92 at (960, 175) to keep the arch clear). Sent to orch-reviewers as a `board` request; its findings land in `D:\FH6\dashes\gt7_cockpit_pro\boards\<round>\review_orch-reviewers\`.

Penpot note for the build thread: never call `penpotUtils.findShapeById` in this 35-page file (it walks every page and times out); find shapes from `penpot.currentPage.root`.
