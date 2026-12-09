# LumenEtch: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for LumenEtch |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once; read the `liquid_glass` reference build | Render the scaffold's `02_mid_cruise` as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch the 12 references (2 direct URLs). Open the cast-acrylic data sheets (grade of n 1.49), US 5,901,266 (the graded law in patent form), a "crystal" award datasheet if the board wants glass. Confirm the PMMA index against its primary source (DGM10). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | No kit. Compare HyperbolicTiles' computed `etched_glass_grain` as a frost candidate. |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · LumenEtch`: the invisible slab with its two face edges, the etched gear, speed, arch, dot strip and tyre plan, the light-pour show, the gear change, the limiter with the top-edge line; four cockpit states. Rule on the three open questions of RESEARCH.md §9 (frost, slab, assets). |
| optics.md | `optical-oled-physics-audit` | Before any code: add PMMA (§1) and the light-guide section (TIR trapping, guided flux, uniform and capped graded etch, top-edge escape, mixing distance) with sources. Kit code: through the coordinator. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Laser-engraved cast-acrylic frost micro-texture, 4096² seamless height plus scatter weight, ≤4% amplitude (LIBRARY GAP). Raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Cycles reference render of an edge-lit engraved PMMA slab (n 1.4905, rear-face engraving, LED bar in the bottom edge), 3840×1600 master, to calibrate κ, λ, hot spots and the top-edge line; bake the frost normal. |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Check the slab reads as clear, not a dark slab; sibling sheet against `LiquidGlass` and the finished Liquid Glass dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Per-pixel etch brightness through a kit route (CATALOG "What the kit can draw today"); the light-guide functions in `fh6_kit::optics` with tests. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); the gear top over the blur gate in every state. |
| 8. Product page | — | `mockups/LumenEtch/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); departures of RESEARCH.md §9; stylised motion named. |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3A), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers reduced flash (strobe to 2 Hz breath; glint and pour dropped) and slip outlines by weight as well as colour. |

## Reuse from the kit and common/

- `fh6_kit::optics` and `fh6_kit::OpticalGlass` for the polished face edges (dark-field, optics.md §7); the `liquid_glass` studio plate and the kit's analytic studio.
- `common::VirtualLight` (azimuth −135° + 25° × clamp(g/1.5)) for the edge light; `common::shift` for the 17-dot strip; `common::speed` (`TabularSpeed`, ghost 8s); `common::hero_gear`; `common::tyre_slip` (`TyreSlipQuad`) as the base for the tyre plan; `common::label`; `common::type_sets`.
- `fh6_kit::Hysteresis` on the lit-LED count and the speed; `fh6_kit::anim` for the pour.
- Shared assets: `assets/glass/blue_noise_128.png` (frost at ≤4%), the Saira, Saira Condensed and Titillium Web atlases.
- `housing.rs`, `review.rs`.
- LIBRARY GAP lines (RESEARCH.md §8): PMMA in optics.md and `Dispersion::PMMA` in `fh6_kit::optics` (the kit has only sapphire, N-BK7 and fused silica); a light-guide section in optics.md with functions and tests; the frost micro-texture (ComfyUI, normal baked in Blender); the Blender reference render; the LED-into-PMMA angular LUT (256 × 1, computed).

## Assets

- Pre-build kit: none (PREBUILD.md lists LumenEtch as procedural only by its brief).
- Recipe: `tools/asset-forge/src/recipes/lumen_etch.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters lumen_etch build --set lumen_etch` under `gpu-lock run --lane cloud`.
- ComfyUI: the engraved-acrylic frost. Blender: the reference render and the baked frost normal. Computed: the LED angular LUT. Each visibly used, each with an `ASSETS.md` row; no texture inside the glass.
- Masters: `D:\FH6\dashes\lumen_etch\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\lumen_etch\` is the fallback.

## Penpot

Page `07 · LumenEtch` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\lumen_etch\boards\`.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster LumenEtch` (cockpit) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters lumen_etch` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-kit optics` after the PMMA and light-guide additions | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/LumenEtch/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` (gear 7:1 at its top) | none (CPU) |
| `$VR probe mockups/LumenEtch/02_mid_cruise.png --anchor cockpit --region <gear top>` and `<gear bottom>` to measure the falloff | none |
| `$VR tiles ... --zoom 3` on the arch lines (moiré) and face edges; `$VR stretch` (off pixels black outside the etch) | none |
| `$VR flash mockups/LumenEtch/sequence --frames 30-41`; `$VR motion`; `$VR static` over the four states plus `sequence` | none |
| `$VR cvd mockups/LumenEtch/04_drift_braking.png` (slip outlines), `$VR blind ... --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster LumenEtch --stats --bench-seconds 60 --bench-out mockups/LumenEtch/live_bench.md` | `gpu.lock` (tell TJX first) |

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
