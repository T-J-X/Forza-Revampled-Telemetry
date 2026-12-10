# AeroPlasmaBlade: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: a 55° delta in perspective across the hood, a discharge along both leading edges, vortex spirals at shift, readable in daylight. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Read NASA TN D-3767 Figs 6 and 9 for K_p and K_v; search delta-wing sideslip vortex asymmetry; cite a textbook for the starting vortex and the 343 m/s Mach constant; confirm which file is the Wikipedia plasma-glow photo (ref 8); check B612 Mono is in `assets/fonts/`. Fetch the remaining references next to the five already in `D:\FH6\dashes\aero_plasma_blade\research\references\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | No pre-build kit. Inventory the shared parts below. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · AeroPlasmaBlade`, hood only. Decide RESEARCH.md §9 items 1 (18.24° view), 3 (leading-edge vortices), 4 (discharge colour), 5 (one-sided halo), 7 (crown strip span) and 10 (burst station). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | `dbd_filament_band_luma` (4096 × 512) and `dye_filament_luma` (2048 × 256), greyscale dressings only (RESEARCH.md §8). Raw material only. |
| 4. Blender | `blender-hero-assets` | `delta_planform_kapton_strip`: copper electrode on amber Kapton over black glossy dielectric at the 18.24° view, rest and two G-swing keys; the hero library has no polyimide material yet, so add it there. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`, daylight hood contrast), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference: the ONERA water-tunnel photograph and the DBD photos; compare with `AeroSmokeTunnel` if it exists by then. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Edges and spirals as SDF in chunks of at most 8 segments; the winding from a LUT. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)), hood only. |
| 8. Product page | `preview-export` | `mockups/AeroPlasmaBlade/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: the 18.24° view, the maths row wording, leading-edge vortices, the incidence MODEL. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3C. |

## Reuse from the kit and common/

- `common::shift` (`ShiftLights`) for the 16-pod crown strip; the `shift_led_32_off` / `_on` sprites of PREBUILD.md for the 34 px pods only if the board accepts the size.
- `common::hero_gear`, `common::speed` (`TabularSpeed` with the 0.6 hysteresis), `common::label` (`MicroLabel` for the Mach label, `LogoZone`).
- `common::ribbon::PathRibbon` or chunked segments for the edges and streamlines (long polylines are costly; CLUSTER_PROMPT "Lessons").
- `fh6_kit::perspective` for the 18.24° camera; `common::VirtualLight` for the G light on rims and spars.
- `fh6_kit::Hysteresis` for the discharge step and the speed.
- ChronoEventHorizon's `accretion_shear_filaments` may be trialled as a dressing inside the discharge band, never as the figure; `antiglare_matte_grain` does not suit (no screen face).
- `review.rs` for the hood states and sequence.
- Library gaps named in RESEARCH.md §8: `dbd_filament_band_luma` (ComfyUI), `delta_planform_kapton_strip` (Blender, with a new polyimide material), `lamb_oseen_winding_lut` (computed, 1024 × 1), `dye_filament_luma` (ComfyUI).

## Assets

- Pre-build kit: none.
- Recipe: [aero_plasma_blade.rs](../../../../../tools/asset-forge/src/recipes/aero_plasma_blade.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters aero_plasma_blade build --set aero_plasma_blade`, queued with `gpu-lock run --lane cloud`.
- ComfyUI: the two filament dressings. Blender: the Kapton electrode strip. Computed: the winding LUT.
- Masters go to `D:\FH6\dashes\aero_plasma_blade\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\aero_plasma_blade\` is the fallback). Runtime files go to `assets/clusters/aero_plasma_blade/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · AeroPlasmaBlade` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\aero_plasma_blade\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AeroPlasmaBlade` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters aero_plasma_blade` (goldens on lavapipe in WSL, hood) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/AeroPlasmaBlade/hood_<state>.png --anchor hood --zone gear:... --zone speed:...` | none (CPU) |
| `$VR tiles mockups/AeroPlasmaBlade/hood_02_mid_cruise.png` (the hood envelope at 1:1, two tiles) | none |
| `$VR static mockups/AeroPlasmaBlade/hood_01_idle.png ... hood_04_drift_braking.png mockups/AeroPlasmaBlade/sequence` (rims and ticks ≤ 0.20) | none |
| `$VR flash mockups/AeroPlasmaBlade/sequence --frames 30-41` (only the crown strip flashes) | none |
| `$VR motion`, `$VR cvd`, `$VR stretch` | none |
| `$VR sheet` of the hood `02_mid_cruise` render beside every finished Sci-Fi dash and `AeroSmokeTunnel` (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AeroPlasmaBlade --stats --bench-seconds 60 --bench-out mockups/AeroPlasmaBlade/live_bench.md` with `mock-udp` | local card, tell TJX first |

View: hood only.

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
