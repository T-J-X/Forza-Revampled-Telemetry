# AmgMbuxSuperscreen: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lane rules (section 5); the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps to skills.

## By step

| Step (CLUSTER_PROMPT.md) | Skills, agents, MCP tools | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Read DESIGN_BAR §2 (the AMG rule) with §1, §4, §5; read [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): this dash is on both the "Loved" (board v4) and "Rejected" (boards v2, v3) lists. Freeze expectations before opening a render. |
| 1. R&D on the web | web search, the built-in browser, `research-scout-lead` for a second read | Start from [RESEARCH.md](RESEARCH.md): the W214 E-Class release (automotiveworld copy), AutoGuide's GLC Sport tour at 1400 rpm, the motaauto W214 Sporty photo. Gap 1 (how the Sporty display moves while driving) is still open: a driving video is the next source. Keep the `Shared AMG MBUX notes` current for the four sibling threads. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Write the inventory into RESEARCH.md before any board change; the shipped one is under "As shipped (v6 final)", "Reuse inventory (KPR)". |
| 2. Penpot | the `penpot` MCP (`high_level_overview`, `penpot_api_info`, `execute_code`, `export_shape`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` AHP11 | Page `07 · AmgMbuxSuperscreen`; every size change goes on a board first (TJX: "just olock in in penpot"). Rounds 6 to 11 changed sizes in code with no board pass (V16): the next board records them. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` KPR1, KPR4, KPR5, KPR8, KPR9; `comfyui-hero-textures` | Raw-material prompts only; record a 1:1 check of every raw SDXL tile (KPR9 was missing). Candidates from the panel: a vetted brushed-metal tile at 4096 px (the current one is 1024 px and coarse), a sky plate whose wrap does not ghost two cloud fields. |
| 4. Blender | `kit-and-prebuild-reuse-gate` KPR4, KPR5; `blender-hero-assets` | The panel's open asset round: a road with real gain and convergence at the vanishing point, an Engine data lens instead of the flat disc, a key light that moves with G (three keys), and the G-Force lens. The recipe hand-rolls `ASSEMBLY_BPY` and `WIDGET_BPY`; use the hero library (`Scene`, `Part`, `mat`) where its parts cover the job, and write the reason where they do not. |
| Masters | `asset-forge --masters amg_mbux_superscreen` | Masters to `D:\FH6\dashes\amg_mbux_superscreen\masters\` (Google Drive is the fallback); add a master-name column to the per-cluster `ASSETS.md`. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | No direction-check decision was recorded for this dash (closing line 35). A rework records one, with R1 (the W214 Sporty photo) and R2 (the GLC Sport photo) as references. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Keep `geom.rs` as the zone table, `hardware.rs` with a procedural fallback for every plate, `weather.rs` and `rain.rs` allocation-free. |
| 7. Verify | `rust-testing`, `gpu-lock` | See "Review commands" below; goldens only on WSL lavapipe ([docs/goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/AmgMbuxSuperscreen/index.html`, five states (the four review states and `05_rain_cruise`). |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Add to [HANDOVER.md](HANDOVER.md); never rewrite its records. |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | Include a `visual-review sheet` against every finished AMG dash and every finished Supercar dash (CATALOG "Tell it apart from its siblings"). |

## Reuse from the kit and common/

Already used (RESEARCH.md "Reuse inventory (KPR)" and the code):
- `fh6-kit`: `Painter` shapes and gradients, `ImagePaint` tints for the light plates, `LayerOptions::bloom`, `Hysteresis` (rpm by 100, torque 4, power 3, boost 0.3 psi, speed 0.6), `Spring`, `Strobe` (10 Hz, `Strobe::breath` at 2 Hz in reduced flash), `TickRing`, `logo::draw`, the kit's `smoothstep`.
- `common/`: `hero_gear::HeroGear` (with `snap` on a fresh frame or a gap), `gball::felt_force` for the G dot, `bezel::level_alpha` and `over_clear` for every translucent part (OOP11), `race` fixed-point text.
- `housing.rs` (`housing::shown`, `default_for` off) and `review.rs` (the opt-in `05_rain_cruise` state this dash added).
- `crate::weather::mode` for the global Weather setting.

What the kit and shared code lack, from the handover's "Requests for shared code":
- A shared "selector strip" or shift cue sized for a 40 px shift symbol that suits a Sporty display with no shift light; it would serve all five AMG dashes.
- A `review.rs` sequence state with lateral G (to check the light swing) and a 21-frame limiter hold (for the 3 to 6 Hz band).
- A GPU timer for the host's idle-dimmed frame (OOP9).
- A review state in gear 10 and a per-dash review car (1000+ hp, a square emblem), as the sibling dashes also ask.

## Assets

- Pre-build kit ([prebuild/](../../../../../assets/clusters/amg_mbux_superscreen/prebuild/), built for v5 rain): `rain_streaks` (12 streak sprites; not used, the dash draws streaks as projected lines), `water_beads` (16 bead sprites; used for the rain beads), `wet_asphalt_2048` (albedo, height, normal, roughness; used under the Blender road). Command: `cargo run --release -p asset-forge -- --lane cloud prebuild amg_mbux_superscreen`.
- Recipe [recipes/amg_mbux_superscreen.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_superscreen.rs) with `plates.rs`: the SDXL dusk sky (seed 1410), the brushed-metal tile (seed 1409, a Blender input), the Blender tunnel assembly with 12 satin-graphite ribs and the wet-asphalt road (seed 1408), the G-Force lens, and eight CPU light plates (`walls_lit`, `walls_dim`, `crescent_body`, `crescent_pipe`, `crescent_hot`, `crescent_glow`, `road_glow`, `gforce_dish`). Stale in the recipe: the `CRESCENT` constant (84 px, 48°) against `Geom` (76 px, 60°).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters amg_mbux_superscreen build --set amg_mbux_superscreen` (in a `gpu-lock run --lane cloud` job). The light plates alone: `cargo run --release -p asset-forge -- build --set amg_mbux_superscreen --only plates` (CPU). Run `cargo run --release -p asset-forge -- cloud down` after the batch.
- Work the reviews call for: the Blender round of TASK.md (road, Engine data lens, moving key light, G-Force lens) and the ComfyUI tile checks above. Masters go to `D:\FH6\dashes\amg_mbux_superscreen\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\amg_mbux_superscreen\` is the fallback.

## Penpot

- Page `07 · AmgMbuxSuperscreen` in the master file "FH6 WheelDash v2 — Design System" ([PENPOT.md](../../../../../docs/design/PENPOT.md)). The page id is not recorded.
- Board v6 (the build): `v6 · 01_idle` `05a6efaa-c835-805e-8009-04d738c9b393`, `v6 · 02_mid_cruise` `05a6efaa-c835-805e-8009-04d73baf48af`, `v6 · 03_redline_strobe` `05a6efaa-c835-805e-8009-04d742c03b4a`, `v6 · 04_drift_braking` `05a6efaa-c835-805e-8009-04d74fe853f5`, `v6 · 05_rain_cruise` `05a6efaa-c835-805e-8009-04d75a11373a`. Boards v1 to v5 stay on the page, marked superseded (README.md).
- Export boards to `D:\FH6\dashes\amg_mbux_superscreen\boards\` (empty on 2026-12-01).

## Review commands

Run from the repo root with this thread's name in every `gpu-lock` call.

| Command | Lane |
|---|---|
| `cargo build --release -p preview-export`, then `cargo run --release -p preview-export -- --cluster AmgMbuxSuperscreen` (five states, cockpit, 60-frame sequence, `index.html`) | build lane for the build, then `gpu.lock` for the run |
| `cargo run --release -p visual-review -- glance mockups/AmgMbuxSuperscreen/<state>_cockpit.png --anchor cockpit --zone gear:555,55,100,135 --zone speed:-110,-210,230,115 --zone rpm:-80,-5,190,75` (the closing round's zones) | build lane (CPU tool) |
| `visual-review flash mockups/AmgMbuxSuperscreen/sequence --frames 30-41`, `motion`, `static` (the five state crops and frames 10 to 59), `stretch`, `cvd` on `02` and `03`, `tiles --zoom 3` on the vanishing point and the tube's right rim, `blind`, `sheet` against R1, R2 and every finished AMG dash | build lane |
| `cargo test -p fh6-clusters amg_mbux_superscreen` (24 unit tests at `4b77a70`) | build lane; it also renders the golden on the card, so build with `--no-run` under the build lane and run under `gpu.lock` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Goldens: `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_superscreen` on WSL lavapipe only, by [docs/goldens.md](../../../../../docs/goldens.md), then twice without the variable | build lane |
| Live bench: `cargo run --release -p mock-udp -- --scenario bmw_m4_cs --port 8000 --duration 120 --rate-hz 60` and `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxSuperscreen --stats --bench-seconds 60 --bench-out mockups/AmgMbuxSuperscreen/live_bench.md`; again with `--scenario parked`; the same on a scaffold dash for the baseline | `gpu.lock` |

Views: cockpit only. There is no hood render to make.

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
