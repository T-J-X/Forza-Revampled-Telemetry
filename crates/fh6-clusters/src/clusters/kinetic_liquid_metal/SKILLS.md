# KineticLiquidMetal: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); [the phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Skills, agents, MCP | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read the branch's `HANDOVER.md` first: the v3 direction check is half done and the panel checker is owed |
| 1. R&D | web search, built-in browser, `research-scout-lead` findings as input | Add a blob benchmark section (star-shaped drops, liquid metal, oil film on metal) and mark the thermometer and crown sections retired; fix the film-law citation (Jeffreys 1930 as quoted by Aurégan and Deike, credited to Mysels 1959); label inferences (140° contact angle, mercury optics on a galinstan drop, Lamb's decay on 2D modes); pre-flight charts across 4-cyl, V8, V12, EV and rotary (`DGM15`); sibling check with `ChronoMultiverse`, `FaradayMandala`, `CymaticResonanceField` (`DGM11`) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Update the KPR4 plan and the KPR5 departures to what the code does (boss, bead bar, pool pad, `StandingWaves`) |
| 2. Penpot | one local copy through `gpu-lock take --lane penpot`, `mcp__penpot-<n>__*`; `driver-glance-and-motion-audit` | Page `07 · KineticLiquidMetal`; any change to the drop, film, beads or readouts goes on the board first |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The track grain: the v3 SDXL tile reads as glass pebbles with baked light; regenerate as a raw-material blasted-metal prompt or make it procedural, and vet at 1:1. The brief's faint caustic plate for the black under the blob is still open |
| 4. Blender | `blender-hero-assets` | Re-render the track and collar with a metal material (`mat::anodised` or blasted metal, not `mat::leather`), lit chamfers, a contact line and G-swing keys; the brief's studio HDR panorama and droplet bead caps |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity`, `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit`, `design:design-critique`, the six panel agents and `review-panel-checker` | The checker runs once on the v3 panel, then the decision and `DIRECTION CHECK KineticLiquidMetal` |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Drop from one polar outline r(θ); film on the lit reflection; held inputs on the limiter; `StrobeClock` for the strip |
| 7. Verify | `rust-testing`, `mattpocock-skills:diagnosing-bugs` for perf | GPU under 0.5 ms in every state and the sequence p99; maths-row tests; parked bench |
| 8. Product page | `preview-export` | `mockups/KineticLiquidMetal/index.html` |
| 9. Handover | `program/HANDOVER_TEMPLATE.md` | handover shots `docs/handover-shots/cluster-kinetic_liquid_metal-*.png`, before and after pair |
| 10. Closing review | `fh6-visual-review` (V1–V26), `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `mattpocock-skills:code-review`, the six-lead panel and its checker | Every seat reads `panel-context.md` and [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) first |

Optics sections that apply ([optics.md](../../../../../docs/specs/optics.md)): §3 "Conductors: mercury" (the metal), §9 thin film with a metal substrate and its drainage paragraph [S46] (on the branch), §1 and §4 for the borosilicate boss, §7 for the G-driven light.

## Reuse from the kit and common/

From the branch's `RESEARCH.md` (KPR2, KPR3) and [inventory](../../../../../crates/fh6-kit/src/):
- `fh6_kit::Shape::Blob` (smooth union, at most 64 pieces) for the drop, the thread, satellites and drips; the v3 GPU cost came from one blob evaluating every piece over its whole bounds, so split satellites and the thread arc into their own shapes.
- `OpticalGlass::metal(Conductor::mercury())` with `Environment::Map` from `liquid_metal_studio_env` (fallback `Environment::Studio`), aimed by `common::VirtualLight`.
- `OpticalGlass::new(&Dispersion::from_abbe(1.4714, 66.0))` for the boss (panel: the v3 boss is not optical glass).
- `anim::Spring` with tokens `ribbon` and `fluidSlosh`; `anim::Hysteresis` for speed, slip and G; `anim::StrobeClock` (v3's `Strip` re-implements it).
- `common::hero_gear::HeroGear` (in a bloom layer, as its `draw` asks), `common::speed::TabularSpeed`, `common::label::{logo_zone, micro_label}`, `common::shift::LimiterCue`, `review.rs` states and sequence.
- Not used, and why (RESEARCH.md): `common::liquid` (its tilt law puts longitudinal g under the tilt), `housing.rs` (a free drop has no housing), `glass_plate`, `needle_dial`, `tach.rs`.
- Kit gaps the panel reported: the Exo 2 MSDF notch in "4" and "9" (shared kit, sent to the coordinator); the film reads only the head-on row of its table because the painter cannot sample it by normal (kit support, report it).

## Assets

- Pre-build kit ([manifest](../../../../../assets/clusters/kinetic_liquid_metal/prebuild/manifest.json), all computed on the CPU): `liquid_metal_studio_env` (used: what the metal mirrors), `oil_on_mercury_film` (used: the film colour by thickness and cos θ), `mercury_fresnel` (checked against `Conductor::mercury`, not drawn); not used: `liquid_metal_env_band`, `chrome_matcap`, `mercury_matcap`, `chrome_fresnel`, `oil_on_chrome_film`. Deferred to the thread: the metaball skin and thickness field, computed live.
- Recipe: [kinetic_liquid_metal.rs](../../../../../tools/asset-forge/src/recipes/kinetic_liquid_metal.rs) has an empty body on `main`; the branch's recipe builds `track.png` (Blender track and collar from a ComfyUI blasted-metal grain, seed 70727). It fails `clippy::assertions_on_constants` at line 429 and has three rustfmt diffs (v3 panel).
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters kinetic_liquid_metal build --set kinetic_liquid_metal`; the kit: `cargo run --release -p asset-forge -- --lane cloud prebuild kinetic_liquid_metal`. Queue each with `gpu-lock run --lane cloud`.
- ComfyUI work the brief and panel call for: a raw-material track grain that vets at 1:1; a faint caustic plate for the black under the blob. Nothing from ComfyUI draws the figure (colour law rule 5).
- Blender work: the studio panorama the chrome reflects, droplet bead caps, the track and collar as metal with G-swing keys.
- Masters go to `D:\FH6\dashes\kinetic_liquid_metal\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\kinetic_liquid_metal\` is the fallback. Move the retired thermometer masters into a `retired_thermometer\` folder and bring the masters list and the branch's `ASSETS.md` into step (technical artist, v3).
- Record the thread's cloud spend (`asset-forge cloud spend`) and `cloud down` in the handover; v3 has none.

## Penpot

Page `07 · KineticLiquidMetal` (`b568ed3f-64cd-806f-8008-fd9c036d02eb`) in the master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, per the branch's `README.md`:

| Board | ID |
|---|---|
| Blob · Cockpit · 01 idle | `42d77dd3-2dcc-80ca-8009-04d425dbcb92` |
| Blob · Cockpit · 02 mid cruise | `42d77dd3-2dcc-80ca-8009-04d3dd6eeabe` |
| Blob · Cockpit · 03 redline strobe | `42d77dd3-2dcc-80ca-8009-04d43c3b840c` |
| Blob · Cockpit · 04 drift braking | `42d77dd3-2dcc-80ca-8009-04d507cfe942` |
| Blob · Motion + material notes | `42d77dd3-2dcc-80ca-8009-04d72b0db5b5` |

The retired thermometer boards stay on the page, renamed `Retired thermometer · …`. How to write: [PENPOT.md](../../../../../docs/design/PENPOT.md). Export boards to `D:\FH6\dashes\kinetic_liquid_metal\boards\`. The board IDs also go in the handover (design director, v3: they are only in the README).

## Review commands

Run from the repo root of the branch worktree. `VR="cargo run --release -p visual-review --"`.

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster KineticLiquidMetal` | `gpu.lock` (local card) through `gpu-lock run`; the build itself through `--lane build` |
| `$VR tiles mockups/KineticLiquidMetal/02_mid_cruise_cockpit.png` and a 3x crop of the drop | none (CPU) |
| `$VR glance mockups/KineticLiquidMetal/<state>_cockpit.png --anchor cockpit` (gear, speed, beads, thread tip, slip, labels) | none |
| `$VR probe mockups/KineticLiquidMetal/02_mid_cruise.png --anchor cockpit --region <drop>` (film chroma on the drop) | none |
| `$VR flash mockups/KineticLiquidMetal/sequence --frames 30-41` and `$VR motion mockups/KineticLiquidMetal/sequence` (drop toggling, LONG G digits) | none |
| `$VR static` over the four states and the sequence (boss rim, lip arcs, logo) | none |
| `$VR stretch`, `$VR cvd`, `$VR blind mockups/KineticLiquidMetal --seed <n> --anchor cockpit --mask <logo zone>` | none |
| `$VR sheet` of the render beside `ChronoMultiverse`, `FaradayMandala` and `CymaticResonanceField` (sibling check) | none |
| `cargo test -p fh6-clusters kinetic_liquid_metal` (twice, no golden rewrite) | `--lane build`; renders, so also `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters kinetic_liquid_metal` on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)) | the WSL run; never on the card |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| live bench: `mock-udp --scenario bmw_m4_cs` + `FH6_WheelDash --demo --cluster KineticLiquidMetal --stats --bench-seconds 60 --bench-out mockups/KineticLiquidMetal/live_bench.md`, plus a scaffold baseline and the `parked` scenario | `gpu.lock`; tell TJX first, it draws on the main display |

View: cockpit only.
