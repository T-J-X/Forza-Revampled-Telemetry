# Koenigsegg Gyro

Catalog row 11 · `ClusterTheme::KoenigseggGyro` (config value `"KoenigseggGyro"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

Status: **in build** (2026-12-22): the Jesko SmartCluster recreation of board v5, full and compact. The motion code is in; the Blender plates of the frame, the airbag ring and the G-meter are being remade, and the drawing follows them. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/koenigsegg_gyro/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/koenigsegg_gyro/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/koenigsegg_gyro.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/KoenigseggGyro_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster KoenigseggGyro
cargo test -p fh6-clusters koenigsegg_gyro
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters koenigsegg_gyro
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster KoenigseggGyro --stats
```
`preview-export --cluster` writes `mockups/KoenigseggGyro/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Boards
The code follows **board v5 final (2026-12-22)**, on Penpot page `07 · KoenigseggGyro` (`aafb1b1d-d2ca-802d-8009-07f32968a772`) of the master file: the full layout at y 11600 and the compact layout for tight binnacles at y 14000. Each state's SVG is rendered to 4K with `visual-review render-svg` and placed as the board's image fill; the two limiter states exported back to PNG match their sources but for Penpot's softer edges (0.31 % of the pixels differ by more than 24 levels).

- Full layout: v5b, R0 PASS (Lead · Design, 2026-12-22 06:51 UTC, `boards\v5_review_orch-reviewers\FINDINGS.md`).
- Compact layout: v5c, R0 PASS (08:26 UTC, `boards\v5c_review_orch-reviewers\FINDINGS.md`).
- Both with that review's three changes: on the limiter and for 0.5 s after it no lit ring cell is above 0.50, the band's rim stands still at 0.6 of the lime, and the compact ground is true black. No new R0 was asked for.
- Sources: `gen_full.mjs` and `gen_compact.mjs` in `D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\`; their geometry tables (`geom.json`, `geom_compact.json`) are the code's.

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

Earlier boards stay on the same page: v1 at y 0 and 2600 (2026-12-01, variants A and B), v3 at y 5200, v4 at y 8400 (2026-12-16). Their files are in `D:\FH6\dashes\koenigsegg_gyro\boards\v1` to `v4`, with Lead · Design's reviews beside them. v2 was never on Penpot.
