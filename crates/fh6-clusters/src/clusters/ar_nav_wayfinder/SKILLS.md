# ArNavWayfinder: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read [RESEARCH.md](RESEARCH.md), [adas-hud.md](../../../../../docs/design/families/adas-hud.md) and the siblings' notes [tesla_adas/RESEARCH.md](../tesla_adas/RESEARCH.md), [windshield_hud/RESEARCH.md](../windshield_hud/RESEARCH.md) and [amg_mbux_track_pace/RESEARCH.md](../amg_mbux_track_pace/RESEARCH.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Grab frames from the Mercedes and VW footage (photos 1 to 5 have no direct URL); fetch the four Commons images; confirm in game how FH6's racing line shows; look for the Mercedes owner's-manual AR pages and circuit brake-marker board sizes (leads not opened). Save to the Drive references and `D:\FH6\dashes\ar_nav_wayfinder\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | No kit and no `LIBRARY GAP` in the research; inventory the kit and `common/` anyway, and record that the bespoke ComfyUI and Blender assets are still owed (section "Assets"). |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · ArNavWayfinder`: the vanishing point on X 1920 at y −140 under the gear, ten chevrons at y −292, the two rails as the tach stopping at y −40, speed on the horizon at left, lap delta and gate distance at right, the ribbon with gate arches and apex diamonds, the ghost gear beside the hero; 4 states per view for cockpit and hood, with the ghost merge and arch flattening in the motion notes. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | The research proposes no texture; the asset rule still asks for one bespoke ComfyUI asset, visibly used. RESEARCH §5 item 8 (b), a ground plane inside the rails at 6% luminance or less, is one place a surface could live; the board decides. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | The asset rule asks for one bespoke Blender asset, visibly used; the board names it. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: MBUX AR navigation frames and the VW ID. AR-HUD footage beside the render; the sibling sheet against the finished Apple Vision dashes and `TeslaAdas`. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | The fixed-capacity road memory and spatial hash, preallocated; `Geom` tables for both views. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM12`, `DGM14`) | Commands below; a recorded telemetry fixture with two passes over one road and one rewind, so the goldens show charted gates. |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The departures of RESEARCH §9 and the four catalog corrections of RESEARCH §4. |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3D, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `fh6_kit::perspective`: the pinhole camera and road-curvature model ported from the v1 Tesla ADAS cluster, allocation-free; the base for the vanishing point, ribbon, gates and rails.
- `common::adas_road` (`AdasRoad`): the family's 2.5D road scene; reuse its curvature and guards, not its ego car or traffic.
- `common::shift` (`RevLimiterStrobe`): the clock of the two limiter beads at the rails' gear ends (board R3.1; the chevron strip is gone).
- `common::ribbon` (`PathRibbon`): the rails and the driving-line ribbon (long paths in chunks, as the pilot's lessons say).
- `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel`, `LogoZone`).
- `fh6_kit::anim` (the `ribbon`, `fast` and `materialize` motions), `text` (MSDF Saira Condensed 800, Saira Light, Titillium Web 600), `palette` and `tokens` (`inkMuted`, `accent`, `caution`, `warning`), `logo::CarLogo`.
- Shared file: `assets/glass/blue_noise_128.png` to dither the gate glows and an optional ground.
- Not used: the `tesla_adas` car sprites and any glass.
- `fh6_core::trail` stores only x and z for 120 nodes and returns a `Vec`, so it cannot hold the road memory. RESEARCH §8 lists the code needs for the handover: a fixed-capacity memory and hash (in `fh6-core`, which is shared code the coordinator schedules, or in this module), a recorded fixture, and a `dash_gates` probe for the race fields and the driving-line bytes.

## Assets

- **Pre-build kit:** none.
- **Recipe:** [ar_nav_wayfinder.rs](../../../../../tools/asset-forge/src/recipes/ar_nav_wayfinder.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters ar_nav_wayfinder build --set ar_nav_wayfinder`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild ar_nav_wayfinder` only if a kit is added for it
- **Work the research calls for:** none; the brief and RESEARCH §8 say every part is a stroke, an SDF or a triangle strip. That conflicts with the asset rule (one bespoke ComfyUI and one bespoke Blender asset, visibly used): the board picks them and the handover records the choice. Every asset at 4K, a row in `assets/clusters/ar_nav_wayfinder/ASSETS.md`.
- **Masters:** `D:\FH6\dashes\ar_nav_wayfinder\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\ar_nav_wayfinder\` is the fallback.

## Penpot

- Page `07 · ArNavWayfinder` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (none in `README.md`; no `HANDOVER.md`).
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\ar_nav_wayfinder\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build ArNavWayfinder dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster ArNavWayfinder` (cockpit and hood) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` on `*_cockpit.png` and `hood_*.png`, `static` for both views, `flash mockups/ArNavWayfinder/sequence --frames 30-41` (only the two limiter beads), `motion`, `cvd` (gate states also read as dashed or solid and by weight), `stretch`, `blind`, `sheet`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters ar_nav_wayfinder` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster ArNavWayfinder --stats --bench-seconds 60 --bench-out mockups/ArNavWayfinder/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked`, and once on a scaffold dash; switch cockpit and hood repeatedly for `DGM12` | GPU: `gpu-lock run`; tell TJX first |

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
