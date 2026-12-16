# AmgMbuxSupersport: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); [the phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Skills, agents, MCP | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §2 | Read the branch's `HANDOVER.md` and `mockups/AmgMbuxSupersport/review/closing/`: the closing review is under way |
| 1. R&D | web search, built-in browser | Done in three passes; still open (RESEARCH.md "Gaps"): the walls' travel speed and the limiter in motion, the typeface, the G-force page's values; "Sources still to open" lists press galleries and owner videos. Read the `Shared AMG MBUX notes` in [AmgMbuxSuperscreen's RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Recorded in RESEARCH.md; the closing KPR review found two departures with no written reason and one stale line (`review/closing/skill_kpr.md`) |
| 2. Penpot | one local copy through `gpu-lock take --lane penpot`, `mcp__penpot-<n>__*`; `driver-glance-and-motion-audit` | Page `07 · AmgMbuxSupersport`; every change (labels, sparks, ribbon tip, floor, hills, the bottom-band idea) goes on a board v6 first (TJX: board first, even for small moves) |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The hills panorama (raw landscape prompt, `HILLS_PROMPT`); its 1:1 vetting note is still open (KPR8); make the hills read as filled ridges, not line traces |
| 4. Blender | `blender-hero-assets` | The tunnel relief (anodised wall panels, brushed ribs, polished rim, lane rails) at three key azimuths; it cannot be named at 3x and the key swing barely shows (mean dE about 1): re-render so the materials and the swing read; Cycles speckle on the swing keys (panel 49) |
| 5. Direction check | done 2026-11-30 / 2026-12-01: go with changes | Recorded in HANDOVER.md with every finding and fix |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `geom.rs` keeps the zone table and the scale map; `mod.rs` the cluster |
| 7. Verify | `rust-testing`; WSL lavapipe per [goldens.md](../../../../../docs/goldens.md) | goldens written twice and checked; live bench with a scaffold baseline; parked bench; GPU under 0.5 ms (last: sequence p99 0.485 ms) |
| 8. Product page | `preview-export` | `mockups/AmgMbuxSupersport/index.html` |
| 9. Handover | `program/HANDOVER_TEMPLATE.md` | add the closing review, handover shots `docs/handover-shots/cluster-amg_mbux_supersport-*.png`, the before and after pair, cloud spend |
| 10. Closing review | `fh6-visual-review` (V1–V26), `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `mattpocock-skills:code-review`, the six-lead panel (`hmi-design-director`, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` | The skill findings ran once on f60900f (review/closing); the cold reviewer ran once (seed 5307); the closing panel has not run. A sibling sheet beside every finished AMG dash (CATALOG "Tell it apart from its siblings") |

## Reuse from the kit and common/

From the branch's `RESEARCH.md` (KPR2, KPR3):
- Kit: `ImagePaint` for the Blender relief, three keys crossfaded by `common::VirtualLight`; radial and linear `Gradient`s; `Shape::arc`, `Shape::Line` chains (`band`) for the walls and the plasma ribbon; `Shape::Polygon` for jets and floor; `SegmentedBar` rows for the halftone (`Geom::wedge_row`); `Spring::update_tracking`, `Spring`, `Smoothed`, `Hysteresis`; one `LayerOptions::bloom()` layer; the speed drawn after it, crisp.
- `common/`: `common::label::logo_zone`, `common::bezel::level_alpha` with `housing::shown`, `common::VirtualLight`; `review::sequence_frame` drives the motion check.
- Not used, with reasons in RESEARCH.md: `TabularSpeed`, `micro_label`, `HeroGear` (the gear rolls in a three-gear strip), `ShiftLights` (no strip), `TachArc`, `GBall`; no optical glass, fluid or mesh pass. `common::ribbon::PathRibbon` is not in the KPR3 list (closing KPR finding).
- Perf lesson from this dash (HANDOVER.md): a polygon costs its point count on every pixel of its box, so the walls and ribbons became chains of butt-ended tapered lines and the plate draws cover only the relief's extent.

## Assets

- Pre-build kit ([manifest](../../../../../assets/clusters/amg_mbux_supersport/prebuild/manifest.json)): `fire_jet_band` (kept, the jet's glow body at low strength), `horizon_haze` (kept, fog at the tunnel's end), `fuse_sparks` (passed at 1:1, not used: sparks are primitives), `fuse_line` and `flame_front_loop` (rejected at 1:1: the real line is a smooth plasma ribbon and the wall a smooth arc), `blue_perforated_panel` (master only). Deferred to the thread: the halftone dots, ribs and scales, procedural.
- Recipe: [amg_mbux_supersport.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_supersport.rs) is empty on `main`; the branch's recipe makes the ComfyUI hills (`sdxl_plate.json`, screened into the halftone) and the Blender tunnel relief through the hero library (`Scene`, `Frame::envelope(&frame::COCKPIT)`, `mat::anodised`/`brushed`/`polished`, `Part::extrude`). It also writes `tunnel_ao.png`, which the dash does not load.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters amg_mbux_supersport build --set amg_mbux_supersport`; the kit: `cargo run --release -p asset-forge -- --lane cloud prebuild amg_mbux_supersport`. Queue each with `gpu-lock run --lane cloud`.
- Masters (HANDOVER.md): `hills_raw.png` (6144×2560 SDXL panorama), `hero_amg_mbux_supersport_tunnel\` (beauty 0..2 at 2880×1120, normal, height, depth, AO), `board_v1..v3\`, `prebuild\`, `references\`. They go to `D:\FH6\dashes\amg_mbux_supersport\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\amg_mbux_supersport\` is the fallback. The Drive set is mixed (panel 47): tidy it and list it in the handover.
- Cloud spend: not recorded yet; add `asset-forge cloud spend` and `cloud down` to the handover.

## Penpot

Page `07 · AmgMbuxSupersport` (`347e5ae2-9e0b-80b1-8009-039ab96ca3ef`) in the master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`. IDs as the branch's `README.md` and `HANDOVER.md` record them:

| Board | ID |
|---|---|
| v1 · 01 idle / 02 / 03 / 04 / 05 motion notes | `347e5ae2-9e0b-80b1-8009-039d00b23109`, `…039d3565c1ab`, `…039d38b57107`, `…039d3c31af94`, `…039d8eb1d71c` |
| v2 · 01 / 02 / 03 / 04 | `347e5ae2-9e0b-80b1-8009-03a02ede3ed6`, `…03a0327b599f`, `…03a03648412d`, `…03a03a859dc7` |
| v3 · 01 / 02 / 03 / 04 | `347e5ae2-9e0b-80b1-8009-03a8ee595be1`, `…03a8f3c502fe`, `…03a8f93273e6`, `…03a8ff2f2124` |
| v4 · 01 idle | `10456061-031e-800e-8009-04d5feb30265` |
| v4 · 02 mid cruise | `10456061-031e-800e-8009-04d605004fda` |
| v4 · 03 redline | `10456061-031e-800e-8009-04d60ff30bbb` |
| v4 · 04 drift braking | `10456061-031e-800e-8009-04d61b2b1971` |
| v4 · 05 motion and signature moments | `10456061-031e-800e-8009-04d6ceaee8d1` |
| v5 · 01 idle | `545af598-83ec-8012-8009-0652c4b5b9e9` |
| v5 · 02 / 03 / 04 | recorded in HANDOVER.md only as suffixes `…06527b952450`, `…0652d581089b`, `…0652ec434f48` |

How to write: [PENPOT.md](../../../../../docs/design/PENPOT.md). On 2026-12-01 only the 03 board of v5 was saved as a PNG; the thread started exporting the rest after the Penpot writers came back that day, and whether all of them landed is not recorded. Export every board to `D:\FH6\dashes\amg_mbux_supersport\boards\`.

## Review commands

Run from the repo root of the branch worktree. `VR="cargo run --release -p visual-review --"`.

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AmgMbuxSupersport` | `gpu.lock` (local card) through `gpu-lock run`; the build through `--lane build` |
| `$VR glance mockups/AmgMbuxSupersport/<state>_cockpit.png --anchor cockpit` with zones for gear, speed, torque, power, the red gate, `M`, "x1000/min", "MODEL" | none (CPU) |
| `$VR probe` on the floor (chroma and hue against the photos) and on each label | none |
| `$VR sheet` of `D:\FH6\dashes\amg_mbux_supersport\research\references\gt63_c192_supersport_idle_01.jpg` (and the SL 63 photo) beside `02_mid_cruise.png@cockpit`, both orders, plus `--blur 8` | none |
| `$VR tiles … --zoom 3` on the tunnel wall and rim (are the materials nameable) | none |
| `$VR flash mockups/AmgMbuxSupersport/sequence --frames 30-41`, `$VR motion mockups/AmgMbuxSupersport/sequence` (wall bounce, gear strip) | none |
| `$VR static` over the four states and the sequence; `$VR stretch`; `$VR cvd` | none |
| `$VR blind mockups/AmgMbuxSupersport --seed <n> --anchor cockpit --mask <logo zone>` | none |
| `$VR sheet` beside `AmgMbuxSuperscreen` and every finished AMG dash | none |
| `cargo test -p fh6-clusters amg_mbux_supersport` (twice, no golden rewrite) | `--lane build` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_supersport` on lavapipe in WSL; the local Vulkan switch is never committed and is undone after | the WSL run (queued through `gpu-lock` by this thread as "lavapipe goldens amg_mbux_supersport") |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| live bench: `mock-udp --scenario bmw_m4_cs` + `FH6_WheelDash --demo --cluster AmgMbuxSupersport --stats --bench-seconds 60 --bench-out mockups/AmgMbuxSupersport/live_bench.md`, a scaffold baseline, and the `parked` scenario | `gpu.lock`; tell TJX first, it draws on the main display |
| `preview-export --osd` (carousel, brand logo on car change, custom name, the `AmgMbuxSupersportCentre` option) | `gpu.lock` |

View: cockpit only.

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
