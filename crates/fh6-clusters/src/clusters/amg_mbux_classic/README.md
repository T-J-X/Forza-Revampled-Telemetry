# AMG MBUX Classic

Catalog row 61 · `ClusterTheme::AmgMbuxClassic` (config value `"AmgMbuxClassic"`) · Supercar category · target `recreation` · Modern Digital 2027 family · cockpit.

Status: **in build** (board v4.1, 2026-12-23; see [TASK.md](TASK.md)). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## What it shows
The Classic menu of the AMG driver display, laid out after TJX's own twin-gauge picture. The left dial is the speedometer with the digital speed in it, the right one the rev counter with the gear in it. Each stands in a machined rim with a well under it. A needle of glowing red runs in each, throws its light on the rim and leaves the hairlines behind it lit. A rod of light in the foot of a rim is a gauge: fuel on the left, the hottest tyre on the right. Between the dials, on an open page between two thin lines, stand this car's trip, `P R N D` and the logo of the car being driven, or the driver's own name. One dark landscape runs on behind all of it, under black cover glass in a satin metal frame. The OSD's housing switch takes that frame away; the dials keep their rims.

The rev limiter is part of the rev counter's scale. The red zone brightens in three steps and turns into one hot block at the shift point, with a warm bar under the gear. On the limiter these step back, and one small block just past the limiter is the only part that flashes.

## Board
Penpot page `07 · AmgMbuxClassic` (`7d82493a-995e-805c-8009-10eb782df0e5`), boards named "IN FORCE" (the older ones say "superseded"):

| Board | ID |
|---|---|
| v4.1, thirteen states, 1:1 crops | `be03668a-ecdc-80bc-8009-235d33d6b642` |
| v4.1, the same with the outside frame off | `be03668a-ecdc-80bc-8009-235d38c55c12` |
| v4.1, the gauges' ends beside the real car | `be03668a-ecdc-80bc-8009-235d3b5abafb` |
| v4.1, 02 cruise, 4K | `be03668a-ecdc-80bc-8009-235d3f75b1fa` |
| v4.1, 02 cruise, frame off, 4K | `be03668a-ecdc-80bc-8009-235d42d3cdc6` |
| v4.1, 04 shift point, 4K | `be03668a-ecdc-80bc-8009-235d45c5f8a7` |
| v4.1, 05 limiter with the block lit, 4K | `be03668a-ecdc-80bc-8009-235d4891f25c` |
| v4.0, the real car and the board at one scale | `3cd18935-b5d6-8016-8009-234b3768096f` |
| v4.0, beside TJX's film | `3cd18935-b5d6-8016-8009-234b3aa1df40` |
| v4.0, over a dimmed display | `3cd18935-b5d6-8016-8009-234b3e0f36ba` |
| v4.0, over a dimmed display, frame off | `3cd18935-b5d6-8016-8009-234b42debb34` |
| v3.7, compact layout | `402b7edb-e1fa-8012-8009-22d32c3b4b2e` |

The same pictures and their generators are in `D:\FH6\dashes\amg_mbux_classic\boards\v4_1\`, `boards\v4_0\` and `boards\v3_7\`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_mbux_classic/`: `mod.rs` (the `Cluster` impl and `make`), `geom.rs`, `lights.rs`, `hands.rs`, `page.rs`, `draw.rs`, `plates.rs` (the rendered display and the needles), `spec.md` (the brief) and this README.
- `assets/clusters/amg_mbux_classic/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_mbux_classic.rs` with its folder (its plates: the display in its frame and without it, the needle, the needle's light).
- Its frame in `crates/fh6-clusters/src/housing.rs` and its row in `crates/fh6-clusters/src/binnacle.rs`.
- `tests/golden/images/AmgMbuxClassic_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AmgMbuxClassic
cargo test -p fh6-clusters amg_mbux_classic
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxClassic --stats
```
`preview-export --cluster` writes `mockups/AmgMbuxClassic/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

The goldens are written and checked only with lavapipe, on GitHub or in WSL: [docs/goldens.md](../../../../../docs/goldens.md).
