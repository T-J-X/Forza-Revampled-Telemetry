# PaganiHorologerie: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations before opening any render. Read [RESEARCH.md](RESEARCH.md), [classic-analog.md](../../../../../docs/design/families/classic-analog.md), and the siblings' notes [bugatti_tourbillon/RESEARCH.md](../bugatti_tourbillon/RESEARCH.md) and [porsche_analog/HANDOVER.md](../porsche_analog/HANDOVER.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Confirm on full-size photos and video: dial sides on the coupe (photo 2), what turns in the portholes (Pagani's C10 film, owner videos), the speedometer end (217 mph is 349.2 km/h), the red-sector start, the rev scale geometry (R8), needle tails, the face finish, any start-up sweep. Fetch photos 1 to 10 into the Drive references and `D:\FH6\dashes\pagani_horologerie\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | Inventory the 4-item kit below, the hero library's materials and parts, and `common/` (section "Reuse"). Write it into `RESEARCH.md`; send the three `LIBRARY GAP` lines to the pre-build thread through the coordinator. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · PaganiHorologerie`: the crescent as light-raked edges and fluting (never a plate), tach left and speedometer right, the centre date window in the Utopia screen's portrait proportions, portholes near 6 o'clock, the brow shift rail, the logo zone; 4 cockpit states and the grande-date motion notes. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | At least one bespoke ComfyUI surface the board shows, prompted as raw material only (never "gauge" or "dial"). Check the kit's swatches first. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | The fluted aluminium crescent and bezels, the porthole movement with a separate rotating wheel layer, the recessed silver dial centres, the needles and domed hubs, each at three light azimuths. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: the Utopia Roadster driver's view (photo 1) and the coupe dashboard (photo 2) side by side with the render, both orders. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | The zone table is `geom.rs` (board v3 px); the models are `scale.rs`, `stages.rs`, `drum.rs`, `porthole.rs`, `readout.rs` and `needles.rs`, each with its unit tests; `config.extra` keys for bezel finish, dial-centre finish and the porthole. Every cargo build runs under `gpu-lock run --lane build` (or `take`) with `CARGO_BUILD_JOBS=4`; `--priority merge` only for closing jobs. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` | Commands below; extreme cars (12,000+ rpm compresses the scale into the arc, a 4,500 rpm diesel, an EV with no idle). |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures from the brief (RESEARCH §9) each with its reason. |
| 10. Closing review | all of step 5 again in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3B, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `common::needle_dial`: the Classic `needleDial` tach, a horology-grade rev counter for a transparent OLED; the base for both dials.
- `common::bezel`: a thin light-driven ring round a black cavity, never a filled plate; the crescent's and bezels' outlines.
- `common::shift` (S1 to S6) and the kit's `Signals` (`shift_rpm`, `limiter_rpm`, `on_limiter`), `Strobe::LIMITER` and `StrobeClock`: the four rev stages of the chapter ring, the drum lip and the hub lamp (`stages.rs`; board v3 has no brow strip and no lamp row).
- `common::hero_gear`: gear state colours and gear-change timing, which the grande-date jump uses.
- `common::speed` (`TabularSpeed`, hysteresis) and `common::label` (`MicroLabel`, `LogoZone`): the speed digits, labels, and the logo zone where the real car has its PAGANI plaque.
- `housing.rs` (`housing::shown`) and `review.rs` (the four states and the 60-frame sequence).
- Kit: `anim` springs, `text` (MSDF, tabular figures), `logo::CarLogo`, `palette` and `tokens`, `optics` for any crystal.
- Hero library: the material cookbook (machined, brushed, sunray, guilloché, polished and knurled bezels, sapphire, lume) and `Part::bezel`, `face`, `ring`, `crystal`, `dome`.
- Other kits: `spun_aluminium_chapter` (T50Floodlit) for the spun silver centres, `brushed_steel_linear` (BugattiTourbillon) for linear brushing, `chrome_matcap` (KineticLiquidMetal) as a brighter hub option.
- What the kit lacks ([RESEARCH.md](RESEARCH.md) §8): a fluted machined aluminium swatch (6 to 8 px pitch, anisotropic); a porthole movement vignette (jewelled toothed wheel, bridge, screws through a Ø120 px aperture, with a rotating wheel layer); a computed conical dial-centre normal map.

## Assets

- **Pre-build kit** ([manifest.json](../../../../../assets/clusters/pagani_horologerie/prebuild/manifest.json)):
  - `clous_de_paris_p12` (Blender tile, 4096², with normal and rmh): the brief's dial guilloché; the photos show none on Utopia dials, so an optional face finish only.
  - `rose_guilloche_p24` (Blender disc, 4096²): secondary guilloché, same caveat.
  - `black_anodised_alu` (Blender tile, 4096²): the brief's case; the real binnacle is bright metal, so a dark variant only.
  - `polished_steel_matcap` (Blender sprite, 1012 px at 1:1, rest key −135° and swing keys −160° and −110°): the needles, hubs and screws. Fits the real car.
- **Recipe:** [pagani_horologerie.rs](../../../../../tools/asset-forge/src/recipes/pagani_horologerie.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie` (local card under `gpu-lock`; the cloud lane is closed, root rule 15)
  - `cargo run --release -p asset-forge -- prebuild pagani_horologerie` (re-makes the kit)
  - Plate v4 and its recipe are orch-hypercar's (PR #88, 2026-12-15): the build thread does not edit the recipe.
- **Work the research calls for:** Blender for the fluted crescent and bezels, the porthole movement and the needles and hubs; a computed cone normal for the silver centres; one bespoke ComfyUI surface chosen on the board. Every asset at 4K, a row in `assets/clusters/pagani_horologerie/ASSETS.md` (recipe, seed, licence, master file name).
- **Masters:** `D:\FH6\dashes\pagani_horologerie\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\pagani_horologerie\` is the fallback.

## Penpot

- Page `07 · PaganiHorologerie` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Board v3 and v3.1 were drawn by orch-hypercar and exported to `D:\FH6\dashes\pagani_horologerie\boards\v3\` and `v3.1\` (`gen4.mjs`, `gen41.mjs`, `*.layers.json`); their page and board IDs are not yet in `README.md`.
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\pagani_horologerie\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build PaganiHorologerie dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster PaganiHorologerie` (cockpit) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- tiles`, `glance`, `static`, `unwrap`, `flash mockups/PaganiHorologerie/sequence --frames 30-41`, `motion`, `cvd`, `stretch`, `blind`, `sheet`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)); `unwrap` reads both dial scales, `static` checks the crescent | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters pagani_horologerie` (goldens written and checked on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster PaganiHorologerie --stats --bench-seconds 60 --bench-out mockups/PaganiHorologerie/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then once with `--scenario parked`, and once on a scaffold dash | GPU: `gpu-lock run`; tell TJX first |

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
