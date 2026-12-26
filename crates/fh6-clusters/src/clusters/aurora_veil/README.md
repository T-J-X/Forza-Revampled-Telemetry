# Aurora Veil

Catalog row 45 · `ClusterTheme::AuroraVeil` (config value `"AuroraVeil"`) · Psychedelic category · target `concept` · Sci-Fi family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/aurora_veil/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/aurora_veil/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/aurora_veil.rs` (the night sky from ComfyUI; the snow massif grown in Rust and lit in Blender; its two modules are in `recipes/aurora_veil/`).
- `tests/golden/images/AuroraVeil_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AuroraVeil
cargo test -p fh6-clusters aurora_veil
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters aurora_veil
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AuroraVeil --stats
```
`preview-export --cluster` writes `mockups/AuroraVeil/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot boards drawn ahead (orch-psychedelic)
Page `07 · AuroraVeil` (id 9d73f38e-fe6d-80be-8009-10e27a5fa825), board "02 · mid cruise (cockpit)" id 9d73f38e-fe6d-80be-8009-10e2bcc78c50, round 1 (2026-12-08); exports in `D:\FH6\dashes\aurora_veil\boards\`, review request `D:\FH6\orchestrators\reviewers\requests\20261208-1745_AuroraVeil_board.md`. The build thread starts from this board and its findings.

## Penpot
Master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · AuroraVeil` `9d73f38e-fe6d-80be-8009-10e27a5fa825`.

| Board | ID | Export on the FH6 drive |
|---|---|---|
| r1 · 02 mid cruise (orchestrator board, 2026-12-09; did not pass) | `9d73f38e-fe6d-80be-8009-10e2bcc78c50` | `D:\FH6\dashes\aurora_veil\boards\r1_02_mid_cruise.png` |
| r2 · 02 · mid cruise (cockpit) | `e6f68f9c-9d7e-8081-8009-1aca9300404b` | `boards\r2\penpot_r2_02_mid_cruise.png` |
| r2 · 03 · at shift, held under limiter (cockpit) | `e6f68f9c-9d7e-8081-8009-1aca930ee452` | `boards\r2\penpot_r2_03_shift_held.png` |
| r2 · states, motion, r1 findings | `e6f68f9c-9d7e-8081-8009-1aca931c51e7` | `boards\r2\penpot_r2_states_board.png` |
| r2.1 · 02 · mid cruise (cockpit) | `5faba644-387e-8072-8009-2284eecbbcc8` | `boards\r21\penpot_r21_02_mid_cruise.png` |
| r2.1 · 03 · at the shift (cockpit) | `5faba644-387e-8072-8009-2284eedb93bb` | `boards\r21\penpot_r21_03_shift.png` |
| r2.1 · 04 · on the limiter (cockpit) | `5faba644-387e-8072-8009-2284eeecbd35` | `boards\r21\penpot_r21_04_limiter.png` |
| r2.1 · idle, limiter off, compact layout, r2 findings | `5faba644-387e-8072-8009-2284eefc2784` | `boards\r21\penpot_r21_sheet.png` |
