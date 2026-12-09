# PorscheAnalog: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU and build lock rules. The phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

The dash is merged and TJX rejected it on 2026-12-01; the rework (see [TASK.md](TASK.md)) walks the steps of [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md).

| Step | Load | What it means for PorscheAnalog |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations before opening the current renders. Read the audit's six findings and TJX's verdict first |
| 1 R&D | web search, the built-in browser | Extend [RESEARCH.md](RESEARCH.md); its gaps are open: the 992.2 shift-light count and order, the rpm at 12 o'clock, the dial material and cover shape, the numeral typeface. Measure how the real 992 sets its five dials into one binnacle (the audit's first finding). Add the sibling check against `HakosukaS20`, `T50Floodlit`, `AmgMbuxClassic`, `PaganiHorologerie`, `Gt3RsApogee` (`DGM11`) |
| 1b gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory `common::needle_dial`, `bezel`, the hero library's `Part::bezel`, `face`, `ring`, `crystal`, `dome` and `hero/demo.rs` (which already rebuilds this dash's hardware with the library) |
| 2 Penpot | `penpot` MCP through a `gpu-lock --lane penpot` copy; `driver-glance-and-motion-audit`; `automotive-hardware-parity` (`AHP11`) | Page `07 · PorscheAnalog`, 4 cockpit states. Show the Retro OSD colour options (needle, backlight, dial face) on the board |
| 3 ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The dial paint. Name the material only: build 1's prompt named a dial and SDXL drew one into the texture (HANDOVER.md, request 3) |
| 4 Blender | `blender-hero-assets` | Tubes, bezels, hub, window rim, needles, pointers through the hero library. HANDOVER.md "What sibling dashes must know" holds the lessons: dark graphite bezels read as OEM, a satin black-chrome cap reads as a hub, needles rendered at eight azimuths |
| 5 Direction check | `fh6-visual-review` steps 1–6, `cold-reviewer`, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference-vs-render sheets in both orders against the photos in `D:\FH6\dashes\porsche_analog\research\references\`; 3× macro crops of the hub, the porthole and the needle (`AHP12`) |
| 6 Build | `rust-best-practices`, `rust-skills`, `rust-testing` | Keep the split into `scale.rs`, `tubes.rs`, `hardware.rs`, `readout.rs`, `tests.rs`; options parsed on config change |
| 7 Verify | `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM12`–`DGM14`) | Lavapipe goldens; parked/dimmed GPU; 31 sprites must not reload on a view change |
| 8 Product page | `preview-export` | `mockups/PorscheAnalog/index.html` |
| 9 Handover | [program/HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Append a rework section to HANDOVER.md, with TJX's 2026-12-01 words quoted |
| 10 Closing review | fixed checklist, the four quality-bar skills, `design:accessibility-review`, `rust-review`, the six-lead panel (`hmi-design-director` 3B hat, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker`) | The panel never ran on this dash (`BEFORE_THE_PANEL` in `crates/fh6-clusters/tests/review_panel_gate.rs`) |

## Reuse from the kit and common/

- `fh6_kit::OpticalGlass`: the crystals and the cyclops over the gear ([docs/specs/optics.md](../../../../../docs/specs/optics.md)).
- `fh6_kit::Hysteresis`, `fh6_kit::logo` (`CarLogo`, `Logo::loading`): readouts and the logo zone.
- `common::HeroGear` (use `snap`; the module still settles the glyph in 30 steps, `GEAR_SETTLE_STEPS`, HANDOVER.md request 7), `common::ShiftLights` (its release never reaches zero; the module works round it, request 10), `common::needle_dial`, `common::bezel`, `common::VirtualLight`, `common::gball`.
- Hero library: `hero/part.rs`, `hero/mat.rs` (machined, brushed and sunray metal, sapphire, lume, piano black), `hero/rig.rs`, `hero/frame.rs`; `hero/demo.rs` is the worked example for this dash.
- What the kit lacks (HANDOVER.md "Requests for shared code"; RESEARCH.md has no `LIBRARY GAP:` lines): a two-image mix paint so the light-swing cross-fade does not pop needle edges; a CPU `Setup` so `update()` can be unit-tested; a wordmark floor in `fh6_kit::logo`; a `spec`/`ior` key on dielectric and leather hero materials; a content check in `make_texture`.

## Assets

- Pre-build kit: none (PREBUILD.md skipped this dash as already built).
- Recipe: [tools/asset-forge/src/recipes/porsche_analog.rs](../../../../../tools/asset-forge/src/recipes/porsche_analog.rs), built (build 6): the ComfyUI dial paint (SDXL, seed 70701, made neutral locally) and the Blender tubes, hub, window rim, needles and pointers.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters porsche_analog build --set porsche_analog`, then `cargo run --release -p asset-forge -- cloud down`. No `prebuild porsche_analog` (no kit).
- The audit asks for what the brief's Phase 6 line already named: brushed or machined metal that reads at glance size, sunburst faces, a crystal reflection, printed ink. Each needs a ComfyUI and Blender pass after the board.
- Masters: `D:\FH6\dashes\porsche_analog\masters\`, with the Google Drive folder `porsche_analog\` as the fallback.

## Penpot

- Page `07 · PorscheAnalog` (`b568ed3f-64cd-806f-8008-fd946dce7013`); boards (prefix `b568ed3f-64cd-806f-8008-`) 01 `fd946df67f24`, 02 `fd946ee9892c`, 03 `fd946f74f160`, 04 `fd946ff7365f` (HANDOVER.md, exit criteria; CATALOG.md row 7).
- Guide: [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md). HANDOVER.md notes the plugin tab sleeps in the background: build boards in small calls.
- Export the boards to `D:\FH6\dashes\porsche_analog\boards\` (empty on 2026-12-01).

## Review commands

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster PorscheAnalog` (cockpit) and `-- --cluster PorscheAnalog --car <ordinal>` for emblem cars (247 Toyota, 1269 BMW, 3667 Porsche) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters porsche_analog` | build lane; the golden test renders, so `gpu.lock` too |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters porsche_analog` | WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)) |
| `cargo test -p asset-forge porsche_analog` | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `cargo run --release -p visual-review -- flash mockups/PorscheAnalog/sequence --frames 30-41` | none (CPU) |
| `visual-review` `glance`, `static`, `stretch`, `cvd`, `unwrap` (the tach), `diff`, `blind`, `sheet` (reference vs render) on `mockups/PorscheAnalog/` | none (CPU) |
| Live bench: `mock-udp --scenario bmw_m4_cs --rate-hz 60`, then `FH6_WheelDash --demo --cluster PorscheAnalog --stats --bench-seconds 60 --bench-out mockups/PorscheAnalog/live_bench.md`, once on a ☐ scaffold dash, and with `--scenario parked` | `gpu.lock` |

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
