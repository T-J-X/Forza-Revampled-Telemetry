# Motorsport category: skills, agents and MCPs per step

Written by `orch-motorsport` on 2026-12-01. The repo-wide map is `SKILLS.md`; this file says which of those tools a Motorsport dash uses at each step of the dash order (rule 14), and what is missing.

| Step | Use | Motorsport notes |
|---|---|---|
| 1. Research | `research-scout-lead` agent; WebSearch / WebFetch (or the `web-fetch` agent); `anthropic-skills:deep-research` for multi-source questions; `context7` for crate APIs; `tests/golden/packets` for telemetry | Name one benchmark device. Real displays: the GT7 online manual (`gran-turismo.com/gb/gt7/manual/race/02..04`; its content API `/gb/gt7/api/manual/?u=/race/04` gives the picture URLs), the PDTools packet decode, Bosch Motorsport DDU pages, irdashies (MIT, code readable), MoTeC i2. Photos go to `D:\FH6\dashes\<snake>\research\references\` (`D:\FH6\LAYOUT.md`) |
| 2. 5-golden inspection and reuse gate | `fh6-visual-review` skill and its `visual-review` tool (`crop --zoom`, `sheet`); `kit-and-prebuild-reuse-gate` skill; `automotive-hardware-parity` skill | Use `visual-review crop --zoom 3` on reference pictures to read tick counts and LED colours. Record the gate in `RESEARCH.md` section 11 |
| 3. Penpot | `penpot-N` local writers through `gpu-lock --lane penpot`; `fh6-hmi-design-rules`; `penpot-ai-kit:penpot-anti-slop`; `design:design-critique` | Draw arc ticks as one 4-point path each, corners computed in code (no `rotation`), grouped; open the page in `execute_code` before `export_shape`; hold a writer only while drawing |
| 4. ComfyUI | `comfyui-hero-textures` skill; `asset-forge` on the local card through `gpu-lock` (local lane; Runpod closed 2026-12-08) | Raw material prompts only (carbon twill, anodised aluminium, anti-glare matrix); never "gauge" or "dial" words |
| 5. Blender | `blender-hero-assets` skill; `asset-forge` on the local card (local lane) | LED lens caps, machined carriers, bezels; the hood recipe `tools/asset-forge/src/recipes/gt7_hood_pro.rs` holds the GT7 materials |
| 6. Code | `rust-best-practices`, `rust-skills`, `rust-testing`; `rust-systems-lead` agent | Fixed ring buffers for traces; `common/` before new code |
| 7. Review | `fh6-visual-review` (flash audit on the limiter frames, motion profile, blind glance read); `driver-glance-and-motion-audit`; `optical-oled-physics-audit`; the six-lead panel and `review-panel-checker`; orch-reviewers' queue | The flash audit is mandatory for every light row; "tell it apart" sheet against every finished Motorsport dash |

## Missing (sent to the project manager)
- A way to take still frames from public gameplay videos (GT7 rev strip at cruise, the lilac stage, the limiter blink; a sim wheel's LED sequence). Several research questions in this category can only be settled by a video frame.
- MoTeC and Cooke pages answer automated fetches with 403; a browser read of those pages works through the built-in browser, so nothing to install, but the research agents need to be told to use it.

## Where things go (TJX, 2026-12-08)
- No cloud: Runpod is closed ("we are no longer using runpod ... on my local gpu as my funds ran out"). Never use `--lane cloud`, `asset-forge cloud ...` or the cloud lanes of `gpu-lock`; ComfyUI and Blender run one job at a time on the local card (RTX 3070 Ti, 8 GB) under the local lane.
- Everything heavy on the external drive D: ("all renders etrc and all cache chould dgo to d"): builds with `CARGO_TARGET_DIR=D:\fh6-targets\<your worktree folder>`, renders and exports under `D:\FH6\dashes\<snake_name>\` (`D:\FH6\LAYOUT.md`). If D: is missing, stop and say so; never fall back to C: or E:.
- Penpot: never call `penpotUtils.findShapeById` in the master file (it walks all pages and times out); look shapes up from `penpot.currentPage.root`.
