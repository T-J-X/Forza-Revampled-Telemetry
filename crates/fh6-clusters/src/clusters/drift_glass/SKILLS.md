# DriftGlass: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)) | Load | What it means for DriftGlass |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read `HANDOVER.md` on the branch first: the direction-check expectations are already frozen there (2026-11-29) and are never edited. |
| 1. R&D | web search, built-in browser | Done (`RESEARCH.md` §1 to §15). The benchmark is the Racelogic DriftBox; the redesign follows R1 to R8 of §15.2. New research only where the direction check finds a gap. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Done in §14.3, but written for the v2 visor. Re-walk `KPR2`–`KPR4` for v3 (bar, window, car, trace, card) before more asset work. |
| 2. Penpot | `penpot` MCP through a writer copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | v3 boards exist (`BOARD.md`). Any change is drawn on the board before code. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | `tarmac.png` exists (seed 81529, raw-material prompt). Re-vet it at 1:1 if the board changes the window. |
| 4. Blender | `blender-hero-assets` | `bar`, `frame`, `glass`, `car` at three key azimuths exist. The `Blender` MCP is for looking only. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` once, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique`, the six-lead panel | Use the frozen inventory F1 to F9. The result card, smoke and kerb hatch need a scored slide or rumble data, which no review state has: a separate render or NOT ASSESSED with that reason. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-testing` | Finish `mod.rs`, `drift.rs`, `geom.rs`, `hardware.rs`; keep `update()` and `draw()` allocation-free. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM11`–`DGM14`) | Goldens on WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)); parked/dimmed GPU cost; gear `10` and the post-upshift dark bar. |
| 8. Product page | `preview-export` | `mockups/DriftGlass/index.html`. |
| 9. Handover | `program/HANDOVER_TEMPLATE.md` | Before/after pair from `mockups/_before/DriftGlass/`; cloud spend; masters list; every departure (visor, hexagon, light pipe, fan dropped; the drift score, SPIN and the signed angle added). |
| 10. Closing review | all of `fh6-visual-review`, the four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, then the six-lead panel (`hmi-design-director` with hat 3B, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker`) | Findings and yes/no only. Panel seats read `panel-context.md` and `tjx-verdicts.md` first. |

## Reuse from the kit and common/

From `RESEARCH.md` §14.3 (v2) and the v3 board, with [the shared inventory](../../../../../crates/fh6-clusters/src/common/mod.rs):
- `common::ShiftLights` and `common::shift`: the 15 LEDs, the stages and the strobe on the strip's own clock (`StrobeClock`).
- `common::hero_gear::HeroGear`: the one oversized gear, its frame-1 change.
- `common::speed::TabularSpeed` and `fh6_kit::Hysteresis`: speed, angle, PEAK and drift-score digits held.
- `common::label` (`micro_label`, `shy`, `logo_zone`): the labels and the logo zone with the shared Brand / Name / Both setting.
- `common::ribbon::PathRibbon`: the drift lines and the trace in chunks of at most 8 segments (the pilot's polyline cost lesson).
- `common::VirtualLight`: the cross-fade of the three Blender key azimuths.
- `common::bezel::level_alpha` for translucent parts over clear pixels; `housing::shown` if a housing toggle applies.
- `fh6_kit::OpticalGlass` with absorption for the cover glass (optics.md §6, polycarbonate from `24b49375`).
- `review.rs` states and `sequence_frame`; no race page (a drift run has no laps).
- LIBRARY GAP: none recorded for v3.

## Motion plan (v8)

One row for every part that moves on the v8 board (`BOARD.md`). Scale: 80 car px to the metre, times the view's scale. Every mover snaps on its first frame, on a `race_on` change and when `dt` is 0.09 s or more. Constants marked (G) are guesses and stand in `RESEARCH.md` §17.4.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The car's yaw | side slip β from the local velocity (`drift.rs`) | one 50 ms low-pass (G) on the angle that is drawn; the run, the peak and the score read the raw angle | car sprite turned by β; 24 light keys 15° apart, the two nearest to (light − β) cross-faded, so the highlights stay on the light's side; its shadow drawn first, not turned with it | planned |
| Front wheels | `steer` | ±127 to ±38° at the road wheel (G), 40 ms low-pass (G) | wheel sprite under the arch, turned β plus the steer angle: counter-steer shows | planned |
| The road | speed × `dt` | scrolls along the line of travel; cross-fades into the streaked plate from 8 to 25 m/s (G), so no pattern beats against the frame rate | asphalt tile multiplied onto the car's light | planned |
| Kerb stones | the learned kerb line (`kerb.rs`, MODEL) and speed | place: metres × 80; crawl: the road's speed, at most 312 px/s, which is three 104 px stone pairs a second (WCAG 2.3.1); their contrast falls as the cap is passed | separate stones, turned with the line, each with its own fade | planned |
| Underglow, the rev light | `Signals` rpm and `shift_rpm` | seven equal steps from `Palette::stages[0]` of the shift point up to it, back 120 rpm lower (token); a step is full on its first frame and decays in 25 ms | atlas cells added on the road, then multiplied by the asphalt | logic written (`Bar`), drawing planned |
| Shift: whole ring and cabin | rpm at or over `shift_rpm`, unless `no_shift_cue` | both on the same frame, steady; dark after an upshift until the revs fall under the shift point; decays in 25 ms | the ring cell in `shift` with a white core; the cabin plate round the gear | logic written, drawing planned |
| Limiter: two exhaust pops | `on_limiter` | `Strobe::LIMITER`: 10 Hz, half on, lit on the first frame, the dark half keeps a fifth of the light; 2 Hz breath with reduced flash; simply lit in the Steady style | flame plate at each pipe, each at most 42 px with its glow; ring and cabin hold a steady dim white | logic written, drawing planned |
| Brake lamps and their pool | `brake` | full on the first frame, 25 ms decay | lamp plate on the car, pool added on the road | planned |
| Gear | `gear`, raw | whole on its first frame, 24 px out at 1.12 times, spring `fast` (0.168 s, ζ 0.9) | upright on the roof, over a soft shade | `HeroGear` |
| Speed | `Signals` speed | whole-number hysteresis 0.6 | tabular figures | `TabularSpeed` |
| Angle figure and arc | the yaw that is drawn | the arc's end is the car's nose, from the same value, so the two cannot part; figure hysteresis 1.0° | figure right; arc from the line of travel to the nose | planned |
| Peak tick and PEAK | the run's peak | steps out with the peak, stays 1.5 s after the run | ink tick on the arc, figure under the angle | logic written |
| Kerb gap: dot, line, lit edge, figure | `KerbMap::gap` (MODEL) | 60 ms low-pass (G); figure hysteresis 0.06 m; colour at 1.0, 0.7 and 0.4 m (PARKTRONIC, §16.1), back 0.05 m later; gone over 2.0 m | from the nearest rear corner to the kerb; the kerb's near edge lights in the same colour | logic written (`kerb.rs`) |
| Tyre smoke | the rear tyres' combined slip (§6.8) | a pool of 24 puffs; up to 14 a second (G), each stays where it was born on the road, grows from 26 to 90 px and lives 0.9 s (G) | four ComfyUI puffs, each with its own turn, lit by the car's lamps | planned |
| Score slot | the run's end | swaps in on that frame for 4 s, 120 ms fade | the score in the angle's place, SCORE or NEW BEST under it | logic written |
| At rest | speed 0 | nothing moves and nothing breathes: `animating()` is false | | planned |
| Race start | the `race_on` edge | every value is right on the first frame; the road light rises in 0.35 s (G) | opacity only | planned |

## Assets

- Pre-build kit: none. `PREBUILD.md` lists DriftGlass as "procedural only by their briefs"; the asset rules still require one bespoke ComfyUI and one bespoke Blender asset, which the branch has.
- Recipe: [`tools/asset-forge/src/recipes/drift_glass.rs`](../../../../../tools/asset-forge/src/recipes/drift_glass.rs), empty on `main`, 649 lines on the branch: tarmac (SDXL), LED bar, window frame, cover glass and car (Blender, hero library).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters drift_glass build --set drift_glass` under `gpu-lock run --lane cloud`; then `asset-forge cloud down` and `asset-forge cloud spend` for the handover. No `prebuild drift_glass` (no kit).
- Masters go to `D:\FH6\dashes\drift_glass\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\drift_glass\` is the fallback). Git keeps only the compressed runtime files in `assets/clusters/drift_glass/`. Never commit the shared ledgers.

## Penpot

- Page `07 · DriftGlass` (`0642f537-df59-8061-8008-fdd49305139b`) in the master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`; see [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md).
- v3 boards (`BOARD.md` on the branch): `01_idle · v3` `93a2be9b-27c0-8018-8009-04dafb23f56c`, `02_mid_cruise · v3` `93a2be9b-27c0-8018-8009-04dafcb6d36a`, `03_redline_strobe · v3` `93a2be9b-27c0-8018-8009-04db00746e45`, `04_drift_braking · v3` `93a2be9b-27c0-8018-8009-04db04f4edaf`, signature `93a2be9b-27c0-8018-8009-04dc71d68c4c`, motion `93a2be9b-27c0-8018-8009-04dd4618ede3`.
- Export boards to `D:\FH6\dashes\drift_glass\boards\` (empty on 2026-12-01; the four existing exports sit under `renders\scratch-slot-8-drift\mockups\DriftGlass\board\`).
- The live boards are v8.3 (`BOARD.md`, "Boards (v8.3)"): nine cockpit states at y 27000, nine hood states at y 29400, the compact layout at y 31800 and 32600, seven chase states at y 33900. v7 stays at y 18000 to 22800, v6 at y 15600.
- Take a seat with `gpu-lock take --lane penpot` as a background command, and work on the seat its output names (`LOCKED penpot-N.lock`).
- `export_shape` often times out on 4K boards. In the plugin, `await shape.export({type:"png", scale:1})` takes about 15 s. POST its bytes as base64 to a small node receiver on 127.0.0.1 that writes `mockups/DriftGlass/board/` (the same CORS route as the large-SVG import). Export two or three boards per call, so each call stays under the tool's time limit.
- A writer restart wipes `storage`. Keep the board helpers in a scratch `.js` file that the same receiver serves, and reload them with one `fetch` and `eval`. Wrap them as `(async function(storage, penpot){...})` and call it with both, because the eval'd code does not see the plugin's `storage`.
- Text strokes on figures under 40 px fill the glyphs black in the export. Outline only figures of 40 px and up (the chase view's black ring), and give the small labels opacity instead.
- With no FH chase frame on disk, the stand-in is a chase frame another dash already fetched (`D:\FH6\dashes\gt7_cockpit_pro\research\references\ref_04_04_gt7_chase_view.jpg`). Scale it so its own HUD falls outside the frame, and label it as a stand-in. Downloading a frame needs TJX's yes.

## Review commands

| Command | Lock |
|---|---|
| `cargo build --release -p preview-export -p visual-review` | build lane (`gpu-lock run --lane build`) |
| `cargo run --release -p preview-export -- --cluster DriftGlass` (cockpit, 4 states, 60-frame sequence) | local GPU (`gpu.lock` through `gpu-lock run`) |
| `cargo run --release -p visual-review -- flash mockups/DriftGlass/sequence --frames 30-41`, and the `glance`, `motion`, `static`, `stretch`, `cvd`, `blind`, `sheet`, `diff`, `annotate` and `probe` commands in their worked forms ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)), with `--anchor cockpit` | none (CPU) |
| `cargo test -p fh6-clusters --lib drift_glass` | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters drift_glass`, then the same without the variable twice | WSL lavapipe only |
| `cargo run --release -p preview-export -- --osd` (carousel, logo, custom name) | local GPU |
| Live bench: `cargo run --release -p mock-udp -- --scenario bmw_m4_cs --port 8000 --duration 120 --rate-hz 60` with `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster DriftGlass --stats --bench-seconds 60 --bench-out mockups/DriftGlass/live_bench.md`, plus the same on a scaffold dash and with `--scenario parked` | local GPU; tell TJX first |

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
