# KaleidoscopeMirror: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: an eyepiece field of mirror copies, 2n points, still at idle, the gear in a true-black core. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Read the 1819 kaleidoscope treatise (Gutenberg was down on 2026-11-28) for light loss and the polyangular scope; find a photo taken through a Bush eyepiece; check a protected-aluminium angle curve for R. Fetch the 14 reference images to `D:\FH6\dashes\kaleidoscope_mirror\research\`. Pre-flight charts (`DGM15`): chip frequencies at 0, 1 and 2 g, copies per gear, the 1-to-10-gear and EV cases. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory the pre-build kit (`eyepiece_ring_380`, `chip_glass_inclusions`), the shared studio plate and the lamp sprites below. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · KaleidoscopeMirror`: the figure at gears 1, 2, 3 and 6 (brief), plus the four states. Decide RESEARCH.md §9 items 1, 2, 3, 5, 7 and 9 on the board. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The ground-glass diffuser disc, 4096² seamless, at most 3% luminance modulation (RESEARCH.md §8). Raw material only in the prompt. |
| 4. Blender | `blender-hero-assets` | The eight cut-glass chips in three shapes (rod, faceted lozenge, round bead), 256 px masters with normal and thickness maps; the two Bush ampoules with a separate bubble sprite if the board keeps them. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference: the Bush kaleidoscope photos and the 1819 figures. Blur gate on gear and lamps with the figure at full light. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Pendulums on a fixed 2 ms substep with a remainder accumulator (RESEARCH.md §4.4), copies instanced. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)); `motion` must show a still idle and no step above 1 Hz. |
| 8. Product page | `preview-export` | `mockups/KaleidoscopeMirror/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: chip lengths, R, neutral and reverse, EV virtual gear, one shift rpm per car. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3C. |

## Reuse from the kit and common/

- Pre-build sprite `eyepiece_ring_380` (keys `_0` rest at −135°, `_1` and `_2` at −160° and −110°): the knurled eyepiece ring, which also satisfies the bespoke Blender rule (RESEARCH.md §8).
- Pre-build `chip_glass_inclusions` (seed 510001, 4096² master): the grain inside the chips; it must be downsized 8 to 16 times, so step 1 checks the bubbles still read.
- The `liquid_glass` studio plate (seed 77203), shared, as the dim studio the mirrors reflect (PREBUILD.md).
- `jewel_lamp_28_off` and `_on` from the `hakosuka_s20` kit for the ten lamps on 760 × 28 (made for 740 × 28; only the pitch differs).
- `common::shift` (`ShiftLights`): the ten lamps, outside-in, strobe on the strip's own clock.
- `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel`, `LogoZone`): gear, speed, labels, the car's logo or the custom name.
- `fh6_kit::Hysteresis`: the felt-force number (0.05 g) and the lamps.
- `fh6_kit::Signals`: `g_lat` already smoothed, `shift_rpm` (one per car).
- `review.rs` for states and sequence.
- Exo 2 and Barlow Semi Condensed are in `assets/fonts/`.
- Library gaps named in RESEARCH.md §8: the eight cut-glass chips (Blender); two Bush-style liquid ampoules with a separate bubble (Blender, optional); the ground-glass diffuser disc (ComfyUI).

## Assets

- Pre-build kit on `main`: `eyepiece_ring_380` sprites and `chip_glass_inclusions` (`prebuild/manifest.json`). Rebuild with `cargo run --release -p asset-forge -- --lane cloud prebuild kaleidoscope_mirror`.
- Recipe: [kaleidoscope_mirror.rs](../../../../../tools/asset-forge/src/recipes/kaleidoscope_mirror.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters kaleidoscope_mirror build --set kaleidoscope_mirror`, queued with `gpu-lock run --lane cloud`.
- ComfyUI: the ground-glass diffuser disc (the brief also names seeds, bubbles and striae, which the computed inclusion map covers).
- Blender: the chips and, if kept, the ampoules.
- Masters go to `D:\FH6\dashes\kaleidoscope_mirror\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\kaleidoscope_mirror\` is the fallback). Runtime files go to `assets/clusters/kaleidoscope_mirror/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · KaleidoscopeMirror` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\kaleidoscope_mirror\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster KaleidoscopeMirror` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters kaleidoscope_mirror` (goldens on lavapipe in WSL) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/KaleidoscopeMirror/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR motion mockups/KaleidoscopeMirror/sequence` (idle still, no flicker) | none |
| `$VR flash mockups/KaleidoscopeMirror/sequence --frames 30-41` (only the lamps flash) | none |
| `$VR sheet mockups/KaleidoscopeMirror/sequence/frame_{39..50}.png --anchor cockpit ...` (the mirror turn) | none |
| `$VR static` over the four states and `sequence` (arc and ring ≤ 0.20) | none |
| `$VR cvd mockups/KaleidoscopeMirror/03_redline_strobe.png` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Abstract dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster KaleidoscopeMirror --stats --bench-seconds 60 --bench-out mockups/KaleidoscopeMirror/live_bench.md` with `mock-udp` | local card, tell TJX first |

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
