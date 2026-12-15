# BionicSpaceframe: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step (CLUSTER_PROMPT.md) | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the frame is the dash; struts dim, ranks 1 to 3 dominate; idle is frozen. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Frame-step an onboard 21C video (Goodwood 2024, Laguna Seca) for shift lights, rev bar and start-up (D7, unconfirmed); open the NeuralNode press images; confirm the Disney anisotropy mapping (Burley 2012) and the titanium F0; measure the 21C parts kept (target `inspired`). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | The kit's `brushed_titanium_strut`; shared `liquid_metal_studio_env`, `brushed_titanium`, `spun_titanium`, `polished_steel_matcap`, `shift_led_32_*`. |
| 2. Penpot | `penpot` MCP; `driver-glance-and-motion-audit` | Page `07 · BionicSpaceframe`: mounts at (±420, +210), beam, hub ring, sub-nodes, 36 px pod strip; exact spirals inside about r 300 and straight chords to beam and mounts beyond (the full wheel leaves the envelope, RESEARCH.md §4.2). AHP11: 1000+ HP in the free-roam tile, square emblems in the logo zone. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Trabecular bone micro-structure height map (LIBRARY GAP 2), raw material only, vetted at 1:1. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The seeded lattice glTF (at most 20k triangles) from the stress-line recipe and its baked 1440×560 RG16F distance and tangent field; the as-printed node skin swatch (gap 1); the LED pod in a turned boss (gap 3); optional bolt sprite (gap 4). |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real versus render: the Quail 2023 chassis photos and the 21C interior; `visual-review sheet` against every finished Hypercar dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | One pass over the envelope sampling the baked field with anisotropic specular; the glint as a 1D arc-length Gaussian of at least 140 px. |
| 7. Verify | `rust-testing` | Unit tests of RESEARCH.md §4.1 and §4.2; GPU about 0.2 ms; parked and dimmed cost. |
| 8. Product page | `preview-export` | Name the NeuralNode on the page; do not quote a 21C redline without the maker's figure (RESEARCH.md §6 item 2). |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Parts kept and departures (target `inspired`). |
| 10. Closing review and panel | all review skills above, `kit-and-prebuild-reuse-gate` (KPR1 to KPR9), `design:accessibility-review`, `rust-review`; six panel agents and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Hat 3B for `hmi-design-director`. |

## Reuse from the kit and common/

- `fh6_kit::mesh` (glTF pass) for the lattice, or the procedural fallback of at most 48 SDF capsules from the same seed baked to the same field at load (brief).
- `fh6_kit::images` for the baked distance and tangent field; `fh6_kit::paint` and `optics` for the specular. The kit lacks an anisotropic GGX lobe: `docs/specs/optics.md` §7 has the isotropic form only (RESEARCH.md §4.3), so the anisotropic form goes there first.
- `common::VirtualLight` (in `common/mod.rs`): light azimuth −135° + 25° × clamp(g_lat ÷ 1.5); lean 6° per g.
- `common::race`: `AlarmColumn` lamps (LIM, FUEL, SPIN, LOCK) and data tiles for the lap and free-roam tiles.
- `common::shift` (`ShiftLights`) for the 10 pods; `common::tach` `bar` for the 12 px beam channel; `common::tyre_slip` for the four tyre nodes; `common::speed`, `common::hero_gear`, `common::label`, `common::type_sets`.
- `crate::housing`: respect `housing::shown(input.config, ClusterTheme::BionicSpaceframe)` for the frame, and `bezel::over_clear` / `bezel::level_alpha` over transparent pixels (OOP11).

## Assets

- Pre-build kit (PREBUILD.md #68): swatch `brushed_titanium_strut` (Blender tile, seamless, 16-bit sRGB, with `_normal` and `_rmh`, 4096²; metal colour (0.542, 0.497, 0.449), aniso 0.85, roughness 0.3): "the struts' surface (base 12% luminance at most); the truss is the dash's Michell geometry". Master in Drive `bionic_spaceframe/prebuild/`; no runtime copy yet.
- Recipe: [recipes/bionic_spaceframe.rs](../../../../../tools/asset-forge/src/recipes/bionic_spaceframe.rs), an empty stub.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters bionic_spaceframe build --set bionic_spaceframe`, and `cargo run --release -p asset-forge -- --lane cloud prebuild bionic_spaceframe` for the kit (both under `gpu-lock run --lane cloud`).
- ComfyUI: trabecular bone height map, 4096² seamless greyscale (the dash's bespoke ComfyUI asset).
- Blender: the lattice glTF and its baked field; the as-printed aluminium node skin (satin, layer lines, bead-blast); the LED lens pod (30 px lens in a 48 px boss), off and on, three light keys; optional 24 px socket-head bolt.
- Masters go to `D:\FH6\dashes\bionic_spaceframe\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · BionicSpaceframe` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet).
- Board exports go to `D:\FH6\dashes\bionic_spaceframe\boards\`.

## Review commands

Thread name: `Build BionicSpaceframe dash`. `GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`.

| Command | Lock |
|---|---|
| `$GL run --lane build --thread "Build BionicSpaceframe dash" --job "build preview-export" -- cargo build --release -p preview-export` | build lane |
| `$GL run --thread "Build BionicSpaceframe dash" --job "renders" -- cargo run --release -p preview-export -- --cluster BionicSpaceframe` | `gpu.lock` |
| `cargo run --release -p visual-review -- tiles mockups/BionicSpaceframe/02_mid_cruise_cockpit.png`, plus a `--zoom 3` region on the hub and a node boss (AHP12) | none (CPU) |
| `cargo run --release -p visual-review -- glance` on each state's `_cockpit.png` with `--anchor cockpit` and `--zone` boxes round the gear and the speed from the `Geom` table | none |
| `cargo run --release -p visual-review -- static` over the four states and `sequence` (strut luminance under the cap) | none |
| `cargo run --release -p visual-review -- flash mockups/BionicSpaceframe/sequence --frames 30-41` and `motion mockups/BionicSpaceframe/sequence` (glint, frozen idle) | none |
| `cargo run --release -p visual-review -- sheet` with the Quail 2023 photos and `02_mid_cruise.png@cockpit`, labelled real and render | none |
| `cargo run --release -p visual-review -- cvd mockups/BionicSpaceframe/03_redline_strobe.png` | none |
| `$GL run --lane build --thread "Build BionicSpaceframe dash" --job "tests" -- cargo test -p fh6-clusters bionic_spaceframe --no-run`, then the same `cargo test` under `$GL run` | build lane, then `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters bionic_spaceframe` on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)), then twice without a rewrite | WSL lavapipe only |
| `$GL run --lane build --thread "Build BionicSpaceframe dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Live bench with `mock-udp --scenario bmw_m4_cs` and `--bench-out mockups/BionicSpaceframe/live_bench.md`; scaffold baseline; parked scenario | `gpu.lock`; tell TJX first |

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
