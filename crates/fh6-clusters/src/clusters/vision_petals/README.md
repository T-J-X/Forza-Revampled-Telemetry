# Vision Petals

Catalog row 51 · build #15 · `ClusterTheme::VisionPetals` (config value `"VisionPetals"`) · Abstract category · target `concept` · Liquid Glass family · cockpit.

A flower of clear sapphire petals, one for each gear. The revs open it exactly as d = R · (rpm − idle) ÷ (shift − idle), and it turns by one petal pitch as it opens, so at the shift point every petal passes through the middle and the figure ends on its own symmetry. Benchmark: the Breathe animation of Apple Watch (`RESEARCH.md` §1 and §11). Where petals overlap the glass is deeper and passes less light (`docs/specs/optics.md` §8, "Stacked floating pieces").

## Design board
- Penpot master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · VisionPetals` (`e49e5e49-ddfa-80ee-8009-04f6443b9d0d`).
- Boards (v1, 2026-11-29): `01 Idle` `10456061-031e-800e-8009-053a720798ef`, `02 Mid cruise` `10456061-031e-800e-8009-053a73b593be`, `03 Redline strobe` (v1.1) `10456061-031e-800e-8009-053d24f07d93`, `04 Drift braking` `10456061-031e-800e-8009-053a77339629`, gears at the shift point `10456061-031e-800e-8009-053a79048443`, signature moments (v1.1) `10456061-031e-800e-8009-053d271d14ef`, notes `10456061-031e-800e-8009-053af442bbfb`. Moved to y 9600 and renamed "v1 (superseded 2026-11-29)".
- Boards (v2, 2026-11-29, after the first cold review): `01 Idle` `10456061-031e-800e-8009-058083f432b1`, `02 Mid cruise` `10456061-031e-800e-8009-058089d6473c`, `03 Redline strobe` `10456061-031e-800e-8009-05808cbce0e7`, `04 Drift braking` `10456061-031e-800e-8009-05808ff0cd7f` (y 0).
- Boards (v3, 2026-12-16, rev limiter built into the flower, no bead row; R0 requested): `01 Idle` `a267a68e-ac3f-8050-8009-1abb47f4c23d`, `02 Mid cruise` `a267a68e-ac3f-8050-8009-1abb4b0e725a`, `03 Redline strobe` `a267a68e-ac3f-8050-8009-1aba4fb5a035`, `04 Drift braking` `a267a68e-ac3f-8050-8009-1abb51ea4c2b` (y 2400); rev instrument stages `a267a68e-ac3f-8050-8009-1abb5f4c0875` and petal count per gear `a267a68e-ac3f-8050-8009-1abb6e87ad63` (y 4800). Superseded by v3.1. Exports in `D:\FH6\dashes\vision_petals\boards\v3\`.
- **Boards (v3.1, 2026-12-16, R0 yes), current for states 01, 02 and 04 and the gear sheet** (y 7200): `01 Idle` `005c537e-0bee-80da-8009-1abf60c9394d`, `02 Mid cruise` `005c537e-0bee-80da-8009-1abf64af37a3`, `03 Redline strobe` `005c537e-0bee-80da-8009-1ac00bd3a522`, `04 Drift braking` `005c537e-0bee-80da-8009-1ac00f5f4c64`, stage sheet `005c537e-0bee-80da-8009-1ac01c68b785`, gear sheet `005c537e-0bee-80da-8009-1ac0417bb35f`, optics evidence at x 24000.
- **Boards (v3.2, 2026-12-22, the limiter after ruling 69), current for state 03 and the stages** (y 7200): stage sheet `48683b57-ee84-8015-8009-22952356e557` (x 32000), `03 Redline strobe` `48683b57-ee84-8015-8009-229524f792e8` (x 36000). Exports in `D:\FH6\dashes\vision_petals\boards\v3.2\`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/vision_petals/`: `mod.rs` (the `Cluster` impl, the zone table and its unit tests), `lines.rs` (the ring scale bent through the petals), `spec.md` (the brief), this README, `RESEARCH.md`, `HANDOVER.md`.
- `assets/clusters/vision_petals/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/vision_petals.rs`.
- `tests/golden/images/VisionPetals_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Commands
```
cargo run --release -p preview-export -- --cluster VisionPetals
cargo test -p fh6-clusters vision_petals
cargo run --release -p asset-forge -- build --set vision_petals
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster VisionPetals --stats
```
