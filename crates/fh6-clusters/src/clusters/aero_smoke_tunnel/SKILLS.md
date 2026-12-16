# AeroSmokeTunnel: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for AeroSmokeTunnel |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold's `02_mid_cruise` as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch R1–R11 (no image bytes were saved). Read what the run could not: PREBUILD.md and kits.rs for `aero_smoke_tunnel`, the Milne-Thomson sign convention, Lamb §72 for the rotating ellipse, Batchelor or Acheson for Kelvin, Corke and Nagib 1977 for smoke-wire timelines, a Strouhal value near 0.2. Search for a plan-view car smoke image. Write the DGM15 pre-flight charts. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | No kit section in PREBUILD.md (it lists this dash among those that "draw their figure from the model"). |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · AeroSmokeTunnel`: the flow window resized (RESEARCH.md recommends 900×420), cruise, drift crossflow, braking fan, limiter, the gear-change pulse, the FLOW · MODEL tag, the yaw readout idea. AHP11 checks. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Smoke-filament grain, 4096×4096 seamless, alpha only, ≤3% modulation (LIBRARY GAP). Raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Plan-view 1 px silhouettes (sedan, SUV, supercar; hypercar and coupe as extras) from the `assets/adas/` meshes by an orthographic line-art pass; the brushed-steel smoke-rake nozzle tile, 64×96 px. |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Measure against B2–B4 of the benchmark (even upstream spacing, shoulder crowding, fat slow lines at the nose, no wake at β = 0); sibling sheet against the finished Psychedelic dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Route (a) of CATALOG "What the kit can draw today": march 9–15 lines on the CPU (RK2) only when α, Ω or r₀ cross a deadband, drawn as `Shape::Polyline` chunks of ≤ 8 segments; the dash phase is one uniform. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); extreme specs (DGM11); spins and reverse. |
| 8. Product page | — | `mockups/AeroSmokeTunnel/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); list every MODEL part and the departures of RESEARCH.md §9; the colour-budget badge note (CATALOG Psychedelic rule 4). |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers moving dashes in the periphery. |

## Reuse from the kit and common/

- `common::shift` (`ShiftLights`, diamond variant) for the modern11 diamonds; `common::ribbon` (`PathRibbon`) for the crown ribbon tach (draws long paths cheaply, per the pilot's lesson).
- `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel` for FLOW · MODEL, `LogoZone`), `common::type_sets`.
- `common::adas_road` holds the yaw-sign assumption (positive right) that check C must confirm.
- `fh6_kit::anim` springs (the `light` spring on α and Ω), `fh6_kit::Hysteresis`, `fh6_kit::noise` is not needed (the flow is closed-form).
- `housing.rs` and `review.rs` (states, sequence, `Driver`).
- Shared assets: `assets/adas/` meshes (`sport_sedan`, `suv`, `supercar`, `hypercar`, `ego_coupe`) as the source of the plan views; `assets/glass/blue_noise_128.png` for dithering the 14–22% ink; the Saira Condensed and Titillium Web atlases.
- LIBRARY GAP lines (RESEARCH.md §8): plan-view silhouettes (Blender, shared with IsochromaticLoadPath), smoke-filament grain (ComfyUI), smoke-rake nozzle tile (Blender).

## Assets

- Pre-build kit: none (no kit section in PREBUILD.md).
- Recipe: `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters aero_smoke_tunnel build --set aero_smoke_tunnel` under `gpu-lock run --lane cloud`.
- ComfyUI: the smoke grain. Blender: silhouettes and nozzle. Each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\aero_smoke_tunnel\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\aero_smoke_tunnel\` is the fallback.

## Penpot

Page `07 · AeroSmokeTunnel` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\aero_smoke_tunnel\boards\`.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AeroSmokeTunnel` (cockpit) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters aero_smoke_tunnel` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/AeroSmokeTunnel/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR motion mockups/AeroSmokeTunnel/sequence` (idle must be still) and `$VR flash ... --frames 30-41` | none |
| `$VR static` over the four states plus `sequence` (silhouette and rake at or below 0.20) | none |
| `$VR cvd mockups/AeroSmokeTunnel/04_drift_braking.png` (ink versus amber fan), `$VR stretch`, `$VR blind ... --anchor cockpit --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AeroSmokeTunnel --stats --bench-seconds 60 --bench-out mockups/AeroSmokeTunnel/live_bench.md` | `gpu.lock` (tell TJX first) |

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
