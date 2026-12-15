# GeodesicWell: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the Apple Vision line (world-fixed graphics, parallax), the family's honesty rule, the comfort rules |
| 1. R&D | web search, the built-in browser | Fetch the GP-B concept art and logo, check B1 to B6 at 1:1, confirm the Gaussian-curvature formula in a printed text if one is found, open the leads of RESEARCH.md §10 (Quilez filterable grids, NASA's GP-B page), measure the benchmark camera pitch |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `fh6_kit::perspective`, `shape` polylines, springs, `blue_noise_128.png`, `common/`; record that there is no kit |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Cockpit and hood boards: lattice, well, puck, path, ring at ρ = s, pods, readouts; the tear; the questions of RESEARCH.md §9 |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The research names no texture: choose at the reuse gate what bespoke asset the exit criteria's ComfyUI line is met by, or report it as a "no" with the reason |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The same for the Blender line |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render sheet against the GP-B image; the Apple Vision sibling sheet; both views |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Preallocated 64 × 32 vertex buffer, RK4 path with κ_g, CPU projection into polylines of at most 8 segments |
| 7. Verify | `rust-testing`, `gpu-lock` | Maths tests; CPU bench of the polyline chunks; moiré and flow checks; goldens on WSL lavapipe for both views |
| 8. Product page | `preview-export` | `mockups/GeodesicWell/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: κ_g path, well direction, ring at ρ = s, cell LOD, comfort switch |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3D |

## Reuse from the kit and common/

- `fh6_kit::perspective` (the pinhole camera and road-curvature model ported from the ADAS cluster) for the floor camera in both views.
- `fh6_kit::shape` (`Shape::Polyline` in chunks of at most 8 segments, SDF circles for the puck and pods) and `fh6_kit::anim` (`gBall` spring for well offset and depth, `fast` for the tear's healing, `slow` for the airborne relax).
- `common::shift` for the twelve pods and their strobe; `common::hero_gear` for the floating gear; `common::speed` (0.6 hysteresis); `common::label` for boost, lap and LogoZone.
- `common::adas_road` is the family's road scene; this dash has no road, so take only its camera and fade conventions if they fit, never its road.
- `assets/glass/blue_noise_128.png` ([file](../../../../../assets/glass/blue_noise_128.png)) to dither the lattice's far fade.
- `housing.rs`, `review.rs` (both views in the review states).
- Kit lacks: nothing named; RESEARCH.md §8 has no LIBRARY GAP line. If the lattice exceeds the CPU budget, the fallback is a kit lattice paint (route (d) of the maths rules), which is shared code the coordinator schedules.

## Assets

- Pre-build kit: none ([PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md): procedural only by its brief).
- Recipe: [geodesic_well.rs](../../../../../tools/asset-forge/src/recipes/geodesic_well.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters geodesic_well build --set geodesic_well`
  - The dash has no pre-build kit, so `prebuild geodesic_well` has nothing to make.
- The brief's Phase 6 line is procedural only (a 64 × 32 grid, SDF puck, pods and ring; MSDF atlases Saira Condensed 800, Saira Light, Titillium Web 600). CLUSTER_PROMPT's exit criteria still ask for one bespoke ComfyUI and one bespoke Blender asset used in the cluster; the thread names them at the reuse gate and board, or reports the line in the handover.
- Masters go to `D:\FH6\dashes\geodesic_well\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · GeodesicWell` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: not recorded. Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\geodesic_well\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build GeodesicWell dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster GeodesicWell` (cockpit and hood) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters geodesic_well` | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images geodesic_well` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)), cockpit and hood goldens | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/GeodesicWell/02_mid_cruise_cockpit.png --anchor cockpit --zone gear:-110,-260,220,200` (gear cap 180 at (0, −160); add the speed zone from the board's `Geom`) | build lane |
| `cargo run --release -p visual-review -- glance mockups/GeodesicWell/hood_02_mid_cruise.png --anchor hood` with the hood zones from the board | build lane |
| `cargo run --release -p visual-review -- motion mockups/GeodesicWell/sequence` (still at 0 m/s; no whole-field oscillation) | build lane |
| `cargo run --release -p visual-review -- flash mockups/GeodesicWell/sequence --frames 30-41` | build lane |
| `cargo run --release -p visual-review -- tiles mockups/GeodesicWell/02_mid_cruise_cockpit.png` (lattice moiré and line width at 1:1) | build lane |
| `cargo run --release -p visual-review -- static mockups/GeodesicWell/01_idle.png mockups/GeodesicWell/02_mid_cruise.png mockups/GeodesicWell/03_redline_strobe.png mockups/GeodesicWell/04_drift_braking.png mockups/GeodesicWell/sequence` and the same for the four `hood_*` states | build lane |
| `cargo run --release -p visual-review -- cvd mockups/GeodesicWell/04_drift_braking.png` (the tear is a gap, not only a hue) | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` with `FH6_WheelDash -- --demo --cluster GeodesicWell --stats --bench-seconds 60 --bench-out mockups/GeodesicWell/live_bench.md`, and once with `--scenario parked` | build lane, then `gpu.lock`; tell TJX first |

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
