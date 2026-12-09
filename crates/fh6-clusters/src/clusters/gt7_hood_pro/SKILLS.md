# Gt7HoodPro: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU and build lock rules. The phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

The dash is merged; a rework (see [TASK.md](TASK.md)) walks the steps of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md).

| Step | Load | What it means for Gt7HoodPro |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations before opening renders. Read HANDOVER.md's "Rev strip fix" section first: the closing tables above it describe older commits |
| 1 R&D | web search, the built-in browser | Extend [RESEARCH.md](RESEARCH.md); its gaps: a GT7 race or pull video to confirm the dark-until-alert strip and the alert range (93% from the tokens against the panel's suggested 85%), the limiter blink rate, the hues from one soft JPEG. Read `gt7_modular_tripod/RESEARCH.md` point 20 and `gt7_cockpit_pro/RESEARCH.md` (siblings) |
| 1b gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory the recipe's plate and tile, the hero library's black glass, chrome, enamel and carbon, `common::gball`, `tyre_slip`, `speed`, `hero_gear`; no `prebuild/` folder exists for this dash. `Gt7CockpitPro` shares this dash's parts (PREBUILD.md) |
| 2 Penpot | `penpot` MCP through a `gpu-lock --lane penpot` copy; `driver-glance-and-motion-audit`; `automotive-hardware-parity` (`AHP11`) | Page `07 · Gt7HoodPro`: bring the v3 boards up to the code (no thousand marks, no tinted zone, dark below the alert, red run) before any new code |
| 3 ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The forged-carbon texture (seed 73101); name only the material. The panel found the carbon not nameable at glance size |
| 4 Blender | `blender-hero-assets` | The plate and the tile at three light azimuths. Lessons in HANDOVER.md: keep the zenith dark, light long edges with strips straight up and down, bake nothing a setting can move |
| 5 Direction check | `fh6-visual-review` steps 1–6, `cold-reviewer`, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11` daylight bonnet), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Hood only: the 4K hood render and its road composite stand in for the cockpit composite. A new blind read is due: V4 and V5 predate the rev strip fix |
| 6 Build | `rust-best-practices`, `rust-skills`, `rust-testing` | Keep `geom.rs` and the drift test `the_recipe_renders_the_same_band`; `hardware::blend` sums coverage to one |
| 7 Verify | `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM12`–`DGM14`) | Lavapipe goldens; a GPU time on the PC's card for the post-fix build (not re-measured after PR #38) |
| 8 Product page | `preview-export` | `mockups/Gt7HoodPro/index.html` with the card's GPU times, not llvmpipe's (panel finding) |
| 9 Handover | [program/HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Append a section to HANDOVER.md that says which earlier lines it changes, as the rev strip fix did |
| 10 Closing review | fixed checklist, four quality-bar skills, `design:accessibility-review`, `rust-review`, the six-lead panel (`hmi-design-director` 3B hat, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker`) | The panel ran once, on the rev strip fix (head `125c053`); a rework runs it again on its own build |

## Reuse from the kit and common/

- `common::HeroGear`, `common::TabularSpeed`, `common::VirtualLight`, `gball::felt_force`: the gear, the speed, the light swing, the tyre loads.
- `fh6_kit::Hysteresis` for the speed and trip; the kit's MSDF text with tabular figures.
- The module's own `RevBar` (alert, strobe on its own clock from the shift point), `Tile`, `tyre_load`, `static_ink`, keyline helpers.
- What the kit lacks (HANDOVER.md "Requests for shared code" and the panel; RESEARCH.md has no `LIBRARY GAP:` lines): an MSDF outline for keylines (the keylines are stamped glyph copies); a hero-library texture cache keyed on file bytes; a ComfyUI master copied under its ledger name; a steer value in the review telemetry; `VirtualLight::settled()`; a near-black floor in `fh6_kit::testing::compare`.

## Assets

- Pre-build kit: none of its own. PREBUILD.md notes that `Gt7CockpitPro` shares this dash's parts.
- Recipe: [tools/asset-forge/src/recipes/gt7_hood_pro.rs](../../../../../tools/asset-forge/src/recipes/gt7_hood_pro.rs), built (third materials pass, tile moved by TJX's spacing pins): the ComfyUI forged carbon (seed 73101, 4096 px seamless) rendered into the plate's car chip, and the Blender plate and suggested-gear tile.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters gt7_hood_pro build --set gt7_hood_pro`, then `cargo run --release -p asset-forge -- cloud down`. No `prebuild gt7_hood_pro` (no kit).
- Open asset work from the panel and the audit: carbon that reads as carbon (clear coat), black glass that is black, domed tyre lenses that read, boost marks wider than 1 to 2 px, a car and tyre icon that reads at a glance, a boost scale, an odometer pill in the band's language; the data, AO, rmh and emission passes are off. Retire `assets/gt7_hood_pro_plate.png` (the v1 plate).
- Masters: `D:\FH6\dashes\gt7_hood_pro\masters\`, with the Google Drive folder `gt7_hood_pro\` as the fallback.

## Penpot

- Page `07 · Gt7HoodPro` (`6fe75c5e-bb22-8084-8008-fd908bb325c8`). v3 boards "Gt7HoodPro · <state>", hood 01 to 04 (prefix `347e5ae2-9e0b-80b1-8009-`): `03764221bdf2`, `03764325442f`, `0376442ccff0`, `0376456775b0`; motion and material notes `03626a7db219`. The v2 zone-table boards and the old design's five boards are kept as "superseded · …" (README.md).
- The v3 boards still show the thousand marks, the tinted alert zone, a lit run below the alert and the violet alert colour.
- Guide: [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md).
- Export the boards to `D:\FH6\dashes\gt7_hood_pro\boards\` (empty on 2026-12-01).

## Review commands

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster Gt7HoodPro` (hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters gt7_hood_pro` | build lane; the golden test renders, so `gpu.lock` too |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters gt7_hood_pro` | WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)) |
| `cargo test -p asset-forge gt7_hood_pro` | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `cargo run --release -p visual-review -- flash mockups/Gt7HoodPro/sequence --frames 30-41` | none (CPU) |
| `visual-review` `glance` (hood renders and the road composite), `static`, `stretch`, `cvd`, `motion`, `diff`, `blind`, `sheet` (against the GT7 Bonnet View reference) | none (CPU) |
| Live bench: `mock-udp --scenario bmw_m4_cs --rate-hz 60`, then `FH6_WheelDash --demo --cluster Gt7HoodPro --stats --bench-seconds 60 --bench-out mockups/Gt7HoodPro/live_bench.md`, once on a ☐ scaffold dash, and with `--scenario parked` | `gpu.lock` |

## Who to ask, and the asset gate (2026-12-09)

| Problem or step | Ask |
|---|---|
| ComfyUI (127.0.0.1:8188, models, nodes, VRAM) or a stuck ComfyUI job | Tools · ComfyUI |
| Blender 5.3, the hero library, the Blender MCP bridge (127.0.0.1:9876) or a stuck Blender job | Tools · Blender |
| Penpot writers, seats or the MCP version | Tools · Penpot |
| A new 4K master or plate, before the dash uses it | Tools · Asset check (A1 to A10: PASS or BACK with crops) |
| A design call, a board review or the rev-limiter rule | Lead · Design (reviewers) |
| The ship board or this dash's row | Lead · Tracking |
| Usage, models and effort, the 3070 lane, RAM or disk | Lead · Efficiency & models |
| Anything TJX must see | Lead · TJX desk |

Session ids are in the root [AGENTS.md](../../../../../AGENTS.md), "Organisation (2026-12-09)". Send tool problems straight to the owner, never to the lead or TJX.

- **Steps 3 and 4 (ComfyUI, Blender):** a master goes to Tools · Asset check before any code or board uses it.
- **Step 10 (panel):** the six seats are parallel Agent calls, then the checker.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own.
