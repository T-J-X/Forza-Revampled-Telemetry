# SolarisWarpCore: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the Sci-Fi line (reads as a dash first), idle is still, the 70% column cap |
| 1. R&D | web search, the built-in browser | Search the Budker Institute and Ivanov and Prikhodko 2013 for a visible-light GDT plasma photo; read Chen and Bellan for the adiabatic exponent; cite a source for bremsstrahlung scaling and for the Balmer intensity ratios (RESEARCH.md §4, unconfirmed lines) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the shared titanium swatches, the `shift_led_32` sprites, `accretion_shear_filaments`, the kit's fluid and noise modules, `common/` |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Board the two columns with circular hoops and a heavier end pair, the arc bridge, the pinch at 0 and full boost, the thermal cells, the boot steps and the upshift cascade |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | `plasma_striation_luma_4096`, a seamless greyscale striation texture (LIBRARY GAP), dressing only |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | `mirror_coil_hoop` off and lit, two weights, three keys (LIBRARY GAP) |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render sheet against the GDT structure figure and the hydrogen glow references; the Sci-Fi sibling sheet |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The mirror profile table, the pinch law, distance-advected dressing, the arc capsule |
| 7. Verify | `rust-testing`, `gpu-lock` | Plasma maths tests; idle-still check; parked GPU cost; goldens on WSL lavapipe |
| 8. Product page | `preview-export` | `mockups/SolarisWarpCore/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: circular hoops, heavier ends, palette core with edge sheath, model fallback, replacements with MODEL labels |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3C |

## Reuse from the kit and common/

- `common::shift` for the 12-pod strip; `common::hero_gear` on its dimming pad; `common::speed`; `common::label` (Chakra Petch micro-labels via the Sci-Fi type set in `common::type_sets`) and LogoZone.
- `fh6_kit::noise` (deterministic, allocation-free) for the striation dressing inside the model's envelope, advected by distance and boost; `fh6_kit::shape` for the SDF capsule arc and the hoop rims; `fh6_kit::anim` (`ribbon` for height, `snap` for the relaxing pinch, `light` for the push and the light azimuth).
- `common::VirtualLight` conventions (optics.md §7) for the G-driven rim light on the hoops.
- `housing.rs`, `review.rs`.
- Kit lacks (RESEARCH.md §8, LIBRARY GAP lines): `mirror_coil_hoop` (Blender), `plasma_striation_luma_4096` (ComfyUI), `mirror_field_profile` (computed 1024 × 1, the axial taper), `balmer_glow_ramp` (computed, after a cited intensity source).

## Assets

- Pre-build kit: none.
- Shared (named by RESEARCH.md §8): `spun_titanium` ([LfaV10Nurburgring kit](../../../../../assets/clusters/lfa_v10_nurburgring/prebuild/manifest.json)), `brushed_titanium` ([KoenigseggGyro kit](../../../../../assets/clusters/koenigsegg_gyro/prebuild/manifest.json)), `brushed_titanium_strut` ([BionicSpaceframe kit](../../../../../assets/clusters/bionic_spaceframe/prebuild/manifest.json)) for the hoops' grain; `shift_led_32_off` and `_on` ([SimInputTrace kit](../../../../../assets/clusters/sim_input_trace/prebuild/manifest.json)) as a stand-in for the pods; `accretion_shear_filaments` ([ChronoEventHorizon kit](../../../../../assets/clusters/chrono_event_horizon/prebuild/manifest.json)) as a trial dressing, never the figure.
- Recipe: [solaris_warp_core.rs](../../../../../tools/asset-forge/src/recipes/solaris_warp_core.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters solaris_warp_core build --set solaris_warp_core`
  - The dash has no pre-build kit; the computed gaps (`mirror_field_profile`, `balmer_glow_ramp`) go to the pre-build thread through the coordinator.
- Brief's Phase 6 line: an optional 16-frame plasma-filament flipbook with a flow map, and a coil-hoop normal strip; the maths row wins over its curl-noise fallback.
- Masters go to `D:\FH6\dashes\solaris_warp_core\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · SolarisWarpCore` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: not recorded. Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\solaris_warp_core\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build SolarisWarpCore dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster SolarisWarpCore` (cockpit) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters solaris_warp_core` | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images solaris_warp_core` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)) | build lane |
| `cargo test -p fh6-clusters --test dash_gates` (two fresh builds fed the same packets draw the same frames) | build lane only |
| `cargo run --release -p visual-review -- glance mockups/SolarisWarpCore/03_redline_strobe_cockpit.png --anchor cockpit` with the gear and speed zones from the board's `Geom` (the gear leads with both columns at their caps) | build lane |
| `cargo run --release -p visual-review -- motion mockups/SolarisWarpCore/sequence` (idle still) | build lane |
| `cargo run --release -p visual-review -- flash mockups/SolarisWarpCore/sequence --frames 30-41` (the arc steady; only the strip flashes) | build lane |
| `cargo run --release -p visual-review -- static mockups/SolarisWarpCore/01_idle.png mockups/SolarisWarpCore/02_mid_cruise.png mockups/SolarisWarpCore/03_redline_strobe.png mockups/SolarisWarpCore/04_drift_braking.png mockups/SolarisWarpCore/sequence` (hoops under 0.20) | build lane |
| `cargo run --release -p visual-review -- cvd mockups/SolarisWarpCore/02_mid_cruise.png` (thermal cells carry a fill level as well as colour) | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` with `FH6_WheelDash -- --demo --cluster SolarisWarpCore --stats --bench-seconds 60 --bench-out mockups/SolarisWarpCore/live_bench.md`, and once with `--scenario parked` | build lane, then `gpu.lock`; tell TJX first |

Worked forms of every `visual-review` command: [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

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
