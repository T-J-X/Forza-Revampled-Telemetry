# Category skills: Psychedelic

Which installed skill, agent or MCP each step of the dash order uses for a Psychedelic dash (root `SKILLS.md` has the full list and the GPU lock rules).

| Step | Use | Notes for this category |
|---|---|---|
| R&D on the web | `research-scout-lead` agent, WebSearch / WebFetch, `context7` for crate APIs | Every equation and constant gets a source; recompute the maths row's test values. Physics papers on arXiv and university notes (e.g. MIT OCW) are the usual open sources. |
| 5-golden inspection and reuse gate | `kit-and-prebuild-reuse-gate`, `fh6-visual-review` | Check `fh6_kit::Fluid`, `StandingWaves`, `optics.rs` (`cie_xyz`, Airy film), `common/`; most figures need route (a) CPU polylines or (c) the dash's own compute pass. |
| Penpot | local writers `penpot-1..10` through `gpu-lock --lane penpot`, one at a time, only while more than 2 GB of RAM is free; `fh6-hmi-design-rules`, `design:design-critique` | Draw in small `execute_code` calls; use `penpot.currentPage.getShapeById`, never `penpotUtils.findShapeById` (it walks every page and hangs the tab). Export with `penpot-export.mjs --copy N` (Dash_Tools\penpot-writers) when `export_shape` times out. Release the writer as soon as the board is saved. Figures are computed in the drawing script from the model, never sketched. |
| ComfyUI | `comfyui-hero-textures`, asset-forge without `--lane cloud`, on the local card under the local `gpu-lock` lane | Runpod is closed (TJX, 2026-12-08; BRIEFING Update 4). One job at a time on the 8 GB card, about 3 times slower: render only what the board needs. Only for materials and plates; a texture never draws the figure (category rule 5). |
| Blender | `blender-hero-assets`, asset-forge without `--lane cloud`, local lane | Hardware around the figure (pole pieces, plates, channels, coils). |
| Builds and renders | `CARGO_TARGET_DIR=D:\fh6-targets\<name>`; renders under `D:\FH6\` | TJX, 2026-12-08 (BRIEFING Update 5): everything on D:. Check `Test-Path D:\FH6\LAYOUT.md` first; if D: is missing, stop and say so, never fall back to C: or E:. |
| Code | `rust-best-practices`, `rust-skills`, `rust-testing` | Unit tests assert the maths row without a GPU. |
| Review | `fh6-visual-review` and its `visual-review` tool, `driver-glance-and-motion-audit`, `optical-oled-physics-audit`, `automotive-hardware-parity`, the six panel agents and `review-panel-checker` | `visual-review flash` on the limiter frames; the "still at idle" check on the motion profile. |

## Missing (sent to the project manager)
- A plotting/numerics helper to check figures (Chladni modes, Joukowski streamlines, harmonograph curves) outside the repo is not needed: recomputation runs in Node or in Rust tests. Nothing else is missing for research and boards.
