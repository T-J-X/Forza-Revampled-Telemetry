# EvaBioSync: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for EvaBioSync |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold's `02_mid_cruise` as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch the 14 references. Read what was not read: the Biostat B brochure (before SP and PV labels), Hexcel HexWeb (doubled node walls), Gillespie pp. 195–230 or Milliken for K_us, Rajamani for the grip bound. Plan check C reads: yaw sign, steer lock with speed. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | Vet `cell_nucleus_grain` at 1:1; list the shared pieces below and the hexagon set shared with RevueltoCorsa. |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · EvaBioSync`: the wings fitted to 1440×560 (cell size decided), capsule, strip, speed, the scope with erase bar, phase-lock fused and split, braking barrier rims, the upshift ripple, the limiter; four cockpit states. AHP11 checks. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | `confluent_culture_defocus_4096`: an out-of-focus phase-contrast cell monolayer, seamless, ≤6% luminance after tint (LIBRARY GAP). Raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | `honeycomb_cell_44` off and lit, `hex_capsule_300` (shared with RevueltoCorsa), `hex_pod_cap_36` off and on; the hero library needs a hexagon primitive (add it there; it is shared). |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Hold it against the IntelliVue photos; sibling sheet against `RetroCyber`, `TeslaAdas` and the finished Sci-Fi dashes; confirm nothing reads as a borrowed UI. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The bicycle model, grip cap, SYNC and the scope buffers as plain Rust with tests; `steer` and the combined slips from `ctx.telemetry`. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); low-speed blend under 3–6 m/s; reverse. |
| 8. Product page | — | `mockups/EvaBioSync/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); every MODEL value (L, ratio, θ_hw, K_us, grip cap) and the departures of RESEARCH.md §9. |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3C), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers priority by asterisk count and line style as well as colour. |

## Reuse from the kit and common/

- Pre-build kit: `cell_nucleus_grain` (computed, seamless 4096², seed 640001), optional modulation of the lit-cell gradient.
- Shared kit sprites (RESEARCH.md §8): `shift_led_32_off` / `_on` (SimInputTrace, SimPitWall) as a stand-in for the 36 px pods; `antiglare_matte_grain` as a 4% micro-grain over the scope window.
- `common::shift` (`ShiftLights`) for the 14 pods; `common::hero_gear` in the capsule; `common::speed` (`TabularSpeed`); `common::ribbon` (`PathRibbon`) for the two 256-point traces (long paths in chunks); `common::VirtualLight` for the capsule rim; `common::label` (Chakra Petch micro type, `LogoZone`); `common::type_sets`.
- `fh6_kit::Hysteresis` (100 rpm on cells and pods), `fh6_kit::anim`.
- `housing.rs`, `review.rs`.
- LIBRARY GAP lines (RESEARCH.md §8): `honeycomb_cell_44`, `hex_capsule_300`, `hex_pod_cap_36` (Blender), `confluent_culture_defocus_4096` (ComfyUI).

## Assets

- Pre-build kit: `cell_nucleus_grain`. Command: `cargo run --release -p asset-forge -- --lane cloud prebuild eva_bio_sync`.
- Recipe: `tools/asset-forge/src/recipes/eva_bio_sync.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters eva_bio_sync build --set eva_bio_sync` under `gpu-lock run --lane cloud`.
- ComfyUI: the culture plate. Blender: the cell, capsule and pod caps. Each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\eva_bio_sync\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\eva_bio_sync\` is the fallback.

## Penpot

Page `07 · EvaBioSync` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\eva_bio_sync\boards\`.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster EvaBioSync` (cockpit) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters eva_bio_sync` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` (the matrix row gains steer, yaw rate, combined slip, G, pedals, idle) | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/EvaBioSync/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR flash mockups/EvaBioSync/sequence --frames 30-41` (only the strip), `$VR motion` (barrier rims and ripple as motion, not flashes) | none |
| `$VR static` over the four states plus `sequence` (unlit cell rims, capsule rim) | none |
| `$VR cvd mockups/EvaBioSync/04_drift_braking.png` (demand and response, gap shading), `$VR tiles ... --zoom 3` on cells and capsule, `$VR blind ... --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster EvaBioSync --stats --bench-seconds 60 --bench-out mockups/EvaBioSync/live_bench.md` | `gpu.lock` (tell TJX first) |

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
