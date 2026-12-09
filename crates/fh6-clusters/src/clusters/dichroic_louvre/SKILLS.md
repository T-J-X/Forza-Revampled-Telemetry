# DichroicLouvre: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md), [optics.md](../../../../../docs/specs/optics.md) §3, §7, §8 and §9 | Freeze expectations: the glass rule, dark-field lighting, the multilayer stack section |
| 1. R&D | web search, the built-in browser | Confirm B1 to B5 on the Sundberg photographs (Architect, figures 4 to 6); look for Carpenter's dichroic louvre window and night photos of the Light Field (RESEARCH.md §9 item 10); re-read the Dielectric mirror formula on its page |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `fh6_kit::optics` (the stack functions now on main), `OpticalGlass`, the `liquid_glass` studio map, the pilot's fonts and `common/` |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Board the arch with the end-fin fix (180° arc, shorter end fins or radial end fins), the backlit and glint states, the shift state, the strip and the tyre fins |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The family allows environment, caustic and normal maps only, never a texture inside the glass; decide whether this dash needs its own studio panorama or reuses the pilot's |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The studio map the fins glint in; optionally the turntable sheet of one uncoated fin (RESEARCH.md §8) |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render sheet against the Sundberg photos; the Liquid Glass sibling sheet |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The 256-entry dichroic LUT baked at load from the palette; 28 instanced fins; hysteresis on the arch state |
| 7. Verify | `rust-testing`, `gpu-lock` | Stack tests; the 7:1 gear gate; flash audit for the 3 Hz rule; goldens on WSL lavapipe |
| 8. Product page | `preview-export` | `mockups/DichroicLouvre/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: third-order stack, backlit fins, glint instead of sheen, end-fin fix |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3A |

## Reuse from the kit and common/

- `fh6_kit::optics`: `multilayer`, `Layer`, `quarter_wave_stack`, `multilayer_colours`, `stack_effective_index`, `angle_shifted_wavelength` (optics.md §9, "Multilayer stacks"; this closes the first LIBRARY GAP line of RESEARCH.md §8), plus `spectrum_to_linear_srgb`, `cie_xyz` and `fresnel_dielectric`.
- `fh6_kit::OpticalGlass` and `tokens.optical_glass(&palette)` for each fin's glass and rims, drawn in one `LayerOptions::glass(0.0)` layer after every light (family spec).
- `common::shift` for the 15-pod strip; `common::hero_gear` on its dimming pad; `common::speed` for the speed with ghost 8s as the brief says; `common::tyre_slip` (TyreSlipQuad) as the base for the four tyre fins in a car footprint; `common::label` for labels and LogoZone; `common::glass_plate` is not used (no slab).
- `fh6_kit::anim` (`ribbon` spring with feed-forward for fin angles, `light` spring for the azimuth); `housing.rs`, `review.rs`.
- Still missing (RESEARCH.md §8): a computed dichroic review table (256 cos θ by 34 design wavelengths) for the board and reviewers; optionally a Blender turntable sheet of one uncoated fin.

## Assets

- Pre-build kit: none ([PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md): procedural only by its brief).
- Shared: the `liquid_glass` studio environment ([studio_env.png](../../../../../assets/clusters/liquid_glass/studio_env.png), Blender studio with its ComfyUI panorama) for the key strip the fins glint in; the pilot's MSDF atlases for Saira Condensed, Saira and Titillium Web.
- Recipe: [dichroic_louvre.rs](../../../../../tools/asset-forge/src/recipes/dichroic_louvre.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters dichroic_louvre build --set dichroic_louvre`
  - The dash has no pre-build kit, so `prebuild dichroic_louvre` has nothing to make.
- The brief's Phase 6 line says procedural only; CLUSTER_PROMPT's exit criteria still ask for one bespoke ComfyUI and one bespoke Blender asset, used in the cluster. For this family those are environment, caustic or normal maps only (family spec, "Assets"): for example a studio panorama and studio map tuned to where the fins glint, and the optional fin turntable.
- Masters go to `D:\FH6\dashes\dichroic_louvre\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · DichroicLouvre` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: not recorded. Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\dichroic_louvre\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build DichroicLouvre dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster DichroicLouvre` (cockpit) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters dichroic_louvre` | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images dichroic_louvre` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)) | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/DichroicLouvre/03_redline_strobe_cockpit.png --anchor cockpit` with the gear and speed zones from the board's `Geom` (the gear needs 7:1 with every fin face-on) | build lane |
| `cargo run --release -p visual-review -- flash mockups/DichroicLouvre/sequence --frames 30-41` (only the strip flashes; the arch holds) | build lane |
| `cargo run --release -p visual-review -- motion mockups/DichroicLouvre/sequence` (no motion at constant rpm) | build lane |
| `cargo run --release -p visual-review -- static mockups/DichroicLouvre/01_idle.png mockups/DichroicLouvre/02_mid_cruise.png mockups/DichroicLouvre/03_redline_strobe.png mockups/DichroicLouvre/04_drift_braking.png mockups/DichroicLouvre/sequence` | build lane |
| `cargo run --release -p visual-review -- cvd mockups/DichroicLouvre/03_redline_strobe.png` (the shift state changes more than hue) | build lane |
| `cargo run --release -p visual-review -- stretch mockups/DichroicLouvre/01_idle.png --view cockpit` (edge-on fins as hairlines, off pixels off) | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` with `FH6_WheelDash -- --demo --cluster DichroicLouvre --stats --bench-seconds 60 --bench-out mockups/DichroicLouvre/live_bench.md`, and once with `--scenario parked` | build lane, then `gpu.lock`; tell TJX first |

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
