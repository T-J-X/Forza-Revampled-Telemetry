# Retro category: skills, agents and MCPs per step

What a Retro dash uses at each step of the dash order (root `AGENTS.md` rule 14; root `SKILLS.md` for the full catalogue). Written by `orch-retro`, 2026-12-01.

| Step | Use | Retro notes |
|---|---|---|
| Research | `research-scout-lead` agent; WebSearch / WebFetch (or the `web-fetch` agent); `anthropic-skills:deep-research` for wide hunts; context7 for crate APIs | Fetch real period photos, datasheets and owner's manuals to `D:\FH6\dashes\<snake>\research\`; sample colours from the photos. Under Update 3, fetching and reading go to one subagent at a time on Sonnet. |
| 5-golden inspection and reuse gate | `kit-and-prebuild-reuse-gate`, `fh6-visual-review` (`visual-review` crop/zoom at 1:1) | PorscheAnalog's golden is a benchmark of what not to do (TJX 2026-12-01). Vet prebuilt sprites at 1:1: several are rejected (see each RESEARCH.md §11). |
| Penpot board | Local writers `mcp__penpot-<n>__*` through `gpu-lock --lane penpot`; `fh6-hmi-design-rules`; `penpot-uiux-design` | Hold a writer only while drawing. export_shape is slow while the PC is loaded: draw the board as SVG, render it to 4K PNG (headless Chrome; orch-retro's generators are in `D:\FH6\orchestrators\orch-retro\board-generators\`), import that with `import_image`, and keep the SVG beside the PNG. Never call `penpotUtils.findShapeById` (it walks all pages and hangs the tab); use `penpot.currentPage.getShapeById(id)` or `penpot.currentPage.root.children.find(...)`. |
| Review of a board | `fh6-visual-review` checklist; orch-reviewers' queue; `automotive-hardware-parity` for recreation and inspired dashes | Always send a real-vs-board sheet. |
| ComfyUI | `comfyui-hero-textures`; asset-forge on the local card (RTX 3070 Ti, 8 GB), one job at a time under the local `gpu-lock` lane; never `--lane cloud` or Runpod (TJX 2026-12-08: "we are no longer using runpod", BRIEFING Update 4) | Raw-material prompts only (paper print, phosphor powder, ABS stipple, walnut, PVC). Never "dashboard", "gauge" or digits. |
| Blender | `blender-hero-assets`; asset-forge hero library; local card under `gpu-lock`, no cloud lane | Missing from the hero library: square LED die with bond wire, ceramic (GlyphDotMatrix); number drums and rim-lamp masks (HakosukaS20); CRT slot mask and halation kernel (SynthwaveOutrun); visor cowl (ZNismoSport); wood material. See `D:\FH6\shared\orchestrators\retro\PLAN.md`. |
| Code | `rust-best-practices`, `rust-skills`, `rust-review`; `optical-oled-physics-audit` for glass, phosphor and LED optics | `common::NeedleDial` is fixed at 270° with a lume needle: HakosukaS20 and others need a sweep option or a private dial. Do not reuse `common::seg7` outside RetroCyber. |
| Review and merge | `driver-glance-and-motion-audit`, `design:accessibility-review`, the six-lead panel and its checker, `review_panel_gate` | The handover lists the Retro OSD keys. |

## Where files go (TJX 2026-12-08, BRIEFING Update 5: "all renders etrc and all cache chould dgo to d")
- Cargo builds: `CARGO_TARGET_DIR=D:\fh6-targets\<folder name used on E:>` (WSL `/mnt/d/fh6-targets/wsl-<name>`), through `gpu-lock run --lane build`, `CARGO_BUILD_JOBS=4`.
- Renders, references, boards, masters and anything heavy: `D:\FH6\` by `D:\FH6\LAYOUT.md` (a dash's files under `D:\FH6\dashes\<snake_name>\{research,boards,masters,renders}`).
- `E:\fh6-scratch` is no longer a fallback. If D: is missing, stop and say so; never fall back to C: or E:. Delete nothing on E:.

## Missing (sent to the project manager, 2026-12-01)
- A PDF page renderer usable from a chat on the PC (owner's manuals and datasheets could not be read as pages; the ZNismoSport research had no renderer).
- Penpot export that finishes under load (a monitoring matter, not an install).
