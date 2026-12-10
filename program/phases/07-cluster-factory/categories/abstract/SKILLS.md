# Abstract category: skills, agents and MCPs per step

Kept by `orch-abstract` (2026-12-01). The repository's `SKILLS.md` is the master list; this file says which of those an Abstract dash uses at each step of the dash order (repository `AGENTS.md` rule 14) and what is missing.

| Step | Use | Notes for Abstract |
|---|---|---|
| 1 · Research | `research-scout-lead` agent (as reviewer), WebSearch / WebFetch, `mattpocock-skills:research`, `anthropic-skills:deep-research` for a wide source sweep, context7 for crate APIs | Primary sources for the equation (papers, lecture notes, Apple newsroom and WWDC); re-compute every value by hand or in a scratch script; references to `D:\FH6\dashes\<snake_name>\research\references\` with `SOURCES.md`. One Sonnet subagent at a time while the pace rule holds. |
| 1b · 5-golden inspection and reuse gate | `fh6-visual-review` (1:1 tiles of the goldens), `kit-and-prebuild-reuse-gate` | Kit pieces the category leans on: `Shape::Polyline`, `Shape::Blob` (exponential smooth union, optics.md §2), `OpticalGlass`, `fluid`, `particles`, `noise`, `palette` (Oklch ramps for the colour law), springs and `Hysteresis` in `anim.rs`. `common::liquid::smooth_union` is the polynomial smooth minimum: do not use it where a brief names the exponential one. |
| 2 · Penpot | the eight local writers through `gpu-lock --lane penpot` (`docs/design/PENPOT.md`), `penpot-uiux-design`, `penpot-ai-kit:penpot-anti-slop`, `fh6-hmi-design-rules` | A computed figure goes onto the board as a 4K PNG made from the model in a scratch script (`import_image`), with gear, speed and lamps as native shapes. Large SVG imports and effects on long paths hung three writer tabs on 2026-12-01 while the PC was loaded: avoid them. |
| 2b · Board review | `fh6-visual-review`, `cold-reviewer`, `hmi-design-director` (hat 3A or 3C), `hmi-ux-lead`, `design:design-critique`, `driver-glance-and-motion-audit`, then orch-reviewers' queue | The sibling sheet (`visual-review sheet`) against every finished Abstract dash. |
| 3 · ComfyUI | `comfyui-hero-textures` via asset-forge on the local card (no `--lane cloud`; Runpod closed 2026-12-08), one job at a time under the local `gpu-lock` lane | Surface dressing only (studio panoramas, materials); never the figure (colour law rule 5). |
| 4 · Blender | `blender-hero-assets` via asset-forge on the local card (no `--lane cloud`), one job at a time under the local `gpu-lock` lane | Normals, thickness and caustic maps for the glass dashes; real 3D where a figure is a solid (`HopfFibration` rings, `KaleidoscopeMirror` eyepiece). |
| 5 · Code | `rust-best-practices`, `rust-skills`, `rust-testing`, `rust-profiling`, `webgpu-specs` (WGSL), context7 for wgpu | The maths row's values as unit tests without a GPU; no allocation per frame; `dash_gates`. |
| 6 · Review | `fh6-visual-review` (flash audit for chaotic figures, motion profile, static parts, blind glance read), `optical-oled-physics-audit` (glass dashes), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (inspired targets only), `rust-review`, the six-lead panel and `review-panel-checker` | Findings and yes/no only. |

## Builds, renders and caches: D: only (2026-12-08, `D:\FH6\orchestrators\BRIEFING.md` Update 5)
- Cargo: `CARGO_TARGET_DIR=D:\fh6-targets\<the folder name the thread used on E:>` (WSL: `/mnt/d/fh6-targets/wsl-<name>`), `CARGO_BUILD_JOBS=4`, through `gpu-lock --lane build`. The first build there is a full rebuild.
- Renders, boards, masters and anything heavy: `D:\FH6\` (per dash `D:\FH6\dashes\<snake_name>\{research,boards,masters,renders}`).
- Never C: or E: (`E:\fh6-scratch` is no longer a fallback). If D: is missing, stop and say so. Delete nothing on E:.

## Missing (sent to the project manager, 2026-12-01)
- A numeric maths checker the research step can call (a Wolfram|Alpha or similar computation MCP) to confirm eigenvalues, dispersion relations and tiling counts instead of hand arithmetic.
- An SVG / canvas rasteriser that runs headless without Chrome (for example the `resvg` CLI) to turn a computed figure into a board PNG; the scratch route today uses headless Chrome.
