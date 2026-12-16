# HyperbolicTiles: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step (CLUSTER_PROMPT.md) | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: two discs, the same tiles in both, still at idle, sliding exactly under the felt force, never two dials. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Check on Dunham's fig. 2 whether Circle Limit IV is centred on a feet point or a wing-tip vertex (B6, unconfirmed); open the Circle Limit II and III records; read Coxeter 1957 and 1979 directly if reachable; re-read arXiv 2309.10844 and the Poincaré disc page; settle the sign of the slide (with the felt force, recommended). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | The kit: `disc_rim_ring_400` and `etched_glass_grain`; the 28 px `hakosuka_s20` lamps fight a mathematical dash (RESEARCH.md §8). |
| 2. Penpot | `penpot` MCP; `driver-glance-and-motion-audit` | Page `07 · HyperbolicTiles`: both discs at rest, at 0.5 g, at 1 g and at the 1.8 limit in fourth gear ({6,4}, the benchmark's tiling); the brief asks for rest and 1 g at least. AHP11. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Etched or acid-frosted glass macro with faint concentric lathe marks (LIBRARY GAP 1), raw material only, vetted at 1:1, at most 4% modulation. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The kit's `disc_rim_ring_400` (rest key −135°, swing −160° and −110°); ten 28 px clear neutral lamp lenses, off and on (LIBRARY GAP 2). |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Against Dunham's Circle Limit IV rendition with {6,4} superimposed; `visual-review sheet` against every finished Abstract dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Möbius matrices composed in f64 on the CPU, renormalised to determinant 1; one `Shape::Arc` per Poincaré edge, `Shape::Line` for diameters and every Klein edge. |
| 7. Verify | `rust-testing` | Unit tests of RESEARCH.md §4; GPU about 0.25 ms (the pre-research estimates well under 0.1 ms). |
| 8. Product page | `preview-export` | Name the two disc models; describe the prints, never reproduce them. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures of RESEARCH.md §9 (cut radius, shared tiles, slide direction, ease, colouring). |
| 10. Closing review and panel | all review skills above, `kit-and-prebuild-reuse-gate` (KPR1 to KPR9), `design:accessibility-review`, `rust-review`; six panel agents and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Hat 3C for `hmi-design-director`. |

## Reuse from the kit and common/

- `fh6_kit::shape` (`Shape::Arc`, `Shape::Line` with `width_a` and `width_b` for tapered edges; the stroke draws lines under 1 px at 1 px with coverage scaled by width) and `fh6_kit::math` for the complex Möbius maths.
- `fh6_kit::anim`: a 250 ms critically damped spring on a for landings, and the slew limit of 4 units per second on t (RESEARCH.md §6).
- `fh6_kit::palette` for a hue ramp by edge direction class, if the board keeps one.
- `fh6_kit::Hysteresis`: rim arcs (one-tick) and the speed digits.
- `common::shift` (`ShiftLights`) for the ten lamps; `common::tach` (`arc`) for the mirrored 270° rim arcs; `common::speed`, `common::hero_gear`, `common::label` (the two model labels and the logo zone), `common::type_sets`.
- `crate::housing`: the machined rims are the dash's hardware; respect `housing::shown` if the board treats them as housing.

## Assets

- Pre-build kit (PREBUILD.md #72):
  - Sprite `disc_rim_ring_400` (Blender, 416 px at 1:1, 832 px master; rest key −135°, swing keys −160° and −110°): the 400 px thin machined rim (8 px width proposed), one render mirrored for both discs.
  - Computed `etched_glass_grain` (4096² master, seed 720001, Worley soft bumps of 14 px cells, luminance 0.5 ± 0.03): the labelled sparkle map on the two disc faces; masters only, the dash downsizes it.
- Recipe: [recipes/hyperbolic_tiles.rs](../../../../../tools/asset-forge/src/recipes/hyperbolic_tiles.rs), an empty stub.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters hyperbolic_tiles build --set hyperbolic_tiles`, and `cargo run --release -p asset-forge -- --lane cloud prebuild hyperbolic_tiles` for the kit (both under `gpu-lock run --lane cloud`).
- ComfyUI: the etched-glass macro, 4096² seamless, the dash's bespoke ComfyUI asset (the pre-build grain came out computed).
- Blender: the kit rim is the bespoke Blender asset; the ten 28 px lamp lenses are a gap.
- The brief's Phase 6 line also names MSDF atlases for Exo 2 300 and 800 and Barlow Semi Condensed 500.
- Masters go to `D:\FH6\dashes\hyperbolic_tiles\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · HyperbolicTiles` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet).
- Board exports go to `D:\FH6\dashes\hyperbolic_tiles\boards\`.

## Review commands

Thread name: `Build HyperbolicTiles dash`. `GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`.

| Command | Lock |
|---|---|
| `$GL run --lane build --thread "Build HyperbolicTiles dash" --job "build preview-export" -- cargo build --release -p preview-export` | build lane |
| `$GL run --thread "Build HyperbolicTiles dash" --job "renders" -- cargo run --release -p preview-export -- --cluster HyperbolicTiles` | `gpu.lock` |
| `cargo run --release -p visual-review -- tiles mockups/HyperbolicTiles/02_mid_cruise_cockpit.png` and a `--zoom 3` region on each disc's rim band (shimmer, slivers in Klein's disc, the machined rim for AHP12) | none (CPU) |
| `cargo run --release -p visual-review -- glance` on each state's `_cockpit.png` with `--anchor cockpit` and `--zone` boxes round the gear and the speed from the `Geom` table | none |
| `cargo run --release -p visual-review -- stretch mockups/HyperbolicTiles/02_mid_cruise.png --view cockpit` (the 2.8 to 3.2 fade to black) | none |
| `cargo run --release -p visual-review -- motion mockups/HyperbolicTiles/sequence` (still at idle; no drift or turn) and `flash mockups/HyperbolicTiles/sequence --frames 30-41` | none |
| `cargo run --release -p visual-review -- static` over the four states and `sequence` (the rims and labels) | none |
| `cargo run --release -p visual-review -- cvd mockups/HyperbolicTiles/03_redline_strobe.png` | none |
| `$GL run --lane build --thread "Build HyperbolicTiles dash" --job "tests" -- cargo test -p fh6-clusters hyperbolic_tiles --no-run`, then the same `cargo test` under `$GL run` | build lane, then `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters hyperbolic_tiles` on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)), then twice without a rewrite | WSL lavapipe only |
| `$GL run --lane build --thread "Build HyperbolicTiles dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Live bench with `mock-udp --scenario bmw_m4_cs` and `--bench-out mockups/HyperbolicTiles/live_bench.md`; scaffold baseline; parked scenario | `gpu.lock`; tell TJX first |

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
