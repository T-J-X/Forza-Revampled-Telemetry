# AMG ONE F1

Catalog row 52 · `ClusterTheme::AmgOneF1` (config value `"AmgOneF1"`) · Hypercar category · target `recreation` · Race Dash family · cockpit.

Status: **a new design is on the board** (v8, "the revs light the room"; thread `Build AmgOneF1 dash`, branch `claude/dash-amg_one_f1`, pull request #56, a draft). `mod.rs` still draws v7, which TJX rejected on 2026-12-09. No visual code of v8 is written before TJX has said yes to the board.

The Mercedes-AMG ONE's driver display as a real, ray-traced room behind black glass. The ceiling is the rev counter: light channels between machined fins, lit from left to right, so the revs light the room. At the shift the whole room lights white; on the limiter it turns red, and only the tips of the two blades strobe. The gear stands in it as a solid machined numeral between two glass crescents that hold the gears before and after. Red anodised blades sweep up both walls, the dotted floor glows navy, and a machined ledge carries brake and power over the speed. Boost and its peak stand on the left, G in a ring of nine glass blocks on the right, the driven car's logo or the driver's name in the plinth.

- Concept, measurements, departures, motion and cost: [RESEARCH.md](RESEARCH.md), "v8 (2026-12-21)".
- Rules of this dash: [AGENTS.md](AGENTS.md); plans and commands: [SKILLS.md](SKILLS.md); what is left: [TASK.md](TASK.md); what happened: [HISTORY.md](HISTORY.md); the held rounds v5 and v6: [HANDOVER.md](HANDOVER.md).
- Penpot: page `07 · AmgOneF1` (`05a6efaa-c835-805e-8009-04e1aeb21e67`). The rows from y 0 to 8200 are v1 to v7; v8 is the row at y 9200.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_one_f1/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/amg_one_f1/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_one_f1.rs` (today v6's alcantara tile and wheel-bar plates; v8's room, gears and frame replace them).
- `tests/golden/images/AmgOneF1_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AmgOneF1
cargo test -p fh6-clusters amg_one_f1
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_one_f1
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgOneF1 --stats
```
`preview-export --cluster` writes `mockups/AmgOneF1/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
