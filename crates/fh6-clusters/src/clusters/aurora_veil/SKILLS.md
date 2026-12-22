# AuroraVeil: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the benchmark photo (reference 1) and its 4 s exposure row (reference 2) before opening any render. Read [optics.md](../../../../../docs/specs/optics.md) before any spectral colour. |
| 1. R&D | web search, built-in browser | Done on 2026-12-22 except one lead: the physics points are checked (RESEARCH.md section 3 T10, 4.4, 9.3), the goldens and siblings compared (1.1, 1.2). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Done: RESEARCH.md section 9.2. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Done: board r2.1 passed, full and compact. Still to swap in: the Blender massif and the bead that is dark until the limiter. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The night sky behind the curtain (`night_sky.png`): stars and faint airglow, at 8% luminance or less, never the figure. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets`, `film-grade-hardware` (FG1 to FG12) | The snow massif in three light groups (outer, middle, inner third of the curtain), so that the live curtain lights it. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Benchmark photo against render, both orders; `visual-review sheet` beside every finished Psychedelic dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The ray profile and line colours computed once at load; the afterglow decays on fall only (0.74 s). |
| 7. Verify | `rust-testing`, `visual-review` | The maths-row tests and RESEARCH.md section 4.2; goldens on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/AuroraVeil/index.html`; the colour-budget badge flags a Psychedelic dash until `preview-export` measures outside the figure. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The figure-layer ruling, the colour choice, the catalog row fix, every drop and replacement. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3C seat of `hmi-design-director`; the research seat checks the physics against the sources. |

## Reuse from the kit and common/

- `fh6_kit::optics::cie_xyz` and `xyz_to_linear_srgb`, with `color`'s OKLab gamut mapping: the emission-line colours (never `spectrum_to_linear_srgb`, which returns black for narrow lines).
- `fh6_kit::anim`: the fluidSlosh spring (T 0.62 s, ζ 0.35) for shear and lift.
- `common::shift` is not used: the curtain and the bead over the gear are the rev cue. The bead's strobe is `anim::Strobe::LIMITER` on its own clock.
- `common::hero_gear`, `common::speed`: the Saira 600 gear (cap 200) and the Saira 300 speed (cap 96).
- `common::label`: Chakra Petch labels and the logo zone.
- `assets/clusters/gt3_rs_apogee/prebuild/` `star_field_tile` (seed 200003): the fallback sky if the dash's own plate does not pass.
- The hero library's `gpu_cycles`, `rig` and passes for the massif scene; `mat::piano_black()` is not used, because the dash has no glass face.
- LIBRARY GAP lines from RESEARCH.md section 8: the sky is made by this dash's recipe; `black_glass_gloss` is dropped; the line colours are computed at load.

## Assets

- Pre-build kit: none (PREBUILD.md: it draws its figure from the model).
- Recipe: [`recipes/aurora_veil.rs`](../../../../../tools/asset-forge/src/recipes/aurora_veil.rs), written: the night sky (`sky`) and the snow massif (`massif`, with `terrain.rs` and `scene.rs` in `recipes/aurora_veil/`). Run it with `asset-forge -- --masters aurora_veil build --set aurora_veil` under the local GPU lock.
- The cloud lane is closed (root AGENTS.md rule 15): never `--lane cloud`. Each job holds the local lane only while it runs.
- Outputs: `night_sky.png`, `massif_night.png`, `massif_outer.png`, `massif_middle.png`, `massif_inner.png` and the folder's own `ASSETS.md`.
- Masters go to `D:\FH6\dashes\aurora_veil\masters\`; the Google Drive folder is the fallback.

## Motion plan

From the motion study of 2026-12-22 (RESEARCH.md section 9.3), by the rules of the `instrument-motion` skill (`D:\FH6\shared\pages_2026-12-21\skills\`). Status of every row: drawn in the study, not built.

| What moves | Driven by | Model and constants | Drawn with |
|---|---|---|---|
| The two beads and their light | `rpm` over `idle_rpm` to `limiter_rpm` | None: they stand on the raw value on its own frame. They bounce with the revs on the limiter, but there the curtain is closed and they are hidden | discs and one gradient sprite each |
| Curtain, lit part | the same fraction, outside in | Follows the beads at once on the way up. On a fall a ray keeps 40% of its light, which fades with the green line's 0.74 s | 340 front and 48 back ray sprites |
| Curtain, height | the same fraction, times the lift | 52 px plus 84 px at the limiter | the same sprites |
| Lean | felt lateral G | 12° at 1.2 g, spring 0.62 s, ζ 0.35, clamped | shear of the sprites |
| Lift and press | felt longitudinal G | up to +7% under power and −20% under braking, the same spring | height of the sprites |
| Fold drift | `distance_traveled` | 0.40 px per metre for the rays, 0.6 of that for the folds; a parked car's curtain is still | place of the sprites |
| Curls along the base | slip above 3° | 62 px apart, 7 px high, running at 2.2 times the drift, on the same spring | place of the sprites |
| Violet border | `rpm` at or over `shift_rpm` | Full on its first frame, off with 25 ms | one arc and its glow |
| Bead over the gear | `on_limiter` | 10 Hz, half on, lit on its first frame; dark otherwise | one disc and a gradient |
| 60% hold | `limiter_held` (pull request 183) | On at once, off 0.5 s after the last limiter frame or on the upshift's own frame | gain on curtain, border and land |
| Upshift fold | `gear` going up | One fold and a brighter patch from the centre outward at 1,900 px/s, fading with 0.5 s | place and light of the sprites |
| Land | the curtain's light by thirds | None: it is lit by the same numbers | three light-group plates |
| Keogram | `rpm` over the last 60 s | One column per 63 ms, newest at the right | a ring of columns |
| Gear and speed | `gear`; `speed` with 0.6 of hysteresis | The new figure is whole on its first frame; the speed's digits stand in equal cells, so MPH does not jump | `common::hero_gear`, `common::speed` |

## Penpot

- Page `07 · AuroraVeil` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: in [README.md](README.md). Board r2.1 is the passed one.
- Export boards at 3840 × 2160 to `D:\FH6\dashes\aurora_veil\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AuroraVeil` (cockpit) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles mockups/AuroraVeil/02_mid_cruise_cockpit.png` | none |
| `$VR glance mockups/AuroraVeil/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` (the curtain must not take the glance) | none |
| `$VR flash mockups/AuroraVeil/sequence --frames 30-41` (only the bead may flash) | none |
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
