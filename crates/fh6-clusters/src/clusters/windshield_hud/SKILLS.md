# WindshieldHud: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the AR-HUD benchmark (RESEARCH.md section 1, B1 to B6) before opening any render. |
| 1. R&D | web search, built-in browser | Check RESEARCH.md at its sources; open the leads it could not (the Mercedes owner's manual AR-HUD pages, the IEEE Spectrum article, the TI solar-loading paper, the NHTSA 1995 review); watch the Mercedes, VW and Audi videos for start-up and stop behaviour. Inspect the five goldens and read `tesla_adas/RESEARCH.md` for the family rules. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `fh6_kit::perspective`, `pool`, `scrim` (the dithered feather), `common::adas_road`, `fh6_core::trail`, `assets/glass/blue_noise_128.png`; no kit of its own exists. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · WindshieldHud`: the raised-HUD guide at (1920, 1595); near band (3 m) and far plane (10 m) if the two-plane choice holds; the pad and its contrast over named backdrops; nothing below y +230. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The review backdrop set where PC capture is not possible (RESEARCH.md section 8, LIBRARY GAP), plus the bespoke ComfyUI asset step 1 names. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The bespoke Blender asset step 1 names; RESEARCH.md proposes none for a stroke display, so the thread proposes one and records why. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Judge the pad over bright sky, overcast, sunset, night street and tunnel exit; `visual-review sheet` beside every finished Apple Vision dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The code gaps of RESEARCH.md section 8: `Layout` has no raised view and `fh6_core::trail` stores only x and z and returns a `Vec`; ask the coordinator for shared-code changes, never edit them on the dash branch. |
| 7. Verify | `rust-testing`, `visual-review` | The model tests of RESEARCH.md section 4; goldens on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/WindshieldHud/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures (two planes, pad halo, colours, units) and every drop with its replacement. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3D seat of `hmi-design-director`; the HMI seat checks the sightline and the contrast over sky. |

## Reuse from the kit and common/

- `fh6_kit::perspective` (pinhole camera and road-curvature model) and `common::adas_road`: the ribbon, κ = ω_y ÷ max(v, 3) with the verified fallback a_lat ÷ v² (as `TeslaAdas`).
- `fh6_kit::pool` and the scrim's dithered smoothstep feather: the model for the feathered dimming pad; `assets/glass/blue_noise_128.png` dithers it.
- `fh6_core::trail`: the 120-point trail; it needs a brake byte per node in its fixed array and an allocation-free read (shared code, through the coordinator).
- `common::hero_gear`, `common::speed`: the gear in its reticle and the B612 Mono speed with 0.6 hysteresis.
- `common::shift` and `tach.rs`: the stave row's outside-in fill and the strobe on the strip's own clock.
- `fh6_kit::anim` springs: the `parallax` spring (ω 12 rad/s), near 4 px/g, far 1.2 px/g.
- Not used: the `tesla_adas` car sprites, the `amg_mbux_supersport` horizon haze.
- LIBRARY GAP from RESEARCH.md section 8: a review backdrop set for the raised HUD, five 3840 × 2160 cockpit frames (noon sky, overcast, sunset into the sun, night street, tunnel exit), captured in FH6 on the PC or made in ComfyUI.

## Assets

- Pre-build kit: none (PREBUILD.md lists it as procedural only by its brief).
- Recipe: [`recipes/windshield_hud.rs`](../../../../../tools/asset-forge/src/recipes/windshield_hud.rs), registered and empty.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters windshield_hud build --set windshield_hud` through `gpu-lock run --lane cloud`; `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)). There is no kit to `prebuild`.
- ComfyUI and Blender: the brief asks for none; the asset rule requires one of each, visibly used. Step 1 names them; record the choice in RESEARCH.md.
- Masters go to `D:\FH6\dashes\windshield_hud\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · WindshieldHud` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\windshield_hud\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md). The raised HUD uses `--anchor hud` and `@hud`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster WindshieldHud` | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles mockups/WindshieldHud/02_mid_cruise_cockpit.png` | none |
| `$VR glance mockups/WindshieldHud/<state>_cockpit.png --anchor hud --zone gear:... --zone speed:...` (gear 7:1, speed 4.5:1; zones from the `Geom` table) | none |
| `$VR glance ... --over <backdrop>` once renders keep their alpha (the tool refuses `preview-export`'s black-backed renders today) | none |
| `$VR flash mockups/WindshieldHud/sequence --frames 30-41` | none |
| `$VR cvd mockups/WindshieldHud/04_drift_braking.png` (zones and stop bar read by thickness too) | none |
| `$VR static` over the four states and `sequence` | none |
| `cargo test -p fh6-clusters windshield_hud` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters windshield_hud` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster WindshieldHud --stats --bench-seconds 60 --bench-out mockups/WindshieldHud/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
