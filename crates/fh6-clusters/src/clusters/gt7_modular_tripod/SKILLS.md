# Gt7ModularTripod: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §4 | Read [RESEARCH.md](RESEARCH.md), [race-dash.md](../../../../../docs/design/families/race-dash.md), [gt7_hood_pro/HANDOVER.md](../gt7_hood_pro/HANDOVER.md) and [gt7_cockpit_pro/RESEARCH.md](../gt7_cockpit_pro/RESEARCH.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Done: [RESEARCH.md](RESEARCH.md), with the manual's pictures as the reference set. Keep every picture out of git. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | Done: RESEARCH §10.3. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · Gt7ModularTripod`, board r5.1: both views, seven states and the fit frames. A visible change goes to the board first. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | The pit garage every glass mirrors (`room.rs`, seed 400402). The anti-glare matrix is computed (`gt7_modular_tripod.rs`, seed 400401), because the pre-built tile failed at 1:1. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets`, `film-grade-hardware` | One plate per view with everything that never moves, and the suggested-gear box in two sprites, each at three light azimuths, rendered at 3 px per 4K px. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`, daylight hood contrast), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: the manual's pictures 1 to 6 beside the render, both orders; the sibling sheet against `Gt7HoodPro`, `Gt7CockpitPro` and the finished Motorsport dashes. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns`, `instrument-motion` | State in files with no `Painter` (`rev.rs`, `lamps.rs`, `gauges.rs`, `pages.rs`), drawing beside it; one config key, `Gt7ModularTripodPage`. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`, `OOP10`), `driver-glance-and-motion-audit` (`DGM12`, `DGM14`) | Commands below; extreme cars (max rpm under 1,000, 12,000+, a 4,500 diesel, an EV). |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The catalog corrections (RESEARCH §9 item 10) and the strip finding for `Gt7HoodPro` (item 4) for the lead. |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3B, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Motion plan

What moves, on what, and how. Every value is raw on its frame unless a model is named, and every mover snaps on the first frame, when `race_on` changes and after a gap of 0.09 s.

| Part | Driven by | Model and constants (source) | Drawn |
|---|---|---|---|
| Speed ring | `speed` | raw, as GT7's fill | vector band in the plate's track |
| Speedometer's scale | speed per rpm of the gear, held within 1.2% for 0.5 s | grows only; glides on the token spring `default`, ring and fill together | print |
| Rev ring | `rpm`, `limiter_held` | raw; on the limiter it rests on the peak for 0.1 s, then follows at 12,000 rpm/s (the needle rule of `instrument-motion`, faster because a fill has no mass) | vector band |
| Tick strip | `shift_rpm`, `limiter_rpm`, `on_limiter`, `limiter_held` | each stage on its crossing frame, released 120 rpm under it (token `revStages.hysteresisRpm`); the tip 10 Hz, 3 frames on and 3 off, or the 2 Hz breath, or steady (`Strobe::limiter_light`) | lit lenses over the rendered caps |
| Red band, limiter mark | the same signals | on their frame | vectors |
| Gear | `gear` | swaps on its frame | figure |
| Suggested-gear box | `shift_rpm`, `gear`, `no_shift_cue` | red on its frame; taken, it drains toward the gear in 1/12 s, 5 frames (RESEARCH §7) | two rendered sprites |
| Telltales, kerb rings | slip ratio, `handbrake`, `rumble_strip`, body slip, `fuel` | full light on the first frame, at least 0.4 s on (under 3 changes a second), then a 25 ms afterglow (a filament's) | vectors on the rendered lenses |
| Braking tint of the pod | the game's AI brake difference | 80 ms time constant, so it never flashes | gradient |
| Pedal bars | `throttle`, `brake` | raw; the red share eases over 50 ms | vectors |
| Page change | config key, a front lock under braking | one window's width on the token spring `default`; title and dots on the frame; the event at most once in 5 s, never on the limiter | clipped content |
| G dot and its tail | `g_lat`, `g_long` | `common::gball`; the tail is 6 dots, 80 ms apart | vectors |
| Slip arc and peak mark | `tyre_slip_ratio` of the driven axle | the arc raw, the figure and mark the peak of the last 2 s | vectors |
| Power arc | `power` | 0.10 s time constant; the figures raw through 3 units of hysteresis | vectors |
| Lock bias | slip under braking | 0.25 s time constant | vectors |
| Trail | `position` | a mark every 0.25 s, 240 of them; the picture turns with the course over 0.20 s | vectors |
| Boost or power arc | `boost`, `power` | 0.10 s time constant; changes from one to the other in 0.08 s, once per car | vectors |
| Light on the metal | `g_lat` | `VirtualLight`, ±25° round −135° | cross-fade of three renders |

Not moving, on purpose: no start-up sweep (GT7's is not documented), and nothing blinks but the strip's tip.

## Reuse from the kit and common/

RESEARCH §10.3 lists what the dash takes from the kit, `common/` and the hero library, and why each own part exists.

## Assets

- **Recipe:** [gt7_modular_tripod.rs](../../../../../tools/asset-forge/src/recipes/gt7_modular_tripod.rs) with `room.rs` (the garage picture and the crowned glass) and `trim.rs` (swept rings and window frames). `cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set gt7_modular_tripod`, on the local GPU lane. Never `build --force` into the masters.
- **Runtime files:** `assets/clusters/gt7_modular_tripod/`: `plate_cockpit_{0,1,2}`, `plate_hood_{0,1,2}`, `box_{0,1,2}`, `suggest_{0,1,2}`, and for the compact layout `plate_compact_{0,1,2}`, `box_compact_{0,1,2}`, `suggest_compact_{0,1,2}` (light at −135°, −160°, −110°), with their rows in its `ASSETS.md`.
- **Masters:** `D:\FH6\dashes\gt7_modular_tripod\masters\`. Look tests: `renders\plate_v3\`.
- **Caps to check on every key:** glints at most 0.35, 95th percentile at most 0.195.

## Penpot

- Page `07 · Gt7ModularTripod` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). The page is `489cb0aa-4cff-80d3-8009-10e47fa37a57`. The board's source is `D:\FH6\dashes\gt7_modular_tripod\boards\src\gt7mt_board_r51.mjs.txt`.
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\gt7_modular_tripod\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build Gt7ModularTripod dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster Gt7ModularTripod` (cockpit and hood) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` on `*_cockpit.png` and `hood_*.png`, `unwrap` on both dials (the 276° sweep and fill), `static` for both views, `flash mockups/Gt7ModularTripod/sequence --frames 30-41` (only the strip), `sheet` of the strobe onset (dark until the alert), `cvd` (each telltale has its own pictogram), `probe` on the small labels, `blind`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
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
