# Tread Seismograph

Catalog row 42 · `ClusterTheme::TreadSeismograph` (config value `"TreadSeismograph"`) · Apple Vision category · target `concept` · ADAS & HUD family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/tread_seismograph/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/tread_seismograph/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/tread_seismograph.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/TreadSeismograph_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster TreadSeismograph
cargo test -p fh6-clusters tread_seismograph
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters tread_seismograph
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster TreadSeismograph --stats
```
`preview-export --cluster` writes `mockups/TreadSeismograph/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-08)
Master file page `07 · TreadSeismograph` (`0b0f2908-51fb-80d7-8009-10e3f67f5eb2`), round 1, cockpit envelope at 1:1 (image boards; source SVGs in `D:\FH6\dashes\tread_seismograph\boards\R1\`): `R1_A_cruise_puddle` `0b0f2908-51fb-80d7-8009-10e3f743c4e5`, `R1_B_kerb_lockup` `0b0f2908-51fb-80d7-8009-10e3f7bac49e`, `R1_C_shift_point` `0b0f2908-51fb-80d7-8009-10e3f835e416`, `R1_D_wheelspin_parallax` `0b0f2908-51fb-80d7-8009-10e3f9137a12`. Reviews: `D:\FH6\orchestrators\reviewers\out\TreadSeismograph\`.
Hood, round 1 (2026-12-08; image boards, sources in `D:\FH6\dashes\tread_seismograph\boards\R1_hood\`): `R1H_A_cruise_puddle` `0b0f2908-51fb-80d7-8009-10e4c8ebdd68`, `R1H_B_kerb_lockup` `0b0f2908-51fb-80d7-8009-10e4c9557784`, `R1H_C_shift_point` `0b0f2908-51fb-80d7-8009-10e4c9b8a64c`, `R1H_D_wheelspin_parallax` `0b0f2908-51fb-80d7-8009-10e4caa94c57`.

## Board round 2 (build chat, 2026-12-16)
Answers the R1 review (`D:\FH6\dashes\tread_seismograph\boards\R1_review_orch-reviewers\FINDINGS.md`) and the rev-limiter spec section 7. Exports in `D:\FH6\dashes\tread_seismograph\boards\R2\` (1:1 envelope crops `R2_cockpit_*`, `R2_hood_*`; full 3840x2160 frames in `frames\`; sheets), generator `boards\gen\ts_board_r2.mjs` (scratch tool on the FH6 drive). States: A rest (puddle lens), B build-up (kerb strike), C shift (steady), D and D2 limiter (strobe on and off), E braking (lock-up), P1 and P2 lateral-G pair. R0 at Lead · Design: HOLD at 09:09 (the stop lens's glow strobed with it), R2.1 PASS at 09:13 (only the 8x34 lens strobes; hood 8x26). Penpot, page `07 · TreadSeismograph` (`0b0f2908-51fb-80d7-8009-10e3f67f5eb2`), R2.1 as image boards below the R1 rows (cockpit row y 2600 and 3260, hood rows y 4020 and 4520):

| State | Cockpit board | Hood board |
|---|---|---|
| A rest, puddle | `2b9b2896-7e0f-8074-8009-1ae6f1a94a30` | `2b9b2896-7e0f-8074-8009-1ae6f28e4272` |
| B build-up, kerb | `2b9b2896-7e0f-8074-8009-1ae6f1c73cbb` | `2b9b2896-7e0f-8074-8009-1ae6f2a981df` |
| C shift, wheelspin | `2b9b2896-7e0f-8074-8009-1ae6f1e81ef7` | `2b9b2896-7e0f-8074-8009-1ae6f2c259b7` |
| D limiter, strobe on, airborne | `2b9b2896-7e0f-8074-8009-1ae6f201e4ce` | `2b9b2896-7e0f-8074-8009-1ae6f2dac447` |
| D2 limiter, strobe off | `2b9b2896-7e0f-8074-8009-1ae6f21a7e7d` | `2b9b2896-7e0f-8074-8009-1ae6f2f4c57c` |
| E braking, lock-up | `2b9b2896-7e0f-8074-8009-1ae6f23629f1` | `2b9b2896-7e0f-8074-8009-1ae6f30f01c0` |
| P1 lateral G left | `2b9b2896-7e0f-8074-8009-1ae6f2515cc7` | `2b9b2896-7e0f-8074-8009-1ae6f32c2e65` |
| P2 lateral G right | `2b9b2896-7e0f-8074-8009-1ae6f2706bde` | `2b9b2896-7e0f-8074-8009-1ae6f3476988` |
