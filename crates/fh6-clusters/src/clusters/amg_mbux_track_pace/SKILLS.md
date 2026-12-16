# AmgMbuxTrackPace: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §2 | Read the "Shared AMG MBUX notes" in [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md) and its [HANDOVER.md](../amg_mbux_superscreen/HANDOVER.md) before searching. Freeze expectations from the manual's three-part legend (RESEARCH.md 1.1). |
| 1. R&D | web search, built-in browser | Grab frames F1 to F11 from the videos of RESEARCH.md section 2.1, in that order of value: the style at rest, a running lap ahead and behind, the crossings, the G-meter while cornering, the track map, an upshift in manual, a Drag Race run, the red colourway, the switch in, the HUD content and the cabin light. Read the MBUSA supplements (C Sedan p. 36, CLE p. 27). Inspect the five goldens. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `common::gball`, `hero_gear`, `speed`, `shift`, `signed_bar`, `label`, `housing.rs` (AMG default off), `scrim::Wash`, `fh6_kit::Hysteresis`; `antiglare_matte_grain` from the `SimInputTrace` kit. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · AmgMbuxTrackPace`: the three detached parts on OLED black in both views, drawn from the frames; the delta swing ahead and behind; `TRAIL` before a closed lap; hood with the delta bar. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The dark panel material behind the telemetry part, after F1 shows it (or a computed halftone if F1 shows the gen-2 dotted halftone). |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The Ø300 G-meter ring and lens, rest key and two G-swing keys, after F1 and F4 fix its form. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11, with the AMG rule), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Frames against render, both orders; `visual-review sheet` beside every finished Supercar dash and every finished AMG dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Fixed lap buffers (two of 4,096 (x, z, t) samples), Douglas-Peucker to 240 points at lap close in fixed scratch arrays, nothing allocates. |
| 7. Verify | `rust-testing`, `visual-review` | The timing tests of RESEARCH.md section 4; goldens on lavapipe in WSL for both views ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/AmgMbuxTrackPace/index.html` under the dash's default red palette; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Each drop and its replacement; the check C status of position and lap fields. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3B seat of `hmi-design-director`; the research seat checks every part against the frames. |

## Reuse from the kit and common/

- `common::gball` (GBall: rings, `gBall` spring T 0.168 s, ζ 0.9): the G-meter's dot; the maxima as held ticks.
- `common::hero_gear`: the gear with the `HeroGear` 1.12 → 1.0 entry and the yellow `M` tag.
- `common::speed`: tabular speed with 0.6 hysteresis.
- `common::shift`: the 12-cell upshift bar, outside-in, strobing on the strip's own clock.
- `common::signed_bar`: the hood view's delta bar.
- `common::label` (LogoZone): the driven car's logo or the custom name; no AMG mark.
- `housing.rs`: `housing::default_for` off for the AMG dashes; `bezel::over_clear` for anything translucent.
- `fh6_kit::scrim::Wash`: the binnacle wash; it takes only the palette primary today, so the delta lean needs a kit hook (shared code, through the coordinator).
- `fh6_kit::Hysteresis`: the shown tenth of the delta (0.05 s).
- `assets/clusters/sim_input_trace/prebuild/` `antiglare_matte_grain`: a screen face behind the telemetry part, if the board puts one there.
- LIBRARY GAP lines from RESEARCH.md section 8: the G-meter ring and lens (Blender), the dark panel material (ComfyUI or computed), a 128² blue-noise tile unless the shared `assets/glass/blue_noise_128.png` serves.

## Assets

- Pre-build kit: none (PREBUILD.md: it waits for its frame grabs).
- Recipe: [`recipes/amg_mbux_track_pace.rs`](../../../../../tools/asset-forge/src/recipes/amg_mbux_track_pace.rs), registered and empty.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters amg_mbux_track_pace build --set amg_mbux_track_pace` through `gpu-lock run --lane cloud`; `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)). There is no kit to `prebuild` until the frames exist.
- ComfyUI: the dark panel material, 4096² seamless, raw material words only. Blender: the G-meter ring and lens at three light azimuths.
- Masters go to `D:\FH6\dashes\amg_mbux_track_pace\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · AmgMbuxTrackPace` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\amg_mbux_track_pace\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md). Every view: cockpit and hood.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AmgMbuxTrackPace` (cockpit and hood) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles` on `02_mid_cruise_cockpit.png` and `hood_02_mid_cruise.png` | none |
| `$VR glance` on each state, `--anchor cockpit` and `--anchor hood` (zones from the `Geom` tables) | none |
| `$VR flash mockups/AmgMbuxTrackPace/sequence --frames 30-41` (only the upshift bar may flash) | none |
| `$VR cvd mockups/AmgMbuxTrackPace/04_drift_braking.png` (delta by sign and arrow) | none |
| `$VR static` over the four states and `sequence`, then over the four hood states | none |
| `$VR sheet` with the frame grabs (`real|render`) and beside every finished AMG dash | none |
| `cargo test -p fh6-clusters amg_mbux_track_pace` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_track_pace` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxTrackPace --stats --bench-seconds 60 --bench-out mockups/AmgMbuxTrackPace/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
