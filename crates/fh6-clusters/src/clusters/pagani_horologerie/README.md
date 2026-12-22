# Pagani Horologerie

Catalog row 8 · `ClusterTheme::PaganiHorologerie` (config value `"PaganiHorologerie"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/pagani_horologerie/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/pagani_horologerie/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/pagani_horologerie.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/PaganiHorologerie_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster PaganiHorologerie
cargo test -p fh6-clusters pagani_horologerie
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters pagani_horologerie
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster PaganiHorologerie --stats
```
`preview-export --cluster` writes `mockups/PaganiHorologerie/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-hypercar, 2026-12-01)
Page `07 · PaganiHorologerie` (`aafb1b1d-d2ca-802d-8009-07f01e2754ec`) in the master file. Board v1 recreates the Pagani Utopia binnacle from the reference photos (step 1 is in `RESEARCH.md`, "Step 1 completed ahead").

| Board | ID |
|---|---|
| Render, cockpit, 01 idle | `aafb1b1d-d2ca-802d-8009-07f020c63988` |
| Render, cockpit, 02 mid cruise | `aafb1b1d-d2ca-802d-8009-07f02251e39c` |
| Render, cockpit, 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f023b6ef98` |
| Render, cockpit, 04 drift braking | `aafb1b1d-d2ca-802d-8009-07f0252cbf3c` |
| Notes (layout, mapping, departures, motion) | `aafb1b1d-d2ca-802d-8009-07f0387ad753` |

The board's vector source (`gen.mjs`), its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\pagani_horologerie\boards\v1\`.

Board v2 (2026-12-08, after a pre-review of v1): `0b0f2908-51fb-80d7-8009-10e7a78ff7b3` (01 idle), `…10e7b378def0` (02 mid cruise), `…10e7b4d07ce1` (03 redline strobe), `…10e7b6357b93` (04 drift braking), notes `…10e7b6584c7d`; renders and source in `D:\FH6\dashes\pagani_horologerie\boards\v2\`.

Page `07 · PaganiHorologerie` is `aafb1b1d-d2ca-802d-8009-07f01e2754ec`. The boards the code follows (2026-12-16, each 3840x2160, eight states: 01 idle, 02 mid cruise, 03 build-up, 04 shift, 05 limiter tip on, 05b tip off, 06 drift braking with the LAT G / LONG G fallback, 07 a four-digit torque):

- Board v3.5 (Lead · Design R3 ruling and gate round 2: satin-black chapter ring, polished domed silver centre, hub 0.17 of the outer ring, fluted crescent, lit outer rim, LIFTER lobe, lit needle core, plaque at 62 px, drum lip bed; drawn before the code and plate v6), rows y 26200 and 28600: `d7bb73c7-0b58-8043-8009-1abdf2d95a32` (01), `…1abdf308237d` (02), `…1abdf335edf4` (03), `…1abdf36815d6` (04), `…1abdf38e6587` (05), `…1abdf3b54337` (05b), `…1abdf3dd64fb` (06), `…1abdf40b7c8f` (07); notes `…1abdf438ceac`. Files: `D:\FH6\dashes\pagani_horologerie\boards\v3.5\` (`gen45.mjs`, `paint_v6_preview.py`).
- Board v3.6 (gate round 2 item 3: a soft shadow under each needle on the dial, lume outline +3 px, sigma 4, black 0.8; and the hub lamp drawn in 04, 05 and 05b), rows y 31000 and 33400: `7bf32ad4-fe13-808e-8009-1b0c53646527` (01), `…1b0c539c4592` (02), `…1b0c53d25c30` (03), `…1b0c5405b5bf` (04), `…1b0c543a30b1` (05), `…1b0c5465f81a` (05b), `…1b0c5493615e` (06), `…1b0c54c13f69` (07). Files: `D:\FH6\dashes\pagani_horologerie\boards\v3.6\`.
- Board v3.4 (blur-gate type, cream print #E8DEC8, whole drum neighbours), rows y 16200 and 18600: `44c4c06d-a570-8063-8009-1a68c045809d` (01), `…1a68c056833a` (02), `…1a68c0668f2c` (03), `…1a68c076b739` (04), `…1a68c0851798` (05), `…1a68c092cb5c` (05b), `…1a68c0a0cd73` (06), `…1a68c0af1f9f` (07), notes `…1a68c0bd4527`; source `D:\FH6\dashes\pagani_horologerie\boards\v3.4\` (`gen44.mjs`).
- Board v3.3 (plaque units, small row units, the G fallback, build-up 9 px at 0.85), rows y 21200 and 23600: `d59a49ac-ae0a-8079-8009-1a6499b91d6c` (01), `…1a6499c778e9` (02), `…1a6499d45da2` (03), `…1a6499e11943` (04), `…1a6499edd8cd` (05), `…1a6499f8e68d` (05b), `…1a649a0516d8` (06), `…1a649a1253ca` (07), notes `…1a649a1de5fa`; source `boards\v3.3\` (`gen43.mjs`).
- Board v3.1 (orch-hypercar), rows y 11200 and 13600, six states.
