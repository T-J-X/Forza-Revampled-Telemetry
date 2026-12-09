# LiquidGlass: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU and build lock rules. The phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

The dash is merged; a rework (see [TASK.md](TASK.md)) walks the same steps of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md).

| Step | Load | What it means for LiquidGlass |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations before opening any render. Read [HANDOVER.md](HANDOVER.md) whole: its frozen inventory F1 to F8 and its "Known issues / debt" are the starting point |
| 1 R&D | web search, the built-in browser | Extend [RESEARCH.md](RESEARCH.md): no frame grab of CarPlay Ultra was measured (§6), and no reference photo is kept. Check new Apple Liquid Glass material since WWDC25. Verify optical constants against [optics.md](../../../../../docs/specs/optics.md) sources (`DGM10`) and add a sibling-uniqueness check against the seven Liquid Glass category siblings (`DGM11`) |
| 1b gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory the kit's optics (`optics.rs`, `OpticalGlass`, `Shape::Blob`) and the recipe's studio; there is no `prebuild/` folder for this dash |
| 2 Penpot | `penpot` MCP through a `gpu-lock --lane penpot` copy; `driver-glance-and-motion-audit` | Page `07 · LiquidGlass`; 4 states per view, cockpit and hood. Check `AHP11` (1000+ HP in the power capsule, square emblems in the logo zone) |
| 3 ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | Only the studio panorama on the cyclorama (seed 77203). Name the raw material only; no caustic from SDXL (it came back as four mismatched quadrants) |
| 4 Blender | `blender-hero-assets` | The studio environment (six 4096 px faces, cleared within 44° of the viewer). The open follow-up is to fade the dim plate within about 56° of the viewer (HANDOVER.md "Known issues / debt") |
| 5 Direction check | `fh6-visual-review` steps 1–6, `cold-reviewer`, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Glance and probe the plain render as well as the cockpit composite: a coverage fault only shows on the plain render (HANDOVER.md lesson) |
| 6 Build | `rust-best-practices`, `rust-skills`, `rust-testing` | Keep the `Geom` table per view, `Strip`, `Readouts`, `static_ink`, `backlash`; no allocation in `update`/`draw` |
| 7 Verify | `optical-oled-physics-audit` (`OOP9` parked GPU), `driver-glance-and-motion-audit` (`DGM12`, `DGM13`) | Goldens on WSL lavapipe only; parked/dimmed GPU; view-switch memory |
| 8 Product page | `preview-export` | `mockups/LiquidGlass/index.html` |
| 9 Handover | [program/HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Append to HANDOVER.md; do not rewrite its history |
| 10 Closing review | the fixed checklist, `kit-and-prebuild-reuse-gate`, the three audit skills, `design:accessibility-review`, `rust-review`, and the six-lead panel (`hmi-design-director` 3A hat, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker`) | The panel never ran on this dash (it is in `BEFORE_THE_PANEL` in `tests/review_panel_gate.rs`); a rework runs it and then takes the dash off that list |

## Reuse from the kit and common/

- `fh6_kit::OpticalGlass`, `tokens.optical_glass(&palette)`, `Shape::Blob` with `Piece` and the smooth union, `Environment`, `Ripple`, `LayerOptions::glass(0.0)`: every piece of glass ([docs/kit/README.md](../../../../../docs/kit/README.md) §4 and §13).
- `fh6_kit::optics` (CPU reference): the unit tests of the maths row.
- `fh6_kit::Hysteresis`: speed, rpm, power and boost digits.
- `common::ShiftLights`, `LimiterCue`, `HeroGear` (with `snap` and `entry`), `TabularSpeed`, `VirtualLight`.
- Not `common::GlassPlate`: it is the one-slab look TJX rejected.
- What the kit lacks, from HANDOVER.md "Requests for shared code" (RESEARCH.md has no `LIBRARY GAP:` lines): a Rust port of the overlay's resolve law; a static-label colour role scaled by light; `staticLumaMaxPct` exposed in `Tokens`; a `p.glow` that ends at zero; a near-field light rig and internal reflection in `OpticalGlass`; `preview-export` renders that keep alpha for `glance --over`; `ShiftLights` that starts its strobe at the shift point.

## Assets

- Pre-build kit: none (PREBUILD.md lists no kit for this dash).
- Recipe: [tools/asset-forge/src/recipes/liquid_glass.rs](../../../../../tools/asset-forge/src/recipes/liquid_glass.rs), built and in use: the ComfyUI studio panorama (seed 77203), the Blender studio environment (seed 77301, 256 samples), and the ray-traced liquid-light caustic (seed 77101).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters liquid_glass build --set liquid_glass`, then `cargo run --release -p asset-forge -- cloud down`. No `prebuild liquid_glass` (no kit).
- Sibling dashes reuse the studio plate (seed 77203): `CarplayIsland`, `HopfFibration`, `VisionPetals`, `LiquidMorph`, `KaleidoscopeMirror`, `GoldenAngle` (PREBUILD.md). A change to the plate reaches them.
- Masters: `D:\FH6\dashes\liquid_glass\masters\`, with the Google Drive folder `liquid_glass\` as the fallback.

## Penpot

- Page `07 · LiquidGlass` (`b568ed3f-64cd-806f-8008-fd9deaa27e48`). Boards (prefix `791061e3-930c-8090-8009-`): cockpit 01 to 04 `02957d24347b`, `02960076ab73`, `029629233a70`, `02965b083da7`; hood 01 to 04 `02968ca40fbd`, `0296a85d0c9f`, `0296ae2e1f90`, `0296b582d923`; notes `02975286a87c` (HANDOVER.md).
- Guide: [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md).
- Export the boards to `D:\FH6\dashes\liquid_glass\boards\` (empty on 2026-12-01).

## Review commands

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster LiquidGlass` (cockpit and hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters liquid_glass` | build lane; the golden test renders, so `gpu.lock` too (it only compares on lavapipe) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters liquid_glass` | WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)) |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `cargo run --release -p visual-review -- flash mockups/LiquidGlass/sequence --frames 30-41` | none (CPU) |
| `visual-review` `glance`, `probe`, `static`, `stretch`, `cvd`, `motion`, `diff`, `blind`, `sheet` (fh6-visual-review skill) on `mockups/LiquidGlass/` | none (CPU) |
| `cargo run --release -p bench-render -- --frames 600` | `gpu.lock` |
| Live bench: `mock-udp --scenario bmw_m4_cs --rate-hz 60`, then `FH6_WheelDash --demo --cluster LiquidGlass --stats --bench-seconds 60 --bench-out mockups/LiquidGlass/live_bench.md`, and once on a ☐ scaffold dash; also `--scenario parked` | `gpu.lock` |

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
