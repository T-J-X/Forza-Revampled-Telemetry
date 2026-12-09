# HopfFibration: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step (CLUSTER_PROMPT.md) | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: a woven torus of solid-looking rings, still at idle, never brighter than 35% of the gear. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Confirm the benchmark image (tubes, colour by base point, base-sphere inset, light ground); open the "not opened" leads (Penrose and Rindler, arXiv:0808.3089, 3D-XplorMath); add the DGM15 pre-flight charts and the five-golden notes. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit of its own; the `liquid_glass` studio plate (PREBUILD.md); `jewel_lamp_28_off` / `_on` (HakosukaS20) or `shift_led_32_*` for the lamps. |
| 2. Penpot | `penpot` MCP; `driver-glance-and-motion-audit` | Page `07 · HopfFibration`: the torus thin, fat and leaning (brief); lamps at y −300; gear at (0, −180); speed at (+260, −180); felt-force number at (−260, −180); figure box 720×330 at (0, +70); the fixed rim ellipse. AHP11 for the logo zone. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The dim studio band the rings catch (LIBRARY GAP 2): 4096×1024 seamless softbox and floor at no more than 3% luminance; raw-material prompt only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The glossy tube cross-section lookup (LIBRARY GAP 3), 256×64, rest key and two G-swing keys; fallback a 512 px tube matcap if `Paint::Image` cannot map across a stroke. |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Ask "made, not plotted?" against the benchmark; `visual-review sheet` against every finished Abstract dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | 16 rings × 48 points on the CPU, the turn, the projection, the 25° camera; 2-segment chunks sorted far to near, each drawn twice (black edge, then light). |
| 7. Verify | `rust-testing` | Unit tests of RESEARCH.md §4 "Values for the unit tests"; GPU time against the brief's estimate of 0.2 ms. |
| 8. Product page | `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures of RESEARCH.md §9: zoom policy, chunk size, swell direction, turn lift, projection. |
| 10. Closing review and panel | all review skills above, `kit-and-prebuild-reuse-gate` (KPR1 to KPR9), `design:accessibility-review`, `rust-review`; six panel agents and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Hat 3C for `hmi-design-director`. |

## Reuse from the kit and common/

- `fh6_kit::Painter` with `Shape::Polyline` in 2-segment chunks (RESEARCH.md §4: correct over and under at every crossing tested, and cheaper than 8-segment chunks); scene limits `MAX_INSTANCES` and `MAX_POINTS` 16,384 hold the 384 instances and 2,304 points per pass.
- `fh6_kit::math` and `fh6_kit::perspective`: the 25° orthographic camera and the 4 px per g near-far parallax.
- `fh6_kit::anim`: springs `ribbon` (θ), `gBall` (tilt), `snap` (the 300 ms slide), `default` (start-up).
- `fh6_kit::palette`: the hue ramp from primary, secondary and accent for ring hue by φ.
- `fh6_kit::Hysteresis`: lamps and speed digits.
- `common::shift` (`ShiftLights`) for the ten lamps; `common::tach` (`arc`) for the fixed rim arc; `common::speed`, `common::hero_gear`, `common::label`, `common::type_sets`.
- `common::gball`: for the optional rank-5 base sphere (RESEARCH.md §5 recommends one showing the actual circle and sixteen dots).
- The kit lacks a way to map an image across a stroke's width if `Paint::Image` cannot (RESEARCH.md §8, LIBRARY GAP 3).

## Assets

- Pre-build kit: none of its own; [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md) says it reuses the existing `liquid_glass` studio plate (seed 77203).
- Recipe: [recipes/hopf_fibration.rs](../../../../../tools/asset-forge/src/recipes/hopf_fibration.rs), an empty stub.
- Build command: `cargo run --release -p asset-forge -- --lane cloud --masters hopf_fibration build --set hopf_fibration` (under `gpu-lock run --lane cloud`).
- ComfyUI: the dim studio band (brief: "the dim studio it catches"), the dash's bespoke ComfyUI asset.
- Blender: the glossy tube cross-section lookup, the bespoke Blender asset the asset rules require although the brief says "Blender: none".
- Computed: the soft glow sprite for the near side of a ring (512 px master, 128 px runtime), a computed Gaussian with a halo instead of ComfyUI (LIBRARY GAP 1).
- MSDF atlases for Exo 2 300 and 800 and Barlow Semi Condensed 500 (fonts are in `assets/fonts/`).
- Masters go to `D:\FH6\dashes\hopf_fibration\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · HopfFibration` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet).
- Board exports go to `D:\FH6\dashes\hopf_fibration\boards\`.

## Review commands

Thread name: `Build HopfFibration dash`. `GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`.

| Command | Lock |
|---|---|
| `$GL run --lane build --thread "Build HopfFibration dash" --job "build preview-export" -- cargo build --release -p preview-export` | build lane |
| `$GL run --thread "Build HopfFibration dash" --job "renders" -- cargo run --release -p preview-export -- --cluster HopfFibration` | `gpu.lock` |
| `cargo run --release -p visual-review -- tiles mockups/HopfFibration/02_mid_cruise_cockpit.png` and a `--zoom 3` region on the figure (over-and-under at the crossings) | none (CPU) |
| `cargo run --release -p visual-review -- glance` on each state's `_cockpit.png` with `--anchor cockpit` and `--zone` boxes round the gear and the speed from the `Geom` table | none |
| `cargo run --release -p visual-review -- stretch mockups/HopfFibration/02_mid_cruise.png --view cockpit` (far strands near black on WOLED) | none |
| `cargo run --release -p visual-review -- motion mockups/HopfFibration/sequence` (still at idle, slide on the gear change) and `flash mockups/HopfFibration/sequence --frames 30-41` | none |
| `cargo run --release -p visual-review -- static` over the four states and `sequence` | none |
| `cargo run --release -p visual-review -- cvd mockups/HopfFibration/03_redline_strobe.png` | none |
| `$GL run --lane build --thread "Build HopfFibration dash" --job "tests" -- cargo test -p fh6-clusters hopf_fibration --no-run`, then the same `cargo test` under `$GL run` | build lane, then `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters hopf_fibration` on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)), then twice without a rewrite | WSL lavapipe only |
| `$GL run --lane build --thread "Build HopfFibration dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Live bench with `mock-udp --scenario bmw_m4_cs` and `--bench-out mockups/HopfFibration/live_bench.md`; scaffold baseline; parked scenario | `gpu.lock`; tell TJX first |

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
