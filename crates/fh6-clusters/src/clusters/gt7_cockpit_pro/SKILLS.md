# Gt7CockpitPro: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for Gt7CockpitPro |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Modern Digital spec, the Motorsport line, the `Gt7HoodPro` goldens and its handover shots, and the audit's findings on `Gt7HoodPro` |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional) | Start from the nine GT7 pictures already on `D:\FH6\dashes\gt7_cockpit_pro\references\`; watch a race-start video for the start-up; confirm `cylinders` 0 means an EV; check the decoded fields (tyre temps, fuel, distance, puddles, rumble, AI brake difference) at check C; tell the coordinator the Chase View correction for `Gt7ModularTripod` |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit of its own; inventory `assets/clusters/gt7_hood_pro/`, the hood recipe's materials, the hood module's helpers (ask the coordinator for a shared helper rather than copying the module), the D: `prebuild-worktree` grain and LUT |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | Answer RESEARCH.md §9 items 1 to 9 (type, readout size, arch rise, tick count, pod, no diamonds); the four states; the crest strobe and the tile hand-off; 60 px of true black between arch and gear; the cockpit board beside the hood board |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The anti-glare micro-matrix for the black-glass carrier at cockpit scale (LIBRARY GAP), raw material only; reuse the forged-carbon master (seed 73101) if the car chip stays |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The arch's LED carrier and smoked lenses on the board's curve (or one instanced lens sprite at three azimuths), the pod, the arch's two machined feet, the gear rim and caps relit for the cockpit, with the hood recipe's materials |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Side-by-side with `Gt7HoodPro` in its hood render; real vs render against `ref_01` (Cockpit View) |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Compose from `common/` and the hood dash's shared parts; never copy its module |
| 7. Verify | `rust-testing`, `fh6-visual-review` | The tests of AGENTS.md "Done means"; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); view switches cockpit ↔ hood (DGM12) |
| 8. Product page | none | `mockups/Gt7CockpitPro/index.html` |
| 9. Handover | none | Departures D1 to D6 and the §9 answers |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) |

## Reuse from the kit and common/

- `common::ShiftLights` and `common::shift` (`PodStyle`, `LimiterCue`): the tick strip on the arch, alert at 93% of the shift point, strobe from the shift point on its own clock, 120 rpm hysteresis (the hood constant).
- `common::ribbon::PathRibbon` (with `arch_270` as a reference helper): the arch path, drawn in chunks of at most 8 segments.
- `common::speed::TabularSpeed` and `common::hero_gear::HeroGear` with the hood's faces (Michroma and Orbitron 600 if the board follows D4) and black keylines.
- `common::gball::GBall` (with its 500 ms trail) and `common::VirtualLight` for the light on every rim; `common::tyre_slip::TyreSlipQuad` only after the tyre fields pass check C.
- `common::label` (`micro_label`, `logo_zone`) and `fh6_kit::Hysteresis` for every readout.
- Shared hood assets: the forged-carbon master `gt7_hood_pro_forged_carbon.png` (ComfyUI seed 73101; a master with no runtime file, rendered into the hood plate), the hood recipe's black glass, black chrome, smoked LED lens, red enamel tile and gunmetal arc; the suggest tile `suggest_0..2.png` (110 × 102) if the board keeps its size. The plate `plate_0..2.png` (1760 × 240) is layout-dependent and is not reused.
- LIBRARY GAP (RESEARCH.md §8): one smoked LED lens cap sprite, 24 × 32 px at three light azimuths, so an arch of any radius is built from instanced lenses; a seamless 4096 px anti-glare micro-matrix for the carrier; MSDF checks for Michroma and Orbitron 600 with an outer band wide enough for the 6/18 px keyline. An anti-glare matte grain is on D: under `masters\prebuild-worktree\computed\` but not on `main`: vet it before use.

## Assets

- Pre-build kit: none. PREBUILD.md says it shares `Gt7HoodPro`'s parts.
- Recipe: [gt7_cockpit_pro.rs](../../../../../tools/asset-forge/src/recipes/gt7_cockpit_pro.rs), registered and empty (11 lines).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters gt7_cockpit_pro build --set gt7_cockpit_pro`, queued with `gpu-lock run --lane cloud`. No `prebuild` kit exists for this dash.
- Brief: Blender relights the gear rim and the caps for the cockpit and adds the arch's two feet as machined end caps; ComfyUI re-makes the fine matrix under the strip at the cockpit scale.
- Masters go to `D:\FH6\dashes\gt7_cockpit_pro\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\gt7_cockpit_pro\` is the fallback.

## Penpot

Page `07 · Gt7CockpitPro` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Place `Gt7HoodPro`'s board beside it for the handover check. Export boards to `D:\FH6\dashes\gt7_cockpit_pro\boards\`.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster Gt7CockpitPro` (cockpit) and `--cluster Gt7HoodPro` for the side-by-side | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters gt7_cockpit_pro` | build lane; `gpu.lock` on the card; goldens written only on WSL lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/Gt7CockpitPro/02_mid_cruise_cockpit.png --anchor cockpit` (gear, speed and strip at a glance) | build lane (CPU only) |
| `cargo run --release -p visual-review -- flash mockups/Gt7CockpitPro/sequence --frames 30-41` (the tick strip only) | build lane |
| `visual-review sheet` with `mockups/Gt7CockpitPro/sequence/frame_{28..31}.png` (alert and strobe onset on the exact frame) | build lane |
| `visual-review static` over `mockups/Gt7CockpitPro/0[1-4]_*.png` and `mockups/Gt7CockpitPro/sequence` | build lane |
| `cargo run --release -p visual-review -- cvd mockups/Gt7CockpitPro/03_redline_strobe.png` | build lane |
| `visual-review sheet` of `02_mid_cruise` beside `Gt7HoodPro`, `BoschDdu`, `Gt7ModularTripod` and the finished Motorsport dashes, and real vs render against `ref_01_01_gt7_cockpit_view.jpg` | build lane |
| Live bench with `mock-udp --scenario bmw_m4_cs`, a scaffold baseline and the `parked` scenario (`--bench-out mockups/Gt7CockpitPro/live_bench.md`) | `gpu.lock`; tell TJX first |
