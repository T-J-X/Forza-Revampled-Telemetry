# AMG MBUX Track Pace

Catalog row 57 · `ClusterTheme::AmgMbuxTrackPace` (config value `"AmgMbuxTrackPace"`) · Supercar category · target `recreation` · Modern Digital 2027 family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_mbux_track_pace/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/amg_mbux_track_pace/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_mbux_track_pace.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/AmgMbuxTrackPace_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AmgMbuxTrackPace
cargo test -p fh6-clusters amg_mbux_track_pace
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_track_pace
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxTrackPace --stats
```
`preview-export --cluster` writes `mockups/AmgMbuxTrackPace/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-supercar, 2026-12-08)
- Page `07 · AmgMbuxTrackPace` (`0b0f2908-51fb-80d7-8009-10e76137f123`) in the master file, round v1. Direction: the lap ribbon of `RESEARCH.md` §11.6, laid out from its proposed zone table. The image shapes on the page:
  - cockpit `01` `0b0f2908-51fb-80d7-8009-10e76ae93ec3`, `02` `…10e76bf91c87`, `03` `…10e76d097aa0`, `04` `…10e76e144173`;
  - hood `01` `…10e76f15d302`, `02` `…10e77015ff0c`, `03` `…10e77121e052`, `04` `…10e7722a516f`;
  - cockpit `02` in the real MBUX blue, as the palette-swap check `…10e77eb03a54`.
- Files are in `D:\FH6\dashes\amg_mbux_track_pace\boards\v1\`: 4K renders, cockpit and hood crops, `sheet_v1_cockpit.png`, `sheet_v1_hood_alt.png`, `sheet_real_board_sibling.png` (the real GT 63 TRACK PACE, this board, the merged Supersport), the glance and static checks in `self_check\`, and the generator (`gen_v1.mjs.txt`; SVG rendered by headless Chrome with the repo's OFL fonts).
- Cockpit (4K px):
  - **Centre:** the upshift bar is 12 cells, 760×24 at y 1523, filling outside-in, and is the only strobe. The gear is Saira Condensed 800, cap 140, centred at y 1626, with the amber `M` tag at (2016, 1568). The speed is Saira 300 italic, cap 56, at y 1752.
  - **Lap ribbon:** horizon at y 1818, near edge at 2034, near half-width 104. It is a pinhole projection of a road of constant curvature, cut off where it leaves 220 px. White band, primary-red edges, a thin `go`/`warning` tint line, and a gold chevron at y 1994.
  - **Left:** the G-Force panel, with a top line and a rule. The target is Ø248 at (1376, 1806), rings at 0.5/1.0/1.5 g, and 2.0 g at the edge. Four axis values, Saira Condensed 700, 36 px, and the total under it. Power, Gas and Brake are at the foot.
  - **Right:** the timing column from x 2270 to 2600: `Lap n`, the lap time (cap ~60), a delta box 240×80 with sign and arrow, Best and Last, three sector chips, and a 330×170 heading-up map labelled `TRAIL` or `LAP`.
  - **Logo zone:** 220×32 at y 2040.
- Hood (4K px):
  - **Centre:** the bar is 640×20 at y 1545. The gear has cap 100 at y 1620 and the speed cap 50 at y 1720. The delta bar is 520×28 at y 1792, growing from the centre (faster grows right in `go`), with the signed text and an arrow.
  - **Sides:** the G target is Ø192 at (1220, 1724). The lap time, `Lap n` and Best sit on the right. The map is dropped.
- Palette: red default (`primary` #E3122E) for structure lines, the target's rim and the ribbon's edges. `go` and `warning` mark the deltas, always with a sign and an arrow. Static labels are #767A80 (0.19). The board also shows cockpit 02 in blue to prove the parts are bound to roles.
- Held G maxima: a white numeral (7.0 to 8.3:1 at glance scale) with a red bar under it, plus the red axis tick. Red numerals measured only 3.1 to 3.5:1, so position and the bar carry "maximum", and the hue is not the only cue.
- Departures, to log in the handover:
  - The real TRACK PACE style shares Supersport's tunnel, mirrored rev scales and fire walls, and has a small-big-small gear strip. This dash drops all of these because the merged Supersport owns them (CATALOG sibling rule): one large gear, and the upshift bar as the only rev cue.
  - Red is the default palette, where the real display is blue (DESIGN_BAR §2).
- Self-check (`self_check\`):
  - Pass: gear 20.6:1 (hood 19.2:1), speed 7.1:1, lap time 11.4:1, delta box 6.5:1 (behind 5.3:1), Best row 5.1:1, power 6.8:1, G values 7.0 to 8.3:1.
  - Static p95 at or below 0.20 and dimmer than the live data in both views: yes.
  - Logged, not forced: the static "G-Force" caption reads 2.0:1, held at 0.19 for OLED care, the same conflict as Gt3RsApogee's captions.
