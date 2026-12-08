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

## Penpot board (drawn ahead by orch-supercar, 2026-12-08)
- Round v1, direction A "Two faces, one ring" of `RESEARCH.md` §11.6, laid out from its proposed zone table. Renders are in `D:\FH6\dashes\lfa_v10_nurburgring\boards\v1\`:
  - the four states at 4K and their cockpit crops: AUTO for 01 and 02, SPORT for 03 and 04, as direction A's cruise and pull faces;
  - `alt_paper_03_redline_strobe.png`, the SPORT paper lifted by full throttle (option c of open ruling 1);
  - the sheets `sheet_v1_cockpit.png` and `sheet_v1_b.png`, the checks in `self_check\`, and the generator `gen_v1.mjs.txt`.
- Penpot page `07 · LfaV10Nurburgring` (`7d82493a-995e-805c-8009-10eb88d6a22b`). The image shapes: `01` `7d82493a-995e-805c-8009-10eb94775177`, `02` `…10eb95812185`, `03` `…10eb9695f3d4`, `04` `…10eb97aadc2c`, and option (c) `…10eb98ccdc2e`.
- Layout (4K px, ring centre (1920, 1795)):
  - **Ring:** gunmetal, Ø 520, with a 31 px band and white specular lips. Its 12 marks sit every 30°. The five on the right arc (12 to 4 o'clock) are the shift strip, lit outside-in and white at the limiter. The other marks are static at 0.19.
  - **AUTO face:** black with a blue rim glow. 0 at 6 o'clock, 30° per 1,000, dot ticks, and the red outer arc from the limiter to 10.
  - **SPORT face:** the annulus from r 156 to 242, held at #7B7B7B (option a). 8 sits at 12 o'clock and 0 to 4 are compressed to 15° per 1,000. The red sector runs from the limiter. The red bath is a steady 30 % fill at the limiter.
  - **Numerals:** Lexend, the nearest lit in AUTO and black on the paper in SPORT.
  - **Needle:** the family `primary` orange-red, tapered.
  - **Disc:**
    - Speed, Lexend 500 cap about 56, with the unit and a rule.
    - The gear, Lexend 800, cap about 84, with dim R and N either side.
    - The AUTO pill or the SPORT word.
    - The top-view car with tyre-temperature steps.
    - A 48×48 logo zone.
  - **Wings:** two shallow D-shaped wings. The bar arcs at r 300 show the front and rear tyre temperature (top) and fuel and torque (bottom). The LAP and EVENT slots sit at ±345.
- Self-check:
  - Pass: gear 19.2:1, speed 11.8:1, lit numeral 6.3:1, LAP 4.7:1, EVENT 6.2:1.
  - Static p95 is 0.099, and static parts are dimmer than the live data: yes.
- Open for the reviewers and the coordinator:
  - **Ruling 1, the white SPORT face against the static cap:** option (a) capped grey (drawn) or option (c) paper lifted by throttle (the alt render).
  - **The red bath:** the house rule's 30 % fill reads muddy over the capped grey.
  - **Fonts:** Lexend stands in for the LFA's wide round sans (OFL).
- Shared code: `needle_dial.rs` does not fit this dash. It has only a 270° scale and an `Afterimage::Lfa` with four ghosts, where the real car holds one Rev Peak. RESEARCH §11.7 asks the coordinator.
