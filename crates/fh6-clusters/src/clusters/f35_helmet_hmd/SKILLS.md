# F35HelmetHmd: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the real page (RESEARCH.md R4: boxes left and right, heading on top, attitude in the centre) before opening any render. |
| 1. R&D | web search, built-in browser | Grab frames from the TWZ and Air & Space images and videos (references 3 to 5) to confirm boxes over tapes; find an archive copy of the Avionics "Tailored to Trap" article; retry DTIC and the NATO note for MIL-STD-1787 line widths; read the NPS F/A-18 thesis. Inspect the five goldens. Public, unclassified material only. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `fh6_kit` shapes and text (B612 Mono and Saira Condensed load as MSDF at run time), `anim` springs, `common::hero_gear`, `speed`, `shift`, `gball`; the `amg_mbux_supersport` `horizon_haze` band for the DAS replacement B. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · F35HelmetHmd`: both views; cockpit with the lock line at y −300, gear brackets top-centre, speed box left, rpm box right, the 560 × 240 attitude window; hood with boxes at ±560 and a 760 × 150 window; the shift and drift moments. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The night cloud-deck band (RESEARCH.md section 8, LIBRARY GAP), only if replacement B of the DAS video is chosen; raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The visor inner-surface reflection plate (LIBRARY GAP), alpha 12 or less, hood view only, never a painted rim. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real page against render, both orders; `visual-review sheet` beside every finished Sci-Fi dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | One geometry table per view; the stroke halo from one profile so no flat rectangle poses as glow. |
| 7. Verify | `rust-testing`, `visual-review` | The mapping tests of RESEARCH.md section 5; goldens on lavapipe in WSL for both views ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/F35HelmetHmd/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures D1 to D8 and each field that waits for check C (pitch, roll, yaw, position y, lap). |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3D seat of `hmi-design-director`; the research seat checks the boxes-over-tapes call against the frames. |

## Reuse from the kit and common/

- `fh6_kit` shapes, paths and MSDF text: every stroke, bracket, rung and box; B612 Mono (`aviation` role) and Saira Condensed are in `assets/fonts/`, so no atlas is a gap (RESEARCH.md section 8).
- `fh6_kit::anim` springs: roll ×2 and pitch ×4 with the 2 s baseline removed.
- `fh6_kit::Hysteresis`: speed 0.6 units; rpm box 100 rpm (RESEARCH.md section 6).
- `common::hero_gear`, `common::speed`: gear in its brackets and the speed box.
- `common::shift`: the lock line's outside-in fill and the strobe on the strip's own clock.
- `common::label` (LogoZone): the driven car's logo, small, under the rpm box (D7).
- `amg_mbux_supersport/prebuild/computed/horizon_haze.png` (seed 110003): replacement B of the DAS video.
- LIBRARY GAP lines from RESEARCH.md section 8: HMD stroke glow profile (computed 256 × 1 LUT), visor inner-surface reflection plate (Blender), night cloud-deck band (ComfyUI).

## Assets

- Pre-build kit: none (PREBUILD.md lists it as procedural only by its brief).
- Recipe: [`recipes/f35_helmet_hmd.rs`](../../../../../tools/asset-forge/src/recipes/f35_helmet_hmd.rs), registered and empty.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters f35_helmet_hmd build --set f35_helmet_hmd` through `gpu-lock run --lane cloud`; `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)). There is no kit on `main` to `prebuild`.
- `D:\FH6\dashes\f35_helmet_hmd\masters\prebuild-worktree\computed\` holds an `hmd_stroke_glow_master.png`; it is not on `main` and has no ledger row. Check where it came from before using it.
- ComfyUI: the night cloud-deck band, 4096 × 1024 seamless, very low luminance. Blender: the visor reflection plate, 3840 × 1080 at 1:1, glossy dielectric.
- Masters go to `D:\FH6\dashes\f35_helmet_hmd\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · F35HelmetHmd` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\f35_helmet_hmd\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md). Every view: cockpit and hood.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster F35HelmetHmd` (cockpit and hood) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles mockups/F35HelmetHmd/02_mid_cruise_cockpit.png` and `$VR tiles mockups/F35HelmetHmd/hood_02_mid_cruise.png` | none |
| `$VR glance` on each state, `--anchor cockpit` and `--anchor hood` (gear 7:1, speed 4.5:1; zones from the `Geom` tables) | none |
| `$VR flash mockups/F35HelmetHmd/sequence --frames 30-41` | none |
| `$VR cvd mockups/F35HelmetHmd/03_redline_strobe.png` (one hue: every state must read by shape) | none |
| `$VR static` over the four states and `sequence`, then over the four hood states | none |
| `$VR stretch mockups/F35HelmetHmd/02_mid_cruise.png --view cockpit` (true black between strokes) | none |
| `cargo test -p fh6-clusters f35_helmet_hmd` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters f35_helmet_hmd` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster F35HelmetHmd --stats --bench-seconds 60 --bench-out mockups/F35HelmetHmd/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
