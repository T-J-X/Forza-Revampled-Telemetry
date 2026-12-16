# Bugatti Tourbillon

Catalog row 9 · `ClusterTheme::BugattiTourbillon` (config value `"BugattiTourbillon"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/bugatti_tourbillon/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/bugatti_tourbillon/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/bugatti_tourbillon.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/BugattiTourbillon_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster BugattiTourbillon
cargo test -p fh6-clusters bugatti_tourbillon
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters bugatti_tourbillon
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster BugattiTourbillon --stats
```
`preview-export --cluster` writes `mockups/BugattiTourbillon/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-hypercar, 2026-12-01)
Page `07 · BugattiTourbillon` (`1f56c9c2-6544-80e9-8009-07e252a738b7`) in the master file. Board v1.1 recreates the real three-dial cluster from the reference photos (step 1 is in `RESEARCH.md` section 11).

| Board | ID |
|---|---|
| Render v1.1, cockpit, 01 idle | `ea1f2d55-c4b9-8054-8009-07ebb96ca0b0` |
| Render v1.1, cockpit, 02 mid cruise | `ea1f2d55-c4b9-8054-8009-07ebc850577c` |
| Render v1.1, cockpit, 03 redline strobe | `ea1f2d55-c4b9-8054-8009-07ebe33d7e6a` |
| Render v1.1, cockpit, 04 drift braking | `ea1f2d55-c4b9-8054-8009-07ebecb98a29` |
| Render v2.3, cockpit, 01–04 (four fix rounds) | `a02f9124-ff44-8029-8009-07fc86225407`, `…07fc8e697efa`, `…07fc9591be35`, `…07fca51dfb5e` |
| Notes v2.3 | `a02f9124-ff44-8029-8009-07fcb5028afd` |
| Notes (layout, mapping, departures, motion) | `ea1f2d55-c4b9-8054-8009-07ebfc995778` |
| Vector, 01 / 03 / 04 (SVG import; 02 did not land) | `1f56c9c2-6544-80e9-8009-07e845a40428`, `…07e84b2b2491`, `…07e850ec6fd1` |

The board's vector source, its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\bugatti_tourbillon\boards\v1\` (`gen.mjs` writes the SVGs). Penpot's export did not answer on 2026-12-01, so the PNGs there are the review evidence.

### Board v2.7 (1:1 with the real cluster in mph; Lead · Design R0 PASS, 2026-12-16)
Image boards at y 11000 on the same page, from `D:\FH6\dashes\bugatti_tourbillon\boards\v2.7\` (`gen27.mjs`):

| Board | ID |
|---|---|
| `01_rest` | `59651fc1-7154-80a4-8009-1ae81d6b8c4c` |
| `02_mid_cruise` | `59651fc1-7154-80a4-8009-1ae81d8c1ca4` |
| `04_shift` (at shift, under limiter) | `59651fc1-7154-80a4-8009-1ae81dad5ece` |
| `05_limiter` | `59651fc1-7154-80a4-8009-1ae81dcc757e` |
