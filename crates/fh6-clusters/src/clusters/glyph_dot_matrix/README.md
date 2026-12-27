# Glyph Dot Matrix

Catalog row 6 · `ClusterTheme::GlyphDotMatrix` (config value `"GlyphDotMatrix"`) · Retro category · target `concept` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/glyph_dot_matrix/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/glyph_dot_matrix/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/glyph_dot_matrix.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/GlyphDotMatrix_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster GlyphDotMatrix
cargo test -p fh6-clusters glyph_dot_matrix
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters glyph_dot_matrix
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster GlyphDotMatrix --stats
```
`preview-export --cluster` writes `mockups/GlyphDotMatrix/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-retro, 2026-12-01)
Penpot master file, page `07 · GlyphDotMatrix` (`b568ed3f-64cd-806f-8008-fd9fe6b662c9`), round 1 at y 2600 and below (the pre-re-cut boards above it are marked superseded): `01_idle` `30cd9ce6-ec0a-8053-8009-07ef01f0b015`, `02_mid_cruise` `30cd9ce6-ec0a-8053-8009-07ef02177154`, `03_redline_strobe` `30cd9ce6-ec0a-8053-8009-07ef023e6426`, `04_drift_braking` `30cd9ce6-ec0a-8053-8009-07ef0264bf1d`, and proposal B (HP red) `02_mid_cruise_B_red` `30cd9ce6-ec0a-8053-8009-07ef028be094`. The 4K exports, SVG sources and the real-vs-board sheet are in `D:\FH6\dashes\glyph_dot_matrix\boards\r1\`; the layout follows `RESEARCH.md` §11.6. Reviews come back in `D:\FH6\orchestrators\reviewers\out\GlyphDotMatrix\`.
Round 2 (2026-12-01, after orch-reviewers' R1 findings: proposal A yes, B only as an OSD option; the speed package rebuilt as a real 4-character HDSP part), on the same page at y 7300: `01_idle` `e4d0c120-5960-80b5-8009-07fde35f7778`, `02_mid_cruise` `e4d0c120-5960-80b5-8009-07fde38ca9ff`, `03_redline_strobe` `e4d0c120-5960-80b5-8009-07fde3b7faf0`, `04_drift_braking` `e4d0c120-5960-80b5-8009-07fde3e21771`; exports in `D:\FH6\dashes\glyph_dot_matrix\boards\r2\`. Its asset kit and masters already exist on the unmerged branch `claude/prebuild-followup-batch-a` (36df44d6): the build thread starts from those and does not add a second kit block.
Round 3 (2026-12-08, after the R2 re-check), on the same page at y 9700: `01_idle` `d7533802-800c-8041-8009-10db5abba21f`, `02_mid_cruise` `d7533802-800c-8041-8009-10db5ae6f2f9`, `03_redline_strobe` `d7533802-800c-8041-8009-10db5b0f606e`, `04_drift_braking` `d7533802-800c-8041-8009-10db5b375e9c`; exports in `D:\FH6\dashes\glyph_dot_matrix\boards\r3\`; the decisions are in `spec.md`.
Round 4 (2026-12-08, r3 findings N1-N12), page y 12100: `01_idle` `75ca64ea-6610-80dd-8009-10f2aedd4ae2`, `02_mid_cruise` `75ca64ea-6610-80dd-8009-10f2af0461fc`, `03_redline_strobe` `75ca64ea-6610-80dd-8009-10f2af2c20f1`, `04_drift_braking` `75ca64ea-6610-80dd-8009-10f2af584ed5`; exports in `D:\FH6\dashes\glyph_dot_matrix\boards\r4\`.
Round 5 (2026-12-08, dyno at intensity 0.75; spec 29ac35eb logs the label exception), page y 14500: `01_idle` `c2a76036-9ed1-8048-8009-10fadc8a8140`, `02_mid_cruise` `c2a76036-9ed1-8048-8009-10fadcb758e5`, `03_redline_strobe` `c2a76036-9ed1-8048-8009-10fadce633d0`, `04_drift_braking` `c2a76036-9ed1-8048-8009-10fadd18c630`; exports in `D:\FH6\dashes\glyph_dot_matrix\boards\r5\`. Board status: every board-level finding closed or logged; what remains is build-thread asset work (spec.md, Phase 6 line) and a cold five-second read after the Update 7 hold.
