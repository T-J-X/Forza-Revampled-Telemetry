# ChronoMultiverse: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for ChronoMultiverse |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Fluid / Generative spec, the Psychedelic line and colour law, and the five goldens |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional) | Re-read Gollwitzer et al. NJP 2009 for the 0.2 mT hysteresis; read Figs 2 to 4 of the EPJ refractive-index paper for the fluid's optical constants; confirm the EMG 901 amplitude unit (mm) against Fig. 3a; check the ferrogel review PDF for the lost exponent; view the 1, 7 and 17-spike photos; settle the sign of `acceleration_y`; fetch the 15 references to `D:\FH6\dashes\chrono_multiverse\references\`; write the DGM15 pre-flight charts (per-car span across 4-cylinder, V8, V12 and EV, emitter aliasing, budget) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit; the shared liquid-metal studio, `polished_steel_matcap`, the blue noise and Exo 2; the D: ferrofluid matcap and Fresnel masters |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | Both views (cockpit crown 1300 px, rise 50, apex y −200; hood crown 1600 px, rise 24, gear cap 150); the two staggered ranks seen side-on; the answers to RESEARCH.md §9 items 1 to 9; the four states per view; the collapse wave and the ferrosoliton crown |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | One bespoke ComfyUI asset that dresses the surface (for example the studio plate the black fluid mirrors), never spikes or a figure; raw material only |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | One bespoke Blender asset: the brief's dark-studio env with two softbox highlights that move with the G-light, or the pole-piece and coil hardware the board calls for; spikes stay the model (mesh pass or computed facets) |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | The blind glance read judges which apex angle reads as ferrofluid (§9 item 3) |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | A_H(ε) with its hysteresis loop held in `&mut self`; no per-frame allocation |
| 7. Verify | `rust-testing`, `fh6-visual-review` | The tests of AGENTS.md "Done means"; goldens for both views on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)) |
| 8. Product page | none | `mockups/ChronoMultiverse/index.html` |
| 9. Handover | none | The departures of RESEARCH.md §9 and every MODEL label |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3C), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) |

## Reuse from the kit and common/

- `fh6_kit::mesh` (mesh pass) or computed facets with true normals: the spikes are a solid figure (rule 6).
- `fh6_kit::anim`: the `ribbon` spring with feed-forward for the front, `snap` with a 2% deadband for throttle, `fluidSlosh` for the pool tilt, `fast` for the fringe migration.
- `fh6_kit::Hysteresis` for speed; the hex-to-square state with its own proteresis.
- `common::liquid` (`smooth_union`, `LiquidSurface`, `slosh_angle`): the pool and the smooth union of cones; `common::ShiftLights` with `common::shift` pods for the twelve 30 px pole caps; `common::speed::TabularSpeed`; `common::VirtualLight`; `common::label` (`micro_label`, `logo_zone`).
- `common::tyre_slip` only as a layout reference: the four ferro-drops read slip by spike count, not colour.
- The kit's `StandingWaves` evaluates ζ exactly but from above; this dash is side-on.
- Shared files: `liquid_metal_studio_env` and `liquid_metal_env_band` (`KineticLiquidMetal` and `FaradayMandala` kits), `polished_steel_matcap` (`PaganiHorologerie` kit), `assets/glass/blue_noise_128.png`, `assets/fonts/exo-2/`. The Phase 6 `matcap_ferro.png`, `plate_ferrofluid_macro.png` and `ferrofluid_beauty_8x8.png` are references only (wrong studio, below 4K, or Voronoi noise).
- LIBRARY GAP (RESEARCH.md §8): computed `ferrofluid_matcap` (1024 runtime, 4096 master) and `ferrofluid_fresnel` (256 × 1) from the shared studio, made by `tools/asset-forge/src/prebuild/liquid.rs` once the fluid's optical constants are read. Masters with those names are on D: under `masters\prebuild-worktree\computed\` but not on `main`: check which constants they used before use.

## Assets

- Pre-build kit: none. PREBUILD.md says this dash draws its figure from the model.
- Recipe: [chrono_multiverse.rs](../../../../../tools/asset-forge/src/recipes/chrono_multiverse.rs), registered and empty (11 lines).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters chrono_multiverse build --set chrono_multiverse`, queued with `gpu-lock run --lane cloud`. No `prebuild` kit exists for this dash.
- The asset rules still require one bespoke ComfyUI and one bespoke Blender asset, visibly used; both dress the surface and the environment.
- Masters go to `D:\FH6\dashes\chrono_multiverse\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\chrono_multiverse\` is the fallback.

## Penpot

Page `07 · ChronoMultiverse` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)), with cockpit and hood boards. Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\chrono_multiverse\boards\`.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster ChronoMultiverse` (cockpit and hood) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters chrono_multiverse` | build lane; `gpu.lock` on the card; goldens written only on WSL lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- motion mockups/ChronoMultiverse/sequence` (still at idle, no boiling on throttle) | build lane (CPU only) |
| `cargo run --release -p visual-review -- flash mockups/ChronoMultiverse/sequence --frames 30-41` (pole caps only) | build lane |
| `cargo run --release -p visual-review -- stretch mockups/ChronoMultiverse/02_mid_cruise.png --view cockpit` (black fluid against true black; rims visible) | build lane |
| `visual-review static` over `mockups/ChronoMultiverse/0[1-4]_*.png` and `sequence`, and over `mockups/ChronoMultiverse/hood_0[1-4]_*.png` | build lane |
| `cargo run --release -p visual-review -- tiles mockups/ChronoMultiverse/hood_02_mid_cruise.png` (the flat hood crown at 1:1) | build lane |
| `visual-review blind` on `mockups/ChronoMultiverse` with the logo zone masked | build lane |
| `visual-review sheet` of `02_mid_cruise` beside `FaradayMandala`, `KineticLiquidMetal` and the finished Psychedelic dashes | build lane |
| Live bench with `mock-udp --scenario bmw_m4_cs`, a scaffold baseline and the `parked` scenario (`--bench-out mockups/ChronoMultiverse/live_bench.md`) | `gpu.lock`; tell TJX first |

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
