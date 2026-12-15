# AmgMbuxClassic: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §2 | Read [RESEARCH.md](RESEARCH.md) (its "Deliberate changes" first), the `Shared AMG MBUX notes` in [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md), [amg_mbux_track_pace/RESEARCH.md](../amg_mbux_track_pace/RESEARCH.md), the Supersport note on `claude/project-thread-yw1el9`, and [modern-digital.md](../../../../../docs/design/families/modern-digital.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Grab frames F1 to F12 (RESEARCH §2.1) from videos V1 to V8, in order of value: F1 (Classic at rest, square to the lens) unblocks the ring, face and needle assets; F3 and F4 settle the upshift bar and where the gear and yellow `M` sit; F5 the Engine Data caps; F6 the start-up; F9 the km/h scale end. Save frames to the Drive references and `D:\FH6\dashes\amg_mbux_classic\research\`; never commit them. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | No kit yet (it waits for the frame grabs). Inventory the kit, `common/`, Supersport's `horizon_haze` and the shared fonts; send the five `LIBRARY GAP` lines through the coordinator once F1 and F5 fix their sizes. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · AmgMbuxClassic`: two tubes (about Ø459 at ±446 by R1's proportions, or the brief's Ø430 at ±400), speed at the top centre, the gear and `M` (placement from F4), the 12-cell bar, the centre content (Engine Data by default), the bottom-gap gauges and status row with the replacements of RESEARCH §5; 4 cockpit states; housing off; red default palette. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | The brief's ComfyUI asset: the AMG dial-face material that the frame grabs show (prompt the raw surface only, never "dial" or "gauge"). |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | The brief's Blender assets: the two dial tubes (ring, face, lens) at three light azimuths and the needle blade, kept a screen's thin bright ring, not machined hardware. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`, AMG MBUX rule), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: R1 and F1 beside the render, both orders; the sibling sheet against every finished AMG dash and the finished Supercar dashes. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | `housing::default_for` off; the OSD option `AmgMbuxClassicCentre`; `config.extra` keys `amg_classic_ring` and `amg_classic_afterglow` (RESEARCH §5). |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`, `OOP10`) | Commands below; a car change rebuilds the scales and clears the run-out table; extreme cars (max rpm under 1,500, 12,000+, a 4,500 diesel, an EV). |
| 8. Product page | built by `preview-export` | Shows the dash under its red default palette; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The deliberate changes, every drop and its replacement, and the catalog correction of RESEARCH §9 item 8. |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3B, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `housing.rs`: `housing::default_for` returns `Some(false)` for the MBUX dashes; floating parts use `bezel::over_clear` (RESEARCH, deliberate change 6).
- `common::shift` (`ShiftLights`, `RevLimiterStrobe`): the 12-cell upshift bar, outside-in, the only strobe.
- `common::hero_gear` (`HeroGear`): the gear numeral, `R` in `warning`, and the gear-change timing.
- `common::speed` (`TabularSpeed`, 0.6 hysteresis): the top-centre digital speed.
- `common::gball` (rings at 0.5, 1.0 and 1.5 g): the G-force centre content.
- `common::label` (`MicroLabel`, `LogoZone`): units, labels, and the logo zone where the real AMG wordmark sits.
- `fh6_kit::perspective`: the Engine Data ladders run on a perspective road to a horizon.
- `fh6_kit::anim` (the `needle` spring T 0.07 s, ζ 0.75 with feed-forward), `text` (MSDF Barlow Semi Condensed with the 0.10 slant from the shared notes), `palette` (the `amgMbux` family default), `logo::CarLogo`.
- Shared files: `assets/glass/blue_noise_128.png`; Supersport's `horizon_haze` for the Engine Data sky, tinted blue; Supersport's `flame_front_loop` only if F5 shows the caps flicker.
- Not to use: T50Floodlit's `dial_ring_480`, LFA's `titanium_ring_480` (machined hardware).
- What the kit lacks ([RESEARCH.md](RESEARCH.md) §8), all computed after the frames: a tube ring (Ø460), a tube face plate with radial hairlines, a light-needle profile (512 × 32), a needle-tip flare and ±15° ring halo LUT, an Engine Data cap glow.

## Assets

- **Pre-build kit:** none; it waits for the frame grabs.
- **Recipe:** [amg_mbux_classic.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_classic.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters amg_mbux_classic build --set amg_mbux_classic`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild amg_mbux_classic` once a kit exists for it
- **Work the brief and research call for:** ComfyUI, the AMG dial-face material; Blender, the dial tubes and the needle blade at three azimuths; computed, the five `LIBRARY GAP` items. Every asset at 4K, a row in `assets/clusters/amg_mbux_classic/ASSETS.md`; no asset carries an AMG, Mercedes or star mark. Reference photos are for study only: never committed, shipped or traced.
- **Masters:** `D:\FH6\dashes\amg_mbux_classic\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\amg_mbux_classic\` is the fallback.

## Penpot

- Page `07 · AmgMbuxClassic` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (none in `README.md`; no `HANDOVER.md`).
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\amg_mbux_classic\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build AmgMbuxClassic dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AmgMbuxClassic` (cockpit) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` (the gear brightest, faces under 20%), `unwrap` on both tubes (count ticks, read the 260° sweep), `static` (rings, ticks, hairlines), `flash mockups/AmgMbuxClassic/sequence --frames 30-41` (only the bar), `probe` on the small labels, `cvd` (the red arc also a thicker band), `sheet` against R1 and the AMG siblings, `blind`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters amg_mbux_classic` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxClassic --stats --bench-seconds 60 --bench-out mockups/AmgMbuxClassic/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked`, and once on a scaffold dash | GPU: `gpu-lock run`; tell TJX first |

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
