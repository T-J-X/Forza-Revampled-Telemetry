# Pagani Horologerie

Catalog row 8 · `ClusterTheme::PaganiHorologerie` (config value `"PaganiHorologerie"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

The binnacle of the Pagani Utopia: a machined crescent under a carbon brow, a rev counter and a speedometer with a wheel turning in a porthole of each, and the car's own screen between them. mph is the default; km/h follows the driver's unit setting.

Status (2026-12-23): **the rework stands on board v4.5 and plate v8,** the plate in the light of TJX's film; its reviews are next. What is done and what is left is in [TASK.md](TASK.md), the evidence in [HANDOVER.md](HANDOVER.md), the measurements and departures in [RESEARCH.md](RESEARCH.md). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/pagani_horologerie/`:

| File | What it holds |
|---|---|
| `mod.rs` | the `Cluster` impl and `make`: fonts, both hands, the wheels, the light, `animating()` |
| `geom.rs` | the zone table, in px round the cockpit anchor |
| `scale.rs` | both dials' scales: 270°, the car's print rules, where each numeral stands |
| `numerals.rs` | the car's stencil numerals as strokes |
| `needles.rs` | both hands' motion and the start-up sweep |
| `stages.rs` | what each rev stage lights |
| `drum.rs`, `readout.rs`, `porthole.rs` | the gear, the screen's figures, the geared wheels |
| `hardware.rs`, `draw.rs` | the rendered plate and sprites, and the drawing order |

- `assets/clusters/pagani_horologerie/` (with its own `ASSETS.md`) and the recipe that makes it, `tools/asset-forge/src/recipes/pagani_horologerie.rs` with `pagani_horologerie/shape.rs` (the binnacle's shapes).
- `tests/golden/images/PaganiHorologerie_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster PaganiHorologerie
cargo test -p fh6-clusters pagani_horologerie
cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster PaganiHorologerie --stats
```
`preview-export --cluster` writes `mockups/PaganiHorologerie/`: the review states at 4K (cockpit), 1:1 crops, thumbnails, the 60-frame sequence (idle → redline strobe → gear change), the 96-frame held sequence and an `index.html` with GPU and colour-budget badges. The goldens are written and checked on lavapipe only, on GitHub or in WSL (`docs/goldens.md`).

## Penpot boards
Page `07 · PaganiHorologerie` (`aafb1b1d-d2ca-802d-8009-07f01e2754ec`) in the master file. Each board is 3840 x 2160 and named `PaganiHorologerie · cockpit · <state> · board <version>`; the page's rows go down by version. Sources and full-size pictures are in `D:\FH6\dashes\pagani_horologerie\boards\<version>\`.

| Board | Where | What changed |
|---|---|---|
| **v4.5 (the code follows this one)** | rows y 59800 and 62200, without the outside frame 64600 | v4.4 on the final plate v8, whose metal stands in the light of TJX's film; both sides of the hands' white ends; TJX's own logo; the dash with and without its outside frame |
| v4.4 | rows y 55000 and 57400 | v4.3 with Lead · Design's stage 4 point: every glow fades out softly, and the torque's unit stands by its label; on the final plate v7.13 with its smooth silver centres |
| v4.3 | rows y 50200 and 52600 | v4.2 on the final plate v7.12: machined lines as on the car, a round crossbar, the standing visor, the car's buttons, the bell plate, LIFTER and SOFT on their smooth strips, turned silver without rings; the wheel's own shadow; a tenth state, the car's last gear; live figures a step brighter than the print; the hand's lit blade white and as wide as its baton |
| v4.2 | rows y 45400 and 47800 | the hand as a fork with a lit blade, the car's porthole, the screen's own type and two colours, the red end as print |
| v4.1 | rows y 40600 and 43000 | both dials fitted on photos of real cars: 270°, the car's print, stencil numerals, pins, slotted hand; light aluminium; mph first |
| v4.0 (R0 PASS, Lead · Design, 2026-12-22) | y 35800 and 38200 | the hardware redrawn from daylight photos; the speed in figures over the crossbar; the gear between two bowed light lines |
| v3.6, v3.5 | y 31000 and 33400, 26200 and 28600 | the needle's shadow; Lead · Design's R3 ruling |
| v3.4, v3.3 | y 16200 and 18600, 21200 and 23600 | the R1 gate's fixes |
| v3.2, v3.1, v3 | y 8400, 11200 and 13600 | the limiter ruling RL13 (c); TORQUE for OIL |
| v2, v1 | top of the page | orch-hypercar's first drawings (2026-12-08, 2026-12-01) |

States of v4.5: 01 idle, 02 mid cruise, 02b the same in km/h, 03 build-up, 04 shift, 05 limiter with its tip lit, 05b with the tip dark, 06 drift and brake (LAT G and LONG G when the game sends no tyre or trip data), 07 a four-digit torque with low fuel, 08 the car's last gear past the shift point (nothing under the gear, no build-up and no shift look).
