# AR Nav Wayfinder

Catalog row 17 · `ClusterTheme::ArNavWayfinder` (config value `"ArNavWayfinder"`) · Apple Vision category · target `concept` · ADAS & HUD family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/ar_nav_wayfinder/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/ar_nav_wayfinder/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/ar_nav_wayfinder.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ArNavWayfinder_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ArNavWayfinder
cargo test -p fh6-clusters ar_nav_wayfinder
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters ar_nav_wayfinder
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ArNavWayfinder --stats
```
`preview-export --cluster` writes `mockups/ArNavWayfinder/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-01)
Master file page `07 · ArNavWayfinder` (`30cd9ce6-ec0a-8053-8009-07e9f7fcae36`), round 1, cockpit envelope at 1:1: `R1_A_cruise_charted` `30cd9ce6-ec0a-8053-8009-07e9f8c4c142`, `R1_B_brake_gate` `30cd9ce6-ec0a-8053-8009-07e9f97ad325`, `R1_C_shift_point` `30cd9ce6-ec0a-8053-8009-07e9f9e53432`, `R1_D_uncharted_parallax` `30cd9ce6-ec0a-8053-8009-07e9faadfde3`. Hood board to come. PNGs: `D:\FH6\dashes\ar_nav_wayfinder\boards\R1\`. Reviews: `D:\FH6\orchestrators\reviewers\out\ArNavWayfinder\`.
Hood, round 1 (2026-12-08; image boards, sources in `D:\FH6\dashes\ar_nav_wayfinder\boards\R1_hood\`): `R1H_A_cruise_charted` `1125b44b-6616-80da-8009-10e26b20af78`, `R1H_B_brake_gate` `1125b44b-6616-80da-8009-10e26c536570`, `R1H_C_shift_point` `1125b44b-6616-80da-8009-10e26d1e0742`, `R1H_D_over_bright_scene` `1125b44b-6616-80da-8009-10e26db882c2`.
Round 3 (2026-12-15; REV-LIMITER-SPEC §7 "Change": chevrons removed, the rails carry the shift; image boards at y 2600–5400, sources in `D:\FH6\dashes\ar_nav_wayfinder\boards\R3\`, `x_R3*` PNGs). Cockpit: `R3_A_cruise_charted` `8b4ee6ac-e16f-801e-8009-19d1ee98f7c5`, `R3_B_brake_gate` `8b4ee6ac-e16f-801e-8009-19d1f50a45b2`, `R3_B2_build_up` `8b4ee6ac-e16f-801e-8009-19d1fad4eb13`, `R3_C_shift_point` `8b4ee6ac-e16f-801e-8009-19d204813027`, `R3_C2_limiter` `8b4ee6ac-e16f-801e-8009-19d20bdc6115`. Hood: `R3H_A_cruise_charted` `8b4ee6ac-e16f-801e-8009-19d21b06ffc8`, `R3H_B_brake_gate` `8b4ee6ac-e16f-801e-8009-19d220d96157`, `R3H_B2_build_up` `8b4ee6ac-e16f-801e-8009-19d227539fd0`, `R3H_C_shift_point` `8b4ee6ac-e16f-801e-8009-19d2318aa567`, `R3H_C2_limiter` `8b4ee6ac-e16f-801e-8009-19d23678a3b5`, `R3H_D_over_bright_scene` `8b4ee6ac-e16f-801e-8009-19d23bf7a8ea`, `R3H_E_depth_g0` `8b4ee6ac-e16f-801e-8009-19d241a3144b`, `R3H_F_depth_g1` `8b4ee6ac-e16f-801e-8009-19d246f12467`.
Round 3.1 (2026-12-16, build chat; R0 PASS by Lead · Design: limiter = two 40 px beads at the rails' gear ends at 10 Hz with the rails steady, steady violet sill under the gear at the shift; image boards at y 6000–9500, motion notes text at y 5800, sources in `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.1\`, generator `boards\gen\make_arnav_r31.mjs`). Cockpit: `R31_A_cruise_charted` `2b9b2896-7e0f-8074-8009-1ae78552afa9`, `R31_B_brake_gate` `2b9b2896-7e0f-8074-8009-1ae78b13a815`, `R31_B2_build_up` `2b9b2896-7e0f-8074-8009-1ae794b29063`, `R31_C_shift_point` `2b9b2896-7e0f-8074-8009-1ae79a800b3b`, `R31_C2_limiter` `2b9b2896-7e0f-8074-8009-1ae7a05bec76`, `R31_C3_limiter_off` `2b9b2896-7e0f-8074-8009-1ae7a6fca38f`, `R31_D_uncharted` `2b9b2896-7e0f-8074-8009-1ae7b800799a`, `R31_E_depth_g0` `2b9b2896-7e0f-8074-8009-1ae7c469d4d0`, `R31_F_depth_g1` `2b9b2896-7e0f-8074-8009-1ae7ca21ce29`. Hood: `R31H_A_cruise_charted` `2b9b2896-7e0f-8074-8009-1ae7d00a6f47`, `R31H_B_brake_gate` `2b9b2896-7e0f-8074-8009-1ae7d513523d`, `R31H_B2_build_up` `2b9b2896-7e0f-8074-8009-1ae7dd6ee1cc`, `R31H_C_shift_point` `2b9b2896-7e0f-8074-8009-1ae7f25b7fcc`, `R31H_C2_limiter` `2b9b2896-7e0f-8074-8009-1ae7fd41fad7`, `R31H_C3_limiter_off` `2b9b2896-7e0f-8074-8009-1ae80f4ba485`, `R31H_D_over_bright_scene` `2b9b2896-7e0f-8074-8009-1ae81947921e`, `R31H_E_depth_g0` `2b9b2896-7e0f-8074-8009-1ae8279372c6`, `R31H_F_depth_g1` `2b9b2896-7e0f-8074-8009-1ae83186cc98`.
