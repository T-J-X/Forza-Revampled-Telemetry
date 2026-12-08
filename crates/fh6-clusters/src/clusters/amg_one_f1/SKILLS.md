# AmgOneF1: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps to skills.

## By step

| Step (CLUSTER_PROMPT.md) | Skills, agents, MCP | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations before opening a render. Read DESIGN_BAR §2 (AMG rule) and the shared AMG notes in [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md), "Shared AMG MBUX notes". |
| 1. R&D | web search, the built-in browser, `research-scout-lead` for a second read | Done on the branch: frames F1–F11 from the press photos and the game's cockpit, and the newest-screen research of 2026-12-01. Any new claim about the real screen (LED lit colours, typeface, red-edge width) is still unconfirmed: find a source or name it as this thread's own design. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Recorded in `RESEARCH.md` (branch). Re-run only if the kit or `common/` changed under the dash. |
| 2. Penpot | `penpot` MCP ([PENPOT.md](../../../../../docs/design/PENPOT.md)), `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Every change goes on the board first, then into code (CLUSTER_PROMPT.md step 2; a later Penpot change loops back through ComfyUI and Blender). Check the 1440×560 envelope, 4-digit power on the right meter and a square emblem on the badge plate. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | Raw-material prompts only (alcantara, carbon, anti-glare grain). Vet each tile at 1:1 before Blender. |
| 4. Blender | `blender-hero-assets` (hero library), `Blender` MCP for looking only | The wheel bar: carbon, 12 domed lenses in black cups, alcantara shoulders, three key azimuths. The audit found the shoulders and wings flat grey: the material must read at glance scale. |
| 5. Direction check | `fh6-visual-review` (DC lines), `cold-reviewer` once, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | TJX gave the direction directly (see AGENTS.md); his words decide. The thread posts a real-vs-board-vs-render sheet with each render (it did so for v3, v3.1 and v4). |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Allocation-free `update()` and `draw()`; palette roles only; the drawn rev scale capped before any loop. |
| 7. Verify | `rust-testing`, `gpu-lock`, `visual-review` | Goldens on lavapipe in WSL only ([goldens.md](../../../../../docs/goldens.md)); `dash_gates`; live bench against a scaffold dash. |
| 8. Product page | `preview-export` | `mockups/AmgOneF1/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The branch's `HANDOVER.md` is a draft; it still needs the closing checklist and `## Review panel`. |
| 10. Closing review | `fh6-visual-review` (V1–V26), `cold-reviewer` once, the four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, then the six-lead panel (`hmi-design-director` with the 3B hat, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The cold reviewer and seven skills ran once on 2026-12-01 at `27bb4c33`; the panel has not run. Put the render beside every finished AMG dash and every finished Hypercar dash in a `visual-review sheet` (CATALOG.md, "Tell it apart from its siblings"). |

## Reuse from the kit and common/

From `RESEARCH.md` (branch, `KPR2`, `KPR3`); the kit guide is [docs/kit/README.md](../../../../../docs/kit/README.md):
- `fh6_kit::Hysteresis` for speed, torque, boost, power and timer digits; `StrobeClock` with `Strobe::LIMITER` and `Strobe::breath` for the row only; `Spring` for the rev fill, the bend and the power ring; `Gradient`, `Shape::round_rect`, `Shape::arc`, `Polyline` (chunks of at most 8 segments); tabular `TextStyle`; images for the Blender plates.
- `common::shift::draw_pod` for the lens optics of the 12 LEDs (own left-to-right fill over it, as `BoschDdu`'s top LEDs do, because the real wheel does not fill outside-in).
- `common::hero_gear::HeroGear` for the gear entry; `common::speed::TabularSpeed`; `common::label::{logo_zone, LogoVariant}` so the logo zone shows brand, name or both; `common::race::format_fixed`; `common::VirtualLight` for the bar's three key azimuths; `common::bezel::level_alpha` with `housing::shown` for the optional housing.
- `housing.rs`: one `Some(false)` arm in `housing::default_for` (on the branch).
- No glass, fluid, particles or mesh: the Race Dash family uses none.
- LIBRARY GAP lines in `RESEARCH.md` §8: a 34 px LED lens cap pair (unless the board accepts the shared 32 px caps), and a bead-blasted aluminium swatch for the optional housing's edge. The kit's font pack has no italic Saira; the scale's italics use the kit's synthetic slant (branch `HANDOVER.md`).

## Assets

- **Pre-build kit** (`assets/clusters/amg_one_f1/prebuild/manifest.json`, on `main`): `carbon_twill_rim` (Blender swatch, 4096², with normal and rmh) for the bar's carbon; `antiglare_matte_grain` (computed, 4096 master) as a micro-grain of at most 4% luminance over the screen face. Deferred by the kit: the housing, the rim and the LED caps.
- **Recipe:** `tools/asset-forge/src/recipes/amg_one_f1.rs`: 11 lines (empty) on `main`; on the branch it builds the ComfyUI alcantara tile (seed 52016) and the Blender wheel bar (`amg_one_f1::bar_scene`, Cycles 384 samples, keys at −135°, −160°, −110°).
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters amg_one_f1 build --set amg_one_f1`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild amg_one_f1`
- **Still called for by the brief and research:** the anti-glare matrix of the screen face (the prebuilt grain exists; the branch's `mod.rs` and `ASSETS.md` do not use it); the optional housing's machined metal edge.
- **Masters:** `D:\FH6\dashes\amg_one_f1\masters\` first; Google Drive `FH6 WheelDash v2 - 4K Masters\amg_one_f1\` as the fallback.

## Penpot

- Page `07 · AmgOneF1` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- IDs recorded in the branch's `README.md`: page `05a6efaa-c835-805e-8009-04e1aeb21e67`; board `AmgOneF1 · v4 modern screen · 02 mid cruise` `3eee7194-b75b-8003-8009-0652ab82de81`; board v3 (approved for the recode) `93a2be9b-27c0-8018-8009-057ea7442ff1`; the four state boards of the first pass (IDs not recorded).
- Export boards to `D:\FH6\dashes\amg_one_f1\boards\` (empty on 2026-12-01).

## Review commands

Run from the repo root. `GL` stands for `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; `VR` for `cargo run --release -p visual-review --`.

| Command | Lock lane |
|---|---|
| `cargo check -p fh6-clusters -p asset-forge` | build (`GL run --lane build ...`) |
| `cargo test -p fh6-clusters amg_one_f1` and `cargo test -p asset-forge amg_one_f1` | build |
| `cargo test -p fh6-clusters --test dash_gates` | build (no GPU) |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings` | build |
| `cargo run --release -p preview-export -- --cluster AmgOneF1` (cockpit) | `gpu.lock` (`GL run -- ...`) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images amg_one_f1` on lavapipe in WSL, then twice without the variable | build ([goldens.md](../../../../../docs/goldens.md)) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgOneF1 --stats --bench-seconds 60 --bench-out mockups/AmgOneF1/live_bench.md`, with `mock-udp --scenario bmw_m4_cs`, and once on a scaffold dash | `gpu.lock`; tell TJX first |
| `$VR glance mockups/AmgOneF1/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none |
| `$VR flash mockups/AmgOneF1/sequence --frames 30-41` (the row only may flash) | none |
| `$VR static mockups/AmgOneF1/01_idle.png ... mockups/AmgOneF1/sequence` | none |
| `$VR tiles mockups/AmgOneF1/02_mid_cruise.png --anchor cockpit --region <bar zone> --zoom 3` (AHP12 macro of the LED lenses) | none |
| `$VR cvd mockups/AmgOneF1/03_redline_strobe.png` (LED stages must read without colour) | none |
| `$VR sheet <real photo> mockups/AmgOneF1/02_mid_cruise.png@cockpit --labels "real|render"` | none |
| `$VR blind mockups/AmgOneF1 --seed <new n> --anchor cockpit --mask <logo zone>` | none |
