# RackFocus: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for RackFocus |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Freeze expectations before any render. Render the scaffold's `02_mid_cruise` as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch the 12 reference images listed in its §2 (none were saved). Check the open points: Cooke S4/i iris at T2, the "Cooke Look" frames, rack timing on reference 9, Lucid Gravity Zen and BMW Panoramic iDrive shy-tech (unconfirmed), ISO 15008. Inspect the five goldens. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | No pre-build kit exists. Record the inventory below in `RESEARCH.md`. |
| 2. Penpot | `penpot` MCP (a copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · RackFocus`: cockpit 1400×500 slab and hood 1760×400 slab, the three planes, sharp and racked states, the gear change, SPIN/LOCK lamps, the free-roam laps tile. Check AHP11 (envelope, 1000+ HP, square emblem). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Obsidian volcanic-glass macro texture, 4096×4096 seamless (RESEARCH.md §8 LIBRARY GAP). Raw material words only in the prompt. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Polished obsidian swatch (normal, rough/metal/height, conchoidal micro-relief) for the rim and crescent at the rest key and two G-swing azimuths; slim 34 px LED lens pod sprite, off and on. |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Hold the render against the Cooke benchmark and the Motorsport line; run the sibling sheet against `BoschDdu`, `Gt7HoodPro` and the other finished Motorsport dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The rack state machine and the iris-pull σ in plain Rust with tests; plane 2 into a quarter-resolution target (360×130) with a 13-tap Gaussian (route (c) of CATALOG "What the kit can draw today": the dash's own small pass, or a shared kit paint through the coordinator). |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); parked/dimmed GPU cost; cockpit ↔ hood switches; the blur pass inside 0.5 ms. |
| 8. Product page | — | `mockups/RackFocus/index.html` from `preview-export`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | — | From [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); list SPIN/LOCK as `MODEL`, the departures of RESEARCH.md §9 and the family TC threshold report. |
| 10. Closing review, panel | `fh6-visual-review`, `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`; agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers the rack as motion (reduced-flash: 500 ms each way, dim only to 85%). |

## Reuse from the kit and common/

- `common::shift` / `ShiftLights`: the 10-pod strip, outside-in, 0 ms attack, strobe on the strip's clock (10 Hz, 2 Hz breath).
- `common::hero_gear`: the gear glyph and the tokens' gear-change motion (outgoing 50 ms to 0.92, incoming from 1.12 with the 24 px slide).
- `common::speed` (`TabularSpeed`): 3 fixed cells, 0.6 hysteresis.
- `common::tach` (`bar` variant): base for the 60-segment bar with per-car numerals.
- `common::race` (`AlarmColumn`, data tiles): lamps and tiles; `common::tyre_slip` (`TyreSlipQuad`) for the tyre quad; `common::gball` for the G-ball tile.
- `common::label` (`MicroLabel`, `LogoZone`): labels and the car-logo or custom-name zone.
- `common::type_sets`: the Motorsport faces (Saira Condensed, Titillium Web).
- `fh6_kit::anim` for the emphasized-decelerate curve and springs; `fh6_kit::Hysteresis` for every readout.
- `housing.rs` (`housing::shown`) and `review.rs` (states, sequence, `Driver`).
- Shared assets: `assets/glass/blue_noise_128.png` (dither against banding on black), the MSDF fonts.
- LIBRARY GAP lines (RESEARCH.md §8): obsidian volcanic-glass texture (ComfyUI), polished obsidian swatch (Blender), eight-leaf iris aperture kernels 256×256 at T2, T2.8, T4, T5.6, T8 (CPU computed), slim 34 px LED lens pod sprite (Blender). The kit has no blur paint a cluster can call per plane; RESEARCH.md §4 sizes it.

## Assets

- Pre-build kit: none (PREBUILD.md lists RackFocus as procedural only by its brief; no `assets/clusters/rack_focus/prebuild/manifest.json`).
- Recipe: `tools/asset-forge/src/recipes/rack_focus.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters rack_focus build --set rack_focus` under `gpu-lock run --lane cloud`.
- ComfyUI: the obsidian volcanic-glass macro texture. Blender: the polished obsidian swatch and the slim pod sprite. Both must be visibly used (CLUSTER_PROMPT asset rules), with `ASSETS.md` rows.
- Masters: `D:\FH6\dashes\rack_focus\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\rack_focus\` is the fallback.

## Penpot

Page `07 · RackFocus` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\rack_focus\boards\`.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster RackFocus` (cockpit and hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters rack_focus` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/RackFocus/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` and the hood equivalent | none (CPU) |
| `$VR flash mockups/RackFocus/sequence --frames 30-41`; `$VR motion mockups/RackFocus/sequence` (the rack must not spike) | none |
| `$VR static` over the four cockpit states plus `sequence`, and the four hood states (rim and crescent at or below 0.20) | none |
| `$VR sheet mockups/RackFocus/sequence/frame_{39..50}.png ...` for the gear change; a sheet of a sharp and a racked frame at 1:1 for plane 2 legibility | none |
| `$VR cvd`, `$VR stretch`, `$VR blind mockups/RackFocus --seed <n> --anchor cockpit --mask <logo zone>` | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster RackFocus --stats --bench-seconds 60 --bench-out mockups/RackFocus/live_bench.md` with `mock-udp` streaming, plus `--scenario parked` | `gpu.lock` (tell TJX first) |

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
