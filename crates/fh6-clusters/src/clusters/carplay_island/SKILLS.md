# CarplayIsland: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for CarplayIsland |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Liquid Glass family spec, the Apple Vision "A render must show" line and the `LiquidGlass` goldens before opening any render |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional fan-out) | Check RESEARCH.md R1 to R17 against their sources; fetch refs 01, 05 to 08 and 12 if Drive lacks them (`D:\FH6\dashes\carplay_island\references\` already holds the Apple and Aston images); measure the dial diameter to gap ratio from ref 01; read the Aston press release and the 2026 maker list that the budget skipped; record the `AmgMbuxClassic` sibling check (DGM11) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit of its own; reuse the `liquid_glass` studio plate (seed 77203) and record the inventory below in RESEARCH.md |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | Board the three depths, the island at rest, mid-stretch and full, the four states, the motion notes and the sibling sheet against `AmgMbuxClassic`; island top edge at y −310 sits 10 px inside the envelope |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The bespoke cyclorama plate of RESEARCH.md §8 (dark cabin at night with a few warm practical lights, 4096 × 2048, seamless); describe the raw scene only, never gauges or dials |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The bespoke studio environment of RESEARCH.md §8: one long thin horizontal key strip so the island's whole top rim mirrors one continuous line at every width, plus the horizon ring; octahedral 4096² and six cube faces |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Glass optics from [optics.md](../../../../../docs/specs/optics.md) §2 (smooth union), §3 (Fresnel), §4 (rim refraction, 1.46 b), §6 (absorption), §7 (the G-driven studio light) |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns`, `instrument-motion` | `geom.rs` per the board; the motion plan below |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Unit tests for the maths row; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)) |
| 8. Product page | none | `mockups/CarplayIsland/index.html` from `preview-export` |
| 9. Handover | none | `HANDOVER.md` from `program/HANDOVER_TEMPLATE.md`; departures from RESEARCH.md §1.2 and §9 |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3A), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | The panel brief is in [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md); every seat reads `panel-context.md` and `tjx-verdicts.md` first |

## Reuse from the kit and common/

- `fh6_kit::OpticalGlass` and `tokens.optical_glass(&palette)`, set up by `liquid_glass::studio_glass`: the two dial crystals, the pane and the island are clear sapphire computed from their outlines, all in one glass layer.
- `common::VirtualLight`: the studio turns with lateral G, for the glass, the dial seats and the car alike.
- `fh6_kit::Spring`, `Hysteresis`, `Strobe`, `StrobeClock`, `LimiterStyle`, and `Signals::{shift_rpm, limiter_rpm, on_limiter, limiter_held, no_shift_cue}`: every threshold and every limiter look comes from the kit.
- `common::hero_gear::HeroGear` for the gear, `common::label::logo_zone` for the logo or the name.
- `common::face_light::{chosen, print}`: how bright the driver wants the lit scales, the white marks and the labels. Live light never follows it.
- `Signals::trip` for the distance: never sum it here.
- Own files: `studio_env.png` and the dial, light and car plates in `assets/clusters/carplay_island/`; type is Inter Tight 600 and 700 from `assets/fonts`, the free face closest to the one on the real cluster.
- `common::glass_plate` is the legacy slab glass: do not use it.

## Motion plan

Each mover is its own type in `motion.rs`, which has no `Painter`; the constants and their sources are in [RESEARCH.md](RESEARCH.md) §10.9. All of them show the live value at once on the first frame, when a race starts or ends, and after a gap of 0.09 s or more.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Front of the light in the rev scale, its tail, the ring round the gear, the marks that turn dark in it | `rpm`, `rpm_rate` | token `ribbon` (0.070 s, ζ 0.9) with feed-forward; on the limiter it rests on the highest revs of the last two stretches of 0.25 s, so a bounce of any depth moves nothing; revs that fall for 0.09 s, or 0.12 s off the limiter, are a lift and let go at once; no feed-forward for 0.15 s after a gear change; never past the data | live gradient on the rendered channel | in code, tested |
| Front of the light in the speed scale and its ring | `speed` | token `ribbon`, no feed-forward (`Signals` has no speed rate) | same | in code, tested |
| Speed, rev and tyre figures | `speed`, the rev front's target, tyre temperature | `Hysteresis`: 0.6, 100 rpm (shown to the nearest 50), 0.6 °C; the rev figure rests with the light through a bounce | live text | in code, tested |
| G figure | `g_lat`, `g_long` | `CalmFigure`: a band of 0.02 g, and every number stands for at least 0.2 s | live text | in code, tested |
| Gear | `gear`; `limiter_held` for its pulse | `HeroGear` (shared) | live text | in code |
| Light in the island | raw `rpm` against `shift_rpm` | none: on its frame, 0 at 75 % of the shift rpm, full at the shift point, released 120 rpm lower | live bar under the glass | in code, tested |
| The island's glass | the light inside it | opens with the light; closes behind it, critically damped at 14 rad/s | live sapphire | in code, tested |
| Middle piece on the limiter | `on_limiter` for the strobe, `limiter_held` for the other two | 10 Hz strobe, 2 Hz breath or steady, as the driver chose; lit on its first frame; the breath and the steady lamp run on through a bounce (RL13) | live bar | in code, tested |
| Violet ring that closes round the gear | the shift point | on its frame | live arc | in code |
| Brake lamps of the car | `brake` | full on the first frame, decay 25 ms | rendered pass, added | in code, tested |
| Light under each tyre | `g_lat`, `g_long` | weight transfer of a rigid car | live glow | in code, tested |
| Pane and island against the dials | `g_lat`, `g_long` | token `parallax`, 2 and 4 px per g | position | in code |
| The studio's light on glass, metal and car | `g_lat` | `VirtualLight`; metal and car cross-fade three rendered lights in linear light | live glass; three plates | in code, plates to come |

## Assets

- Recipe: [carplay_island.rs](../../../../../tools/asset-forge/src/recipes/carplay_island.rs) with `carplay_island/dial.rs` and `car.rs`.
- Build: `asset-forge --masters carplay_island build --set carplay_island` on the PC's card, queued with `gpu-lock run --lane local` (root [AGENTS.md](../../../../../AGENTS.md) rule 15: never the cloud lane).
- ComfyUI: the cabin plate on the studio's cyclorama. Blender: the studio with its four soft boxes, the turned dial seats at three lights, the light in their channel, and the car from above at three lights with its brake lamps.
- No plate holds the sapphire: the glass stays live. The metal seats and the rendered car were allowed by Lead · Design with board R8.1.
- Masters go to `D:\FH6\dashes\carplay_island\masters\`; the Google Drive folder `FH6 WheelDash v2 - 4K Masters\carplay_island\` is the fallback.

## Penpot

Page `07 · CarplayIsland` (`30cd9ce6-ec0a-8053-8009-07e1ce192195`) in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)); the board ids are in [README.md](README.md). Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Exports go to `D:\FH6\dashes\carplay_island\boards\<round>\`; the scripts that draw a round are in its `src\` folder.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock` (build first, then run under `gpu.lock`).

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster CarplayIsland` (cockpit only) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters carplay_island` (unit tests and goldens; goldens written only on WSL lavapipe) | build lane; `gpu.lock` on the card |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only (no GPU) |
| `cargo run --release -p visual-review -- tiles mockups/CarplayIsland/02_mid_cruise_cockpit.png` | build lane (CPU only) |
| `cargo run --release -p visual-review -- flash mockups/CarplayIsland/sequence --frames 30-41` (island strobe) | build lane |
| `cargo run --release -p visual-review -- motion mockups/CarplayIsland/sequence` (no stall in the pulls) | build lane |
| `cargo run --release -p visual-review -- static mockups/CarplayIsland/01_idle.png mockups/CarplayIsland/02_mid_cruise.png mockups/CarplayIsland/03_redline_strobe.png mockups/CarplayIsland/04_drift_braking.png mockups/CarplayIsland/sequence` (tick rings ≤ 0.20) | build lane |
| `cargo run --release -p visual-review -- stretch mockups/CarplayIsland/02_mid_cruise.png --view cockpit` (glass must not read as a grey box) | build lane |
| `cargo run --release -p visual-review -- cvd mockups/CarplayIsland/03_redline_strobe.png` | build lane |
| `visual-review sheet` of `02_mid_cruise` beside `AmgMbuxClassic`, `VisionSpatialGlass` and `LiquidGlass` | build lane |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster CarplayIsland --stats --bench-seconds 60 --bench-out mockups/CarplayIsland/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, plus a scaffold baseline and the `parked` scenario | `gpu.lock`; tell TJX first |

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
