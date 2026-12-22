# AMG MBUX Classic

Catalog row 61 · `ClusterTheme::AmgMbuxClassic` (config value `"AmgMbuxClassic"`) · Supercar category · target `recreation` · Modern Digital 2027 family · cockpit.

Status: **in build** (board v3.9, 2026-12-22; see [TASK.md](TASK.md)). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## What it shows
The Classic menu of the AMG driver display, laid out after TJX's own twin-gauge picture. The left dial is the speedometer with the digital speed in it, the right one the rev counter with the gear in it. A needle of red light runs in each and leaves the hairlines behind it glowing. The open foot of a ring holds a gauge: fuel on the left, the hottest tyre on the right. Between the dials, on an open page between two thin lines, stand this car's trip, `P R N D` and the logo of the car being driven, or the driver's own name. One dark landscape runs on behind all of it.

The rev limiter is part of the rev counter's scale. The red zone brightens in three steps and turns into one hot block at the shift point, with a warm bar under the gear. On the limiter these step back, and one small block just past the limiter is the only part that flashes.

## Board
Penpot page `07 · AmgMbuxClassic` (`7d82493a-995e-805c-8009-10eb782df0e5`), boards named "IN FORCE" (the older ones say "superseded"):

| Board | ID |
|---|---|
| v3.9, thirteen states, 1:1 crops | `dd59a9c9-56df-80f9-8009-22f3e879a113` |
| v3.9, the mirror floor beside the real car | `dd59a9c9-56df-80f9-8009-22f3eb097c2f` |
| v3.9, 01 at rest, 4K | `dd59a9c9-56df-80f9-8009-22f3f53eec68` |
| v3.9, 02 cruise, 4K | `dd59a9c9-56df-80f9-8009-22f3ed999f60` |
| v3.9, 04 shift point, 4K | `dd59a9c9-56df-80f9-8009-22f3f026cc4a` |
| v3.9, 05 limiter with the block lit, 4K | `dd59a9c9-56df-80f9-8009-22f3f2b4de13` |
| v3.9, 10 tenth gear, 4K | `3029ee74-90de-8086-8009-22f8b19f1dc0` |
| v3.9, the tenth gear, old and new size | `3029ee74-90de-8086-8009-22f8b4305ec0` |
| v3.8, the labels beside the real car | `4f66df6a-168a-8020-8009-22f07547a98b` |
| v3.7, the ring beside the real car | `402b7edb-e1fa-8012-8009-22d33081b5f9` |
| v3.7, compact layout | `402b7edb-e1fa-8012-8009-22d32c3b4b2e` |

The same pictures and their generators are in `D:\FH6\dashes\amg_mbux_classic\boards\v3_9\`, `boards\v3_8\` and `boards\v3_7\`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_mbux_classic/`: `mod.rs` (the `Cluster` impl and `make`), `geom.rs`, `lights.rs`, `hands.rs`, `page.rs`, `draw.rs`, `spec.md` (the brief) and this README.
- `assets/clusters/amg_mbux_classic/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_mbux_classic.rs` (its plates: ring, two dial faces, the page's landscape).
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
