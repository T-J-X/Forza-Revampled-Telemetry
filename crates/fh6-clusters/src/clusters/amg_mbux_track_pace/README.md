# AMG MBUX Track Pace

Catalog row 57 · `ClusterTheme::AmgMbuxTrackPace` (config value `"AmgMbuxTrackPace"`) · Supercar category · target `recreation` · Modern Digital 2027 family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_mbux_track_pace/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/amg_mbux_track_pace/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_mbux_track_pace.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/AmgMbuxTrackPace_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AmgMbuxTrackPace
cargo test -p fh6-clusters amg_mbux_track_pace
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_track_pace
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxTrackPace --stats
```
`preview-export --cluster` writes `mockups/AmgMbuxTrackPace/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot
Page `07 · AmgMbuxTrackPace` (`0b0f2908-51fb-80d7-8009-10e76137f123`) in the master file. Board v3 (2026-12-16, the rev horizon): `6efa5c38-1b31-802b-8009-1acd9409371c`, 19 locked 4K renders from `D:\FH6\dashes\amg_mbux_track_pace\boards\v3\` (cockpit and hood 01-04, rev stages 1-3, shift, limiter on and off, notes and CHECK, real / v2 / v3, blue palette swap). The v1 renders sit above it on the same page. Board v3.1 (2026-12-16, R0 pass): `1e3f8e34-3e20-80a9-8009-1aeb22ef0591` below it, 4 locked renders from `boards\v3_1\` (build-up v3 vs v3.1, hood v3 vs v3.1, cockpit and hood 01-04). Board v3.2 (RL13 fix): `a296903f-f29e-80c6-8009-1af292056bc9` below v3.1, the 2x limiter sheet.
