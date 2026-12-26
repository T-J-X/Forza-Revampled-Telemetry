# Twin Dial Charm

Catalog row 74 · `ClusterTheme::TwinDialCharm` (config value `"TwinDialCharm"`) · Retro category · target `inspired` · Classic Analog family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/twin_dial_charm/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, the rule files `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`, and any private submodules.
- `assets/clusters/twin_dial_charm/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/twin_dial_charm.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/TwinDialCharm_*.png` and `TwinDialCharm_hood_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools, the shared G-force charm) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster TwinDialCharm
cargo test -p fh6-clusters twin_dial_charm
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters twin_dial_charm
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster TwinDialCharm --stats
```
`preview-export --cluster` writes `mockups/TwinDialCharm/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges. Goldens are written and checked on lavapipe only, on GitHub or in WSL ([docs/goldens.md](../../../../../docs/goldens.md)).

## Recovered branch checkpoint (historical, not an active ruling)

The current task and latest review rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; earlier completion claims refer only to those earlier research or board stages, and no new visual acceptance is implied.

### Recovered section 1

````markdown
`preview-export --cluster` writes `mockups/TwinDialCharm/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges. Goldens are written and checked on lavapipe in WSL only ([docs/goldens.md](../../../../../docs/goldens.md)).

## Board

| What | Where |
|---|---|
| Penpot file | `FH6 WheelDash v2 — Design System.` (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`) |
| Page | `07 · TwinDialCharm` |
| Board r2 (R0) | `TwinDialCharm · R0 board r2`, id `8ec33d86-e388-8030-8009-19c15c8771b1`, 3500×4840 |
| Board r2.1 (R0 condition) | `TwinDialCharm · R0 board r2.1 · charm hull ±28°`, id `9ebac1f5-b2a4-8051-8009-1ab75c114213`, 1600×1980: the CH2 hull check at ±28° and the charm tilt fix; export `D:\FH6\dashes\twin_dial_charm\boards\r2_1_board.png` |
| Export | `D:\FH6\dashes\twin_dial_charm\boards\r2_board.png`; the 4K state frames and their envelope crops are in `boards\r2\png\` and `boards\r2\crops\` |

The board shows the four review states in both views at 1:1 (cockpit envelope 1440×560, hood 1760×400), TJX's reference, the goldens-and-siblings sheet, the centre LCD pages, the charm hull and lane, the Retro OSD keys, the rev-device stages and the glance gates.
````
