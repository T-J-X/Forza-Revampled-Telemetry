# Sim Input Trace

Catalog row 59 · `ClusterTheme::SimInputTrace` (config value `"SimInputTrace"`) · Motorsport category · target `concept` · Race Dash family · cockpit+hood.

Status: **in work** on branch `claude/dash-sim-input-trace` (draft PR 186). The boards and the logic are done, the plates are next; [TASK.md](TASK.md) has the state. Until the drawing code lands, `mod.rs` draws the shared under-construction frame from `common::scaffold`. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/sim_input_trace/`: `mod.rs` (the `Cluster` impl and `make`), `geom.rs` (the layout of both views), `trace.rs` (the moving chart: bins, marks, breaks), `revs.rs` (the rev rule's stages), `line.rs` (cuts a trace into short draws without a seam), `shade.rs` (the lines that shade trail braking), `reading.rs` (the number over a pedal's bar), `spec.md` (the brief), `RESEARCH.md`, this README, the rule pages `AGENTS.md`, `SKILLS.md`, `TASK.md` and `HISTORY.md`, and later `HANDOVER.md`.
- `assets/clusters/sim_input_trace/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/sim_input_trace.rs` (the hard-coat macro, the plates of all three layouts and their light sprites).
- `tests/golden/images/SimInputTrace_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Penpot
File `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · SimInputTrace` (`d7533802-800c-8041-8009-10e25c22e32a`). The boards on it, by the first part of their id and the rest per state:

| Board | Id starts with | 01 cruise | 02 build-up | 03 shift | 04 limiter, lit | 04, dark | 05 braking | 06 both pedals | fit, gear 10 | 02 with the name |
|---|---|---|---|---|---|---|---|---|---|---|
| r5.2 cockpit | `30c7f905-7ef4-8013-8009-229a` | `65a4ba22` | `671b8488` | `68168bdb` | `69ee02d5` | `6b1df18b` | `6d89394c` | `6f1b41d3` | `7070bfe2` | `716cb74c` |
| r5.2 hood | `30c7f905-7ef4-8013-8009-229a` | `7bfd3bb3` | `7d258f30` | `7e8ccd1e` | `7fbbdd0d` | `80ed0c7a` | `82055dc6` | `82f189fa` | `83e4a453` | `852e8853` |
| r5.2 compact | `30c7f905-7ef4-8013-8009-229a` | `88d1a857` | `89c4e2be` | `8adb9dc7` | `8c13afec` | `8d021e75` | `8de4b895` | `8ee4f0d4` | `90458fba` | `91791729` |
| r5.1 cockpit | `9a70d257-0afb-80e0-8009-226d5` | `07887b1` | `0fd516c` | `166fa34` | `1b9ca0e` | `2100f15` | `268e81b` | none | `2c70e23` | `31fb421` |
| r5.1 hood | `9a70d257-0afb-80e0-8009-226d5` | `377a584` | `3c85a4c` | `41e91c5` | `47777b2` | `4cb3aa8` | `52d0135` | none | `5840483` | `5d86665` |
| r5.1 compact | `e4c3ddce-1088-8023-8009-226a` | `2fbf0c97` | `3005461a` | `3048e902` | `308c1bab` | `30ce5c95` | `3112a8cd` | none | `315836ae` | `319e4b6d` |

Compact on two cars at their real size: GT-R `31e29475`, Subaru Legacy `3229518a` (same start as r5.1 compact). Pictures and generators of every round are in `D:\FH6\dashes\sim_input_trace\boards\`.

## Commands
```
cargo run --release -p preview-export -- --cluster SimInputTrace
cargo test -p fh6-clusters sim_input_trace
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster SimInputTrace --stats
```
`preview-export --cluster` writes `mockups/SimInputTrace/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges. Checks run on GitHub at each push; goldens are written and checked on lavapipe in WSL only ([docs/goldens.md](../../../../../docs/goldens.md)).

## Historical design board (drawn ahead, 2026-12-08)

This was the first round only; the current design decisions and completed review evidence are in [RESEARCH.md](RESEARCH.md) section 12.

Penpot page `07 · SimInputTrace` `d7533802-800c-8041-8009-10e25c22e32a`, round 1: 04 drift braking (cockpit) `d7533802-800c-8041-8009-10e25c56ef62`, drawn to `RESEARCH.md` §11.6. Exports: `D:\FH6\dashes\sim_input_trace\boards\`. Sent to orch-reviewers (`board`). Still to draw: the other three states and the hood layout. Penpot note: never call `penpotUtils.findShapeById` in the master file; use `penpot.currentPage.getShapeById`.
