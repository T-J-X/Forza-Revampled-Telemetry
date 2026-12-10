# MclarenSlimDisplay: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for MclarenSlimDisplay |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold (cockpit and hood) as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Step through McLaren's film frame by frame: fold direction, hinge, duration (frame count), ramps or overshoot, strip order and proportions, colours, typeface, shift-light count. Measure the driver screen against the 8-inch central screen in a 765LT press photo. Check a 600LT cabin photo. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | Vet `antiglare_matte_grain` and `alcantara_black` at 1:1; list the twill swatches below. |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · MclarenSlimDisplay`: the full slab (cockpit) and the slim strip (hood), the fold key frames, the three looks (Comfort, Sport, Track) if kept, four states per view, the hood strip over a bright road. AHP11 checks (1000+ HP on the right-hand readouts, square emblem). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The brief's anti-glare screen matrix and Alcantara dash top exist as computed kit surfaces; CLUSTER_PROMPT still needs one bespoke ComfyUI asset visibly used: decide which at step 1b (for example a ComfyUI Alcantara or carbon surface), raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The display body (satin-black housing, glass face, hinge edge) at five fold angles with normal maps (brief); satin soft-touch polymer swatch and hinge-knuckle profile strip (LIBRARY GAP); the carbon-clad strip from the twill swatches. |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render sheets against the film frames; sibling sheet against the finished Supercar dashes (the AMG dashes among them). |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The trapezoid profile and the homography as plain Rust with tests; θ is state, so a reversal starts from the current angle. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); cockpit ↔ hood switches (DGM12, the fold is that switch). |
| 8. Product page | — | `mockups/MclarenSlimDisplay/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); parts kept and departures (RESEARCH.md §1b and §9). |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers the fold as motion (reduced-flash option: a 150 ms crossfade) and stage cues by cell count. |

## Reuse from the kit and common/

- Pre-build kit: `antiglare_matte_grain` (computed, 4096², seed 160001, ≤4% modulation on the screen face) and `alcantara_black` (computed, 4096², seed 650002, the dash top and the occluder of the 20.6 px sliver at 90°).
- Shared swatches (RESEARCH.md §8): `carbon_twill_surround` and `carbon_twill_pane_frame` (GtrNismoMfd, T50Floodlit) for the carbon-clad strip and the optional carbon surround.
- `fh6_kit::perspective` and `fh6_kit::math` for the fold homography; `fh6_kit::anim` (`fast` spring for the tab roll; the fold itself is a timed profile).
- `common::shift` (`ShiftLights`) for the 12 cells and the strip's cells; `common::tach` (`bar`) for the rev bar; `common::hero_gear`; `common::speed` (`TabularSpeed`); `common::gball` for the G dot; `common::signed_bar` or plain bars for the pedals; `common::VirtualLight` for the housing edges; `common::label` (`LogoZone`); `common::type_sets`.
- `housing.rs` (`housing::shown`, the slab toggle), `review.rs`; `fh6_kit::Hysteresis` on stages and digits.
- LIBRARY GAP lines (RESEARCH.md §8): satin soft-touch black polymer swatch (Blender), dark-cabin reflection environment for the cover glass (computed), hinge-knuckle profile strip (Blender).

## Assets

- Pre-build kit: `antiglare_matte_grain`, `alcantara_black`. Command: `cargo run --release -p asset-forge -- --lane cloud prebuild mclaren_slim_display`.
- Recipe: `tools/asset-forge/src/recipes/mclaren_slim_display.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters mclaren_slim_display build --set mclaren_slim_display` under `gpu-lock run --lane cloud`.
- Blender: the display body at five fold angles, the polymer swatch, the hinge strip. ComfyUI: one bespoke surface chosen at step 1b. Each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\mclaren_slim_display\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\mclaren_slim_display\` is the fallback.

## Penpot

Page `07 · MclarenSlimDisplay` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\mclaren_slim_display\boards\`.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster MclarenSlimDisplay` (cockpit and hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters mclaren_slim_display` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance` on the four cockpit states and `$VR glance mockups/MclarenSlimDisplay/hood_<state>.png --anchor hood --zone gear:... --zone speed:...` (the 86 px strip) | none (CPU) |
| `$VR sheet <film frames> mockups/MclarenSlimDisplay/02_mid_cruise.png@cockpit --labels "real|render"` and the same for the hood strip | none |
| `$VR flash mockups/MclarenSlimDisplay/sequence --frames 30-41`; `$VR motion` | none |
| `$VR static` over the four cockpit states plus `sequence`, and the four hood states (housing edges) | none |
| `$VR tiles ... --zoom 3` on the hinge edge and strip tab (AHP12); `$VR cvd`; `$VR blind ... --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster MclarenSlimDisplay --stats --bench-seconds 60 --bench-out mockups/MclarenSlimDisplay/live_bench.md` | `gpu.lock` (tell TJX first) |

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
