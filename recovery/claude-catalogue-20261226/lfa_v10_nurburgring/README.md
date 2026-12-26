# LFA V10 Nürburgring

Catalog row 10 · `ClusterTheme::LfaV10Nurburgring` (config value `"LfaV10Nurburgring"`) · Supercar category · target `recreation` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/lfa_v10_nurburgring/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/lfa_v10_nurburgring/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/LfaV10Nurburgring_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster LfaV10Nurburgring
cargo test -p fh6-clusters lfa_v10_nurburgring
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters lfa_v10_nurburgring
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster LfaV10Nurburgring --stats
```
`preview-export --cluster` writes `mockups/LfaV10Nurburgring/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot boards
Page "07 · LfaV10Nurburgring" (`7d82493a-995e-805c-8009-10eb88d6a22b`) in "FH6 WheelDash v2 — Design System".
- v1 (review NO, 2026-12-08): the five boards at y 0 to 4460.
- v3 (2026-12-16, for R0): 17 image-fill boards from y 5000. They are the 4K renders and sheets in `D:\FH6\dashes\lfa_v10_nurburgring\boards\v3\`.
  - Row 1, y 5000: 01 idle `2b9b2896-7e0f-8074-8009-1ae5e75c03b4`, 02 cruise `…1ae5e9e9a0e7`, 03 strobe on `…1ae5ebd2152c`, 03b strobe off `…1ae5ede7f8e5`.
  - Row 2, y 7300: 04 drift braking `…1ae5f9e023d5`, 05 AUTO `…1ae5fc1ff2a2`, 06 OSD ring slide `…1ae5fe3533a3`, stage 0 `…1ae60055f627`.
  - Row 3, y 9600: stages 1 `…1ae60923b20d`, 2 `…1ae60bd5abc9`, 3 `…1ae60dee85ea`, 4 shift `…1ae6166750b5`.
  - Row 4, y 11900: stage 5 on `…1ae62890a3a8` and off `…1ae62a91a462`; sheets P1 board `…1ae62cedfd9d`, P1 stages `…1ae62de5b55a`, real vs board `…1ae62e9ae408`.
  - Every v3 id starts `2b9b2896-7e0f-8074-8009-`.
- v3.1 (2026-12-16, the R0 fixes): 4 boards at y 14400. They are 04 drift braking `59651fc1-7154-80a4-8009-1ae9e168a50c`, stage 4 shift `…1ae9e9f2dbfa`, the P2 sheet `…1ae9eb453559` and the R0 fixes 1–2 sheet `…1ae9ebe3f49b`.
- v3.2 (2026-12-16, Lead · Design's terms; R0 PASS): 8 boards from y 17000.
  - Sheets: ladder `1e3f8e34-3e20-80a9-8009-1aeb9bccdf29`, luminance and deuteranopia `…1aeb9ce995ee`, lamp on/off `…1aeb9d7acaee`.
  - States: limiter on `…1aeb9f858003`, limiter off `…1aebad678301`, 01 idle `…1aebaf62b868`, Dark shift `…1aebb147c6e5`, Dim cruise `…1aebb3456f33`.
- v3.3 (2026-12-16, B3 keystone; R0 B3 PASS): 4 boards at y 21800. They are the keystone on/off sheet `e61af2be-7bc3-8038-8009-1aed907f9c66`, the diff heat `…1aed921a0d71`, limiter on `…1aed947424a6` and limiter off `…1aed968f1e90`.
