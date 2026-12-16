# Lightpainter: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: a long exposure of the last 2 km in true elevation from a fixed high camera, a shutter strip and an exposure-meter tach. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). View the Stelvio benchmark at 1:1 (B4, B5 lamp colours); read one light-trail guide; confirm how FH6 rewinds and whether `distance_traveled` resets (check C items); find a source for white reversing lamps. Fetch R1 and the other photos to `D:\FH6\dashes\lightpainter\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | No pre-build kit. Inventory `fh6_core::trail`, `perspective`, the blue-noise tile, `ApertureNine`'s blade swatch, the kit budgets (`MAX_PAINTS` 2,048, `MAX_INSTANCES` 16,384) and the blend modes. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · Lightpainter`, cockpit and hood. Decide RESEARCH.md §9 items 1 (stops scale ending at the limiter), 2 (throttle or dwell), 4 (×6 split or near field), 5 (camera placement) and 9 (best-lap exposure). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | Long-exposure dark-frame grain, seamless 4096², ≤ 2% modulation, faint warm fog (RESEARCH.md §8). Raw material only. |
| 4. Blender | `blender-hero-assets` | The shutter blade sprite for the 64 px pods: brushed black titanium with a polished chamfer, rest and two G-swing keys. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference: the Stelvio photograph. Glance gate on gear and speed over the streak, in both views. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | A preallocated 1,024-node ring; tapered `Shape::Line` segments (Polyline is constant width); colours quantised into runs for the paint budget. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)) for both views; `DGM12` view switches. |
| 8. Product page | `preview-export` | `mockups/Lightpainter/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: stops not EV, width ∝ speed, the split exaggeration, the MODEL wheelbase. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3D. |

## Reuse from the kit and common/

- `fh6_core::trail`: appends a point every 2 m and resets on a jump; the dash keeps its own 1,024-node ring with arc length per node (RESEARCH.md §5).
- `fh6_kit::perspective`: the pinhole camera from the ADAS road views.
- `assets/glass/blue_noise_128.png`: dither for the streak's low-alpha tail.
- `ApertureNine`'s `brushed_black_titanium_blade` swatch for the blade pods' finish.
- `common::shift` (`ShiftLights`) for the nine-pod shutter strip; `common::hero_gear`, `common::speed`, `common::label` (`MicroLabel`, `LogoZone`).
- `common::VirtualLight` for the 1 px rim light from lateral G; `fh6_kit::Hysteresis` (60 rpm on the cursor tick and over-range mark).
- `review.rs` for both views' states and the sequence.
- Fonts: Saira Condensed 800, Saira Light, Titillium Web 600.
- The kit lacks a max blend mode (`BlendMode` is Normal, Add, Screen, Multiply): use Screen with the ≤ 160 cap, or ask the coordinator for `BlendMode::Max` (shared code).
- Library gaps named in RESEARCH.md §8: an 18-point diffraction star sprite (computed); a streak cross-section lookup table (computed); the shutter blade sprite (Blender); dark-frame grain (ComfyUI).

## Assets

- Pre-build kit: none.
- Recipe: [lightpainter.rs](../../../../../tools/asset-forge/src/recipes/lightpainter.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters lightpainter build --set lightpainter`, queued with `gpu-lock run --lane cloud`.
- ComfyUI: the dark-frame grain. Blender: the shutter blade sprite. Computed in asset-forge: the diffraction star and the cross-section table.
- Masters go to `D:\FH6\dashes\lightpainter\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\lightpainter\` is the fallback). Runtime files go to `assets/clusters/lightpainter/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · Lightpainter` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\lightpainter\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster Lightpainter` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters lightpainter` (goldens on lavapipe in WSL, cockpit and hood) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/Lightpainter/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` and `$VR glance mockups/Lightpainter/hood_<state>.png --anchor hood ...` | none (CPU) |
| `$VR tiles mockups/Lightpainter/04_drift_braking.png --anchor cockpit --region <head> --zoom 3` (the axle split and brake core) | none |
| `$VR flash mockups/Lightpainter/sequence --frames 30-41` (only the shutter strip flashes) | none |
| `$VR motion mockups/Lightpainter/sequence` (idle still, no re-zoom pumping) | none |
| `$VR static` for both views' four states (corner marks and ticks ≤ 0.20) | none |
| `$VR stretch`, `$VR cvd` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Apple Vision dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster Lightpainter --stats --bench-seconds 60 --bench-out mockups/Lightpainter/live_bench.md` with `mock-udp` | local card, tell TJX first |

Views: cockpit and hood.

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
