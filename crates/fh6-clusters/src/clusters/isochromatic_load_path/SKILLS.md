# IsochromaticLoadPath: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: a black field where light exists only under load, four pinch points on a car outline. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Re-check M1 to M6, the polycarbonate constant C ≈ 84 (Covestro), the Michel-Lévy order, and the corrected sweep of §4.3 by re-running its Jones-calculus numbers. Find a lawful copy of Sadd Fig. 8-28. Fetch R1 to R13 to `D:\FH6\dashes\isochromatic_load_path\research\`. Write the pre-flight charts (`DGM15`): loops per patch for 4-cyl, V8, V12 and EV, emitter aliasing at high N, GPU budget. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | No pre-build kit (PREBUILD.md lists this dash among those that draw their figure from the model). Record the reuse list below in `RESEARCH.md`. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · IsochromaticLoadPath`. Decide the open questions of RESEARCH.md §9 on the board: sweep form, monochrome or white light, wing fan cap 5 or 6, in-plane load direction. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | Polycarbonate surface wear, 4096² seamless, roughness and normal only (RESEARCH.md §8). Prompt the raw material only. |
| 4. Blender | `blender-hero-assets` | The engraved polariscope angle scale disc (black anodised, 100 divisions) and the plan-view single-seater line art (RESEARCH.md §8 LIBRARY GAP lines). |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference for the parity check is the loaded-disc benchmark (R1, R3, R8). Check the black floor with `visual-review stretch`. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Per-pixel Flamant sum over the patch clips; the load model and ε mapping as pure functions with tests. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)); parked bench; extreme car specs. |
| 8. Product page | `preview-export` | `mockups/IsochromaticLoadPath/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: the three pre-research corrections, slip thresholds, any white-light choice. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3C. |

## Reuse from the kit and common/

- `fh6_kit::optics` (`spectrum_to_linear_srgb`): the white-light colour table of RESEARCH.md §4.6, if the board picks white light.
- `fh6_kit::anim` springs: `fast` (patch loads, 2% deadband), `ribbon` with feed-forward (puck), `snap` (fan release), `light` (ε sweep).
- `common::shift` (`ShiftLights`): the 13 pills, outside-in, strobe on the strip's own clock.
- `common::hero_gear` and `common::speed` (`TabularSpeed`): gear glyph and speed, in the user's font.
- `common::label` (`LogoZone`, `MicroLabel`): the car's logo or the custom name; the `MODEL` label on modelled loads.
- `fh6_kit::Hysteresis`: hold the frozen cap and any order figure at the limiter.
- `review.rs` for the four states and the 60-frame sequence; `housing.rs` (`housing::shown`) if any housing is added.
- `assets/glass/blue_noise_128.png` for low-alpha fringe tails; Exo 2 from `assets/fonts/exo-2/`.
- `assets/adas/*.glb` give GT and SUV top-view outlines; none is an open-wheel single-seater.
- The kit has no per-dash fragment shader (`Paint` is `Solid`, `Gradient`, `Image`, `Glass` or `OpticalGlass`). The per-pixel Flamant field takes one of the four routes of CATALOG.md "Real geometry and maths": CPU evaluation into shapes, a texture built at load, the dash's own small compute pass registered with `Images::register_view` (as `fh6_kit::Fluid` does), or a new kit paint, which is shared code the coordinator schedules.
- Library gaps named in RESEARCH.md §8: plan-view single-seater outlines (plus GT, SUV, truck) as 1 px-rim SVG paths; a white-light isochromatic colour table (1024×1, 16-bit linear, 0 to 2,300 nm); an engraved polariscope angle scale disc (4096², Blender); polycarbonate surface wear (4096², ComfyUI).

## Assets

- Pre-build kit: none (PREBUILD.md).
- Recipe: [isochromatic_load_path.rs](../../../../../tools/asset-forge/src/recipes/isochromatic_load_path.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters isochromatic_load_path build --set isochromatic_load_path`, queued with `gpu-lock run --lane cloud`.
- ComfyUI: polycarbonate wear (hairline scratches, polishing swirl), converted to normal and roughness in Blender, at most 3% luminance contribution.
- Blender: the angle scale disc and the single-seater plan-view line art; both stay at the family's low lit area.
- Masters go to `D:\FH6\dashes\isochromatic_load_path\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\isochromatic_load_path\` is the fallback). Runtime files go to `assets/clusters/isochromatic_load_path/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · IsochromaticLoadPath` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\isochromatic_load_path\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster IsochromaticLoadPath` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters isochromatic_load_path` (goldens on lavapipe in WSL) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/IsochromaticLoadPath/<state>_cockpit.png --anchor cockpit --zone gear:...` | none (CPU) |
| `$VR stretch mockups/IsochromaticLoadPath/02_mid_cruise.png --view cockpit` (the black field must stay at 0) | none |
| `$VR static` over the four states and `sequence` (chassis rims ≤ 0.20) | none |
| `$VR flash mockups/IsochromaticLoadPath/sequence --frames 30-41` (only the pills flash) | none |
| `$VR motion mockups/IsochromaticLoadPath/sequence` (idle must be still) | none |
| `$VR cvd mockups/IsochromaticLoadPath/03_redline_strobe.png` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Psychedelic dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster IsochromaticLoadPath --stats --bench-seconds 60 --bench-out mockups/IsochromaticLoadPath/live_bench.md` with `mock-udp` | local card, tell TJX first |

View: cockpit only.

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
