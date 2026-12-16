# Aero Smoke Tunnel

Catalog row 35 · `ClusterTheme::AeroSmokeTunnel` (config value `"AeroSmokeTunnel"`) · Psychedelic category · target `concept` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/aero_smoke_tunnel/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/aero_smoke_tunnel/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/AeroSmokeTunnel_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AeroSmokeTunnel
cargo test -p fh6-clusters aero_smoke_tunnel
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters aero_smoke_tunnel
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AeroSmokeTunnel --stats
```
`preview-export --cluster` writes `mockups/AeroSmokeTunnel/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot (board r2, 2026-12-16)

Page `07 · AeroSmokeTunnel` (`a1a8b5f5-0db9-8072-8009-1ad33b52b0e2`) in the master file "FH6 WheelDash v2 — Design System.". Each board holds the 4K render of `D:\FH6\dashes\aero_smoke_tunnel\boards\r2\` as an image fill.

| Board | ID |
|---|---|
| AST r2 · 01 idle | `a1a8b5f5-0db9-8072-8009-1ad3d290d33a` |
| AST r2 · 02 cruise | `a1a8b5f5-0db9-8072-8009-1ad3d29fb3b7` |
| AST r2 · 03d build-up | `a1a8b5f5-0db9-8072-8009-1ad3d2b0fb4e` |
| AST r2 · 03a shift | `a1a8b5f5-0db9-8072-8009-1ad3d2bf5bbf` |
| AST r2 · 03b limiter on | `a1a8b5f5-0db9-8072-8009-1ad3d2cf35f5` |
| AST r2 · 03c limiter off | `a1a8b5f5-0db9-8072-8009-1ad3d2dd1da7` |
| AST r2 · 04 drift + braking | `a1a8b5f5-0db9-8072-8009-1ad3d2eb9f20` |
| AST r2 · P1 sheet | `a1a8b5f5-0db9-8072-8009-1ad3d2f8dda9` |
