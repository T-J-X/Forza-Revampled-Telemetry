# Gt7ModularTripod: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §4 | Read [RESEARCH.md](RESEARCH.md), [race-dash.md](../../../../../docs/design/families/race-dash.md), [gt7_hood_pro/HANDOVER.md](../gt7_hood_pro/HANDOVER.md) and [gt7_cockpit_pro/RESEARCH.md](../gt7_cockpit_pro/RESEARCH.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Confirm with a GT7 video: the fill band with no needle, the strip dark until the alert and the tach fill turning red, the blink rate, the start-up, R and N, the grey arrows at the pod corners (point 13). Capture the URLs of the other five MFD pictures. Keep every picture out of git; save to the Drive references and `D:\FH6\dashes\gt7_modular_tripod\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | No kit; inventory `gt7_hood_pro`'s assets and recipe materials, `common/` and the hero library; send the four `LIBRARY GAP` lines through the coordinator. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · Gt7ModularTripod`: the meter at 0.773 scale in the cockpit (1756 × 724 measured), the re-arranged hood layout (dials about Ø365 level with the pod, MFD under it), the MFD pages of RESEARCH §5 (TRAIL, G-G, SLIP, POWER, BRAKE, FUEL, SURFACE, LAP), the grip telltales; 4 states per view and the dark-to-red strip and slot hand-off in the motion notes. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | A seamless 4096 px smoked anti-glare micro-matrix for the pod and MFD panels, so they read as tinted display glass, not flat grey; raw-material prompt only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | The dial ring sprite (Ø486 at 4K, a satin dark 5 px track with a machined lip, three azimuths −110°, −135°, −160°), the glass swatch sampled from the ComfyUI matrix, and the smoked LED lens cap (24 × 32 px, shared with `Gt7CockpitPro`). |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`, daylight hood contrast), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: the manual's pictures 1 to 6 beside the render, both orders; the sibling sheet against `Gt7HoodPro`, `Gt7CockpitPro` and the finished Motorsport dashes. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | `Geom` tables for both views; `config.extra` keys `Gt7ModularTripodPage` and `Gt7ModularTripodPanel` (RESEARCH §9 item 9). |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`, `OOP10`), `driver-glance-and-motion-audit` (`DGM12`, `DGM14`) | Commands below; extreme cars (max rpm under 1,000, 12,000+, a 4,500 diesel, an EV). |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The catalog corrections (RESEARCH §9 item 10) and the strip finding for `Gt7HoodPro` (item 4) for the lead. |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3B, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `common::shift` (`ShiftLights`, `RevLimiterStrobe`): the tick strip, dark until the alert, strobing on its own clock.
- `common::race` (`AlarmColumn` lamps and data tiles): the circled telltale rows and the MFD page values.
- `common::gball` (rings at 0.5, 1.0 and 1.5 g): the G-G page drawn in the radar's rings.
- `common::tyre_slip` (`TyreSlipQuad`): the tyre diagram block.
- `common::hero_gear`, `common::speed` (`TabularSpeed`, hysteresis), `common::label` (`MicroLabel`, `LogoZone`).
- `fh6_kit::anim` (the `default` spring for the page slide, a critically damped fill), `text` (MSDF; the `Gt7HoodPro` faces Michroma, Orbitron and Titillium Web as defaults), `palette`, `logo::CarLogo`.
- From `gt7_hood_pro` on `main`: the red enamel suggested-gear tile `suggest_0..2.png` (110 × 102, scale 0.79 or re-render to 87 × 72), the recipe's black glass, black chrome and smoked LED lens materials, the forged-carbon master (seed 73101) only if the tyre block gets a car chip. Its 1760 × 240 plate is layout-bound and not reusable.
- What the kit lacks ([RESEARCH.md](RESEARCH.md) §8): the smoked anti-glare micro-matrix, the Ø486 dial ring sprite, a circled telltale icon set in GT7's thin-ring style (SVG for the kit's icon atlas), the smoked LED lens cap.

## Assets

- **Pre-build kit:** none.
- **Recipe:** [gt7_modular_tripod.rs](../../../../../tools/asset-forge/src/recipes/gt7_modular_tripod.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters gt7_modular_tripod build --set gt7_modular_tripod`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild gt7_modular_tripod` only if a kit is added for it
- **Work the research calls for:** ComfyUI, the anti-glare micro-matrix; Blender, the dial ring sprite, the glass swatch and the LED lens cap; the telltale icon set drawn in Penpot. Materials serve realism only (Race Dash rule). Every asset at 4K, a row in `assets/clusters/gt7_modular_tripod/ASSETS.md`.
- **Masters:** `D:\FH6\dashes\gt7_modular_tripod\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\gt7_modular_tripod\` is the fallback.

## Penpot

- Page `07 · Gt7ModularTripod` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (none in `README.md`; no `HANDOVER.md`).
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\gt7_modular_tripod\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build Gt7ModularTripod dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster Gt7ModularTripod` (cockpit and hood) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` on `*_cockpit.png` and `hood_*.png`, `unwrap` on both dials (the 276° sweep and fill), `static` for both views, `flash mockups/Gt7ModularTripod/sequence --frames 30-41` (only the strip), `sheet` of the strobe onset (dark until the alert), `cvd` (telltales carry letters), `probe` on the small labels, `blind`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters gt7_modular_tripod` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster Gt7ModularTripod --stats --bench-seconds 60 --bench-out mockups/Gt7ModularTripod/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked`, and once on a scaffold dash; switch cockpit and hood repeatedly for `DGM12` | GPU: `gpu-lock run`; tell TJX first |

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
