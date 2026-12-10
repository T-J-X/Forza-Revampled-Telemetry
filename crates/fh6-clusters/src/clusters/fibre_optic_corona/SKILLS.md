# FibreOpticCorona: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step (CLUSTER_PROMPT.md) | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: one bright collar, a fan of dark strands, a crown of bright points; clear sapphire, no painted rim. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). View the photos of entries 1 and 3 to 6 (not viewed by the pre-research); tie §4.1 to §4.5 to Hecht's *Optics* and Senior's *Optical Fiber Communications*; read the SCHOTT faceplate page and the two patents. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit (PREBUILD.md "procedural only"); confirm with `prebuild --plan`; the `liquid_glass` studio plate (seed 77203), `chrome_matcap` and `chrome_fresnel` (KineticLiquidMetal) for a metal ferrule. |
| 2. Penpot | `penpot` MCP; `driver-glance-and-motion-audit` | Page `07 · FibreOpticCorona`: the fan with 600×260 as semi-axes, the ferrule with its 240 px face, the 15-pod strip (40 px; family maximum 42 px), speed, the 37-cell faceplate. AHP11. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The fused-faceplate micro texture (LIBRARY GAP 4), raw material only (a faceplate macro under a microscope); computed in asset-forge if SDXL draws the hexagons badly. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The Cycles reference render of the fan (LIBRARY GAP 3), 3840×1600 master: 96 PMMA end-glow fibres from a polished ferrule, bead tips, a bend leak on a few, black studio. It calibrates the side glow, bead glow and bend glints. |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real versus render against the Fantasia and Commons lamp photos; `visual-review sheet` against every finished Liquid Glass dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Fibres baked at load into a distance and arc-length texture (RG16F over the clip), one fetch per pixel; glass in one `LayerOptions::glass(0.0)` layer. |
| 7. Verify | `rust-testing` | Unit tests of RESEARCH.md §4.7; GPU about 0.16 ms. |
| 8. Product page | `preview-export` | Label the packet and the side glow as stylised and `MODEL`. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures of RESEARCH.md §9: semi-axes, equal arrival, side glow, index pair, bead model. |
| 10. Closing review and panel | all review skills above, `kit-and-prebuild-reuse-gate` (KPR1 to KPR9), `design:accessibility-review`, `rust-review`; six panel agents and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Hat 3A for `hmi-design-director`. |

## Reuse from the kit and common/

- `fh6_kit::OpticalGlass` and `fh6_kit::optics` ([optics.md](../../../../../docs/specs/optics.md)) for the sapphire disc: lensing of the glyph (§4), Fresnel rim (§2, §3), the G-driven light (§7). Kit gaps (RESEARCH.md §8): no fibre-optic section in `optics.md` and `optics.rs` (NA, guided angle, bend criterion, bend-loss model, modal ratio, side-glow law), and no fibre materials in `Dispersion` (the 1.48/1.46 pair and PMMA 1.49/1.40). `optics.md` says an effect is added there before a cluster uses it: ask the coordinator.
- `fh6_kit::images` for the baked fibre texture; `assets/glass/blue_noise_128.png` to dither the long fibre gradients.
- `common::VirtualLight` for the ferrule rim azimuth; `fh6_kit::Hysteresis` on the lit-fibre count and the speed.
- `common::shift` (`ShiftLights`) for the 15 pods; `common::speed` (ghost 8s), `common::hero_gear`, `common::label`, `common::type_sets`.
- The pilot's reference build `crates/fh6-clusters/src/clusters/liquid_glass/` for the dome lens, the black core and the glass layer.

## Assets

- Pre-build kit: none ([PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md): "procedural only by their briefs").
- Recipe: [recipes/fibre_optic_corona.rs](../../../../../tools/asset-forge/src/recipes/fibre_optic_corona.rs), an empty stub.
- Build command: `cargo run --release -p asset-forge -- --lane cloud --masters fibre_optic_corona build --set fibre_optic_corona` (under `gpu-lock run --lane cloud`).
- The brief says "Procedural only", which fails the bespoke-asset rule; RESEARCH.md §8 proposes the assets that meet it.
- ComfyUI: the fused-faceplate micro texture, 4096² seamless greyscale, used at no more than 4% inside the 37 cells.
- Blender: the fan reference render, 3840×1600 master.
- Computed: the tip far-field look-up table, 256×1, for both index pairs.
- Glass assets stay environment, caustic and normal maps only; nothing is painted inside the sapphire.
- Masters go to `D:\FH6\dashes\fibre_optic_corona\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · FibreOpticCorona` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet).
- Board exports go to `D:\FH6\dashes\fibre_optic_corona\boards\`.

## Review commands

Thread name: `Build FibreOpticCorona dash`. `GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`.

| Command | Lock |
|---|---|
| `$GL run --lane build --thread "Build FibreOpticCorona dash" --job "build preview-export" -- cargo build --release -p preview-export` | build lane |
| `$GL run --thread "Build FibreOpticCorona dash" --job "renders" -- cargo run --release -p preview-export -- --cluster FibreOpticCorona` | `gpu.lock` |
| `cargo run --release -p visual-review -- tiles mockups/FibreOpticCorona/02_mid_cruise_cockpit.png` and a `--zoom 3` region on the ferrule rim (fibre pitch, moiré, the Fresnel rim) | none (CPU) |
| `cargo run --release -p visual-review -- glance` on each state's `_cockpit.png` with `--anchor cockpit` and `--zone` boxes round the gear and the speed from the `Geom` table | none |
| `cargo run --release -p visual-review -- flash mockups/FibreOpticCorona/sequence --frames 30-41` and `motion mockups/FibreOpticCorona/sequence` (the one-frame tip flash on the upshift) | none |
| `cargo run --release -p visual-review -- static` over the four states and `sequence` (unlit fibres and faceplate grid) | none |
| `cargo run --release -p visual-review -- stretch mockups/FibreOpticCorona/02_mid_cruise.png --view cockpit` | none |
| `cargo run --release -p visual-review -- cvd mockups/FibreOpticCorona/03_redline_strobe.png` (the tip colour is not the only limiter cue) | none |
| `$GL run --lane build --thread "Build FibreOpticCorona dash" --job "tests" -- cargo test -p fh6-clusters fibre_optic_corona --no-run`, then the same `cargo test` under `$GL run` | build lane, then `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters fibre_optic_corona` on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)), then twice without a rewrite | WSL lavapipe only |
| `$GL run --lane build --thread "Build FibreOpticCorona dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Live bench with `mock-udp --scenario bmw_m4_cs` and `--bench-out mockups/FibreOpticCorona/live_bench.md`; scaffold baseline; parked scenario | `gpu.lock`; tell TJX first |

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
