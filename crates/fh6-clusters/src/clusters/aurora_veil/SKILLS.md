# AuroraVeil: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the benchmark photo (reference 1) and its 4 s exposure row (reference 2) before opening any render. Read [optics.md](../../../../../docs/specs/optics.md) before any spectral colour. |
| 1. R&D | web search, built-in browser | Check RESEARCH.md at its sources; read the leads it could not (the AFRL Handbook chapter 9 for the Chapman form, Fang et al. 2010, the 2024 GRL curls paper); confirm or drop the ~3 Hz pulsation claim (T10); re-check kδ = 0.4446 and growth 0.1897 against Michalke (1964). Write the pre-flight charts (DGM15). Inspect the five goldens. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `fh6_kit::optics` (`cie_xyz`, `xyz_to_linear_srgb`), `color` (OKLab), `anim` (fluidSlosh), `common::shift`, `hero_gear`, `speed`, `label`; the `gt3_rs_apogee` `star_field_tile`; `mat::piano_black()` in the hero library. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · AuroraVeil`: the 1300 px arc with 100 px sagitta, 64 rays as the tach, the strip under the arc, gear and speed, in the four states, plus the solar-wind lean, the shift closing and the upshift fold as motion notes; check the 160 px curtain and the gear's 7:1. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The `polar_night_airglow_plate` (RESEARCH.md section 8, LIBRARY GAP), at 8% luminance or less, behind the curtain, never the figure. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The `black_glass_gloss` swatch (LIBRARY GAP), the floating black-glass face of the Lucid Gravity reference. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Benchmark photo against render, both orders; `visual-review sheet` beside every finished Psychedelic dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The ray profile and line colours computed once at load; the afterglow decays on fall only (0.74 s). |
| 7. Verify | `rust-testing`, `visual-review` | The maths-row tests and RESEARCH.md section 4.2; goldens on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/AuroraVeil/index.html`; the colour-budget badge flags a Psychedelic dash until `preview-export` measures outside the figure. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The figure-layer ruling, the colour choice, the catalog row fix, every drop and replacement. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3C seat of `hmi-design-director`; the research seat checks the physics against the sources. |

## Reuse from the kit and common/

- `fh6_kit::optics::cie_xyz` and `xyz_to_linear_srgb`, with `color`'s OKLab gamut mapping: the emission-line colours (never `spectrum_to_linear_srgb`, which returns black for narrow lines).
- `fh6_kit::anim`: the fluidSlosh spring (T 0.62 s, ζ 0.35) for shear and lift.
- `common::shift`: the 16-pod strip, its stages and its strobe on the strip's own clock.
- `common::hero_gear`, `common::speed`: the Saira 600 gear (cap 200) and the Saira 300 speed (cap 96).
- `common::label`: Chakra Petch labels and the logo zone.
- `assets/clusters/gt3_rs_apogee/prebuild/` `star_field_tile` (seed 200003): the optional faint sky, at 8% luminance or less.
- The hero library's `mat::piano_black()`: a black-glass binnacle face.
- LIBRARY GAP lines from RESEARCH.md section 8: `polar_night_airglow_plate` (ComfyUI), `black_glass_gloss` (Blender swatch), `aurora_line_colours` (computed table and Chapman ramp).

## Assets

- Pre-build kit: none (PREBUILD.md: it draws its figure from the model).
- Recipe: [`recipes/aurora_veil.rs`](../../../../../tools/asset-forge/src/recipes/aurora_veil.rs), written: the night sky (`sky`) and the snow massif (`massif`, with `terrain.rs` and `scene.rs` in `recipes/aurora_veil/`). Run it with `asset-forge -- --masters aurora_veil build --set aurora_veil` under the local GPU lock.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters aurora_veil build --set aurora_veil` through `gpu-lock run --lane cloud`; `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)). There is no kit on `main` to `prebuild`.
- ComfyUI: `polar_night_airglow_plate`, 3840 px wide, seamless left to right, faint airglow low over a black horizon with sparse stars. Blender: `black_glass_gloss`, 4096² seamless with normal and roughness passes. Computed: `aurora_line_colours`, a 16-bit linear table and a 256 × 1 ramp from `cie_xyz`.
- Masters go to `D:\FH6\dashes\aurora_veil\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · AuroraVeil` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\aurora_veil\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AuroraVeil` (cockpit) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles mockups/AuroraVeil/02_mid_cruise_cockpit.png` | none |
| `$VR glance mockups/AuroraVeil/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` (the curtain must not take the glance) | none |
| `$VR flash mockups/AuroraVeil/sequence --frames 30-41` (only the strip may flash) | none |
| `$VR motion mockups/AuroraVeil/sequence` (a still idle; sway only from G) | none |
| `$VR cvd mockups/AuroraVeil/03_redline_strobe.png` (stages by position) | none |
| `$VR stretch mockups/AuroraVeil/02_mid_cruise.png --view cockpit` (a black sky between rays) | none |
| `$VR static` over the four states and `sequence` | none |
| `cargo test -p fh6-clusters aurora_veil` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters aurora_veil` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AuroraVeil --stats --bench-seconds 60 --bench-out mockups/AuroraVeil/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
