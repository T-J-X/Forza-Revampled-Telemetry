# Shibuya Chromatic Prisma

Catalog row 26 · `ClusterTheme::ShibuyaChromaticPrisma` (config value `"ShibuyaChromaticPrisma"`) · Liquid Glass category · target `concept` · Sci-Fi family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/shibuya_chromatic_prisma/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/shibuya_chromatic_prisma/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/shibuya_chromatic_prisma.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ShibuyaChromaticPrisma_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ShibuyaChromaticPrisma
cargo test -p fh6-clusters shibuya_chromatic_prisma
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters shibuya_chromatic_prisma
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ShibuyaChromaticPrisma --stats
```
`preview-export --cluster` writes `mockups/ShibuyaChromaticPrisma/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (Penpot, drawn ahead by orch-liquid-glass, 2026-12-01)
Master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · ShibuyaChromaticPrisma` (`fa52d927-f350-80ef-8009-07e03dfa6ec0`). Drawn from section 0 of [RESEARCH.md](RESEARCH.md) before this dash's thread starts, refined in rounds with the `fh6-visual-review` checklist and sent to the reviewers' orchestrator; the build thread takes it over at its board step.

| Board | ID |
|---|---|
| v1 · Cockpit · 01 Idle | `fa52d927-f350-80ef-8009-07e03e24ae96` |
| v1 · Cockpit · 02 Mid cruise | `fa52d927-f350-80ef-8009-07e03e8cc050` |
| v1 · Cockpit · 03 Redline strobe | `fa52d927-f350-80ef-8009-07e03eb57f35` |
| v1 · Cockpit · 04 Drift braking | `fa52d927-f350-80ef-8009-07e03ee18f76` |
| v1 · Notes · zones, optics, motion | `98153eeb-49a6-80aa-8009-07ead01923fc` |

Board exports (4K frames and 1:1 envelope crops, round v1r6; the reviewers' v1r5 findings and the answer are beside them in `v1r5_review_orch-reviewers` and `v1r6_RESPONSE.md`) are on the external drive under `D:\FH6\dashes\shibuya_chromatic_prisma\boards\`.
