# VisionPetals: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)) | Load | What it means for VisionPetals |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read the branch's `HANDOVER.md`: the frozen expectations (F1 to F6, written 2026-11-29 20:10 UTC) and the work log with the next command. |
| 1. R&D | web search, built-in browser | Done on the branch (§11: the photos settle 8 circles and lighter overlaps on the shipped Watch; §12 the stacked-glass light; §11.4 the per-engine opening). Still open: the Watch's turn amount (B4), from Apple's own video. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Done (§14). |
| 2. Penpot | `penpot` MCP through a writer copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | v1 and v2 boards exist. Record the v2 board IDs. The board must also show gears 1, 2, 3, 6 and 10 at d = R and the near-closed eighth gear (§13). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The bespoke dusk panorama (4096 × 2048, seamless left to right) for the rims to mirror. No texture inside the glass. |
| 4. Blender | `blender-hero-assets` | The studio environment, octahedral 4096², following the `liquid_glass` recipe's pattern; the six cube faces exist, the resample to `studio_env.png` is unfinished. No petal normal bake is needed (§14, `KPR5`). |
| 5. Direction check (resume) | `fh6-visual-review` (DC lines), `automotive-hardware-parity`, `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit`, `design:design-critique`, `design:accessibility-review`, the six-lead panel | The cold reviewer already ran once (seed 51291) and is not asked again. Render the fixes, then glance, flash, static, stretch and motion, the critiques and the panel; post `DIRECTION CHECK VisionPetals`. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-testing` | `mod.rs` with its zone table and 13 tests. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM11`, `DGM14`) | GPU per state was 0.17 to 0.36 ms on the first build (p99 0.34 ms); recheck with ten petals at d = R and with the second glass layer. |
| 8 to 10 | as CLUSTER_PROMPT.md; panel seats `hmi-design-director` (hat 3A), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Findings and yes/no only. |

## Reuse from the kit and common/

From `RESEARCH.md` §14 and §13.1 (branch):
- `OpticalGlass` with `Piece::circle(..).section(..)` for the petals and `Piece::circle(..).dome(..)` for the gear lens, beads and G lens; `LayerOptions::glass(0.0)` twice (petals, beads and G lens first; the gear lens alone second, so petal rims never cross the numeral at d = R).
- `BlendMode::Multiply` for each petal's underside face and the 1000 rpm rings in the pool of light; `LayerOptions::bloom()` for the beads and the limiter gear.
- `Shape::arc` and `TickRing` for the tach arc; `Spring`, `Hysteresis`, `Tween`, `Strobe` for motion; `logo::draw` for the logo zone; `optics::{normal_reflectance, absorption_coefficient, Profile}` in the unit tests.
- `common::{ShiftLights, VirtualLight}`, `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::shift::LimiterCue`; `review::sequence_frame`. No housing, no race page.
- The family's reference build: [`liquid_glass`](../liquid_glass/) (its `mod.rs` zone table, recipe and `HANDOVER.md`).
- LIBRARY GAP (pre-research §8): a bespoke ComfyUI studio panorama and a bespoke Blender studio environment (both now in the recipe); a petal normal and thickness bake only if the board leaves the kit's profile (it does not).

## Assets

- Pre-build kit: none. `PREBUILD.md` says VisionPetals reuses the `liquid_glass` studio plate (seed 77203) and that the petal lens is optical glass computed from the outline. The thread chose its own bespoke panorama and environment instead, for the asset rules (§14 `KPR4`).
- Recipe: [`tools/asset-forge/src/recipes/vision_petals.rs`](../../../../../tools/asset-forge/src/recipes/vision_petals.rs), empty on `main`, 479 lines on the branch.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters vision_petals build --set vision_petals` under `gpu-lock run --lane cloud`; the plate and the cube faces are cached, so a rerun only resamples. Then `cloud down` and `cloud spend`. `prebuild vision_petals` does not apply (no kit).
- The family's asset rule: environment, caustic and normal maps only; nothing painted inside the glass.
- Masters go to `D:\FH6\dashes\vision_petals\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\vision_petals\` is the fallback); git keeps `assets/clusters/vision_petals/studio_env.png` and its `ASSETS.md`.

## Penpot

- Page `07 · VisionPetals` (`e49e5e49-ddfa-80ee-8009-04f6443b9d0d`) in the master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`; see [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md).
- v1 boards (branch `README.md`): `01 Idle` `10456061-031e-800e-8009-053a720798ef`, `02 Mid cruise` `10456061-031e-800e-8009-053a73b593be`, `03 Redline strobe` (v1.1) `10456061-031e-800e-8009-053d24f07d93`, `04 Drift braking` `10456061-031e-800e-8009-053a77339629`, gears at the shift point `10456061-031e-800e-8009-053a79048443`, signature moments (v1.1) `10456061-031e-800e-8009-053d271d14ef`, notes `10456061-031e-800e-8009-053af442bbfb`.
- v2 boards: not recorded.
- The Penpot export tool timed out on full boards; the thread pulled preview PNGs through `execute_code` instead. Exports go to `D:\FH6\dashes\vision_petals\boards\`.

## Review commands

| Command | Lock |
|---|---|
| `cargo test -p fh6-clusters --lib vision_petals` | build lane (`gpu-lock run --lane build`) |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `cargo run --release -p preview-export -- --cluster VisionPetals` (cockpit, 4 states, 60-frame sequence) | local GPU (`gpu.lock` through `gpu-lock run`) |
| `cargo run --release -p visual-review -- flash mockups/VisionPetals/sequence --frames 30-41`, and `glance` (with `--anchor cockpit`), `static`, `stretch`, `motion`, `cvd`, `sheet` (beside `LiquidGlass`, `ApertureNine`, `KaleidoscopeMirror`), `diff` against the first build, `probe` on overlap depths, as in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md) | none (CPU) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters vision_petals`, then twice without it | WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)) |
| `cargo run --release -p preview-export -- --osd` | local GPU |
| Live bench: `cargo run --release -p mock-udp -- --scenario bmw_m4_cs --port 8000 --duration 120 --rate-hz 60` with `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster VisionPetals --stats --bench-seconds 60 --bench-out mockups/VisionPetals/live_bench.md`, a scaffold baseline, and `--scenario parked` | local GPU; tell TJX first |
