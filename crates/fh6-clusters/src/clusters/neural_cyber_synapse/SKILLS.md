# NeuralCyberSynapse: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read [RESEARCH.md](RESEARCH.md), [sci-fi.md](../../../../../docs/design/families/sci-fi.md) (FUI dialect) and the family pattern-setter [retro_cyber/RESEARCH.md](../retro_cyber/RESEARCH.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Open the benchmark's figures (PMC10312650, Fig. 1d to 1f, Fig. 2g) and the Commons images; check whether an active front passes a Rall-matched branch point without delay (the 1974 lead in RESEARCH §4); check the 1952 squid-axon speeds against the paper; confirm the FitzHugh–Nagumo figure file name. Save to the Drive references and `D:\FH6\dashes\neural_cyber_synapse\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | Inventory the one-item kit, `common/`, the hero library and the shared LED sprites; send the five `LIBRARY GAP` lines through the coordinator. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks, `DGM15` pre-flight), `automotive-hardware-parity` (`AHP11`) | Page `07 · NeuralCyberSynapse`: the 260 px soma with the gear (cap 210), the symmetric five-level tree over 1300 px with √d level lengths (391.5 to 155.4 px) and the 12.70 → 2.00 px taper, the straight 30 px strip of 16 boutons, speed right of the soma, the rank-4 patch traces or kymograph; 4 cockpit states with the front, plateau and retreat in the motion notes. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | `neuropil_defocus_4096`: an out-of-focus fluorescent neuropil plate, seamless 4096² greyscale, at 6% luminance or less after tint, depth behind the tree only, never the figure. Raw-material prompts only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | `synaptic_bouton_30` (off and on, three keys), `soma_body_260` (a thin translucent membrane shell with a lit 1 px rim and a dark interior, three keys), `vesicle_16`. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: the benchmark's amplitude and delay maps and the confocal Purkinje image beside the render; the sibling sheet against the finished Sci-Fi dashes. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | The tree computed once at load and drawn as SDF capsules; `config.extra` keys for dark-fibre alpha, neuropil on and brightness, spine detail, and the rank-4 panel (RESEARCH §9 item 8). |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM11`) | Commands below; extreme cars (max rpm under 1,000, a 4,500 rpm diesel, 12,000+ rpm, an EV). |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The departures of RESEARCH §9 (neuron type, taper, level lengths, "EEG" renamed, no saltatory beads, palette roles, spike height). |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3C, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `fh6_kit::shape` and `painter`: SDF capsules for the 31 fibres and 16 boutons, instanced; `common::ribbon` (`PathRibbon`) or polylines in chunks of at most 8 segments for the three 512-point traces (the pilot's long-path lesson).
- `common::shift` (`ShiftLights`, `RevLimiterStrobe`): the 16-bouton strip, outside-in, strobing on its own clock.
- `common::hero_gear`: the soma glyph and its gear-change timing.
- `common::speed` (`TabularSpeed`, hysteresis) and `common::label` (`MicroLabel` in Chakra Petch, `LogoZone`).
- `fh6_kit::particles`: the fixed-capacity pool for the 12-particle vesicle burst.
- `fh6_kit::anim` (the `ribbon` spring for the front, `snap` for the retreat cap, `light` for the azimuth), `text` (MSDF Saira, Saira Condensed, Chakra Petch), `palette` and `tokens`, `logo::CarLogo`.
- Kit file: `soma_membrane_grain` (computed, seed 370001) as an optional modulation inside the soma; a gradient is the fallback.
- Other kits: `shift_led_32_off` and `_on` (SimInputTrace, SimPitWall) as a stand-in for the bouton caps if the board accepts 32 px. The 2k plates in `assets/scifi/` are references only, not runtime 4K assets.
- What the kit lacks ([RESEARCH.md](RESEARCH.md) §8): `synaptic_bouton_30`, `soma_body_260`, `neuropil_defocus_4096`, `dendrite_spine_strip` (computed, 4096 × 128) and `vesicle_16`.

## Assets

- **Pre-build kit** ([manifest.json](../../../../../assets/clusters/neural_cyber_synapse/prebuild/manifest.json)): `soma_membrane_grain`, a computed seamless surface (colour, height, normal), 4096² master only: faint fibres and 34 px granules, grey 0.38 to 0.6, for the inside of the 260 px soma.
- **Recipe:** [neural_cyber_synapse.rs](../../../../../tools/asset-forge/src/recipes/neural_cyber_synapse.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters neural_cyber_synapse build --set neural_cyber_synapse`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild neural_cyber_synapse` (re-makes the kit)
- **Work the research calls for:** ComfyUI `neuropil_defocus_4096`; Blender `synaptic_bouton_30`, `soma_body_260`, `vesicle_16`; computed `dendrite_spine_strip`. Every asset at 4K, a row in `assets/clusters/neural_cyber_synapse/ASSETS.md`.
- **Masters:** `D:\FH6\dashes\neural_cyber_synapse\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\neural_cyber_synapse\` is the fallback.

## Penpot

- Page `07 · NeuralCyberSynapse` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (none in `README.md`; no `HANDOVER.md`).
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\neural_cyber_synapse\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build NeuralCyberSynapse dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster NeuralCyberSynapse` (cockpit) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` (the gear in the soma at 7:1), `static` (dark fibres and soma rim), `flash mockups/NeuralCyberSynapse/sequence --frames 30-41` (only the boutons), `motion` (idle still, traces flat under constant input), `cvd`, `stretch`, `blind`, `sheet`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters neural_cyber_synapse` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster NeuralCyberSynapse --stats --bench-seconds 60 --bench-out mockups/NeuralCyberSynapse/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked`, and once on a scaffold dash | GPU: `gpu-lock run`; tell TJX first |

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
