# KoenigseggGyro: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the Jesko SmartCluster, a turning polished frame round a level zone, Koenigsegg's analogue instruments as the family bridge. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Watch the Motor1 France video from 5 min 36 s for the counter-rotation timing and settle R13 (do the corners turn?). Count the segment ring on a sharper frame (R6). Capture photos 5 to 8. Fetch all photos to `D:\FH6\dashes\koenigsegg_gyro\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory the kit (`carbon_twill_12`, `brushed_titanium`, `instrument_ring_540`) and the shared parts below; the ring sprite survives only if the board keeps a round frame. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · KoenigseggGyro`. Decide RESEARCH.md §9 items 1 (frame shape), 2 (rotation range), 3 (pendulum instead of horizon), 6 (corner rotation), 7 (square digit face) and 8 (colour) on the board; check the 480 × 288 fit. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | One bespoke surface the hardware wears, for example the black Alcantara of the rim band if the board draws it (RESEARCH.md §8 names `alcantara_black` from another kit as a reuse; a bespoke asset is still required). Raw material only in the prompt. |
| 4. Blender | `blender-hero-assets` | The polished 5:3 bezel, the lacquered G-meter face (orange and lime), the glossy cover-glass reflection map and the engraved-line strip (RESEARCH.md §8 LIBRARY GAP lines). |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Real-vs-render sheets against photos 1 to 3, in both orders. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Frame and counter-rotation from one spring state so the level zone never lags. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)); a steering sweep to check the level zone holds. |
| 8. Product page | `preview-export` | `mockups/KoenigseggGyro/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | Departures from RESEARCH.md §1.3 and §5 "What the game cannot send", each with its replacement. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3B. |

## Reuse from the kit and common/

- Pre-build kit: `carbon_twill_12` (gloss carbon of the lower rim; the recess under the screen has its own weave), `brushed_titanium` (the G-meter case side), `instrument_ring_540` (only for a round frame).
- Shared kits: `chrome_matcap` and `chrome_fresnel` (KineticLiquidMetal) for the polished bezel and hub ring; `alcantara_black` (McLarenSlimDisplay) for a rim band; the Koenigsegg dial logo; Michroma MSDF (`assets/fonts/michroma`) for square digits. `antiglare_matte_grain` is not wanted: the real cover glass is glossy.
- `common::needle_dial` for the pendulum G-meter and any Chronocluster satellite; `common::bezel` (`bezel::over_clear` / `bezel::level_alpha`, never `bezel::on_screen`) and `housing::shown`.
- `common::shift` (`ShiftLights`) for the strip; `common::hero_gear`, `common::speed`, `common::label` (`LogoZone` for the car's logo or the custom name).
- `fh6_kit::anim` springs (the critically damped frame spring; `ribbon` for the segment ring) and `fh6_kit::Hysteresis` (60 rpm on the last digit and the segment edge).
- `review.rs`; the hero library's polished-metal, carbon and lacquer materials.
- Library gaps named in RESEARCH.md §8: a lacquered G-meter face swatch (orange and lime, 4096² disc); a glossy cover-glass reflection map (4096²); an engraved-line normal strip (2048 × 64). All Blender.

## Motion plan

As the skill `instrument-motion` asks (IM1). The code is [motion.rs](motion.rs): one value per part and frame, no clock of its own, no `Painter`; its tests step 60, 120 and 144 Hz. Positions are px round the pivot, the middle of the band.

| Part | Fixed to | Driven by | Model and constants | Drawn |
|---|---|---|---|---|
| Frame, screen, lime circle, shields, four corner gauges | one piece, turning round the pivot | `steer` | steer × 0.1, at most ±4° (Orchestrator · Hypercar, 2026-12-16, variant A), critically damped at 12 rad/s (token `parallax`) | frame sprite in three light keys, the rest live, all by one angle |
| Core: rev ring, POWER and BOOST, gear, band, logo, trip, speed; the ring of the hub below | the car's body | nothing | stays level, as in the car (RESEARCH R2) | live; the hub ring a sprite |
| G-meter's bar, needle and cap with their shadow | the G-meter's axis at (−500, 0) | lateral G | −atan(g), at most ±70°, spring 0.5 s, ζ 0.6. **A guess**: no source gives the damping (RESEARCH 4.3) | five renders at −70, −35, 0, 35 and 70°, the two nearest cross-faded; the shadow live |
| Rev cells | the ring | rpm, `limiter_held` | none, light has no inertia; full through a limiter bounce; lit cells at 0.50 while the limiter holds, so the shift stays the brightest moment | live |
| Shift arrows | the band | rpm, shift point | fill from the tail over the last 8 % before the shift point, whole at it, no attack | live |
| Arrow heads | the arrows | `on_limiter`, limiter style | Strobe 10 Hz, lit first, the dark half keeps a fifth; Breath 2 Hz, 40 % deep, from its top; Steady. The only parts that strobe | live |
| Rim of the band's noses | the band | `limiter_held` | one steady rise, 0.6 of the lime | live |
| Chevrons | the core | shift point | whole at once, out with 25 ms (token `shiftLights`); dark in top gear when the host says so | live |
| POWER, BOOST | the ring | power, boost | `Smoothed`, 0.10 s | live |
| Throttle, brake and G cells | the corner gauges | their raw values | none; between two cells they share one cell's light | live |
| Digits | their cells | rpm, speed | hysteresis 60 rpm and 0.6; the rpm rests on the peak of a bounce | live |
| Light on the metal | the room | lateral G | `VirtualLight`: −135° ± 25°, 0.150 s; the frame takes the light's angle less its own | three renders cross-faded |

Start-up: none. The first frame, a race start and a gap of 0.09 s or more snap every part to the telemetry. Idle: nothing moves, and `Motion::moving` is false.

## Assets

- Pre-build kit: sprites on `main`, swatches as masters; rebuild with `cargo run --release -p asset-forge -- --lane cloud prebuild koenigsegg_gyro`.
- Recipe: [koenigsegg_gyro.rs](../../../../../tools/asset-forge/src/recipes/koenigsegg_gyro.rs): four sprites (`frame`, `ring`, `meter`, `pendulum`) for board v5. `levels.txt` in its scratch folder brings a look test's light levels.
- Build: `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro`, on the PC's card through `gpu-lock run` (the cloud lane is closed).
- Masters go to `D:\FH6\dashes\koenigsegg_gyro\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\koenigsegg_gyro\` is the fallback). Runtime files go to `assets/clusters/koenigsegg_gyro/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · KoenigseggGyro` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); the IDs of its 15 boards are in [README.md](README.md).
- Export every board to `D:\FH6\dashes\koenigsegg_gyro\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster KoenigseggGyro` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters koenigsegg_gyro` (goldens on lavapipe in WSL) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/KoenigseggGyro/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR sheet mockups/references/KoenigseggGyro/<photo> mockups/KoenigseggGyro/02_mid_cruise.png@cockpit --labels "real|render"` | none |
| `$VR unwrap` on the segment ring; `$VR annotate --protractor` on the frame angle | none |
| `$VR tiles mockups/KoenigseggGyro/02_mid_cruise.png --anchor cockpit --region <bezel> --zoom 3` (3× macro, `AHP12`) | none |
| `$VR static`, `$VR flash --frames 30-41`, `$VR motion`, `$VR cvd` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Hypercar dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster KoenigseggGyro --stats --bench-seconds 60 --bench-out mockups/KoenigseggGyro/live_bench.md` with `mock-udp` | local card, tell TJX first |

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
