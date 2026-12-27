# T.50 Floodlit

Catalog row 63 · `ClusterTheme::T50Floodlit` (config value `"T50Floodlit"`) · Hypercar category · target `inspired` · Classic Analog family · cockpit.

Status: **in work**, on `claude/t50-floodlit` (PR 142). It draws board v5; what is done and what comes next is in [TASK.md](TASK.md). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## What it is
One deep round dial that makes no light of its own, after the rev counter of the Gordon Murray T.50. Six lamps hidden under the rim flood its turned metal face, and the needle throws two computed shadows. As the shift point comes, the lamps turn from blue to amber, from the top down, and at the shift point all six jump to gold on one frame. On the limiter the wall burns red and one window at 12 o'clock strobes white. Speed and tyre temperatures stand on the left screen, G and power on the right, both under navy leather.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/t50_floodlit/`: `mod.rs` (the `Cluster` impl and `make`), `motion.rs` (needle, lamps, limiter), `scale.rs`, `dial.rs`, `hardware.rs`, `panels.rs` and `screens.rs` (what the two screens show), and the pages: `AGENTS.md`, `SKILLS.md`, `TASK.md`, `HISTORY.md`, `RESEARCH.md`, `spec.md` (the brief), `HANDOVER.md`.
- `assets/clusters/t50_floodlit/` (with its own `ASSETS.md`), and the recipe that makes it: `tools/asset-forge/src/recipes/t50_floodlit.rs` with its folder `t50_floodlit/`.
- `tests/golden/images/T50Floodlit_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster T50Floodlit
cargo test -p fh6-clusters t50_floodlit
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster T50Floodlit --stats
```
The goldens are written and checked on lavapipe only, never on the card ([docs/goldens.md](../../../../../docs/goldens.md)).

`preview-export --cluster` writes `mockups/T50Floodlit/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board
Page `07 · T50Floodlit` (`aafb1b1d-d2ca-802d-8009-07f1f044fdf7`) in the master file. **Board v5 final (2026-12-22) is the one the dash follows**: R0 PASS, then Lead · Design's five photo answers and their four changes of stage 4. Source, 4K renders and every check: `D:\FH6\dashes\t50_floodlit\boards\v5\p42\`. The ids share the prefix `a0034bd7-29b7-8054-8009-`.

| Board v5 final | ID ends in |
|---|---|
| Cockpit 01 idle, 02 mid cruise, 03 build-up | `22c79c3d7613`, `22c79efe8b26`, `22c7a18cc585` |
| Cockpit 04 shift, 05 limiter, 05b limiter's dark half | `22c7a43413b4`, `22c7a6ca8c5f`, `22c7a9aba0e8` |
| Cockpit 06 drift and braking, 07 the T.50's own scale | `22c7ac687849`, `22c7aef34ac5` |
| Compact 1200 x 540: 02 mid cruise, 04 shift, 05 limiter, 07 the T.50's scale | `22c7b16e0ff8`, `22c7b3d0b668`, `22c7b5eeca62`, `22c7b8156b12` |
| Notes | `22c7c959796e` |
| Materials, twelve parts with their light (below the frames) | `5cf7d42c-e551-80a4-8009-22fc1b919097` |

### Older boards
Board v1 (drawn ahead by orch-hypercar, 2026-12-01): one floodlit tube rev counter between two low panes, after the T.50's real dial (step 1 is in `RESEARCH.md`, "Step 1 completed ahead").

| Board | ID |
|---|---|
| Render, cockpit, 01 idle | `aafb1b1d-d2ca-802d-8009-07f1f1ee6144` |
| Render, cockpit, 02 mid cruise | `aafb1b1d-d2ca-802d-8009-07f1f318c6b8` |
| Render, cockpit, 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f1f4847281` |
| Render, cockpit, 04 drift braking | `aafb1b1d-d2ca-802d-8009-07f1f6450d21` |
| Notes (layout, light and shadow, departures) | `aafb1b1d-d2ca-802d-8009-07f1f659cd98` |

The board's vector source (`gen.mjs`), its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\t50_floodlit\boards\v1\`.

Board v2 (2026-12-08, after a pre-review of v1): `0b0f2908-51fb-80d7-8009-10e7c42e5df3` (01 idle), `…10e7c56fc385` (02 mid cruise), `…10e7c6b9174d` (03 redline strobe), `…10e7c7f1e4a1` (04 drift braking), notes `…10e7c80c6a92`; renders and source in `D:\FH6\dashes\t50_floodlit\boards\v2\`.

Board v3 (2026-12-09, after orch-reviewers held v2 for plates): renders, guides and checks in `D:\FH6\dashes\t50_floodlit\boards\v3\` (Penpot page when a writer is free).
