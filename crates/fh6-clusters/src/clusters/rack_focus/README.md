# Rack Focus

Catalog row 38 · `ClusterTheme::RackFocus` (config value `"RackFocus"`) · Motorsport category · target `concept` · Race Dash family · cockpit+hood.

Status: **in work** (draft pull request 174). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

A cine lens pulls focus. The gear, the speed and the shift lamps stay sharp; when the car is loaded (0.85 g or more together, or 35 % brake) everything else goes out of focus behind them, and comes back when the load is gone.

| Plane | What | Under load |
|---|---|---|
| 0 | the barrel with ten shift lamps, the jewel, the iris ring and the brand; gear, speed | sharp |
| 1 | the stone with the rev bar; the figures of the tiles; the tyre seats | a little soft |
| 2 | the G dish, the pedal slots, the telltales, every label | out of focus and dimmer |

A warning that lights is always sharp.

## The code
| File | What |
|---|---|
| `mod.rs` | the `Cluster`: reads a frame, draws nothing itself |
| `rack.rs` | the focus pull: when it starts and ends, the lens formula, each car's learned trigger |
| `revs.rs` | the lamps, the jewel, the rev bar and the shift cue as one sequence |
| `tiles.rs` | laps, power, tyres, G, pedals and the four warnings |
| `barrel.rs` | the turning rings and the light on their paint |
| `geom.rs` | where everything stands, one table per layout |
| `art.rs` | the rendered pictures, and plain hardware without them |
| `face.rs` | the drawing, plane by plane |

Settings in `config.json`: `RackFocusTriggerG` (0.4 to 2.0 g; learned per car without it), `RackFocusBrake` (0.1 to 1), `RackFocusBlur` (0 to 12 px, 0 turns the effect off) and `RackFocusLight` (0.35 to 1).

## Penpot
Page `07 · RackFocus` (`980af304-1a53-807a-8009-1ab7af4479c8`). Board r6, ids starting `980af304-1a53-807a-8009-`: cockpit 01 `1ab7c4e86f1c`, 02 `1ab7c677637f`, 03 `1ab7c784b168`, 04L `1ab7c89ad187`, rack compare `1ab7f5012fde`; hood 01 `1ab7d1940bb8`, 02 `1ab7d6125f3f`, 03 `1ab7da19345b`, 04L `1ab7e23e8178`, 04 `1ab7f7096e50`, 03 by day `1ab80181ccf8`; notes `1ab8019321d0`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/rack_focus/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and the modules above.
- `assets/clusters/rack_focus/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/rack_focus.rs` with its folder `recipes/rack_focus/` (the plates).
- `tests/golden/images/RackFocus_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster RackFocus
cargo test -p fh6-clusters rack_focus
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters rack_focus
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster RackFocus --stats
```
`preview-export --cluster` writes `mockups/RackFocus/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
