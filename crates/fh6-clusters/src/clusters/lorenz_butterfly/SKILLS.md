# LorenzButterfly: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the benchmark plot (RESEARCH.md section 1, features 1 to 4) before opening any render. |
| 1. R&D | web search, built-in browser | Check RESEARCH.md at its sources (Lorenz 1963, Doedel, Krauskopf and Osinga, Cantisán et al., Sprott, Tucker); confirm the "to confirm" image URLs of section 2 and fetch them to `D:\FH6\dashes\lorenz_butterfly\references\`; optionally confirm 13.926 and 24.06 in Sparrow (1982). Re-run the integrations, then write the DGM15 pre-flight charts. Inspect the five goldens. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the kit (`pad_rim_powder_coat`), `hakosuka_s20`'s `jewel_lamp_28_off/on`, `common::ribbon`, `shift`, `hero_gear`, `speed`, `label`, `fh6_kit::anim` (the `ribbon` spring), `math`, `pool`, and the Exo 2 and Barlow Semi Condensed fonts. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · LorenzButterfly`: the board at ρ = 0.5, 10, 20 and 28 (brief), with ρ = 10 and 20 judged first; both views with the scale fix; the parabola, its numeral column, the eyes, the trails, the gear and speed pads, the ten lamps. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | A 4096² seamless soft-grain plate for the pads' faces at 2% modulation (RESEARCH.md section 8, LIBRARY GAP), raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The gear pad's rim bevel at Ø200 (216 px sprite, rest key and two G-swing keys) in powder coat over true black (LIBRARY GAP). |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Benchmark plot against the ρ = 28 render; `visual-review sheet` beside every finished Abstract dash and `HarmonographDrive`. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Fixed-step RK4 (h = 0.005) with a remainder accumulator, at most 64 steps a frame; one point integrated and the other mirrored; trails as fixed rings with cubic Hermite segments. |
| 7. Verify | `rust-testing`, `visual-review` | The maths-row tests and RESEARCH.md sections 4.1 to 4.3; goldens on lavapipe in WSL for both views ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/LorenzButterfly/index.html`; the colour-budget badge flags an Abstract dash until `preview-export` measures outside the figure. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The clock and release choice, the scale fix, the maths row's amendments. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3C seat of `hmi-design-director`; the Rust seat checks determinism and the step cap. |

## Reuse from the kit and common/

- `common::ribbon::PathRibbon`, or line chunks of at most 8 segments sorted far to near: the trails (the brief estimates 250 chunks).
- `fh6_kit::anim`: the `ribbon` spring for the view turn (12° per g, clamped to ±1 g).
- `fh6_kit::pool`: the true-black gear and speed pads drawn over the trail.
- `common::shift`: the ten lamps on a straight line and the strobe on the strip's own clock.
- `common::hero_gear`, `common::speed`: the Exo 2 800 gear (cap 150) and the Exo 2 300 speed (cap 84).
- `common::label`: the logo zone; Barlow Semi Condensed numerals in a fixed column.
- `assets/clusters/hakosuka_s20/prebuild/` `jewel_lamp_28_off` and `_on`: 28 px jewel lenses that fit the ten lamps (only the pitch differs).
- LIBRARY GAP lines from RESEARCH.md section 8: a soft glow sprite for the eyes (computed Gaussian-plus-halo, 512 px master), the gear pad's rim bevel (Blender), a soft-grain plate for the pads' faces (ComfyUI).

## Assets

- Pre-build kit ([manifest](../../../../../assets/clusters/lorenz_butterfly/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): computed `pad_rim_powder_coat` (seed 330001 per RESEARCH.md section 8), labelled grain on the rims of the gear and speed pads; the attractor is the dash's RK4.
- Recipe: [`recipes/lorenz_butterfly.rs`](../../../../../tools/asset-forge/src/recipes/lorenz_butterfly.rs), registered and empty.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters lorenz_butterfly build --set lorenz_butterfly`, and for the kit `cargo run --release -p asset-forge -- --lane cloud prebuild lorenz_butterfly`. Queue each through `gpu-lock run --lane cloud`; run `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)).
- ComfyUI: the soft-grain plate for the pads' faces (the brief also names a glow sprite for the eyes; RESEARCH.md finds a computed sprite exact and cheaper). Blender: the gear pad's rim bevel.
- Masters go to `D:\FH6\dashes\lorenz_butterfly\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · LorenzButterfly` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\lorenz_butterfly\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md). Every view: cockpit and hood.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster LorenzButterfly` (cockpit and hood) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles` on `02_mid_cruise_cockpit.png` and `hood_02_mid_cruise.png` | none |
| `$VR glance` on each state, `--anchor cockpit` and `--anchor hood` (the figure at 30% of the gear or less) | none |
| `$VR flash mockups/LorenzButterfly/sequence --frames 30-41` (only the lamps may flash) | none |
| `$VR motion mockups/LorenzButterfly/sequence` (a still idle and cruise) | none |
| `$VR cvd mockups/LorenzButterfly/03_redline_strobe.png` (revs read by the eyes' height, not hue) | none |
| `$VR stretch mockups/LorenzButterfly/02_mid_cruise.png` (stray light outside the envelope at the widest excursions) | none |
| `$VR static` over the four states and `sequence`, then over the four hood states | none |
| `cargo test -p fh6-clusters lorenz_butterfly` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters lorenz_butterfly` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster LorenzButterfly --stats --bench-seconds 60 --bench-out mockups/LorenzButterfly/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
