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
- **Round v4 (2026-12-08, after orch-reviewers' v3 re-check)**: renders, crops, glance and static checks and the generator in `D:\FH6\dashes\gt3_rs_apogee\boards\v4\` (`self_check\`). What changed:
  - **Apogee tab:** a 10×18 ceramic tab at the shift rpm on the pod (R 248 to 266), static at about 0.18 luminance; at capture it turns the shift blue and glows.
  - **Numeral band and labels:** the band drops to near black (#080808 to #0E0E0E). Static numerals and labels are #76787C (luminance 0.188). The two lit numerals near the craft are Saira Condensed 700 at 48 px (8.4:1 at glance scale).
  - **Readouts:** "SHIFT NOW" alone at capture, with no second line. Units on every delta ("TO SHIFT +73 MPH"). The readout block is dimmer and smaller (32/26 px, #C9CED6/#A9AEB5), so it ranks below the speed.
  - **Board note on 02:** a note outside the envelope says the synthetic state's 191 mph is above the RS's 184 mph top speed.
  - **Ball:**
    - The FDAI pole patches are a dark non-alert red (#3A1717). They are logged as the ball's physical marking, with no state meaning, so "colour means state" holds.
    - The 30° figures are drawn only away from the limb, the centre, the needles, the prograde marker and each other.
    - The needles are 6 px with a thin dark edge and stop 32 px short of the centre. The nose symbol is narrower, and the prograde marker has a black keyline.
    - Yaw rate is labelled "YAW RATE · MODEL" until check C confirms `angular_velocity_y`.
  - **Text rendering:** rendered with greyscale anti-aliasing (Chrome `--disable-lcd-text`).
- **Self-check on v4** (`visual-review`, numbers in `self_check\`):
  - Static p95 is 0.187, and static parts are dimmer than the live data: both yes.
  - Gear 20.4:1, speed 14.0:1, lit numeral 8.4:1, readout 4.9:1, NEUTRAL 5.3:1: all pass.
  - Still under 4.5:1 at glance scale, and logged:
    - The static numerals (2.1:1), the apogee tab at rest (1.8:1) and the micro-labels (1.6 to 3.1:1, bold). These are rank-5 static captions held at 0.19 luminance for OLED care, so the static cap and the glance gate cannot both hold for them.
    - The idle FDAI needle over the sky half (2.7:1). A thin rank-4 needle over a lit hemisphere; making it wider would turn it into a bar.
- **Speed cap, reason corrected:** the round-2 re-check showed that the car's window does not limit the speed. The inner zone (R 160) cannot hold both the brief's gear cap (190) and speed cap (96). The gear keeps rank 1 at a cap of about 147, and the speed keeps a cap of about 81 in a navy window about 1.6 times the car's. Speed reads 14.0:1 at glance.
- v4 image shapes on page `07 · Gt3RsApogee`: `01` `0b0f2908-51fb-80d7-8009-10e49192b3b8`, `02` `…10e49314f7e5`, `03` `…10e494b69f06`, `04` `…10e496213c2f` (named `v4 · <state>`, locked).
- **Round v5 (2026-12-08, after the round-3 findings, `boards\v4\review_orch-reviewers\FINDINGS.md`):** renders and the generator are in `D:\FH6\dashes\gt3_rs_apogee\boards\v5\`. Image shapes on the page: `01` `75ca64ea-6610-80dd-8009-10f5a80642d9`, `02` `…10f5a92b0349`, `03` `…10f5aa39dd53`, `04` `…10f5ab4a2c12`. Changes:
  - The numeral band is true black (#000000), as the review asked, so the 0.19 numerals sit on black.
  - The dim 100-rpm yellow track is lowered to 34 % opacity. The static spots at 0.203 to 0.224, such as pixel (1678, 1838), are gone.
  - The nose symbol is smaller, so the 04 ball centre is clearer.
  - Self-check: static p95 is 0.187. The listed areas over the cap are gear glyphs that overlap between states, plus one 86 px antialiasing area at 0.202. On `visual-review glance` the static numeral still reads 2.2:1, because the glance blur averages a 44 px numeral with black. Unblurred, 0.188 on black is 4.75:1, the figure the review used.
  - Still open: V15 (the car's brightest ring is its numerals on a lit bezel), and V17, TV1 to TV3 and TV6 (flat ring; the Blender plate is the asset step).
- **Round v6 (2026-12-08, after orch-reviewers' v5 re-check, `D:\FH6\dashes\gt3_rs_apogee\boards\v6`):**
  - **Scale numerals:** Saira Condensed 800 at 54 px (v5: 600 at 44 px), still #76787C. The two lit numerals beside the craft are 800 at 58 px. At the gate the static numerals read 2.7–3.3:1 (v5 2.2–2.3:1), which is still under 4.5:1. They are logged as an exception in `spec.md`, with the arithmetic.
  - **Static bars:** the major bars are drawn over the flown arc, which had lifted the 0 bar to 0.224 in every state. They are one step darker (#6E7074, 0.16). Every static structure area is now at or below 0.187, including the two tick edges at (2125, 1743) and (2131, 1670) that v5 left at 0.201–0.204. The only areas over the cap are gear glyphs that overlap between the four states, which are live.
  - **Ball centre:** the nose symbol is gone, so the prograde marker and the needles' 32 px stop gap are the only centre marks.
  - **Board note:** the 02 note about the synthetic gearing is no longer drawn in the frame. It stays here: review state 02 gives 191 mph at the shift point, above the GT3 RS's 184 mph top speed, because the four states share no gearing.
  - Drawn offline (headless Chrome, generator copy `gen_v6.mjs.txt`), then imported to the Penpot page (named, locked): v6 shapes 75ca64ea-6610-80dd-8009-11442b9248c4 (01), …11442cca9b91 (02), …11442e2085fb (03), …11442f37d30e (04), at y 20800 and 23100.
  - Still open: V15, and V17, TV1 to TV3 and TV6, which wait on the Blender plate (asset-forge recipe `gt3_rs_apogee`, in progress).
- **v6 review (orch-reviewers, 2026-12-09, `boards6eview_orch-reviewersFINDINGS.md`):** fixes 2, 3, 4 and 5 are yes. Fix 1: the reviewers measured the numerals at 3.0 and 2.7:1, the same as the self-check. V6 stays "no, with a logged exception" (`spec.md`), which only the panel and TJX can accept. Nothing else is open on the board, so it goes to the asset steps. V15, V17 and TV1 to TV3 and TV6 wait on the Blender plate.
