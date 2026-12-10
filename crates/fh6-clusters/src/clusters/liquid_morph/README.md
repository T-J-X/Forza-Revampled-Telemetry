# Liquid Morph

Catalog row 56 · `ClusterTheme::LiquidMorph` (config value `"LiquidMorph"`) · Abstract category · target `concept` · Liquid Glass family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/liquid_morph/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/liquid_morph/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/liquid_morph.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/LiquidMorph_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster LiquidMorph
cargo test -p fh6-clusters liquid_morph
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters liquid_morph
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster LiquidMorph --stats
```
`preview-export --cluster` writes `mockups/LiquidMorph/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-abstract, 2026-12-01)
- Page `07 · LiquidMorph`: `f620700b-5e59-8077-8009-07f2ffd43ed2`.
- Round 2 boards (3840 × 2160, each holding the 1:1 crop of the computed 4K frame at its true position): idle `89e7ff4a-05a5-8099-8009-08032ffe4695`, cruise `30cd9ce6-ec0a-8053-8009-07f4831956cc`, stage `89e7ff4a-05a5-8099-8009-080330045db5`, redline `30cd9ce6-ec0a-8053-8009-07f4f1b0dc65`, braking `89e7ff4a-05a5-8099-8009-0803300e4c79`, lateral `89e7ff4a-05a5-8099-8009-0803301373bb`.
- Full 4K frames, crops, the contact sheet and the generator: `D:\FH6\dashes\liquid_morph\boards\2026-12-01_round2\`; round 1 and orch-reviewers' findings on it: `D:\FH6\dashes\liquid_morph\boards\2026-12-01_round1\`.
- Round 2 answers round 1: the rail necks into the gear drop (a drip), the speed and power drops hang from the gear drop and join it by the longitudinal-G blend length; flat-top bevels 36 and 18 px with Snell refraction (n 1.768) and exact Fresnel; shift lamps dark until their stage, shift role violet. Departures from the brief to log in the handover: the rpm is a rev ribbon under a thin rail (the ten drops are the shift stages only), and the y +170 channel is dropped.
- Round 3 (2026-12-08), answering orch-reviewers' round-2 re-check (`...\2026-12-01_round2\review_orch-reviewers\FINDINGS.md`): six boards at x 8440, ids prefixed `0b0f2908-51fb-80d7-8009-`: idle `10e5343d6e0b`, cruise `10e5344a7c7b`, stage `10e53457e8fa`, redline `10e53466cee9`, braking `10e53475f591`, lateral `10e53486f1b5`. Frames, crops, sheet and generator: `D:\FH6\dashes\liquid_morph\boards\2026-12-08_round3\`. Changes: three round drops in an asymmetric cascade (gear r125, speed r120 at 22° right, power r82 at 36° left, gaps 65 px) instead of pills; bevel blended by the smooth-union weights; the lean turns the side drops about the gear centre (8 px/g, gaps held) while the numerals stay; LED dies under the rail drops; a rev-light ring under each big drop's bevel; labels 36 px at #787C84; ribbon 11 px; Saira 500 tabular speed, 400 values. Departures to log once reviewed: ribbon as tach, the asymmetric cascade.
- Round 4 (2026-12-08), answering the round-3 re-check (`...\2026-12-08_round3\review_orch-reviewers\FINDINGS.md`): frames only, in `D:\FH6\dashes\liquid_morph\boards\2026-12-08_round4\` (no Penpot writer during the pace hold). Clear joins with a 5 px rim, a 1.15x dome over the gear numeral, the under-bevel light as a caustic brightest at the bottom, labels Titillium 700 40 px #767A82, ribbon alpha 0.75, power in the gear white. Round 3 agreed the departures to log: ribbon as tach and the asymmetric round cascade.
