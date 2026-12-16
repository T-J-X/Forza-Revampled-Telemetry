# GoldenAngle: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for GoldenAngle |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold (cockpit and hood) as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch the 13 references of §2 (Commons URLs given). Confirm the g_lat sign on a recorded right-hand corner. Write the DGM15 pre-flight charts: seed counts per view and per c, rim motion per g, slew limits, cost of 856 and 1,592 positions a frame. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | Inventory the kit below; vet `seed_bead_26` (baked amber) and `bead_inner_sparkle` at 1:1. |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · GoldenAngle`: the field at rest, +0.557 g (34 rays), −1.46 g (21 rays), the curled ±1 g arms, braking and accelerating breath, limiter, the gear-change ring; cockpit and hood. AHP11 checks for the pads (1000+ HP power on the left pad). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Striped sunflower achene shell macro, 4096² seamless, at ≤4% modulation inside each bead (LIBRARY GAP). Raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Neutral clear variant of `seed_bead_26` (three keys) so the palette ramp tints it (LIBRARY GAP); optional contact-shadow ring for overlapping beads. |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Compare against the Commons head and ABOP fig. 4.2; sibling sheet against the finished Abstract dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Positions on the CPU each frame (route (a) of CATALOG "What the kit can draw today"), culled to the ellipse and drawn as instanced sprites. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); rim boiling on a sharp turn-in in the sequence. |
| 8. Product page | — | `mockups/GoldenAngle/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); departures of RESEARCH.md §9; the colour-budget badge note (CATALOG Psychedelic and Abstract rule 4). |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3C), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers the field's motion in corners and deuteranopia on the 6% to 20–35% lit step. |

## Reuse from the kit and common/

- Pre-build kit (`assets/clusters/golden_angle/prebuild/`): `seed_bead_26` (38 px sprite at 1:1, rest key −135° and swing keys −160°/−110°) and `bead_inner_sparkle` (computed, 4096² master).
- The `liquid_glass` studio plate (seed 77203) is the studio the bead reflects (PREBUILD.md).
- HakosukaS20's `jewel_lamp_28_off` and `_on` for the ten lamps (RESEARCH.md §8; its row is 740 × 28, this dash's 760 × 28).
- `common::shift` (`ShiftLights`) for the lamps, outside-in, strobe on the strip clock; `common::hero_gear`; `common::speed` (`TabularSpeed`); `common::tach` (`bar`) for the light bar; `common::label`; `common::type_sets` (Exo 2, Barlow Semi Condensed).
- `fh6_kit::anim` springs and slew limiting, `fh6_kit::Hysteresis` on the lit count (one seed) and the readouts, `fh6_kit::palette` for the mod-21 ramp.
- `housing.rs` and `review.rs`.
- LIBRARY GAP lines (RESEARCH.md §8): neutral `seed_bead_26` variant (Blender), achene-shell macro (ComfyUI), optional overlap contact-shadow ring (computed).

## Assets

- Pre-build kit: `seed_bead_26` (Blender sprite), `bead_inner_sparkle` (computed). Command: `cargo run --release -p asset-forge -- --lane cloud prebuild golden_angle`.
- Recipe: `tools/asset-forge/src/recipes/golden_angle.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters golden_angle build --set golden_angle` under `gpu-lock run --lane cloud`.
- Bespoke work the research calls for: the achene-shell ComfyUI macro and the neutral bead in Blender, each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\golden_angle\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\golden_angle\` is the fallback.

## Penpot

Page `07 · GoldenAngle` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\golden_angle\boards\`.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster GoldenAngle` (cockpit and hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters golden_angle` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/GoldenAngle/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` and `$VR glance mockups/GoldenAngle/hood_<state>.png --anchor hood ...` | none (CPU) |
| `$VR motion mockups/GoldenAngle/sequence` (still at steady input), `$VR flash ... --frames 30-41` | none |
| `$VR static` over the four cockpit states plus `sequence`, and the four hood states (unlit seeds at or below 0.20) | none |
| `$VR cvd`, `$VR stretch`, `$VR tiles ... --zoom 3` on beads at 1:1, `$VR blind mockups/GoldenAngle --seed <n> --anchor cockpit --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster GoldenAngle --stats --bench-seconds 60 --bench-out mockups/GoldenAngle/live_bench.md` | `gpu.lock` (tell TJX first) |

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
