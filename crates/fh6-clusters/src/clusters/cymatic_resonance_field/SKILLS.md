# CymaticResonanceField: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)) | Load | What it means for CymaticResonanceField |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read the branch's `HANDOVER.md` work log first: it names the next commands. |
| 1. R&D | web search, built-in browser | Done on the branch (`RESEARCH.md` §11 to §18: Grabec and Devauchelle hop model sourced, Leissa table re-solved, per-car charts, five-golden notes, siblings, reuse gate). Open leads: the Leissa annular value (§4.6) and a measured sand settling time (§11, R3). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Done (§17). Re-walk `KPR4` before assets: §17 planned one bespoke ComfyUI texture, the recipe now says none (see TASK.md). |
| 2. Penpot | `penpot` MCP through a writer copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Eight boards exist. Record their IDs in `README.md` and `HANDOVER.md`; settle the tilt (72°/78° in §18, 76°/80° on the boards). Check hood legibility of spokes at the steep tilt (§9 item 8). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | §8 and §17 name two candidates: a lapped black-anodised aluminium surface for the plate, or a quartz-sand grain macro for per-grain sparkle (never placing a grain). Raw-material prompts only. |
| 4. Blender | `blender-hero-assets` | The recipe renders the plate (lapped top, polished chamfer, bead-blasted wall), the centre nut and one tine sprite, each at the rest key and the ±25° swing, ortho at 2 px per 4K px. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` once, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit` (DC lines), `design:design-critique`, the six-lead panel | Freeze expectations first: the benchmark features B1 to B6 of `RESEARCH.md` §1, the nine modes, the key frames (throw at frame 42). Both views. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-testing` | `plate.rs` (free-plate modes, `mode_for`, `step_mode`), `sand.rs` (Grabec walk at load), `mod.rs`. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM11`, `DGM12`, `DGM14`) | Load time of the sand images (§13 estimates under 0.3 s), memory across cockpit ↔ hood switches, the diesel's narrowest band (226 rpm) against hysteresis. |
| 8 to 10 | as CLUSTER_PROMPT.md; the panel seats `hmi-design-director` (hat 3C), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Findings and yes/no only. |

## Reuse from the kit and common/

From `RESEARCH.md` §13 and §17 (branch):
- Sand: settled sector images built at load (`Images::upload_mips`), drawn with `Painter::image` under one affine per copy, crossfaded with `BlendMode::Add`. Not live instances: `fh6_kit::scene::MAX_INSTANCES` is 16,384 and `Cluster::update` has no encoder.
- Throw spray: about 600 `Shape::circle` grains from a fixed pool (the dash's own, for a byte-stable sequence, rather than `particles::Emitter`).
- `anim::Spring` (`ribbon`, `light`), `anim::Hysteresis`, `anim::StrobeClock`; `pool.rs` dimming pads; `optics::chladni_square` as the procedural fallback figure the brief keeps.
- `common::HeroGear`, `common::speed::TabularSpeed`, `common::label::{logo_zone, micro_label}`, `common::glass_plate::dimming_pad`, `common::ribbon::PathRibbon` (the near-rim tach in chunks of at most 8 segments), `common::VirtualLight`, `common::ShiftLights` (thresholds and strobe; the tines drawn with the dash's geometry).
- No housing (`housing.rs`: a lab plate on black). `review.rs` states and `sequence_frame`.
- Shared prebuilds (§8): `kinetic_liquid_metal` `chrome_matcap` and `chrome_fresnel` for the centre nut, optional.
- LIBRARY GAP (pre-research §8): a black-chrome or black-anodised plate swatch at 4096²; tuning-fork tine sprites at three keys; a 128² blue-noise tile computed on the CPU; a seamless 4096² quartz-sand grain macro texture (ComfyUI). The branch's recipe covers the plate and the tine itself.

## Assets

- Pre-build kit: none. `PREBUILD.md` says the rim is an optional profile strip and the brief's analytic bevel is the default. A `prebuild-worktree\` folder on `D:\FH6\dashes\cymatic_resonance_field\masters\` holds a prebuild sheet, sand-grain computed maps and an anodised chassis swatch; check where it came from before using it.
- Recipe: [`tools/asset-forge/src/recipes/cymatic_resonance_field.rs`](../../../../../tools/asset-forge/src/recipes/cymatic_resonance_field.rs), empty on `main`; on the branch (400 lines) the plate, centre nut and tine through the hero library, no ComfyUI texture, not rendered yet.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters cymatic_resonance_field build --set cymatic_resonance_field` under `gpu-lock run --lane cloud`; then `cloud down` and `cloud spend`. `prebuild cymatic_resonance_field` does not apply (no kit).
- The CLUSTER_PROMPT asset rules need at least one bespoke ComfyUI asset and one bespoke Blender asset, visibly used.
- Masters go to `D:\FH6\dashes\cymatic_resonance_field\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\cymatic_resonance_field\` is the fallback); git keeps the compressed runtime files in `assets/clusters/cymatic_resonance_field/` with their own `ASSETS.md`.

## Penpot

- Page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`) in the master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`; see [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md).
- Board IDs: not recorded (the branch's `HANDOVER.md` names "8 state boards (cockpit and hood × 01–04)"; `README.md` still has the scaffold text).
- Export boards to `D:\FH6\dashes\cymatic_resonance_field\boards\` (empty on 2026-12-01).

## Review commands

| Command | Lock |
|---|---|
| `cargo test -p fh6-clusters --lib cymatic` and `cargo test -p asset-forge cymatic` | build lane (`gpu-lock run --lane build`) |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `cargo run --release -p preview-export -- --cluster CymaticResonanceField` (cockpit and hood, 4 states each, 60-frame sequence) | local GPU (`gpu.lock` through `gpu-lock run`) |
| `cargo run --release -p visual-review -- flash mockups/CymaticResonanceField/sequence --frames 30-41`, and `glance` (both views, with `--anchor cockpit` and `--anchor hood`), `motion` (idle must settle), `static`, `stretch`, `cvd`, `blind`, `sheet` (beside the Psychedelic siblings), `diff`, `probe` as in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md) | none (CPU) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters cymatic_resonance_field`, then twice without it | WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)) |
| `cargo run --release -p preview-export -- --osd` | local GPU |
| Live bench: `cargo run --release -p mock-udp -- --scenario bmw_m4_cs --port 8000 --duration 120 --rate-hz 60` with `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster CymaticResonanceField --stats --bench-seconds 60 --bench-out mockups/CymaticResonanceField/live_bench.md`, a scaffold baseline, and `--scenario parked` | local GPU; tell TJX first |
