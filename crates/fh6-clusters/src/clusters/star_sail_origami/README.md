# Star Sail Origami

Catalog row 43 · `ClusterTheme::StarSailOrigami` (config value `"StarSailOrigami"`) · Apple Vision category · target `concept` · Sci-Fi family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/star_sail_origami/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/star_sail_origami/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/star_sail_origami.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/StarSailOrigami_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster StarSailOrigami
cargo test -p fh6-clusters star_sail_origami
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters star_sail_origami
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster StarSailOrigami --stats
```
`preview-export --cluster` writes `mockups/StarSailOrigami/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-08)
Master file page `07 · StarSailOrigami` (`0b0f2908-51fb-80d7-8009-10e702043b82`), round 1, image boards at 1:1 of each envelope (sources and PNGs in `D:/FH6/dashes/star_sail_origami/boards/R1/`, drawn from RESEARCH.md 11.8.4).
Cockpit: `R1_A_idle_folded` `0b0f2908-51fb-80d7-8009-10e70af4945e`, `R1_B_corner_parallax` `0b0f2908-51fb-80d7-8009-10e70b57dd8d`, `R1_C_shift_glint` `0b0f2908-51fb-80d7-8009-10e711851ab3`, `R1_D_limiter_lock` `0b0f2908-51fb-80d7-8009-10e711f18b07`.
Hood: `R1H_A_idle_folded` `0b0f2908-51fb-80d7-8009-10e717f213f2`, `R1H_B_corner_parallax` `0b0f2908-51fb-80d7-8009-10e71856738d`, `R1H_C_shift_glint` `0b0f2908-51fb-80d7-8009-10e718b5b8a0`, `R1H_D_limiter_lock` `0b0f2908-51fb-80d7-8009-10e71916a769`.
Parallax proof: `R1_parallax_pair.png` (rest, 3° tilt, onion skin). Review request: `D:/FH6/orchestrators/reviewers/requests/20261208-1646_StarSailOrigami_board.md`; findings land in `D:/FH6/orchestrators/reviewers/out/StarSailOrigami/`.

Round 2 (2026-12-09, from the R1 findings of orch-reviewers), same page, from y 2500.
- Changes:
  - The sail roots pass behind the capsule, which magnifies them 1.18×. The parallax pair is drawn at 8° of head tilt.
  - The locked slab is #5A5A5A (0.10) and the rims are under 0.20.
  - Facets are 0.02 + 0.12·E. The pods are 28 px at 85%.
  - There is no idle sparkle.
  - On the hood every element is 40 px or more inside the envelope.
- Cockpit: `R2_A_idle_folded` `1333e8eb-f022-8056-8009-114861473ffd`, `R2_B_corner_parallax` `1333e8eb-f022-8056-8009-114861e1003c`, `R2_C_shift_glint` `1333e8eb-f022-8056-8009-1148625c20ee`, `R2_D_limiter_lock` `1333e8eb-f022-8056-8009-114862c88e72`, `R2_B_rest` `1333e8eb-f022-8056-8009-1148633d2dc6`.
- Hood: `R2H_A_idle_folded` `1333e8eb-f022-8056-8009-114863bd3525`, `R2H_B_corner_parallax` `1333e8eb-f022-8056-8009-11486423d709`, `R2H_C_shift_glint` `1333e8eb-f022-8056-8009-114864a6d4b2`, `R2H_D_limiter_lock` `1333e8eb-f022-8056-8009-1148651308fb`, `R2H_B_rest` `1333e8eb-f022-8056-8009-11486581f1c2`.
- Files: `D:\FH6\dashes\star_sail_origami\boards\R2\`, with the full 4K frames in `frames\`.

Round 2.1 (2026-12-09), same page, from y 4400. It answers the R2 lens findings: the sail inside the lens is clipped to the full capsule outline and warped radially in five bands (1.02× at the rim up to 1.18× in the middle), with a Fresnel rim (static p95 under 0.20).
- Cockpit: R2_1_A `75ca64ea-6610-80dd-8009-114c0c285cf9`, R2_1_B `…114c0c826ca2`, R2_1_C `…114c0cda474d`, R2_1_D `…114c0d34dfca`, R2_1_B_rest `…114c0d90dde8`.
- Hood: R2_1H_A `…114c0df3a80e`, R2_1H_B `…114c0e5e1211`, R2_1H_C `…114c0ebf2551`, R2_1H_D `…114c0f191a72`, R2_1H_B_rest `…114c0f737cb4`.
- Files: `D:\FH6\dashes\star_sail_origami\boards\R2_1\` (with `frames\`).

Round 3.1 (2026-12-16, the redraw for rev-limiter spec section 7; R0 PASS from Lead · Design), same page, from y 6600, imported as image boards at 1:1.
- Changes:
  - The pod row is gone: the sail is the only rev display. Its span is linear from idle to the limiter.
  - Build-up lights the column creases in the primary colour, from the tips inward.
  - Shift is steady: shift-colour creases, the middle ridge, and a ring on the capsule bevel.
  - The limiter is the deploy lock: a flat sail with steady white rims. A 34 px apex jewel is its only strobe (RL13).
- Cockpit: R3_1_A_cruise `59651fc1-7154-80a4-8009-1ae448b9717e`, R3_1_B_buildup `…1ae448ee2a29`, R3_1_C_shift `…1ae449237f42`, R3_1_D_limiter_on `…1ae4495079d8`, R3_1_D_limiter_off `…1ae449843b06`, R3_1_E_corner_tilt3 `…1ae449b0954b`, R3_1_E_rest_tilt0 `…1ae449e29ed0`.
- Hood: R3_1H_A_cruise `…1ae44a15834d`, R3_1H_B_buildup `…1ae44a497c5f`, R3_1H_C_shift `…1ae44a7e6d11`, R3_1H_D_limiter_on `…1ae44ab1e856`, R3_1H_D_limiter_off `…1ae44ae47550`, R3_1H_E_corner_tilt3 `…1ae44b1892f0`, R3_1H_E_rest_tilt0 `…1ae44b4a356c`.
- Limiter diff (P2): `…1ae44b7dcb3b`.
- Files: `D:\FH6\dashes\star_sail_origami\boards\R3_1\` (with `frames\`). The R0 review is `D:\FH6\orchestrators\reviewers\requests\20261216-0840_StarSailOrigami_board_R3_R0.md`.
