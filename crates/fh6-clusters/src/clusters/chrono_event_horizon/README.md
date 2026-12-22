# Chrono Event Horizon

Catalog row 22 · `ClusterTheme::ChronoEventHorizon` (config value `"ChronoEventHorizon"`) · Sci-Fi category · target `concept` · Sci-Fi family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/chrono_event_horizon/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/chrono_event_horizon/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/chrono_event_horizon.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ChronoEventHorizon_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ChronoEventHorizon
cargo test -p fh6-clusters chrono_event_horizon
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters chrono_event_horizon
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ChronoEventHorizon --stats
```
`preview-export --cluster` writes `mockups/ChronoEventHorizon/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (ahead of the build thread, orch-sci-fi, 2026-12-01)
Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · ChronoEventHorizon` `e6c95bd1-6edc-80d6-8009-07e27403bf4a`, round 2 (78°, 1100 × 220 disk; round 3 follows the review and `RESEARCH.md` §11's 84° geometry):

| Board | ID |
|---|---|
| 01 idle | `e6c95bd1-6edc-80d6-8009-07e846515508` |
| 02 mid cruise | `e6c95bd1-6edc-80d6-8009-07e6da59fdeb` |
| 03 redline | `e6c95bd1-6edc-80d6-8009-07e84bce9e9b` |
| 04 drift + braking | `e6c95bd1-6edc-80d6-8009-07e852585344` |

The 3840 × 2160 exports and the 1:1 envelope crops are in `D:\FH6\dashes\chrono_event_horizon\boards\`; the reference photos are in `D:\FH6\dashes\chrono_event_horizon\references\`.

**Round 3 (current), 2026-12-01:** page `07 · ChronoEventHorizon r3` `dc972159-1a02-805c-8009-07f74c4138a6`, six boards named `Chrono r3 · 01 idle` … `Chrono r3 · 06 strip stages: 95% of shift` (02 mid cruise `dc972159-1a02-805c-8009-07f806b78fd5`), drawn from `RESEARCH.md` §12. Exports in `D:\FH6\dashes\chrono_event_horizon\boards\r3_*.png`. Opening the round 2 page dropped two writer tabs on 2026-12-01; the Penpot monitor later traced writer hangs to `penpotUtils.findShapeById`, so the page may open fine with page-local lookups, but round 3 is the current board.

**Round 5 (current), 2026-12-08:** page `07 · ChronoEventHorizon r5` `75ca64ea-6610-80dd-8009-10e63da64bec`; boards 01 `75ca64ea-6610-80dd-8009-10e6a0cfc65a`, 02 `75ca64ea-6610-80dd-8009-10e63de09ee4`, 03 `75ca64ea-6610-80dd-8009-10e6a53be50e`, 04 `75ca64ea-6610-80dd-8009-10e6ad955ac9`, 05 (86% of shift) `75ca64ea-6610-80dd-8009-10e6b708dc1f`, 06 (95%) `75ca64ea-6610-80dd-8009-10e6c08fb62a`. Exports `D:\FH6\dashes\chrono_event_horizon\boards\r5_*.png`. Decisions in `RESEARCH.md` §12, §12.1, §12.2.

**Round 9 (current), 2026-12-09:** labels to the static cap (page `07 · ChronoEventHorizon r9`, same ids); exports `r9_*.png`; §12.6.

**Round 8, 2026-12-09:** exports `r8_*.png`; §12.5.

**Round 7, 2026-12-08:** the round 6 boards edited in place (page then `07 · ChronoEventHorizon r7`, same ids); exports `D:FH6dashesrono_event_horizonboards7_*.png`, sheet `r7_sheet_cockpit_envelope_1x.png`; decisions `RESEARCH.md` §12.4. Round 6 exports stay in `r6_*.png`.

**Round 6, 2026-12-08:** page `07 · ChronoEventHorizon r6` `75ca64ea-6610-80dd-8009-10f7628f3b8a`; boards 01 `75ca64ea-6610-80dd-8009-10f7f20f2e09`, 02 `75ca64ea-6610-80dd-8009-10f7c051f950`, 03 `75ca64ea-6610-80dd-8009-10f7f63f822b`, 04 `75ca64ea-6610-80dd-8009-10f802002b0f`, 05 `75ca64ea-6610-80dd-8009-10f809c3bfa9`, 06 `75ca64ea-6610-80dd-8009-10f812eecac0`. Exports `D:\FH6\dashes\chrono_event_horizon\boards\r6_*.png`; decisions `RESEARCH.md` §12.3.
