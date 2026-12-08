# Revuelto Corsa

Catalog row 67 · `ClusterTheme::RevueltoCorsa` (config value `"RevueltoCorsa"`) · Supercar category · target `inspired` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/revuelto_corsa/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/revuelto_corsa/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/revuelto_corsa.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/RevueltoCorsa_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster RevueltoCorsa
cargo test -p fh6-clusters revuelto_corsa
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters revuelto_corsa
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster RevueltoCorsa --stats
```
`preview-export --cluster` writes `mockups/RevueltoCorsa/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-supercar, 2026-12-08)
- Round v1, direction A "Corsa Letterbox" of `RESEARCH.md` §11.6, laid out from its proposed zones (Z0 to Z11). Z12, the optional hexagon pod, is not drawn: the honeycomb already carries the hexagon. Renders are in `D:\FH6\dashes\revuelto_corsa\boards\v1\`:
  - the four states at 4K and their crops, and `sheet_v1_cockpit.png`;
  - `sheet_board_vs_real.png`, beside Lamborghini's Corsa render;
  - the checks in `self_check\` and the generator `gen_v1.mjs.txt`.
- Layout (4K px):
  - **Ground:** a dark honeycomb (flat-top cells, about 48 px pitch, 3 px walls #24242A), clipped to a chamfered letterbox and brighter towards the wings.
  - **Rev arc:** chord 1,051, sagitta 96, apex at (1920, 1550). The numeral spacing is the real one, read from ref_01: 0 to 4 small and dim, 5 to 10 large, 10 in red. There is a tick every 100 rpm, a live white fill and marker, and the red hatch from the limiter.
  - **Top edge:** the lit red top edge with a V-notch at each end, rising to the corner strips.
  - **Gear:** an outlined, slanted (12°) Michroma gear in red, with a bright core line. Red alone reaches about 4.6:1, short of the gear's 7:1 gate.
  - **Shift strip:** the Y arms, 6 cells each, outside-in, white at the limiter. This is our idea, as in the brief; the Y inside the real display is unconfirmed.
  - **Speed and mode:** the speed in Saira Condensed 600, the CORSA plate, and the logo zone.
  - **Wings:** a G ring and total on the left; power with its bar on the right (4-digit "1015 hp" fits).
  - **Edges:** outer bars for throttle and brake, white with red ends, and corner strips for tyre temperature in four steps.
- Self-check:
  - Pass: gear 8.5:1, speed 13.7:1, power 9.6:1, lit numeral 6.6:1.
  - Static p95 at or below 0.20 and dimmer than the live data: yes.
- Open for the reviewers:
  - Whether the Y arms (our shift strip) suit the car, since the real display shows no shift lights.
  - The gear's bright core line against the real thin red outline.
  - The honeycomb density.
  - All lit images are Lamborghini's renders, not a production car (RESEARCH §11.1).
- Penpot page `07 · RevueltoCorsa` (`7d82493a-995e-805c-8009-10edf2da8f98`). The image shapes: `01` `7d82493a-995e-805c-8009-10edfa95f6f5`, `02` `…10edfc2be3b7`, `03` `…10edfd6c1ca3`, `04` `…10edfe7c410a`.
