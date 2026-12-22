# TreadSeismograph: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for TreadSeismograph |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold (cockpit and hood) as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch R1–R15 (R1 and R8 by direct URL); view R1 and R3 at 1:1 to settle the trace colour (B2, unconfirmed); open Gillespie ch. 5 directly. Plan the check C reads: the suspension-travel sign, the slip-ratio sign for spin against lock, the tyre-temperature unit. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | No kit (PREBUILD.md: procedural only by its brief). |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · TreadSeismograph`: the low chase view, four ribbons at depth, cruise, kerb strike, spin and lock, puddle segment, airborne gap, gear-change lift, limiter off-scale; four states per view. Rule on reverse, baseline, clip and the Motorsport-trait question (RESEARCH.md §9). AHP11 checks. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Smoked-paper soot ground, 4096² seamless, ≤3% modulation (LIBRARY GAP); optionally the shellac sheen. Raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Stylus pod sprite (pen-carriage arm, polished steel, capillary tip; pen-up and pen-down keys plus G-swing) and the rpm stylus head (heated tip, emissive pinned variant). |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Hold it against the Göttingen record; sibling sheet against `VisionSpatialGlass` and the finished Apple Vision dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Four 256-bin ring buffers (24,576 bytes) updated in place; per-wheel fields from `FrameInput.telemetry`; the quarter-car `MODEL` fallback. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); still ribbons at a standstill; long-jump gaps. |
| 8. Product page | — | `mockups/TreadSeismograph/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); every decoded field marked "decoded, offset confirmed at check C"; the teeth named a drawing convention. |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3D), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers shape cues (spin band, lock dashes, glass segment, teeth) beside colour. |

## Reuse from the kit and common/

- `fh6_kit::perspective` (pinhole camera from the ADAS road) for the low chase view; `common::adas_road` for the family's camera and fade conventions.
- `fh6_kit::OpticalGlass` for the puddle segment (water n 1.333, R₀ ≈ 0.020 computed by the kit).
- `common::shift` (`ShiftLights`) for the ten stylus pods; `common::hero_gear`; `common::speed` (`TabularSpeed`); `common::tach` for the horizontal rpm scale; `common::ribbon` (`PathRibbon`) for the ribbons and the 1.5 s trace; `common::label`; `common::type_sets`.
- `fh6_kit::Hysteresis` (60 rpm on pods and digits).
- `housing.rs`, `review.rs`.
- Shared assets: `assets/glass/blue_noise_128.png` for the 40% tail fade at alpha ≤140; the Saira Condensed, Saira and Titillium Web atlases.
- LIBRARY GAP lines (RESEARCH.md §8): soot ground (ComfyUI), stylus pod sprite (Blender), rpm stylus head (Blender), shellac sheen (computed or ComfyUI).

## Assets

- Pre-build kit: none.
- Recipe: `tools/asset-forge/src/recipes/tread_seismograph.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters tread_seismograph build --set tread_seismograph` under `gpu-lock run --lane cloud`.
- ComfyUI: the soot ground. Blender: the stylus pods and the rpm stylus head. Each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\tread_seismograph\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\tread_seismograph\` is the fallback.

## Penpot

Page `07 · TreadSeismograph` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\tread_seismograph\boards\`.

## Motion plan (2026-12-22)

One value per mechanism per frame; the movers are in `motion.rs` and `record.rs`, neither of which has a `Painter`. All of them take the live value on the first frame, when the race flag changes and after a gap of 0.09 s.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The four papers, away from the pens | `speed_ms` x `dt` | Exact: 128 m of record in 256 bins of 0.5 m; stands still under 0.3 m/s | Kit: trace, notches and grain over the belts plate | logic tested |
| A pen across its paper, and its carriage | suspension travel of its wheel | Travel less its own 3 s average, 0.25 of the stroke to the stop (gap); the pen reads the newest value, so it is always on the end of its trace | Blender plate per wheel, moved along the rod | logic tested |
| Needle bars, up at a gear change | `gear` | 0.055 s up, 0.016 s rise, 0.035 s fall (gaps); a wheel in the air holds its bar up | Three Blender poses | logic tested |
| Drums and their flanges | `speed_ms` | The paper's own speed over an 11 px radius | Blender: spokes at rest, a turned blur from 0.3 to 1.5 m/s (gap) | plate in round 3 |
| Stylus head | `rpm`, `rpm_rate` | Token `needle` (0.070 s, 0.75) with the three rules of `instrument-motion`; put on the shift notch at the shift and run to the stop on the limiter (Lead · Design, 2026-12-22) | Nine Blender places, the two nearest blended | logic tested |
| The 1.5 s line | the head's place | 45 samples of 1/30 s, up to 72 px (hood 40) | Kit polyline | logic tested |
| Head lamp | the rev stage | Full on the first frame; token `shiftLights.releaseMaxMs` (25 ms) to go out | Blender lamp pass, added | logic tested |
| Stop lens | the limiter's own latch | `Strobe::LIMITER` 10 Hz, first frame lit, 0.2 in the dark half (gap); `Strobe::breath` under reduced flash | Blender lamp pass, added | logic tested; takes `limiter_style` once PR 177 is on `main` |
| The rows under lateral g | `g_lat` | Token `parallax.omegaRadS` (12 rad/s, critically damped), 0.10 m per g, at most 0.15 m (gap) | The whole picture sheared about the horizon | logic tested |
| Light on the hardware | `g_lat` | `VirtualLight` | Three Blender lights, blended | plate in round 3 |

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster TreadSeismograph` (cockpit and hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters tread_seismograph` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` (the matrix row grows to the per-wheel fields) | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance` on the four cockpit and four hood states with gear and speed zones (ribbons must not outrank them) | none (CPU) |
| `$VR motion mockups/TreadSeismograph/sequence` (still at a standstill), `$VR flash ... --frames 30-41` | none |
| `$VR static` over the four cockpit states plus `sequence`, and the four hood states (footprint and scale) | none |
| `$VR cvd mockups/TreadSeismograph/04_drift_braking.png`, `$VR stretch` (the soot ground near black), `$VR blind ... --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster TreadSeismograph --stats --bench-seconds 60 --bench-out mockups/TreadSeismograph/live_bench.md` | `gpu.lock` (tell TJX first) |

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
