# Gt7ModularTripod: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| The picture of the pod and the compact board | `automotive-hardware-parity`, `fh6-hmi-design-rules`, `fh6-visual-review`; the `penpot` MCP on one writer | Beside ref_12 and ref_02 at one dial size |
| Plates v3 | `comfyui-hero-textures` for the garage, then `film-grade-hardware`, `blender-hero-assets` | Released on 2026-12-22. The table below; bar stills 03 and 06 |
| Code, which is written | `rust-best-practices`, `instrument-motion`, `kit-and-prebuild-reuse-gate` | Tests first, then the first export |
| Direction check | `automotive-hardware-parity`, `fh6-visual-review` | Our render beside ref_12 at the same dial size, both orders |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter over 21 frames or more, 8 blind frames |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by Orchestrator · Motorsport |

## Blender plan

Recipe `gt7_modular_tripod.rs` with its `room.rs` (the garage) and `trim.rs` (rings and frames): Cycles, straight-down camera at 2 px per 4K px, the key light 38 degrees high at -135, -160 and -110 degrees, exposure -3 stops on real metal colours, highlights rolled off from 0.12 and held under 0.35. Rows run from the lowest layer up. Heights are px over the floor in the recipe of 2026-12-22, which is on the branch. GT7's meter has no hardware of its own: these parts give its light a place to sit and never read before it.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Pit garage over the camera | rows of LED tubes, seen only in the glass | every glass mirrors it | ComfyUI, seed 400402, since look 3 | v3, look tests; it stays (Lead · Design, 2026-12-22, no. 276) | no strip behind a digit, a numeral or a page's figure |
| Pedal slots: floor 0.7, frame 3.6 | black glass; rolled black chrome, dark ledge, polished land | wall 2.1, so a shadow of 2.7 px | none | v3, look tests | a slot, not a line |
| Page window: glass 2.7, frame 5.4 | crowned smoked glass; the same frame | wall 1.9, shadow 2.4 px | micro-matrix | v3, look tests; a strip in both upper corners | the glass lies below its frame |
| Dial glasses 2.0 | smoked glass, crown 5.5, haze 0.055 | GT7's shade is darkest at the band (63 to 48 of 255 over 22 px, ref_04) | micro-matrix, 4 px cells, seed 400401 | v3, look tests; a strip by 80 to 100 and one by the 5 | the face changes across it; no mesh pattern |
| Band track 2.2 to 2.8, 12.3 px wide | dark anodised, dished, turned: `mat::spun`, roughness 0.48 | 2.8 under the outer lip, which shades it | none | v3, look tests; reads as a channel | the grain runs round the dial |
| Dial lips: outer 5.6, inner 4.8 | polished aluminium, roughness 0.15, with turned lands: `mat::spun`, 0.32 | a streak that runs along the turning; open at the foot | none | v3, look tests; the outer lip has gaps at 16 samples | one unbroken line on the light's side; turned metal at 3x |
| Logo, odometer and drivetrain windows: pane 2.15, frame 3.4 | black glass; the same frame, 3.4 px wide | wall 0.45, shadow 0.6 px: too low to see | none | v3, look tests; an outline on the glass | a wall with visible depth |
| Pod glass 3.5, edge 5.2 | crowned smoked glass in rolled black chrome | the arc's rim catches light on its upper left | micro-matrix | v3, look tests; clear of strips | the pod stands in front of the panel |
| Rail 4, 100 lens caps 6.4 | black glass rail let into the pod; smoked clear caps, 4.2 px wide, roughness 0.08 | one small glint in each cap, black between them | none | v3, look tests | an unlit lens is a lens, not a grey bar |
| Two page buttons, six lamps | low black glass domes in rolled bezels; lamps 50 px (44 on the hood) | each dome holds the garage in small | none | v3, look tests; the best parts | keep them |
| Gear+1 box, own sprites | rest: an empty window; shift: a red key lit from below, its centre 2.2 times its rim | the window's wall 1.9 | none | `box_*` passed v2; `suggest_*` again, as GT7's red | the key looks like enamel; for the black digit its luminance is 0.175 or more |

Cured since plates v2: the grain runs round the ring (`mat::spun` on meshes set at the dial's centre; `mat::brushed` drew straight lines across it), and the page window and pedal slots are openings with a wall. Still to cure before the full render:
- **The three dial windows.** Their pane lies 0.15 px above the dial's glass. With the key 38 degrees high a wall throws 1.28 times its height: raise the frame from 1.4 to 3.3 px over the glass (`window()`), and the shadow grows from 0.6 to 3 px.
- **The strips on the dials.** They are only 1.4 to 1.5 times as bright as the glass beside them, but they pass between the numerals. Move the tubes or lower the crown until both numeral rings are clear.

## Motion plan

The code is on the branch and passes GitHub's check (`ba7730af`, 2026-12-22); no render or sequence from it is posted. "Written" below means that; the file is named where a constant lives.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev band | rpm | raw on its frame. While the limiter holds, keep the peak for 0.1 s after a drop, then follow at 12,000 rpm/s down to the input. On release follow the input immediately (`rev.rs`) | kit arc in the plate's track, cut straight at its end | written |
| Speed band | speed | raw, the value the digits show; GT7's band ends within 0.1 of its figure | the same | written |
| Speed scale's end | the car's class, then its gearing | 160 to 280 mph by class; a gear whose speed per rpm holds within 1.2% for 0.5 s gives the real top speed; it only grows, on the default spring (`gauges.rs`). Numerals that slide in a pull are hard to read: let it grow at a stop, or at once when the band is within 5% of its end | ticks and numerals follow | written; the last sentence is a proposal |
| Tick strip | rpm, from the alert start to shift | Raw, each lens whole. Design message 100 calls for a shared start at 0.86 of shift and a 120 rpm release. Keep the strip dark at idle | lit body and core over the baked caps, 5 px of spill | live `stage3` is 0.93. Only `board_rig` in the tests uses 0.86 |
| Steering dot | `steer` | never the revs; -127 to 127 runs from one end of the rail to the other (RESEARCH.md, section 5) | a white dot on the strip's bow; the grey centre mark stands still | to write |
| Limiter tip | `on_limiter` | 10 Hz, half on, lit on its first frame; 2 Hz with reduced flash | five lenses | written |
| Gear, gear+1 tile | gear; the shift state | the new gear is whole on its first frame; the tile empties towards it in 1/12 s and asks again only after the revs have dropped | `suggest_*` over `box_*` | written |
| Panel page | the setting `Gt7ModularTripodPage`; hard braking | title and dots on the frame, the page slides one window on the default spring (0.237 s, damping 0.9). A locked wheel at 60% pedal turns to BRAKE, at most once in 5 s, and back 2 s after. Still on the limiter (`pages.rs`) | clipped layer | written; question 8 |
| Tyre page | slip and temperature of each tyre (RESEARCH.md, section 5); neither field is checked in the real game yet | pills by slip, frames that redden outside the temperature band: the research's proposal | GT7's car of two arcs and a capsule, four white pills | to write |
| G dot | lateral and long G | the token gBall spring; the figure moves in steps of 0.03 g; a tail of 6 dots, 0.08 s apart | `common::gball` | written |
| Boost or power arc | boost; power on a car without a turbo | time constant 0.10 s; fills from 0, to the other side for vacuum; the finding is kept for 30 cars | kit | written |
| Pedals | throttle, brake | raw; the brake's red share eases in 0.05 s, up to 0.35 of the bar | kit | written; the throttle's red share is off (`THROTTLE_CUT`) |
| Lamps, pod tint | their own thresholds; the game's braking cue | full on the first frame, lit for 0.4 s or more, off in 0.025 s; the tint eases in 0.08 s (`lamps.rs`) | icons over the baked domes | written |
| Light on the metal | lateral G | the shared virtual light cross-fades the three keys | the three plates of a view | written |
| Start-up | first race start seen | bands up in 0.35 s and back in 0.30 s, once; gear and speed live throughout | kit | proposal; not in the code, and GT7's own is not confirmed |

## Reuse

- In use already: `fh6_kit::{Strobe, StrobeClock, Hysteresis, Spring}`, `common::gball::GBall`, `common::speed::TabularSpeed`, `common::VirtualLight`, the kit's `logo::draw`.
- Ticks on our 376 px dial, from GT7's: a numeral's tick 9 x 2.5 px, the half thousand 15.5 x 1.2, the others 5.5 x 1.5, all from a 1 px hairline on the inner lip (`geom::tick` draws them).
- One wide face for speed and gear, on all three GT7 dashes: Michroma for both, with `Painter::transform` and `Affine::scale_xy(1.25, 1.0)` round the call and `TextStyle.weight` raised until the stroke is 0.13 of the cap. Its 1 needs an own outline without the foot.
- `visual-review unwrap` unrolls a dial of a GT7 picture, to count ticks and read where a band ends; the centres are in [TASK.md](TASK.md), "While you wait".
- Do not use `needle_dial` (no hand here), nor the slip limits 0.15 and 0.08 of `race` for SPIN and LOCK: the game's slip is normalised, and `lamps.rs` lights at 1.0.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters gt7_modular_tripod
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set gt7_modular_tripod
cargo run --release -p preview-export -- --cluster Gt7ModularTripod --out D:\FH6\dashes\gt7_modular_tripod\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\Gt7ModularTripod\held_sequence --frames 45-71
```

## Gaps

- The hero library has no turned ring over an open arc and no rolled window frame; this recipe's `trim.rs` builds both and could move there.
- No shared fill-band dial that rests on the limiter's peak: `TachArc` does not hold there, `rev.rs` here does.
- `TabularSpeed` and `HeroGear` take a font and a cap height, no weight and no width.
- No input for a paged panel: the game sends no D-pad, so the page is a setting.

## Recovered branch design context (historical)

The records below were recovered from the earlier branch. Later decisions and unresolved gates above remain authoritative; this is not design or release sign-off.

| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §4 | Read [RESEARCH.md](RESEARCH.md), [race-dash.md](../../../../../docs/design/families/race-dash.md), [gt7_hood_pro/HANDOVER.md](../gt7_hood_pro/HANDOVER.md) and [gt7_cockpit_pro/RESEARCH.md](../gt7_cockpit_pro/RESEARCH.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Done: [RESEARCH.md](RESEARCH.md), with the manual's pictures as the reference set. Keep every picture out of git. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | Done: RESEARCH §10.3. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · Gt7ModularTripod`, board r5.1: both views, seven states and the fit frames. A visible change goes to the board first. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | The pit garage every glass mirrors (`room.rs`, seed 400402). The anti-glare matrix is computed (`gt7_modular_tripod.rs`, seed 400401), because the pre-built tile failed at 1:1. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets`, `film-grade-hardware` | One plate per view with everything that never moves, and the suggested-gear box in two sprites, each at three light azimuths, rendered at 3 px per 4K px. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`, daylight hood contrast), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: the manual's pictures 1 to 6 beside the render, both orders; the sibling sheet against `Gt7HoodPro`, `Gt7CockpitPro` and the finished Motorsport dashes. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns`, `instrument-motion` | State in files with no `Painter` (`rev.rs`, `lamps.rs`, `gauges.rs`, `pages.rs`), drawing beside it; one config key, `Gt7ModularTripodPage`. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`, `OOP10`), `driver-glance-and-motion-audit` (`DGM12`, `DGM14`) | Commands below; extreme cars (max rpm under 1,000, 12,000+, a 4,500 diesel, an EV). |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The catalog corrections (RESEARCH §9 item 10) and the strip finding for `Gt7HoodPro` (item 4) for the lead. |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3B, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Motion plan

What moves, on what, and how. Every value is raw on its frame unless a model is named, and every mover snaps on the first frame, when `race_on` changes and after a gap of 0.09 s.

| Part | Driven by | Model and constants (source) | Drawn |
|---|---|---|---|
| Speed ring | `speed` | raw, as GT7's fill | vector band in the plate's track |
| Speedometer's scale | speed per rpm of the gear, held within 1.2% for 0.5 s | grows only; glides on the token spring `default`, ring and fill together | print |
| Rev ring | `rpm`, `limiter_held` | raw; on the limiter it rests on the peak for 0.1 s, then follows at 12,000 rpm/s (the needle rule of `instrument-motion`, faster because a fill has no mass) | vector band |
| Tick strip | `shift_rpm`, `limiter_rpm`, `on_limiter`, `limiter_held` | each stage on its crossing frame, released 120 rpm under it (token `revStages.hysteresisRpm`); the tip 10 Hz, 3 frames on and 3 off, or the 2 Hz breath, or steady (`Strobe::limiter_light`) | lit lenses over the rendered caps |
| Red band, limiter mark | the same signals | on their frame | vectors |
| Gear | `gear` | swaps on its frame | figure |
| Suggested-gear box | `shift_rpm`, `gear`, `no_shift_cue` | red on its frame; taken, it drains toward the gear in 1/12 s, 5 frames (RESEARCH §7) | two rendered sprites |
| Telltales, kerb rings | slip ratio, `handbrake`, `rumble_strip`, body slip, `fuel` | full light on the first frame, at least 0.4 s on (under 3 changes a second), then a 25 ms afterglow (a filament's) | vectors on the rendered lenses |
| Braking tint of the pod | the game's AI brake difference | 80 ms time constant, so it never flashes | gradient |
| Pedal bars | `throttle`, `brake` | raw; the red share eases over 50 ms | vectors |
| Page change | config key, a front lock under braking | one window's width on the token spring `default`; title and dots on the frame; the event at most once in 5 s, never on the limiter | clipped content |
| G dot and its tail | `g_lat`, `g_long` | `common::gball`; the tail is 6 dots, 80 ms apart | vectors |
| Slip arc and peak mark | `tyre_slip_ratio` of the driven axle | the arc raw, the figure and mark the peak of the last 2 s | vectors |
| Power arc | `power` | 0.10 s time constant; the figures raw through 3 units of hysteresis | vectors |
| Lock bias | slip under braking | 0.25 s time constant | vectors |
| Trail | `position` | a mark every 0.25 s, 240 of them; the picture turns with the course over 0.20 s | vectors |
| Boost or power arc | `boost`, `power` | 0.10 s time constant; changes from one to the other in 0.08 s, once per car | vectors |
| Light on the metal | `g_lat` | `VirtualLight`, ±25° round −135° | cross-fade of three renders |

Not moving, on purpose: no start-up sweep (GT7's is not documented), and nothing blinks but the strip's tip.

## Reuse from the kit and common/

RESEARCH §10.3 lists what the dash takes from the kit, `common/` and the hero library, and why each own part exists.

- **Recipe:** [gt7_modular_tripod.rs](../../../../../tools/asset-forge/src/recipes/gt7_modular_tripod.rs) with `room.rs` (the garage picture and the crowned glass) and `trim.rs` (swept rings and window frames). `cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set gt7_modular_tripod`, on the local GPU lane. Never `build --force` into the masters.
- **Runtime files:** `assets/clusters/gt7_modular_tripod/`: `plate_cockpit_{0,1,2}`, `plate_hood_{0,1,2}`, `box_{0,1,2}`, `suggest_{0,1,2}`, and for the compact layout `plate_compact_{0,1,2}`, `box_compact_{0,1,2}`, `suggest_compact_{0,1,2}` (light at −135°, −160°, −110°), with their rows in its `ASSETS.md`.
- **Masters:** `D:\FH6\dashes\gt7_modular_tripod\masters\`. Look tests: `renders\plate_v3\`.
- **Caps to check on every key:** glints at most 0.35, 95th percentile at most 0.195.

- Page `07 · Gt7ModularTripod` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). The page is `489cb0aa-4cff-80d3-8009-10e47fa37a57`. The board's source is `D:\FH6\dashes\gt7_modular_tripod\boards\src\gt7mt_board_r51.mjs.txt`.
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\gt7_modular_tripod\boards\`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster Gt7ModularTripod` (cockpit and hood) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` on `*_cockpit.png` and `hood_*.png`, `unwrap` on both dials (the 276° sweep and fill), `static` for both views, `flash mockups/Gt7ModularTripod/sequence --frames 30-41` (only the strip), `sheet` of the strobe onset (dark until the alert), `cvd` (each telltale has its own pictogram), `probe` on the small labels, `blind`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters gt7_modular_tripod` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster Gt7ModularTripod --stats --bench-seconds 60 --bench-out mockups/Gt7ModularTripod/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked`, and once on a scaffold dash; switch cockpit and hood repeatedly for `DGM12` | GPU: `gpu-lock run`; tell TJX first |
