# GeodesicWell: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the Apple Vision line (world-fixed graphics, parallax), the family's honesty rule, the comfort rules |
| 1. R&D | web search, the built-in browser | Fetch the GP-B concept art and logo, check B1 to B6 at 1:1, confirm the Gaussian-curvature formula in a printed text if one is found, open the leads of RESEARCH.md §10 (Quilez filterable grids, NASA's GP-B page), measure the benchmark camera pitch |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `fh6_kit::perspective`, `shape` polylines, springs, `blue_noise_128.png`, `common/`; record that there is no kit |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `instrument-motion` | Done: board R2.5, cockpit, hood and compact. Audit a moving run of a board (24 frames at 60 Hz through `visual-review flash`), never only its stills (RESEARCH.md 12.2) |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The studio panorama that the steel ball mirrors (SDXL and 4x-UltraSharp, seed 145211) |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets`, `film-grade-hardware` (FG1 to FG12) | The polished steel ball, layer by layer (the panorama, the sheet, the lamps), and the limiter's jewel |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render sheet against the GP-B image; the Apple Vision sibling sheet; both views |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Lattice pieces of about 60 px as `Shape::Line` with butt caps, from the maths in [field.rs](field.rs) and the movers in [motion.rs](motion.rs); no path |
| 7. Verify | `rust-testing`, `gpu-lock` | Maths tests; CPU bench of the polyline chunks; moiré and flow checks; goldens on WSL lavapipe for both views |
| 8. Product page | `preview-export` | `mockups/GeodesicWell/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: κ_g path, well direction, ring at ρ = s, cell LOD, comfort switch |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3D |

## Motion plan

The movers live in [motion.rs](motion.rs), with no painter and no clock of their own; each has one value a frame, and every part that belongs to it reads that value. "Code" means written and tested; nothing is drawn yet.

| What moves | Driven by | Model and constants (source) | Drawn | Status |
|---|---|---|---|---|
| The well under the ball | the felt force, from `g_lat` and `g_long` | Spring 0.168 s, ζ 0.9 on each axis (token `gBall`). Sets off at half a sigma per g (the brief) and eases off toward the view's limit (RESEARCH.md 12.3, computed from the board). A jump over 3 g between two packets holds it 0.2 s (guess) | the sheet, the rim, the jewel, the bowl and the ball's mirror | Code |
| The well's depth | the size of the same force | 0.32 s, + 0.107 s per g, at most 0.427 s (RESEARCH.md section 4) | the same | Code |
| The rim's two arms | raw `rpm` between `idle_rpm` and `limiter_rpm` | None: a lit scale follows the raw revs (`instrument-motion`, bar) | light in the rim's channel, from the near point to the far point | Code |
| The build-up | raw `rpm` from 0.85 of `shift_rpm` (token `revStages`) | Straight line from 0.35 of its light at the first frame to 1 at the shift (guess, seen on the board) | the halo, the core and the arms' heads | Code |
| The shift | `shift_rpm`; lets go 120 rpm lower (token) | Full on its frame, then an afterglow of 25 ms (token `shiftLights`) | rim white, bowl and halo blue, steady | Code |
| The limiter's red | `Signals::limiter_held` | Full on its frame, held 0.5 s by the kit, then 25 ms | bowl and halo red, steady | Code |
| The jewel | `on_limiter` | `Strobe::LIMITER`, 10 Hz, lit on its first frame, a fifth of its light in the dark half (token `limiterStrobe`); a 2 Hz breath or a steady light by `limiter_style` | the lens at the rim's far point, the only strobe | Code |
| The lattice | `velocity_x`, `velocity_z` | Squares of (v + 8) / 10 m, so at most 10 lines a second (RESEARCH.md 12.1). A family of lines gives its light to a steady glow between 1.5 and 2.5 lines a second (12.2). Still under 0.05 m/s, and with the comfort switch | faint grey lines; the lit threads in the bowl | Code |
| The slip chevron | the same two | `atan2`, above 5 m/s and moving forward; fades in between 2 and 6 degrees (blind read) | a mark on the sheet beside the ball | Code (angle); the fade comes with the drawing |
| The tear | `tire_combined_slip_*` over 1.0, heals under 0.9; the drift angle over 6 degrees when the packet has no slip | Opens on 0.102 s, ζ 1 (token `snap`), heals on 0.168 s, ζ 0.9 (token `fast`); one side at a time | the rift, its amber edges and torn threads, the gap in the rim | Code |
| The upshift's wave | `HeroGear::since_change`, upshifts only | One ridge from the ball to the rim in 0.2 s, 0.027 s high (guess) | the sheet | Code (shape); the clock is the kit's |
| Start-up | the first `race_on` the dash sees | The sheet is laid outward in 0.6 s (guess, on token `emphasizedDecelerate`); the light runs round the rim and back in 0.35 and 0.30 s (token `ignitionSweep`) | the lattice and the rim | Code |
| The lamps on the ball, the rim's lips and the shadow | `g_lat` | `common::VirtualLight`: -135° and up to 25° at 1.5 g, 0.150 s, ζ 1 (token `light`) | the ball's lamp layer turns about its centre; lips and shadow are live | With the plates |
| Speed | `speed` | `Hysteresis` 0.6 (`common::speed`) | figures | With the drawing |

Everything takes its place at once on the first frame, when the race starts or stops, and after a frame of 0.09 s or more. With reduced flash there is no start-up show and no wave. KIT GAP: a layout hook for the compact view.

## Reuse from the kit and common/

- `fh6_kit::perspective` (the pinhole camera and road-curvature model ported from the ADAS cluster) for the floor camera in both views.
- `fh6_kit::shape` (`Shape::Polyline` in chunks of at most 8 segments, SDF circles for the puck and pods) and `fh6_kit::anim` (`gBall` spring for well offset and depth, `fast` for the tear's healing, `slow` for the airborne relax).
- `common::hero_gear` for the floating gear; `common::speed` (0.6 hysteresis); `common::label` for boost, lap and LogoZone.
- `common::adas_road` is the family's road scene; this dash has no road, so take only its camera and fade conventions if they fit, never its road.
- `assets/glass/blue_noise_128.png` ([file](../../../../../assets/glass/blue_noise_128.png)) to dither the lattice's far fade.
- `housing.rs`, `review.rs` (both views in the review states).
- Kit lacks: nothing named; RESEARCH.md §8 has no LIBRARY GAP line. If the lattice exceeds the CPU budget, the fallback is a kit lattice paint (route (d) of the maths rules), which is shared code the coordinator schedules.

## Assets

- Pre-build kit: none ([PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md): procedural only by its brief).
- Recipe: [geodesic_well.rs](../../../../../tools/asset-forge/src/recipes/geodesic_well.rs): the panorama, 13 Blender passes, the knees and the sprites.
- Commands (the card's jobs through `gpu-lock run --lane local`, rule 15), with the release `asset-forge`:
  - `GEODESIC_WELL_PREVIEW=1 asset-forge build --set geodesic_well`: a small test render, no runtime files
  - `GEODESIC_WELL_STAGE=render asset-forge build --set geodesic_well`: the card's part of the full run; the same command without it then does the CPU's part outside the lane
  - The dash has no pre-build kit, so `prebuild geodesic_well` has nothing to make.
- The brief's Phase 6 line is procedural only. The two bespoke assets are the panorama and the steel ball that mirrors it (Lead · Design's general rule B, 2026-12-22, allows exactly this).
- Masters go to `D:\FH6\dashes\geodesic_well\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · GeodesicWell` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: [README.md](README.md). Board R2.5 is on D: and waits for a Penpot seat.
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
