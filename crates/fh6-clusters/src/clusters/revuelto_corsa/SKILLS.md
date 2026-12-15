# RevueltoCorsa: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the Revuelto's Corsa screen (honeycomb ground, wide arc, outlined gear) plus this dash's own Y ignition and hexagon pod. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Find one owner video of a cold start and of the limiter on the screen (start-up and shift lights are unconfirmed); read the corner-gauge labels of photo 1 at full size; try Lamborghini's HMI page again. Fetch photos 1 to 10 to `D:\FH6\dashes\revuelto_corsa\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory `forged_composite_large_chips` and the two deferred items (pod, grille); confirm `forged_carbon_marble` is not reused. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · RevueltoCorsa`. Decide RESEARCH.md §9 items 1 (Corsa arc for the hexagonal ring), 4 (default palette roles) and 5 (`RevueltoCorsaLook` Corsa and Strada). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The brief's hexagonal mesh for the wing panels and, if the computed chips need it, a forged-composite surface with larger, flatter chips than `ValkyrieLmp1`. Raw material only. |
| 4. Blender | `blender-hero-assets` | The 300 px hexagon pod (forged-composite body, machined and anodised chamfers) and the slanted Y cell caps (64 × 34 px, sheared about 17°), three light azimuths each. The hero library has no hexagon outline or perforation yet: add them there. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Real-vs-render sheets against the Corsa and Strada teasers (photos 1, 2), in both orders. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Instanced cells and one pod plate; the gear as an outline glyph. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/RevueltoCorsa/index.html`; say on it that the Y strip is this dash's own idea. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | Departures from RESEARCH.md §1c and the replacements of §5. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3B. |

## Reuse from the kit and common/

- Pre-build `forged_composite_large_chips` (about 1,100 broad flakes, 4096² with height, normal and direction maps) for the pod body.
- `common::shift` (`ShiftLights`) for the 2 × 6 Y cells, outside-in, strobe on the strip's own clock.
- `common::gball` (`GBall`) for the G dot on the `gBall` spring; `common::signed_bar` or plain bars for the wing panels.
- `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel`, `LogoZone`).
- `common::tach` arc variant or `common::ribbon` for the Corsa arc; `fh6_kit::Hysteresis` on stage thresholds and digits.
- `common::bezel` (`over_clear` / `level_alpha`) and `housing::shown` if a housing is drawn; `common::VirtualLight` for the chamfer light.
- `review.rs`; Saira Condensed 600 and 800 and Titillium Web 600 in `assets/fonts/`.
- Do not reuse `ValkyrieLmp1`'s `forged_carbon_marble`.
- Library gaps named in RESEARCH.md §8: a seamless honeycomb mesh mask (4096², computed); an outline-glyph treatment for the gear (stroke-only MSDF); a slanted LED cell cap (64 × 34, Blender). PREBUILD.md adds: no hexagon outline and no hexagon perforation in the hero library.

## Assets

- Pre-build kit: `forged_composite_large_chips`; rebuild with `cargo run --release -p asset-forge -- --lane cloud prebuild revuelto_corsa`.
- Recipe: [revuelto_corsa.rs](../../../../../tools/asset-forge/src/recipes/revuelto_corsa.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters revuelto_corsa build --set revuelto_corsa`, queued with `gpu-lock run --lane cloud`.
- ComfyUI: the hexagonal mesh for the wing panels. Blender: the hexagon pod and the Y cell caps. Computed: the honeycomb mask.
- Masters go to `D:\FH6\dashes\revuelto_corsa\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\revuelto_corsa\` is the fallback). Runtime files go to `assets/clusters/revuelto_corsa/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · RevueltoCorsa` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\revuelto_corsa\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster RevueltoCorsa` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters revuelto_corsa` (goldens on lavapipe in WSL) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/RevueltoCorsa/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:... --zone rpm:...` (the arc must pass the blur gate) | none (CPU) |
| `$VR sheet mockups/references/RevueltoCorsa/<photo> mockups/RevueltoCorsa/02_mid_cruise.png@cockpit --labels "real|render"` and the reverse order | none |
| `$VR tiles ... --zoom 3` on the pod chamfers and Y cells (`AHP12`, cell aliasing) | none |
| `$VR flash mockups/RevueltoCorsa/sequence --frames 30-41` (only the Y arms flash) | none |
| `$VR static`, `$VR motion`, `$VR cvd` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Supercar dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster RevueltoCorsa --stats --bench-seconds 60 --bench-out mockups/RevueltoCorsa/live_bench.md` with `mock-udp` | local card, tell TJX first |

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
