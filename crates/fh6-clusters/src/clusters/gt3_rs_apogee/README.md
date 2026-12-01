# GT3 RS Apogee

Catalog row 54 · `ClusterTheme::Gt3RsApogee` (config value `"Gt3RsApogee"`) · Supercar category · target `inspired` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/gt3_rs_apogee/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/gt3_rs_apogee/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/gt3_rs_apogee.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/Gt3RsApogee_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster Gt3RsApogee
cargo test -p fh6-clusters gt3_rs_apogee
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters gt3_rs_apogee
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster Gt3RsApogee --stats
```
`preview-export --cluster` writes `mockups/Gt3RsApogee/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-supercar, 2026-12-01)
- Page `07 · Gt3RsApogee` (`180be92d-cb84-806f-8009-07ebc92767a3`) in the master file. Round v2, direction A of `RESEARCH.md` §11.6 ("Apogee Track Face"), as four 4K renders placed on the page: `01 idle` `e6c95bd1-6edc-80d6-8009-07f204ad4d43`, `02 mid cruise` `…07f20db0cda7`, `03 redline` `…07f216ea469e`, `04 drift braking` `…07f220816947`. A v1 vector draft of 02 (`56a46b4f-8045-807f-8009-07edc5e6c3ae`) is also on the page.
- The PC was out of RAM, so the Penpot writers timed out on text. The board was therefore drawn as SVG from one script and rendered at 3840×2160 by headless Chrome with the repo's OFL fonts. Files are in `D:\FH6\dashes\gt3_rs_apogee\boards\v2\`: the four states, 1:1 cockpit crops, `sheet_real_vs_board.png`, the SVG/HTML sources and the generator (`gen_v2.mjs.txt`).
- Layout (4K px, cockpit envelope 1440×560 from (1200, 1515)):
  - The dial is Ø500 at (1920, 1812), on a titanium ring R 250 to 262 with six safety-wired fasteners. The outer track runs R 217 to 250: white bars every 1,000 rpm (R 222 to 247) and 100-rpm ticks (R 233 to 246, lit from R 229).
  - The charcoal numeral band runs R 160 to 217, with numerals at R 188 (Barlow Semi Condensed 600, 38 px). The inner zone (R < 160) has a dark gold-foil tone.
  - The scale is turned with the shift rpm at 12 (`DialScale` Track maths; 240° sweep, 24° per 1,000 at a 10,000 top).
  - The gear is Saira Condensed 800, 236 px, centred at y 1754. The speed is Saira Condensed 600, 86 px, in a navy window chord from y 1874 to 1956.
  - The craft is a lemon #F2EA65 chevron riding R 236, with a throttle plume (an amber retro plume while braking). The apogee index is a 10×12 notch at 12 o'clock, `shift` colour at the limiter.
  - The docking strip is 12 caps of 52×22, gap 12, at y 1522, filling outside-in (`go`, `caution`, then `shift` at the limiter). Unlit caps are smoked lenses with a rim highlight.
  - The attitude ball is R 118 at (1440, 1830), in a cage and roll ring out to R 148 with 30° figures; yaw rate sits on a 220×10 strip at y 2004; the logo zone is 150×34 at (1365, 2036).
  - The transfer plot is at (2400, 1830): the next orbit at r₂ 140, with r₁ = 140 ÷ q.
- The shift assistant: the 100-rpm ticks from the gear's landing rpm up to the current rpm light up (#F5C84A with a glow). Below the landing rpm they stay a dim ochre track: dark until useful.
- **Round v3 (2026-12-01, after orch-reviewers' v2 findings):** image shapes on the page: `01` `ea437936-1e91-8099-8009-080106673f0b`, `02` `…0801076fcacd`, `03` `…0801087815c2`, `04` `…0801097d216e`. Renders and the generator are in `D:\FH6\dashes\gt3_rs_apogee\boards\v3\`. Changes from v2:
  - **Face:** the 992.1 RS face (5 at 12, 24° per 1,000, red bars at 9 and 10 at the lower right), with white Saira Condensed numerals. The two numerals nearest the rpm light up; the rest are static at about 0.2 luminance.
  - **Ticks:** the 100-rpm track is always in the car's yellow #DBBE49 at a low level. The shift assistant lights it brighter from the landing rpm.
  - **Shift index:** an index on the pod at the shift rpm, the apogee of each pull.
  - **Craft:** a 48 px sprite with a black keyline, and a dim flown arc from 0 rpm.
  - **Logo:** the logo zone and the car's "1/min × 1000" sit in the lower dead zone.
  - **Docking strip:** dark until the shift point, then a blue capture of lens caps that each have a core and a rim, kept inside the envelope.
  - **Ball:** a projected FDAI ball, with foreshortened meridians, 30° figures, red pole caps reachable at any pitch, three yellow needles (lateral G, longitudinal G, yaw rate) and LM-style rate scales (roll, pitch, yaw).
  - **Plot:** only the flown part of the transfer is bright; the readouts are in Saira Condensed, at least 18 px cap and with no jargon.
- **Logged instead of changed:** the "SHIFT AT" readout uses the speed-per-rpm learned from the current frame, as the code will. The four review states are synthetic and share no gearing (5th at 8,680 rpm = 152 mph, yet 4th at 5,200 rpm = 118 mph), so the readouts cannot agree with each other. The speed cap is about 81 px, not the brief's 96, to stay inside the car's navy window.
- The hardware is still drawn as placeholder gradients: the Blender step makes the machined pod, the safety-wired fasteners and the ball.
