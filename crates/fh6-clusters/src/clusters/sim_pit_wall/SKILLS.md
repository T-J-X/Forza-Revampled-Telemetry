# SimPitWall: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the Motorsport line (exact data, strict grid, real shift-light behaviour, nothing decorative), the 35% cap on rank 4 |
| 1. R&D | web search, the built-in browser | Measure the i2 dark scheme from `D:\FH6\dashes\sim_pit_wall\references\ref_01` to `ref_05` (plot colour, grid colour and weight, channel palette, UI font, tabular figures); watch the HP Academy g-g videos; compare ATLAS and Pi Toolbox screenshots (RESEARCH.md §9 item 10) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the four kit items, `blue_noise_128.png`, the fonts, `common::gball`, `common::race`, `common::shift` |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Board the strict grid: gear, speed, LED row, rev bar over the curve, g-g diagram, channel table; the envelope growth and the landing marker; the empty-curve first pull |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Etched anti-glare cover glass macro, 4096² seamless (LIBRARY GAP), raw-material prompt |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The anodised frame-edge strip at three light azimuths (LIBRARY GAP); the LED carrier from `carbon_twill_carrier`; lit LEDs at the swing keys if they must swing |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render against `ref_01` and `ref_05`; the Motorsport sibling sheet |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Fixed arrays for the envelope `[f32; 24]`, the curve `[f32; 48]`, the trail and the lap delta `[f32; 1024]`; growth gates |
| 7. Verify | `rust-testing`, `gpu-lock` | The §4 tests; hostile telemetry (6 g spikes); goldens on WSL lavapipe |
| 8. Product page | `preview-export` | `mockups/SimPitWall/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures: acceleration (not felt force) on the g-g, band width, tyre circles and Δ BEST gated by check C |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3B |

## Reuse from the kit and common/

- `common::gball` (GBall: rings at 0.5, 1.0, 1.5 g) as the base of the g-g diagram, with this dash's 24-sector envelope, trail and engineer's axis convention added.
- `common::race` (alarm lamps and data tiles) for the channel table's tiles and alignment; `common::shift` for the 14 LEDs and their strobe; `common::hero_gear`; `common::speed`; `common::tach` (`bar`) for the rev bar; `common::label` for labels, `MAX` tags and LogoZone.
- `fh6_kit::shape` (polylines of at most 8 segments for the curve and envelope), `fh6_kit::Hysteresis`, `fh6_kit::stack_str` for allocation-free figures; `Signals` (`g_lat`, `g_long`, `shift_rpm`, `unit`, `power_unit`).
- `assets/glass/blue_noise_128.png` ([file](../../../../../assets/glass/blue_noise_128.png)) to dither the trail fade.
- `housing.rs`, `review.rs`.
- Kit lacks (RESEARCH.md §8, LIBRARY GAP lines): the anodised frame-edge profile strip; a bespoke ComfyUI anti-glare cover-glass texture; lit LEDs at the swing keys (only if needed).

## Assets

- Pre-build kit ([manifest.json](../../../../../assets/clusters/sim_pit_wall/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): `carbon_twill_carrier` (Blender tile, the LED carrier), `shift_led_32_off` and `_on` (40 px caps, the same design as `SimInputTrace`'s), `antiglare_matte_grain` (computed micro-grain, luminance modulation of 4% at most).
- Recipe: [sim_pit_wall.rs](../../../../../tools/asset-forge/src/recipes/sim_pit_wall.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters sim_pit_wall build --set sim_pit_wall`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild sim_pit_wall`
- Brief's Phase 6 line: Blender for the LED row in a machined carrier and thin anodised frame edges with three light azimuths; ComfyUI for the anti-glare matrix and a carbon surface for the carrier; MSDF atlases for Saira Condensed 600 and 800, Chakra Petch 500 and Titillium Web 600; a procedural fallback for every part.
- Masters go to `D:\FH6\dashes\sim_pit_wall\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · SimPitWall` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: not recorded. Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\sim_pit_wall\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build SimPitWall dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster SimPitWall` (cockpit) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters sim_pit_wall` | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images sim_pit_wall` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)) | build lane |
| `cargo test -p fh6-clusters --test dash_gates` (hostile telemetry, warm-frame allocation) | build lane only |
| `cargo run --release -p visual-review -- glance mockups/SimPitWall/02_mid_cruise_cockpit.png --anchor cockpit --zone gear:-110,-180,220,240` (gear cap 200 at (0, −60); add speed and table zones from the board's `Geom`) | build lane |
| `cargo run --release -p visual-review -- sheet D:/FH6/dashes/sim_pit_wall/references/ref_05_i2_rfactor_2_workspace.jpg mockups/SimPitWall/02_mid_cruise.png@cockpit --labels "real\|render" --out mockups/SimPitWall/review/real_vs_render.png` | build lane |
| `cargo run --release -p visual-review -- flash mockups/SimPitWall/sequence --frames 30-41` (only the LED row) | build lane |
| `cargo run --release -p visual-review -- static mockups/SimPitWall/01_idle.png mockups/SimPitWall/02_mid_cruise.png mockups/SimPitWall/03_redline_strobe.png mockups/SimPitWall/04_drift_braking.png mockups/SimPitWall/sequence` (grid, rings and labels under 0.20) | build lane |
| `cargo run --release -p visual-review -- probe mockups/SimPitWall/02_mid_cruise.png --anchor cockpit` with the table's region from the board (rank 4 under 35%) | build lane |
| `cargo run --release -p visual-review -- cvd mockups/SimPitWall/04_drift_braking.png` (growth shown by line weight and tag, not colour alone) | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` with `FH6_WheelDash -- --demo --cluster SimPitWall --stats --bench-seconds 60 --bench-out mockups/SimPitWall/live_bench.md`, and once with `--scenario parked` | build lane, then `gpu.lock`; tell TJX first |

Worked forms of every `visual-review` command: [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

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

## Motion plan

Every part that moves on board r5b, one row each (`instrument-motion`, IM1). [session.rs](session.rs) advances all of it once a frame; the movers are in [motion.rs](motion.rs), [revs.rs](revs.rs), [curve.rs](curve.rs), [gg.rs](gg.rs) and [channels.rs](channels.rs), with no `Painter` in any of them. "Token" is the `motion` block of `data/design_tokens.json`. A constant marked **choice** has no source outside this dash.

| What moves | Driven by | Model and constants | Drawn | Fixed to it, and where it rests |
|---|---|---|---|---|
| **Lit pipe and the curve's fill** | raw `rpm` | none: light has no inertia | live | end at the revs on their own frame |
| **Rev arm** (hairline, index, two rods, carriage rail) | `rpm`, `rpm_rate` | token `needle`: 0.070 s, ζ 0.75, feed-forward, with the three rules of `instrument-motion` section 3: rests on the peak of a bounce under 200 rpm for 0.1 s, then sinks at 400 rpm/s; no feed-forward for 0.15 s after a gear change; never past the data, on any frame | sprite `arm`, live shadow and hairline | the pen's carriage and the rpm flag ride on it; rests at the revs |
| **Power pen** on the arm | `power` | first order, 0.06 s (`valkyrie_lmp1` has 0.10 s), and at most the whole axis in 0.2 s, a servo's top speed (**choice**, asked for by Lead · Design on r5). On the limiter it stands at the pull's power for 0.6 s, then sinks by half of it each second (**choice**) | sprite `pen`, live shadow | parks with its lower edge above the pipe at zero power |
| **g-g slide and pen** | `g_lat`, `g_long` from `Signals` (already smoothed 60 ms) | none of its own. On the limiter only the fore and aft surge is calmed, 0.25 s, let go over 0.2 s (**choice**) | sprites `slide` and `tip`, live shadows | the slide takes the pen's x, the tip its x and y, both from one value |
| **Pen's trail** | the pen, looked at every 1/64 s | the last 32 points, half a second (B9) | live line | runs out while the pen stands |
| **Dots on the paper** | the pen, when it comes to a place without a dot (0.0325 of the scale from every other) | whole on their frame; a place visited again takes the new speed's colour. The paper keeps the last 256 places, and the 16 longest unvisited fade before they are dropped | live rings | stay until the car changes |
| **Held edge** (24 directions) | three samples in a row, on their own packets, that reach it | moves out at once, never in; the grown edge and its tag are steady for 1.5 s (brief), then fade in 0.15 s | live | stays |
| **Scale of the g-g and of the power axis** | an edge past 1.9 g; a peak over the axis | first order, 0.08 s (**choice**) | live | steps, then stands |
| **Landing marker and its flag** | an upshift, at the rpm the new gear lands on | whole on its frame, steady for 1.5 s (research G-A), fades in 0.15 s; the flag fades over the last 8 px when the arm comes over it | live | gone after 1.65 s |
| **Limiter's segment** | `on_limiter` | `Strobe::LIMITER`, 10 Hz, half on, lit on its first frame, at most 40 px; the driver's `limiter_style` turns it into a breath or a steady light | live | dark red zone |
| **Rest of the limiter's look** (grey pipe and fill) | `limiter_held` | the kit's hold: on with the limiter and for 0.5 s after it, ended at once by a gear change | live | |
| **Rev stages** | `rpm` over the shares of `shift_rpm` | on their own frame; let go 120 rpm lower | live | |
| **Shift cursors beside the gear** | the shift stage | on and off on their own frame, steady | live | |
| **Gear** | `gear` | `HeroGear`: the token `gearChange`, whole on its first frame | live | |
| **Speed** | `speed` | `TabularSpeed`: moves for 0.6 | live | |
| **Report and figures** | their channels | held for a step (0.02 g, 3 hp or 1%, 0.2 psi) and at most ten times a second | live | |
| **rpm flag** | the arm | in tens, moves for 50 rpm; changes sides of the arm once, near the ruler's end | live | |
| **Light on the metal** | `g_lat` | `VirtualLight`: −135°, up to 25° to a side, 0.150 s | three renders of each part, cross-faded; the shadows fall 1.28 px for each px of height, away from the light | |

**There is no start-up sweep.** A recorder's pens stand where the car is, so nothing sweeps on the first frame, for another car, after a gap of 0.09 s or when `race_on` changes: every mover is put on the live value.

**What has been tested without a GPU:** the arm, the pens, the strip and the recorder at 60, 120 and 144 Hz where a rate matters, and with the review sequences; the test names are in each module.
