# Isochromatic Load Path

Catalog row 46 · `ClusterTheme::IsochromaticLoadPath` (config value `"IsochromaticLoadPath"`) · Psychedelic category · target `concept` · Fluid / Generative family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/isochromatic_load_path/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/isochromatic_load_path/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/isochromatic_load_path.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/IsochromaticLoadPath_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster IsochromaticLoadPath
cargo test -p fh6-clusters isochromatic_load_path
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters isochromatic_load_path
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster IsochromaticLoadPath --stats
```
`preview-export --cluster` writes `mockups/IsochromaticLoadPath/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot (master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`)
Page `07 · IsochromaticLoadPath`: `7c052bd3-2dfb-8094-8009-1ad1058ae776`. Each board is 3840×2160 and holds locked renders at 1:1.

Board r3 (2026-12-22, at R0), from `D:\FH6\dashes\isochromatic_load_path\boards\r3\`:

| Board | ID |
|---|---|
| r3 · tyres: white or blue | `94977c6f-3eb2-8067-8009-228cb9a69f14` |
| r3 · beside r2 | `94977c6f-3eb2-8067-8009-228cba0dcd27` |
| r3 · rev pictures | `94977c6f-3eb2-8067-8009-228cba23c9d3` |
| r3 · compact in the GT-R and Subaru | `94977c6f-3eb2-8067-8009-228cba3734dd` |
| r3 · 01 idle | `94977c6f-3eb2-8067-8009-228cba499e2a` |
| r3 · 02 mid cruise | `94977c6f-3eb2-8067-8009-228cba59730c` |
| r3 · 02b build-up | `94977c6f-3eb2-8067-8009-228cba6d0b74` |
| r3 · 03a shift | `94977c6f-3eb2-8067-8009-228cba7de710` |
| r3 · 03b limiter on | `94977c6f-3eb2-8067-8009-228cba8ebe7f` |
| r3 · 03c limiter off | `94977c6f-3eb2-8067-8009-228cba9e3b78` |
| r3 · 04 drift braking, white | `94977c6f-3eb2-8067-8009-228cbaadcc61` |
| r3 · 04 drift braking, blue | `94977c6f-3eb2-8067-8009-228cbabe4159` |

Board r2 (2026-12-16, HOLD), from `D:\FH6\dashes\isochromatic_load_path\boards\`:

| Board | ID |
|---|---|
| r2 · sheet | `7c052bd3-2dfb-8094-8009-1ad105c1bb8d` |
| r2 · 01 idle | `7c052bd3-2dfb-8094-8009-1ad1060a0335` |
| r2 · 02 mid cruise | `7c052bd3-2dfb-8094-8009-1ad106186b18` |
| r2 · 03 redline strobe | `7c052bd3-2dfb-8094-8009-1ad106234a69` |
| r2 · 04 drift braking | `7c052bd3-2dfb-8094-8009-1ad1062ef354` |
