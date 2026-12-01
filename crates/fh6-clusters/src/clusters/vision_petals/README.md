# Vision Petals

Catalog row 51 · build #15 · `ClusterTheme::VisionPetals` (config value `"VisionPetals"`) · Abstract category · target `concept` · Liquid Glass family · cockpit.

A flower of clear sapphire petals, one for each gear. The revs open it exactly as d = R · (rpm − idle) ÷ (shift − idle), and it turns by one petal pitch as it opens, so at the shift point every petal passes through the middle and the figure ends on its own symmetry. Benchmark: the Breathe animation of Apple Watch (`RESEARCH.md` §1 and §11). Where petals overlap the glass is deeper and passes less light (`docs/specs/optics.md` §8, "Stacked floating pieces").

## Design board
- Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · VisionPetals` (`e49e5e49-ddfa-80ee-8009-04f6443b9d0d`).
- Boards (v1, 2026-11-29): `01 Idle` `10456061-031e-800e-8009-053a720798ef`, `02 Mid cruise` `10456061-031e-800e-8009-053a73b593be`, `03 Redline strobe` (v1.1) `10456061-031e-800e-8009-053d24f07d93`, `04 Drift braking` `10456061-031e-800e-8009-053a77339629`, gears at the shift point `10456061-031e-800e-8009-053a79048443`, signature moments (v1.1) `10456061-031e-800e-8009-053d271d14ef`, notes `10456061-031e-800e-8009-053af442bbfb`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/vision_petals/`: `mod.rs` (the `Cluster` impl, the zone table and its unit tests), `spec.md` (the brief), this README, `RESEARCH.md`, `HANDOVER.md`.
- `assets/clusters/vision_petals/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/vision_petals.rs`.
- `tests/golden/images/VisionPetals_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Commands
```
cargo run --release -p preview-export -- --cluster VisionPetals
cargo test -p fh6-clusters vision_petals
cargo run --release -p asset-forge -- --lane cloud build --set vision_petals
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster VisionPetals --stats
```
