# ApertureNine: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: black blades read through one clear lens, round at idle, nine flats touching a ring at shift. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Time the Hasselblad iris video (photo 5) frame by frame; check the blade edge is a circular arc on photo 3; re-read the Zeiss ghost formula; look for a maker's "round to about two stops" figure. Fetch the 13 direct-URL photos to `D:\FH6\dashes\aperture_nine\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory `brushed_black_titanium_blade`, the `liquid_glass` studio plate, `Profile::magnifier`, `VirtualLight`, `optics::multilayer`. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · ApertureNine`. Decide RESEARCH.md §9 items 1 (tangency at shift), 2 (300° spin or a lit index), 4 (coating), 5 (element power) and 6 (housing r 310) on the board. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | A bespoke surface the hardware wears, such as the lens housing's barrel finish (the board sizes the housing and engraved scales; RESEARCH.md §8). Raw material only. |
| 4. Blender | `blender-hero-assets` | The blades with the brushed swatch rotated per blade, the lens housing and the engraved ring; for the glass, environment and normal maps only, never a texture inside it. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference: Canon photos 1 and 2. The optics audit checks the element is clear, not tinted. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Nine analytic blade SDFs in one quad; the iris drawn at r ÷ m under the magnifier; gear after the glass. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)); the gear's 7:1 inside the aperture in every state. |
| 8. Product page | `preview-export` | `mockups/ApertureNine/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: the shift event, the spin, `snap` for `ribbon`, the References line. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3B, with 3A's glass rules for the lens. |

## Reuse from the kit and common/

- Pre-build swatch `brushed_black_titanium_blade` (4096², `_normal`, `_rmh`): the blades' anisotropic lobe at ≤ 18% luminance; rotate it per blade.
- `fh6_kit::OpticalGlass` and `Profile::magnifier(radius, m, n)` (optics.md §4) for the front element; `common::VirtualLight` and optics.md §7 for the G-driven light.
- `fh6_kit::optics::multilayer` and `thin_film_reflectance` (optics.md §9): the coating, single layer or a real multicoat stack; the multilayer gap the research named is now on `main`.
- The `liquid_glass` pilot's `assets/clusters/liquid_glass/studio_env.png` (dark-field studio), with the kit's analytic studio as fallback.
- `common::shift` (`ShiftLights`) for the 15-pill crown; `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel`, `LogoZone`).
- `fh6_kit::Hysteresis` for the ring index, pills and the ladder's lit tick; `fh6_kit::anim` (`snap` spring).
- Fonts in `assets/fonts/`: Saira Condensed 600/800, Barlow Semi Condensed 600, Titillium Web 600.
- Library gaps still open (RESEARCH.md §8): ghost reflections shaped like the stop, and a polygon-aperture diffraction star (2N spikes for odd N); each goes into `docs/specs/optics.md` with its source first, and only if the board picks the ghost sweep or the sunstar.

## Assets

- Pre-build kit: `brushed_black_titanium_blade`; rebuild with `cargo run --release -p asset-forge -- --lane cloud prebuild aperture_nine`.
- Recipe: [aperture_nine.rs](../../../../../tools/asset-forge/src/recipes/aperture_nine.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters aperture_nine build --set aperture_nine`, queued with `gpu-lock run --lane cloud`.
- ComfyUI: one bespoke visible surface (the housing finish the board picks). Blender: blades, housing, engraved ring, the element's environment and normal maps.
- Masters go to `D:\FH6\dashes\aperture_nine\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\aperture_nine\` is the fallback). Runtime files go to `assets/clusters/aperture_nine/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · ApertureNine` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\aperture_nine\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster ApertureNine` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters aperture_nine` (goldens on lavapipe in WSL) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/ApertureNine/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR unwrap mockups/ApertureNine/02_mid_cruise.png --anchor cockpit --center <iris> --radius 110,220` (aperture shape and ring) | none |
| `$VR tiles ... --zoom 3` on the blade rims and touch points (`AHP12`) | none |
| `$VR stretch mockups/ApertureNine/02_mid_cruise.png --view cockpit` (blades stay black) | none |
| `$VR flash mockups/ApertureNine/sequence --frames 30-41`; `$VR sheet` of frames 39 to 50 (the snap) | none |
| `$VR static`, `$VR motion`, `$VR cvd` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Liquid Glass category dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster ApertureNine --stats --bench-seconds 60 --bench-out mockups/ApertureNine/live_bench.md` with `mock-udp` | local card, tell TJX first |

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
