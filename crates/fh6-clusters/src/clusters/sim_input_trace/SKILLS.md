# SimInputTrace: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the irdashies Input widget (reference 1 on D:) and the `BoschDdu` goldens before opening any render. |
| 1. R&D | web search, built-in browser | Check RESEARCH.md at its sources (the irdashies, SimTrace and Marble Trace code, the FH6 Data Out page); capture references 7 to 10 (MoTeC i2 worksheets, the LMU HUD, VirtualCoach, HP Academy); read RaceLab owner captures to decide whether the review should measure it instead (item 11). Read `bosch_ddu/RESEARCH.md` for the Race Dash grid. Inspect the five goldens. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the kit (carrier swatch, LED sprites, matte grain), `common::ribbon::PathRibbon`, `common::race`, `shift`, `tach.rs` (`bar`), `hero_gear`, `speed`, `label`, `assets/glass/blue_noise_128.png`, the hero library's anodised materials and LED caps. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · SimInputTrace`: both views on a strict grid; the 1000 × 170 trace window at (0, +110) with the 16-LED row and gear above; the hood's 1500 × 110 window with its own LED row and gear and speed in the 260 px beside it; shift marks, `COAST` and the hatch as motion notes; CVD read of the three traces. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The etched anti-glare cover glass macro (RESEARCH.md section 8, LIBRARY GAP), raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The anodised frame-edge profile strip for the trace window at three light azimuths (LIBRARY GAP); the `shift_led_32_on` swing keys if the `On` sprites need them; the LED carrier bar sized by the board. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Benchmark against render, both orders; `visual-review sheet` beside every finished Motorsport dash. Measure the trace drawing cost first (brief). |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Fixed ring buffers (six channels × 1024 bins), bin index from `FrameInput.t`, never the wrapping `TimestampMS`. |
| 7. Verify | `rust-testing`, `visual-review` | The time-base tests of RESEARCH.md section 4; goldens on lavapipe in WSL for both views ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/SimInputTrace/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The time-base correction, every replacement, the fields that wait for check C. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3B seat of `hmi-design-director`; the Rust seat checks the trace cost and the warm-frame allocation. |

## Reuse from the kit and common/

- `common::ribbon::PathRibbon`: each trace as a height field, never a naive long polyline (three 512-point polylines would cost about 4.3 ms, RESEARCH.md section 4).
- `common::shift`: the 16-LED row in the green, red, blue order of sim hardware (`go`, `warning`, `shift`), the strobe on the strip's own clock, 120 rpm off-hysteresis.
- `common::tach` (`bar` variant) and its steady limiter cue: the segmented rev bar numbered from `EngineMaxRpm`.
- `common::race`: the Race Dash grid and data-tile conventions.
- `common::hero_gear`, `common::speed`: the gear and tabular speed (0.6 hysteresis).
- `common::label`: `THR`, `BRK`, `STR` and the logo zone.
- `assets/glass/blue_noise_128.png`: dither for the brake area's fill and the hatch.
- LIBRARY GAP lines from RESEARCH.md section 8: the anodised frame-edge profile strip (Blender), the etched anti-glare cover glass macro (ComfyUI), `shift_led_32_on` at the two G-swing keys (Blender, only if needed).

## Assets

- Pre-build kit ([manifest](../../../../../assets/clusters/sim_input_trace/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): swatch `dark_anodised_carrier` (Blender tile, the LED carrier and the trace window's frame edge); sprites `shift_led_32_off` and `shift_led_32_on` (Blender, 40 px at 1:1, 16 LEDs on 780 × 32 tinted by the kit); computed `antiglare_matte_grain` (labelled micro-grain over the screen face, 4% modulation at most).
- Recipe: [`recipes/sim_input_trace.rs`](../../../../../tools/asset-forge/src/recipes/sim_input_trace.rs), registered and empty.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters sim_input_trace build --set sim_input_trace`, and for the kit `cargo run --release -p asset-forge -- --lane cloud prebuild sim_input_trace`. Queue each through `gpu-lock run --lane cloud`; run `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)).
- ComfyUI: the etched anti-glare cover glass macro, 4096² seamless, SDXL plus refiner. Blender: the frame-edge profile strip, about 4096 × 64, and the LED carrier.
- Masters go to `D:\FH6\dashes\sim_input_trace\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · SimInputTrace` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\sim_input_trace\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md). Every view: cockpit and hood.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster SimInputTrace` (cockpit and hood) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles` on `02_mid_cruise_cockpit.png` and `hood_02_mid_cruise.png` | none |
| `$VR glance` on each state, `--anchor cockpit` and `--anchor hood` (zones from the `Geom` tables) | none |
| `$VR flash mockups/SimInputTrace/sequence --frames 30-41` (only the LED row may flash) | none |
| `$VR motion mockups/SimInputTrace/sequence` (constant scroll, a still idle) | none |
| `$VR cvd mockups/SimInputTrace/04_drift_braking.png` (traces by weight and style) | none |
| `$VR static` over the four states and `sequence`, then over the four hood states | none |
| `cargo test -p fh6-clusters sim_input_trace` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters sim_input_trace` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster SimInputTrace --stats --bench-seconds 60 --bench-out mockups/SimInputTrace/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
