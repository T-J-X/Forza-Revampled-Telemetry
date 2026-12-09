# VisionSpatialGlass: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lane rules (section 5); the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps to skills.

## By step

| Step (CLUSTER_PROMPT.md) | Skills, agents, MCP tools | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, `apple-design`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | The `LiquidGlass` goldens are the benchmark for optical glass; read the pilot's `RESEARCH.md` §2 and §4 and [optics.md](../../../../../docs/specs/optics.md) before touching glass. Freeze expectations (the F1 to F15 list in HANDOVER.md is the template). |
| 1. R&D on the web | web search, the built-in browser, `research-scout-lead` | Start from [RESEARCH.md](RESEARCH.md). Fetch the frames still wanted (§10.2): WWDC25 219 at 7:20 and 16:50, the HIG Windows bottom-ornament figure, WWDC23 10076's eye-focus highlight; the panel called R2 a weak lensing reference (D15, R5). Re-derive the maths row's slab-shift values from optics.md §4 and §5. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Write the inventory into RESEARCH.md before any board change (KPR1 to KPR3 were no). The dash has no pre-build kit; `PREBUILD.md` lists it as procedural only. |
| 2. Penpot | the `penpot` MCP, `driver-glance-and-motion-audit`, `automotive-hardware-parity` AHP11 | Page `07 · VisionSpatialGlass`. Open board items: the speed's place and the idle "0" (D2, D3, H3), the puck over the pane (D6, V19), "RPM ×1000" crossed by rings (D12), the mirrored double rpm scale (audit, H6), the logo zone inside the right wing (audit), the corner rails (audit, D19), the wings' contents in perspective (D14). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` KPR1, KPR4, KPR5, KPR8, KPR9; `comfyui-hero-textures` | Glass family: environment, caustic and normal maps only, never a texture inside the glass. The cabin panorama (seed 102_203) has invented lettering and an emblem in its raw master (KPR9): re-prompt with "text", "logo", "gauges" and "emblem" in the negative and check the raw tile at 1:1. |
| 4. Blender | `kit-and-prebuild-reuse-gate` KPR4, KPR5; `blender-hero-assets` | The cabin lit in the Liquid Glass family's Blender studio (seed 102_301) gives `cabin_env.png`; the panel called it a token that the family studio dominates (T3). |
| Masters | `asset-forge --masters vision_spatial_glass` | Masters to `D:\FH6\dashes\vision_spatial_glass\masters\`; Google Drive is the fallback. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, DC lines of the three audits, `design:design-critique` | The 28 Nov check was "go with changes", carried by TJX's "on path to being insane". A rework runs a new one with R1 and R2. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The zone table (`Geom`) at the top of `mod.rs`; all glass in one `LayerOptions::glass(0.0)` layer; numerals under the untilted pane. |
| 7. Verify | `rust-testing`, `gpu-lock` | See "Review commands". |
| 8. Product page | `preview-export` | `mockups/VisionSpatialGlass/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Add to [HANDOVER.md](HANDOVER.md); never rewrite its records. |
| 10. Closing review and panel | the V1 to V26 checklist (V19 for glass), the four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; agents `hmi-design-director` (hat 3A), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | Include a `visual-review sheet` against every finished Apple Vision dash and `LiquidGlass`. |

## Reuse from the kit and common/

Already used (HANDOVER "Review findings", KPR answers):
- `fh6-kit`: `OpticalGlass` pieces (tapered `Outline::Capsule` wings, pane, puck, blade dome), bloom layers, `Hysteresis`, springs and `Smoothed`, `Color::intensity` dimming, `SignalSmoother`.
- `common/`: `HeroGear`, `TabularSpeed`, `ShiftLights`, `LimiterCue`, `VirtualLight`; the Liquid Glass family's `studio_glass`, `aim_studio` and `load_studio`.
- `housing.rs` is not used (no housing); `review.rs` for states and the sequence.
- `RESUME_DT` (0.09 s) resume on show, as PorscheAnalog does; AmgMbuxSuperscreen later ported the same rule.

Copied rather than shared (HANDOVER "Requests for shared code"): `Strip` (the 15-pod strobed strip on a clock from the shift point), `static_ink` and `backlash` from `liquid_glass/mod.rs`; the recipe's cube-map helpers from `recipes/liquid_glass.rs`. Move them to `common/` and `pub(crate)` family helpers.

What the kit lacks (research and panel):
- A quadrilateral glass outline: the kit has circle, capsule and arc, so the homography wings became tapered capsules (RESEARCH §7, §9).
- A per-piece rim-light gain for a glint through the glass: the Z-hop glints are painted strokes (D4, OOP3).
- One material across a smooth union of different glass pieces: no liquid fusion (D10).
- Clean sampling at a steep bevel: the pane's outer bevel aliases to a stipple with single green pixels at 6x (T7, AHP12).
- `ShiftLights` releasing at once after an upshift (H2: higher stages show for 3 frames).
- A GPU timer for the idle-dimmed frame (OOP9).

## Assets

- No pre-build kit: `PREBUILD.md` lists this dash as procedural only by its brief.
- Recipe [recipes/vision_spatial_glass.rs](../../../../../tools/asset-forge/src/recipes/vision_spatial_glass.rs): a ComfyUI cabin panorama lit in the family's Blender studio, encoded as the environment map `cabin_env.png`, blurred 6 px, lit at 0.30, the 44° round the viewer cleared. Its plate cache key hashes only the first graph and a tag, and can fall back to a constant key (T5, S10).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters vision_spatial_glass build --set vision_spatial_glass` in a `gpu-lock run --lane cloud` job; `cloud down` after the batch, and record the spend (closing line 34 was no: no spend line for this dash).
- Work the reviews call for: a better cabin or sky environment plate (T3), a clean SDXL master (T4). Masters go to `D:\FH6\dashes\vision_spatial_glass\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\vision_spatial_glass\` is the fallback.

## Penpot

- Page `07 · VisionSpatialGlass` (`347e5ae2-9e0b-80b1-8009-03925c3ac4cb`) in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Board v5 (the build): 01 idle `832d0cea-d688-8052-8009-04d6a323fca1`, 02 mid cruise `…04d6bf308168`, 03 redline strobe `…04d71b33a4d1`, 04 drift braking `…04d73fdb2901`, 05 what changed from v4 `…04d86174e27c` (ids start `832d0cea-d688-8052-8009-`). Board v4 and the earlier boards (motion notes, ideas, gear placement, gear change) are listed in [README.md](README.md) and HANDOVER.md.
- Export the boards to `D:\FH6\dashes\vision_spatial_glass\boards\` (empty on 2026-12-01); the thread's exports are in `mockups/VisionSpatialGlass/board/`.

## Review commands

Run from the repo root with this thread's name in every `gpu-lock` call.

| Command | Lane |
|---|---|
| `cargo build --release -p preview-export`, then `cargo run --release -p preview-export -- --cluster VisionSpatialGlass` (four states, cockpit, 60-frame sequence, `index.html`) | build lane, then `gpu.lock` |
| `cargo run --release -p visual-review -- glance mockups/VisionSpatialGlass/<state>_cockpit.png --anchor cockpit --zone gear:-120,-150,240,280 --zone speed:-140,-228,190,104 --zone pods:-525,-316,1050,52:3 --zone ribbon:320,12,350,36:3` (the closing round's zones) | build lane (CPU tool) |
| `visual-review flash mockups/VisionSpatialGlass/sequence --frames 30-41`, `motion`, `static` (four states, frames 10 to 59), `stretch`, `cvd` on `03` and `04`, `tiles --zoom 3` on the pane's bevel and the puck over the pane, `blind`, `sheet` of the upshift frames 39 to 50, `sheet` against R1, R2, `LiquidGlass` and the Apple Vision siblings | build lane |
| `cargo test -p fh6-clusters vision_spatial_glass` (12 unit tests at the merge) | build with `--no-run` under the build lane, run under `gpu.lock` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Goldens: `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters vision_spatial_glass` on WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)), then twice without it | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` and `--scenario parked`, `fh6-app --bin FH6_WheelDash -- --demo --cluster VisionSpatialGlass --stats --bench-seconds 60 --bench-out mockups/VisionSpatialGlass/live_bench.md`, and a scaffold dash for the baseline | `gpu.lock` |

Views: cockpit only.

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
