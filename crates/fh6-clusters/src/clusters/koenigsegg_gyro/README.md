# Koenigsegg Gyro

Catalog row 11 · `ClusterTheme::KoenigseggGyro` (config value `"KoenigseggGyro"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

Status: **in build** (2026-12-16): the Jesko SmartCluster recreation of board v3, with Blender frame and G-meter plates in `assets/clusters/koenigsegg_gyro/`. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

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
- **Board v4 (2026-12-16, this dash's build chat), the board the code follows.** Offline SVG (generator `gen4.mjs`, board v3's `gen3.mjs` with these changes) in `D:\FH6\dashes\koenigsegg_gyro\boards\v4\`: the four corner gauges carry THR, BRK, LAT and LON (the only corner data the game sends, verified); both rev rows fill upward to the gear, lime past the shift zone; the limiter's off-phase `05b` beside `05` (arrows 42 × 34 px, lime on and dark off, the band rim breathing between full and 60% light). Lead · Design: changes yes (08:00), `05b` R0 PASS (09:35), `boards\v4_review_orch-reviewers\FINDINGS.md`.
- **Board v3 (orch-hypercar, 2026-12-15).** Offline SVG (`gen3.mjs`), variant A (frame tilt = steer × 0.1, clamped to ±4°, window 660 × 396), six states (01 idle, 02 mid cruise, 03 build-up, 04 shift, 05 limiter, 06 drift braking). R0 PASS (Lead · Design, 2026-12-15), `boards\v3_review_orch-reviewers\FINDINGS.md`.
- **Board v2 (orch-hypercar, 2026-12-09).** Offline SVG (`gen2.mjs`), variants A and B, in `boards\v2\`.
- **Penpot board v1 (orch-hypercar, 2026-12-01).** Page `07 · KoenigseggGyro` (`aafb1b1d-d2ca-802d-8009-07f32968a772`) in the master file, the four states of variant A and two of variant B:

| Board | ID |
|---|---|
| A, cockpit, 01 idle | `aafb1b1d-d2ca-802d-8009-07f335f12638` |
| A, cockpit, 02 mid cruise | `aafb1b1d-d2ca-802d-8009-07f33f63279e` |
| A, cockpit, 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f34922775b` |
| A, cockpit, 04 drift braking | `aafb1b1d-d2ca-802d-8009-07f357410420` |
| B, cockpit, 02 mid cruise (life size) | `aafb1b1d-d2ca-802d-8009-07f36255e2e3` |
| B, cockpit, 04 drift braking (life size) | `aafb1b1d-d2ca-802d-8009-07f36d4c0e7b` |
| Notes | `aafb1b1d-d2ca-802d-8009-07f36d62c6c7` |

Board v3 is on the same page at y 5200 (image-filled rectangles, `82ee7b73-c6cf-8043-8009-12d7393be0d6` to `…12d774e1747c`, notes `…12d7803b036d`), and **board v4 at y 8400** (imported 2026-12-16: each state's SVG rendered to 4K with `visual-review render-svg` and placed as the board's image fill, the light route of the Penpot notes; the export of 04 back to PNG matches its source in layout, with edges softened by Penpot's resampling, mean ΔE 0.52):

| Board v4 | ID |
|---|---|
| cockpit, 01 idle | `2fc8dafe-0d23-8076-8009-1b380c3b28fe` |
| cockpit, 02 mid cruise | `2fc8dafe-0d23-8076-8009-1b380e5d3d34` |
| cockpit, 03 build-up | `2fc8dafe-0d23-8076-8009-1b3810505421` |
| cockpit, 04 shift | `2fc8dafe-0d23-8076-8009-1b381243d983` |
| cockpit, 05 limiter (on) | `2fc8dafe-0d23-8076-8009-1b381e9f8fce` |
| cockpit, 05b limiter (off) | `2fc8dafe-0d23-8076-8009-1b3820975f1e` |
| cockpit, 06 drift braking | `2fc8dafe-0d23-8076-8009-1b38229753aa` |
| Notes v4 | `2fc8dafe-0d23-8076-8009-1b3822aef130` |
