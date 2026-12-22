# AMG MBUX Supersport

Catalog row 49 · `ClusterTheme::AmgMbuxSupersport` (config value `"AmgMbuxSupersport"`) · Supercar category · target `recreation` · Modern Digital 2027 family · cockpit.

Status: **built** (board v5, 2026-12-01; first built on board v4, 2026-11-29): the 1:1 Supersport tunnel with the Blender relief, ComfyUI hills, plasma ribbons, fire walls and the rolling gear strip. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_mbux_supersport/`: `mod.rs` (the `Cluster` impl and `make`), `geom.rs` (the zone table, the rev scale map, torque from power), `spec.md` (the brief), `RESEARCH.md`, this README and `HANDOVER.md`.
- `assets/clusters/amg_mbux_supersport/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_mbux_supersport.rs` (ComfyUI hills, Blender tunnel relief).
- `tests/golden/images/AmgMbuxSupersport_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AmgMbuxSupersport
cargo test -p fh6-clusters amg_mbux_supersport
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_supersport
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxSupersport --stats
```
`preview-export --cluster` writes `mockups/AmgMbuxSupersport/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board
The limiter look (2026-12-22): page `08 · Limiter look` (`0fb0b58c-a947-8078-8009-22c579893d43`) of the same file, board `AmgMbuxSupersport · limiter look r1` (`0fb0b58c-a947-8078-8009-22c59d20ca38`).

Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · AmgMbuxSupersport` (`347e5ae2-9e0b-80b1-8009-039ab96ca3ef`). Board v1 (2026-11-28, a 1:1 measure of the real blue Supersport plus the elevated notes):

| Board | ID |
|---|---|
| v1 · 01 idle | `347e5ae2-9e0b-80b1-8009-039d00b23109` |
| v1 · 02 mid cruise | `347e5ae2-9e0b-80b1-8009-039d3565c1ab` |
| v1 · 03 redline strobe | `347e5ae2-9e0b-80b1-8009-039d38b57107` |
| v1 · 04 drift braking | `347e5ae2-9e0b-80b1-8009-039d3c31af94` |
| v1 · 05 motion notes | `347e5ae2-9e0b-80b1-8009-039d8eb1d71c` |

Board v2 (2026-11-28): thick fire jets shot from the tunnel-end mesh, the real blue brightness, subtler hills and gear, a bolder speed (TJS 09:12).

| Board | ID |
|---|---|
| v2 · 01 idle | `347e5ae2-9e0b-80b1-8009-03a02ede3ed6` |
| v2 · 02 mid cruise | `347e5ae2-9e0b-80b1-8009-03a0327b599f` |
| v2 · 03 redline strobe | `347e5ae2-9e0b-80b1-8009-03a03648412d` |
| v2 · 04 drift braking | `347e5ae2-9e0b-80b1-8009-03a03a859dc7` |

Board v3 (2026-11-28 09:55): no upshift strip, flame edges on the rev line and the floor edge, the speed in front with an extrude and shadow, the gear set back in the haze (TJS 09:52). Open item for the next pass: the real flame is a smooth plasma ribbon that swells and pinches, while v3 draws it as a spiky edge (RESEARCH.md, "Board v3 notes", item 2).

| Board | ID |
|---|---|
| v3 · 01 idle | `347e5ae2-9e0b-80b1-8009-03a8ee595be1` |
| v3 · 02 mid cruise | `347e5ae2-9e0b-80b1-8009-03a8f3c502fe` |
| v3 · 03 redline strobe | `347e5ae2-9e0b-80b1-8009-03a8f93273e6` |
| v3 · 04 drift braking | `347e5ae2-9e0b-80b1-8009-03a8ff2f2124` |

Exports (PNG and SVG) are in the Drive masters folder `amg_mbux_supersport/board_v1/`, `board_v2/` and `board_v3/`.

Board v4 (2026-11-29): regenerated 1:1 from the real display (geometry measured on the frontal SL 55 photo at scale 0.92, the same numbers as `geom.rs`). TJX on 2026-11-29: "the design is close but research more yesterday you had it 1 for 1 but even better", then "you are so close genius". It brings back the vivid blue tunnel, the lit floor, the horn-shaped walls and the halftone jets, and adds the plasma ribbon, sparks, load-lit hills, a g-driven horizon, the large orange gear with its rolling three-gear strip (from the driving frames), and the motion board.

| Board | ID |
|---|---|
| v4 · 01 idle | `10456061-031e-800e-8009-04d5feb30265` |
| v4 · 02 mid cruise | `10456061-031e-800e-8009-04d605004fda` |
| v4 · 03 redline | `10456061-031e-800e-8009-04d60ff30bbb` |
| v4 · 04 drift braking | `10456061-031e-800e-8009-04d61b2b1971` |
| v4 · 05 motion and signature moments | `10456061-031e-800e-8009-04d6ceaee8d1` |

Board v5 (2026-12-01, current): v4 plus the direction-check round: the dark interior and lit cyan rim, the dot screens on the walls and the floor, the feathered top, the red gate always lit and drawn over the walls, streak sparks, brighter values and the orange gear (exports in `mockups/AmgMbuxSupersport/board/`, copies on `D:h6dashesmg_mbux_supersportoardsv5`). the closing review's later moves (the gear raised 26 px, the rpm unit below the floor corner, model always shown, the bluer floor, the filled hills) were made in code after v5 and are not on a board (reported in the handover).

| board | id |
|---|---|
| v5 · 01 idle | `545af598-83ec-8012-8009-0652c4b5b9e9` |
| v5 · 02 mid cruise | `545af598-83ec-8012-8009-06527b952450` |
| v5 · 03 redline | `545af598-83ec-8012-8009-0652d581089b` |
| v5 · 04 drift braking | `545af598-83ec-8012-8009-0652ec434f48` |

## Option
`config.extra["AmgMbuxSupersportCentre"]`: `"gear"` (default), `"gforce"` (the G-force rings round the gear) or `"engine"` (boost under the gear), the real vertical menu's pages that the packet can drive.
