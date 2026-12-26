# Koenigsegg Gyro

Catalog row 11 · `ClusterTheme::KoenigseggGyro` (config value `"KoenigseggGyro"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

Status: **built and verified, before the gate and the panel** (2026-12-23): the Jesko SmartCluster recreation of board v5, full and compact, all of it in code: the screen in both layouts, its cover glass, and the metal (frame, airbag ring, G-meter with its pendulum) from Blender renders, all of them passed. The driver can switch the outside frame off in the menu. The goldens are drawn and the live bench has run; the orchestrator's gate and the six-lead panel are next ([HANDOVER.md](HANDOVER.md)). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/koenigsegg_gyro/`: the code below, `spec.md` (the catalog's brief), this README, and the dash's own rule pages.
  - `mod.rs`: the `Cluster` impl, `make`, the choice between the two layouts, and the zone table of the full one
  - `geom.rs`: where everything stands, one table per layout, taken from the boards' generators
  - `motion.rs`: everything that moves or lights, one value per part (motion plan in [SKILLS.md](SKILLS.md))
  - `screen.rs`: the picture on the screen, for both layouts, and the colours at the board's levels
  - `glass.rs`: what lies on the cover glass of the full layout: the frame's shadow and one window's light
  - `mirrored.rs`: the light on the metal: which two of a part's renders it asks for, and the windows that run along the sides and round the rings
  - `hardware.rs`: the metal round the glass: the frame's lean, the pendulum with its shadow, the driver's name in the crown, the fade at the feet and the screen's light on the airbag's ring; without the outside frame, the display's own rim alone (`draw_rim`)
  - `tests.rs`: both layouts recorded on wgpu's no-op device
- `assets/clusters/koenigsegg_gyro/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/koenigsegg_gyro.rs` (four sprites: `frame`, `ring`, `meter`, `pendulum`).
- `tests/golden/images/KoenigseggGyro_*.png` (its goldens), `docs/handover-shots/cluster-koenigsegg_gyro-*.png`, and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster KoenigseggGyro
cargo test -p fh6-clusters koenigsegg_gyro
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster KoenigseggGyro --stats
```
The goldens are drawn by GitHub on the pushed head, never on the PC's card ([docs/goldens.md](../../../../../docs/goldens.md)).

`preview-export --cluster` writes `mockups/KoenigseggGyro/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Boards
The code follows **board v5 final (2026-12-22)**, on Penpot page `07 · KoenigseggGyro` (`aafb1b1d-d2ca-802d-8009-07f32968a772`) of the master file: the full layout at y 11600 and the compact layout for tight binnacles at y 14000. Each state's SVG is rendered to 4K with `visual-review render-svg` and placed as the board's image fill; the two limiter states exported back to PNG match their sources but for Penpot's softer edges (0.31 % of the pixels differ by more than 24 levels).

- Full layout: v5b, R0 PASS (Lead · Design, 2026-12-22 06:51 UTC, `boards\v5_review_orch-reviewers\FINDINGS.md`).
- Compact layout: v5c, R0 PASS (08:26 UTC, `boards\v5c_review_orch-reviewers\FINDINGS.md`).
- Both with that review's three changes: on the limiter and for 0.5 s after it no lit ring cell is above 0.50, the band's rim stands still at 0.6 of the lime, and the compact ground is true black. No new R0 was asked for.
- Sources: `gen_full.mjs` and `gen_compact.mjs` in `D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\`; their geometry tables (`geom.json`, `geom_compact.json`) are the code's.

**Where the code departs from the board**, each time in a detail the boards do not show:
- The white is the kit's ink (`#F4F7FB`); the boards were drawn with `#F2EEF8`.
- The gear is white in every gear, as on the car. The kit's red R and grey N would be hard to read on violet.
- In km/h the compact layout sets `KM/H` 0.86 wide, so that it stands on the tile's foot as `MPH` does. In hp the full layout reads `(hp)`, spaced on the ring as closely as `(kW)`.

| Board v5 final | ID |
|---|---|
| full, 01 idle | `22c762b5-3bf7-800c-8009-228d6e53b35b` |
| full, 02 mid cruise | `22c762b5-3bf7-800c-8009-228d6f662dc2` |
| full, 03 build-up | `22c762b5-3bf7-800c-8009-228d708a2fe7` |
| full, 04 shift | `22c762b5-3bf7-800c-8009-228d7196a1a3` |
| full, 05 limiter (on) | `22c762b5-3bf7-800c-8009-228d75b3320e` |
| full, 05b limiter (off) | `22c762b5-3bf7-800c-8009-228d76d5d7a6` |
| full, 06 drift braking | `22c762b5-3bf7-800c-8009-228d792547e0` |
| compact, 01 idle | `22c762b5-3bf7-800c-8009-228d7bf2ee44` |
| compact, 02 mid cruise | `22c762b5-3bf7-800c-8009-228d7cfd673b` |
| compact, 03 build-up | `22c762b5-3bf7-800c-8009-228d7e171705` |
| compact, 04 shift | `22c762b5-3bf7-800c-8009-228d7f3e24e1` |
| compact, 05 limiter (on) | `22c762b5-3bf7-800c-8009-228d82d6b51f` |
| compact, 05b limiter (off) | `22c762b5-3bf7-800c-8009-228d83ef05c6` |
| compact, 06 drift braking | `22c762b5-3bf7-800c-8009-228d85400aa2` |
| compact, 07 tenth gear | `22c762b5-3bf7-800c-8009-228d8649dfec` |
| Notes v5 final | `22c762b5-3bf7-800c-8009-228d8669f336` |

Four later boards change one thing each:

| Board | What changes | IDs | Sources in `D:\FH6\dashes\koenigsegg_gyro\boards\` |
|---|---|---|---|
| v5d, y 17200 | the mark on the panel: the maker's lettering alone on a Koenigsegg, every other logo as large as the panel allows | full `58f9dcdc-2b37-80ed-8009-2315ba0af05b` (Koenigsegg), `…2315bb9289c5` (Toyota); compact `…2315bcf32c92`, `…2315be2befd3` | `v5d_logo_panel\` |
| v5e, y 20600 | the picture lies behind glass, the metal is about one stop darker, and no white line stands on a cell's end | full `9010b1f4-e179-80a7-8009-23245fbc1106` (Koenigsegg), `…232462dc3318` (Toyota) | `v5e_glass\`; `glass.py` lays the glass over the drawing in linear light, with the numbers of `glass.rs` |
| v5f, y 23900 | five rpm figures in the full layout, for cars that rev past 9,999 rpm: 35 px tall and 31.9 px apart, so that no two touch | now and new side by side `ebf64f0d-8470-8031-8009-23472f917203` | `v5f_five_figures\` |
| v5g | the outside frame switched off: the display alone in its own polished rim, same size and place (Lead · Design's R0, 2026-12-22 23:57 UTC) | at y 27200, `c685f308-acce-807b-8009-235e30b2c9cb`, notes `…235e311c5831` | `v5g_frame_on_off\board_v5g.png`; the `off_*.png` beside it are a proposal that was turned down |

Earlier boards stay on the same page: v1 at y 0 and 2600 (2026-12-01, variants A and B), v3 at y 5200, v4 at y 8400 (2026-12-16). Their files are in `D:\FH6\dashes\koenigsegg_gyro\boards\v1` to `v4`, with Lead · Design's reviews beside them. v2 was never on Penpot.
