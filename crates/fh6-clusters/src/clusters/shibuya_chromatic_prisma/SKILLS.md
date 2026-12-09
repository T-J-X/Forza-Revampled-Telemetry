# ShibuyaChromaticPrisma: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the benchmark photo (RESEARCH.md section 1) before opening any render. Read [optics.md](../../../../../docs/specs/optics.md) sections 1 to 10 before any glass. |
| 1. R&D | web search, built-in browser | Check every RESEARCH.md point at its source: the mercury-lamp photo (B1 to B5), N-BK7 and N-SF11 Sellmeier values, the Shaw glitter paper, the FH6 Data Out page (puddle flags, normalised tyre slip). Read the Blade Runner 2049 source for a real quote (the catalog phrase "degradation as register" was not found there). Inspect the five goldens. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `fh6_kit::optics` (`prism_deviation`, `Dispersion::CROWN_BK7`), `OpticalGlass`, the `wet_asphalt_ripple` manifest, the `liquid_glass` studio plate, `common/` and `housing.rs`; write it into RESEARCH.md. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · ShibuyaChromaticPrisma`: the prism (280 px equilateral, 242.5 px tall), the beam, the fan at idle, cruise, shift and full slip, the 15-pod strip, the four tyre beams, the mirror; check the fan's 133 to 225 px drop fits the 1440 × 560 envelope (RESEARCH.md section 9, item 8). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The rain-night street panorama (RESEARCH.md section 8, LIBRARY GAP), raw material words only; environment only, never inside the glass. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The rain-night octahedral environment (Liquid Glass studio rig with the panorama on the cyclorama) and the machined slit collimator sprite; 36 px pod caps if the board does not take the shared 32 px caps. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | The benchmark is the photo, not a car: the parity audit compares the prism's dark-field read and the discrete bands. `visual-review sheet` beside every finished Liquid Glass dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The in-plane beam is the dash's own CPU trace of optics.md section 10, sharing the index table with `OpticalGlass`. |
| 7. Verify | `rust-testing`, `visual-review` | The maths tests of RESEARCH.md section 4.6; goldens on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/ShibuyaChromaticPrisma/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | List the departures of RESEARCH.md section 9 and every brief change. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3C seat of `hmi-design-director`; the panel checks the glass rule line by line. |

## Reuse from the kit and common/

- `fh6_kit::optics` (`prism_deviation`, Snell, exact Fresnel, Beer-Lambert, `Dispersion::CROWN_BK7`) and `OpticalGlass`: the prism body and the band angles (RESEARCH.md sections 4.1 to 4.5). N-SF11 is not in the kit; adding it means adding it to optics.md section 1 first, with its source and a test.
- `common::VirtualLight` and optics.md section 7: the key light azimuth from lateral G.
- `common::shift`: the 15-pod strip and the limiter strobe on the strip's own clock.
- `common::hero_gear` and `common::speed`: the gear under the prism's flat top and tabular speed.
- `common::label` (LogoZone): the driven car's logo or the custom name.
- `assets/clusters/liquid_glass/studio_env.png`: the studio the bevel mirrors until the rain-night environment exists.
- `fh6_kit::Hysteresis`: 1.5% on the fan tip at the ruler's end (RESEARCH.md section 6).
- Signals' 80 ms body-slip smoothing: no extra spring on the prism (RESEARCH.md section 3).
- LIBRARY GAP lines from RESEARCH.md section 8: rain-night street panorama (ComfyUI), rain-night octahedral environment (Blender), slit collimator sprite (Blender), 36 px pod caps off and on (Blender).

## Assets

- Pre-build kit ([manifest](../../../../../assets/clusters/shibuya_chromatic_prisma/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): computed `wet_asphalt_ripple`, the greyscale height for the mirror-ripple normal map (4096 × 4096 master, seed 260001 per RESEARCH.md section 8).
- Recipe: [`recipes/shibuya_chromatic_prisma.rs`](../../../../../tools/asset-forge/src/recipes/shibuya_chromatic_prisma.rs), registered and empty.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters shibuya_chromatic_prisma build --set shibuya_chromatic_prisma`, and for the kit `cargo run --release -p asset-forge -- --lane cloud prebuild shibuya_chromatic_prisma`. Queue each through `gpu-lock run --lane cloud`; run `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)).
- ComfyUI: the rain-night street panorama, 4096 × 2048 equirectangular, distant neon at low radiance; the bespoke ComfyUI asset.
- Blender: the rain-night octahedral environment, 4096 × 4096, and the slit collimator sprite (about 160 × 56 px, rest key and two G-swing keys); the bespoke Blender asset.
- Masters go to `D:\FH6\dashes\shibuya_chromatic_prisma\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · ShibuyaChromaticPrisma` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\shibuya_chromatic_prisma\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster ShibuyaChromaticPrisma` (cockpit) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles mockups/ShibuyaChromaticPrisma/02_mid_cruise_cockpit.png` | none |
| `$VR glance mockups/ShibuyaChromaticPrisma/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` (zones from the `Geom` table) | none |
| `$VR flash mockups/ShibuyaChromaticPrisma/sequence --frames 30-41` | none |
| `$VR cvd mockups/ShibuyaChromaticPrisma/04_drift_braking.png` (the split must read by width and position) | none |
| `$VR static` over the four states and `sequence` | none |
| `$VR sheet` beside every finished Liquid Glass dash | none |
| `cargo test -p fh6-clusters shibuya_chromatic_prisma` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters shibuya_chromatic_prisma` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster ShibuyaChromaticPrisma --stats --bench-seconds 60 --bench-out mockups/ShibuyaChromaticPrisma/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
