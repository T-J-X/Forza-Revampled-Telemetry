# SuminagashiMarble: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations before any render: the Abstract line ("no texture draws it"), the maths row, the family's idle-is-still rule |
| 1. R&D | web search, the built-in browser | Check [RESEARCH.md](RESEARCH.md) point by point: fetch R1 to R11 to the PC, confirm B3 (wobbling circles) on the photos, time a real suminagashi demonstration for drop spread and brush cadence (§3, unconfirmed), add the DGM15 pre-flight charts (per-car rev ranges, edge aliasing at 192 points, the comb cap, the CPU budget) and the DGM11 sibling check |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the three kit surfaces, the Hakosuka jewel lamps, `fh6_kit` shapes and springs, `common/` parts; write it into RESEARCH.md |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Board with the rings at gears 1, 4 and 8, combed and uncombed (brief); the tray, stones, lamps and the limiter state; check AHP11 envelope and the 2.1 px clearance between ring 9 and the side stones (RESEARCH.md §4.2) |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Only what the kit lacks: the black river-stone surface (LIBRARY GAP), and a lacquer or water texture only if the computed ones fail at 1:1. Prompts name the raw material only |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The tray rim in black lacquer and the three stones as river pebbles at 4K with the G-swing light keys (brief) |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Review against R1 (the benchmark sheet) and the sibling sheet of finished Abstract dashes |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The drop and tine maps with their inverses, ring edges of 192 points in fixed arrays, no allocation per frame |
| 7. Verify | `rust-testing`, `gpu-lock` | Maths tests of RESEARCH.md §4.5; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); parked GPU cost; extreme rev ranges |
| 8. Product page | `preview-export` | `mockups/SuminagashiMarble/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures (light on black, live comb, comb cap, stroke order), cloud spend |
| 10. Closing review | all four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3C for the design director |

## Reuse from the kit and common/

- `fh6_kit::shape` and `Painter` polylines (route (a) of the maths rules: closed-form on the CPU, `Shape::Polyline` in chunks of at most 8 segments) for the ring edges; the brief's perf line counts about 240 line chunks.
- `fh6_kit::anim` springs: `snap` for ring areas (RESEARCH.md §3), the default spring for the optional bamboo twist (§7 G2).
- `common::shift` (ShiftLights, RevLimiterStrobe) for the ten lamps, filling outside-in with the house strobe.
- `common::hero_gear` for the gear on its stone; `common::speed` (TabularSpeed) for the speed stone; `common::label` for MicroLabel and LogoZone.
- `common::type_sets` for the Abstract type set; Exo 2 and Barlow Semi Condensed are in `assets/fonts/` (RESEARCH.md §8).
- `housing.rs` for the OSD housing toggle; `review.rs` for the review states and the 60-frame sequence.
- `fh6_kit::palette` for the colour-law ramp baked from `primary`, `secondary`, `accent`.
- Kit lacks (RESEARCH.md §8, LIBRARY GAP lines): a black river-stone surface swatch; a 28 px lamp lens in this dash's idiom if the board rejects the Hakosuka jewels; a kirikane gold-leaf flake sprite set (optional).

## Assets

- Pre-build kit ([manifest.json](../../../../../assets/clusters/suminagashi_marble/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): `urushi_lacquer` (computed, the tray rim's lacquer), `still_water_sheen` (computed, greyscale height for the water's faint sheen normal), `washi_paper_fibre` (computed, fibre texture under the labels). Deferred: the gear stone (Ø200) and the side stones (260 × 130), modelled with the layout.
- Shared: `jewel_lamp_28_off` and `jewel_lamp_28_on` from the `HakosukaS20` kit, if the board wants glass lamps.
- Recipe: [suminagashi_marble.rs](../../../../../tools/asset-forge/src/recipes/suminagashi_marble.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters suminagashi_marble build --set suminagashi_marble`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild suminagashi_marble`
- ComfyUI (brief): the grain of the lacquer, the faint sheen of still water as a normal map, a washi fibre texture; the computed kit covers all three, so ComfyUI adds the stone surface and any texture the 1:1 vetting rejects. Blender (brief): the tray rim and three river-pebble stones at 4K with the G-swing light variants.
- Masters go to `D:\FH6\dashes\suminagashi_marble\masters\`; the Drive folder `FH6 WheelDash v2 - 4K Masters\suminagashi_marble\` is the fallback.

## Penpot

- Page `07 · SuminagashiMarble` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md) for the file ID, the eight local writers and the page rules.
- Page and board IDs: not recorded (no board yet). Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\suminagashi_marble\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build SuminagashiMarble dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster SuminagashiMarble` (cockpit: 4 states, crops, 60-frame sequence, `index.html`) | build lane for the build, then `gpu.lock` |
| `cargo test -p fh6-clusters suminagashi_marble` (unit tests and the golden render) | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images suminagashi_marble` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)) | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/SuminagashiMarble/02_mid_cruise_cockpit.png --anchor cockpit --zone gear:-100,-80,200,200 --zone speed:290,-45,260,130` (zones from the brief's stones; replace with the board's `Geom`) | build lane |
| `cargo run --release -p visual-review -- flash mockups/SuminagashiMarble/sequence --frames 30-41` | build lane |
| `cargo run --release -p visual-review -- static mockups/SuminagashiMarble/01_idle.png mockups/SuminagashiMarble/02_mid_cruise.png mockups/SuminagashiMarble/03_redline_strobe.png mockups/SuminagashiMarble/04_drift_braking.png mockups/SuminagashiMarble/sequence` | build lane |
| `cargo run --release -p visual-review -- motion mockups/SuminagashiMarble/sequence` (idle must be still) | build lane |
| `cargo run --release -p visual-review -- cvd mockups/SuminagashiMarble/03_redline_strobe.png` (ring identity by position, not hue) | build lane |
| `cargo run --release -p visual-review -- stretch mockups/SuminagashiMarble/02_mid_cruise.png --view cockpit` | build lane |
| Live bench: `cargo run --release -p mock-udp -- --scenario bmw_m4_cs --port 8000 --duration 120 --rate-hz 60` with `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster SuminagashiMarble --stats --bench-seconds 60 --bench-out mockups/SuminagashiMarble/live_bench.md`, and once more with `--scenario parked` | build lane for the build, then `gpu.lock`; tell TJX first |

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
