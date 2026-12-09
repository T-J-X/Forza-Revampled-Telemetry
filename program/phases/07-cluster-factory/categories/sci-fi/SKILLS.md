# Sci-Fi category: skills, agents and MCPs per step

Written by `orch-sci-fi` on 2026-12-01. The repo-wide map is `SKILLS.md`. This file says which of those tools a Sci-Fi dash uses at each step of the dash order (rule 14), and what is missing.

| Step | Use | Sci-Fi notes |
|---|---|---|
| 1. Research | `research-scout-lead` agent; WebSearch / WebFetch (or the `web-fetch` agent); `anthropic-skills:deep-research`; `context7` for crate APIs; `tests/golden/packets` for telemetry | Physics first: every geometry number Computed with its working (lensing tables, mirror ratio, Rall's law, the Marx RC ladder, delta-wing sweep). Wikimedia answers bursts with HTTP 429: fetch a few at a time. Recreations: public-domain government imagery (DVIDS, NASA). Photos go to `D:\FH6\dashes\<snake>\research\references\` (`D:\FH6\LAYOUT.md`) |
| 2. 5-golden inspection and reuse gate | `fh6-visual-review` skill and its `visual-review` tool; `kit-and-prebuild-reuse-gate`; `automotive-hardware-parity` for the two recreations | Record the gate in `RESEARCH.md` section 11. Vet every prebuilt texture at 1:1 (KPR8 and KPR9) |
| 3. Penpot | `penpot-N` local writers through `gpu-lock --lane penpot` (hold one only while drawing); `fh6-hmi-design-rules`; `design:design-critique`; `penpot-ai-kit:penpot-anti-slop` | Build each state with one draw function per dash, with the geometry from `RESEARCH.md` §11. The MCP `export_shape` times out on full 4K boards: export through the plugin's `shape.export({type:"png", scale:1})` to a local receiver, and export twice (the first export can be stale). Judge on 1:1 envelope crops. Never call `penpotUtils.findShapeById` (it walks every page and hangs the tab); look shapes up on the current page (`penpot.currentPage.root.children.find`). Keep glows and drop shadows to a few hero groups per board |
| 4. ComfyUI | `comfyui-hero-textures`; `asset-forge` on the local card, one job at a time under the local `gpu-lock` lane (TJX 2026-12-08: no more Runpod) | Raw material prompts only (plasma striation, ceramic glaze, brushed titanium). Physics images (lensing, fields, fronts) are computed, never SDXL |
| 5. Blender | `blender-hero-assets`; `asset-forge` on the local card under the local `gpu-lock` lane | Hardware only: coil hoops (`Part::ring` in `brushed_titanium`), electrode sphere, insulator stacks. No Blender for symbology dashes (F35HelmetHmd) |
| 6. Code | `rust-best-practices`, `rust-skills`, `rust-testing`; `rust-systems-lead` agent | Tables at load with tests against `RESEARCH.md`; kit glow and bloom on ranks 1 to 3 only |
| 7. Review | `fh6-visual-review` (flash audit on the limiter and on every arc or cascade event, static burn-in check for rings, blind glance read); `driver-glance-and-motion-audit`; `optical-oled-physics-audit`; the six-lead panel and `review-panel-checker`; orch-reviewers' queue | The tell-apart sheet against every Sci-Fi board, at thumbnail size |

## Missing (sent to the project manager)
- A reliable image fetch for Wikimedia Commons (HTTP 429 on bursts), for example a throttled fetch helper or the Commons API with a user agent. Two research agents lost photos to it today.
- Penpot `export_shape` at 3840 × 2160 times out on a board with gradients and shadows. A writer-side export to a file path (what the local receiver does now, from a scratchpad script) would help every board thread; the Penpot monitoring chat owns that.

## Storage (TJX, 2026-12-08: "all renders etrc and all cache chould dgo to d")
- Builds: `CARGO_TARGET_DIR=D:\fh6-targets\<worktree folder>` (WSL `/mnt/d/fh6-targets/wsl-<name>`), through `gpu-lock run --lane build`.
- Renders, board exports, references and masters: `D:\FH6\dashes\<snake_name>\` (`D:\FH6\LAYOUT.md`). `E:\fh6-scratch` is no longer a fallback.
- If D: is missing, stop and say so; never fall back to C: or E:. Delete nothing on E:.

## Priority and rev limiter (2026-12-09)

- **Priority (TJX, 2026-12-09):** The first four categories, in order, are Motorsport, Hypercar, Apple Vision, Supercar; every other category follows in catalog order, on spare 3070 lane time. Sci-Fi is not one of the first four.
- **Rev limiter:** The rev limiter is built into this dash's own form (its dial, ribbon, road, frame or glass), never a separate row of dots or pods. The checkable yes/no lines come from `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md` (Lead · Design) and join the closing checklist when they land. For this category that means the limiter lives in the dash's own motif (its rings, arcs, glyphs or light); a row of dots or pods beside the motif fails the Done line. TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad."
- **Asset gate:** every 4K master passes Tools · Asset check (A1 to A10) before a dash uses it.
