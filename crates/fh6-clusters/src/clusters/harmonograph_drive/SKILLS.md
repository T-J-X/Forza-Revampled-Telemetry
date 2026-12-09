# HarmonographDrive: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read [RESEARCH.md](RESEARCH.md), [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md), the Psychedelic and Abstract rules in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), and [lorenz_butterfly/RESEARCH.md](../lorenz_butterfly/RESEARCH.md), the other curve dash. |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Get a direct image of RS.11169 from the picture library viewer; open RS.11170 and RS.11167; read the twin-elliptic chapter of the 1909 *Harmonic Vibrations and Vibration Figures*; check typical EV overall ratios in game. Fetch the Commons and Science Museum images into the Drive references and `D:\FH6\dashes\harmonograph_drive\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | No kit; inventory the matcaps and brushed steel of other kits, the blue-noise tile, the fonts, `common/` and the hero library; send the `LIBRARY GAP` lines through the coordinator. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks, `DGM15` pre-flight charts), `automotive-hardware-parity` (`AHP11`) | Page `07 · HarmonographDrive`: the two mirrored 90° arcs (R 300 round (0, −60)) with outboard numerals, the gear (Exo 2 800, cap 200), the speed, the 15 bobs at y −300, a card at least about 165 px tall (3:2, for example 360 × 240) moving the speed or wordmark as needed, the caption; 4 cockpit states with grip-is-stillness, the new card and the limiter in the motion notes. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | The smoked-glass card: 4096² seamless lamp-black soot on glass with faint grain at 3% luminance modulation or less (the dash's bespoke ComfyUI asset); raw-material prompt only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | The polished brass bob (Ø22, 30 px runtime, 60 px master, domed lamp lens, off and on, three keys, plus a steel variant), the machined steel U-channel strip for the arcs (4096 × 64 normal and roughness, about 24 px wide), the optional glass pen nib. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: RS.11169 and the Commons harmonograph drawings beside the render; the sibling sheet against the finished Psychedelic dashes and `LorenzButterfly`. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | A fixed `[f32; 10]` learned-ratio table; the 4,096-vertex stroke; `config.extra` keys `HarmonographCard`, `HarmonographBob`, `HarmonographForm` and the caption toggle (RESEARCH §5). |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM11`) | Commands below; extreme cars (max rpm 0, 12,000+, a 4,500 diesel, an EV with one gear), airborne and crash clamps. |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The departures of RESEARCH §9 and the maths-row and brief corrections for the lead. |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3C, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `fh6_kit::painter` with `Shape::Polyline` in chunks of at most 8 segments, or `common::ribbon` (`PathRibbon`): the single 2 px stroke with its length-wise fade (the pilot's long-path lesson).
- `common::tach` (`arc` variant with its steady limiter cue): the two mirrored arcs filling bottom to top with rpm on the `ribbon` spring.
- `common::shift` (`ShiftLights`, `RevLimiterStrobe`): the 15 bobs, outside-in, strobing on their own clock.
- `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel`, `LogoZone` with the Michroma wordmark).
- `fh6_kit::anim` (`ribbon`, `fast`, `slow` springs), `text` (MSDF Exo 2, Barlow Semi Condensed, Michroma), `palette`, `logo::CarLogo`.
- Shared files: `assets/glass/blue_noise_128.png` for the faint stroke ends; `polished_steel_matcap` (`pagani_horologerie` kit) or `chrome_matcap` (KineticLiquidMetal) for the steel channels; `brushed_steel_linear` (BugattiTourbillon kit) for the channel floor.
- What the kit lacks ([RESEARCH.md](RESEARCH.md) §8): the pendulum bob sprite, the smoked-glass card texture, the steel U-channel profile strip, and optionally the glass pen nib.

## Assets

- **Pre-build kit:** none.
- **Recipe:** [harmonograph_drive.rs](../../../../../tools/asset-forge/src/recipes/harmonograph_drive.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters harmonograph_drive build --set harmonograph_drive`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild harmonograph_drive` only if a kit is added for it
- **Work the research calls for:** ComfyUI, the smoked-glass card; Blender, the brass bob, the steel U-channel and the optional pen nib. The figure itself stays the model; no asset draws it. Every asset at 4K, a row in `assets/clusters/harmonograph_drive/ASSETS.md`.
- **Masters:** `D:\FH6\dashes\harmonograph_drive\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\harmonograph_drive\` is the fallback.

## Penpot

- Page `07 · HarmonographDrive` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (none in `README.md`; no `HANDOVER.md`).
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\harmonograph_drive\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build HarmonographDrive dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster HarmonographDrive` (cockpit) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` (the gear at 7:1 between the arcs), `motion` (the figure still at idle and in grip), `static` (arcs and card), `flash mockups/HarmonographDrive/sequence --frames 30-41` (only the bobs), `tiles --zoom 3` on the card (line separation), `stretch`, `cvd`, `blind`, `sheet`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters harmonograph_drive` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster HarmonographDrive --stats --bench-seconds 60 --bench-out mockups/HarmonographDrive/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked`, and once on a scaffold dash | GPU: `gpu-lock run`; tell TJX first |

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
