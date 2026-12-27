# ArcLadderCascade: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r4 | `fh6-hmi-design-rules`, `driver-glance-and-motion-audit`, `instrument-motion` (IM1), `kit-and-prebuild-reuse-gate`, `penpot` MCP on one writer | One bay drawn by the table below and turned by 20 degrees a step. The cascade as three frames. The ladder at 80, 90 and 100 % of the range |
| Look render for the board | `film-grade-hardware`, `blender-hero-assets` | The sphere and three bays beside references 01, 05 and 16 and the film still `02-natural-aluminium-G04351.png` |
| ComfyUI panorama | `comfyui-hero-textures`, `kit-and-prebuild-reuse-gate` (KPR8, KPR9) | `hv_hall_pano`: the dark test hall that the sphere, the balls and the plates mirror. The prompt names an empty hall, its walls and two rows of lamps, nothing else |
| Blender plate | `film-grade-hardware` (FG1 to FG12), `blender-hero-assets` | One scene, three light keys, three light groups |
| Code | `rust-best-practices`, `instrument-motion` | Each mover in a file with no `Painter`. The charge clock is computed at load and tested against RESEARCH.md 4.3 |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` | The flash audit on the cascade and on the held limiter; static over at least 7 states |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-sci-fi |

## Blender plan

Nothing is rendered yet. All still parts go into one `Scene` at their real heights, on `Frame::envelope(&frame::COCKPIT).scaled(2.0)`, with three light keys (the rest key and two azimuths in `Scene::swing`). Each metal keeps its real colour; start at -4 stops (`sc.rig.exposure`), then a knee. The sphere and the gap balls copy references 16 and 05, so board r4 asks for the brighter terms of real hardware for these two (shared rules, section 8). Every other part keeps the normal caps, and the plates stay at 0.20 until they are lit. Behind the numeral the sphere stays at 0.10 or under: white on it then reads 7:1.

The sizes were worked out on 2026-12-22, in px round (1920, 1835). Those of the stage and of the gap balls are ruled (item 1 of TASK.md); the others are the proposal for r4. They leave 95 px to the widest gear glyph and, over the crown, 8 px for the corona's glow: nothing may be drawn outside the envelope (closing line 24). The parts stand in order from the back to the front.

| Part | Size and place | Material and finish | Edge and light | Build with | Check at 1:1 |
|---|---|---|---|---|---|
| Carrier sheet | arch from 150 to 390 degrees, edges at radius 224 and 314 | clear acrylic, as on 01 and 05; r3's two thin rings become its cut edges | black in front; the cut edges take the gaps' blue | `Part::extrude`, `mat::glass` | no ring of metal; the edges light up only with a gap |
| Charging resistors, 22 | two rods in each of the 11 bays, 7 px thick, at radius 298 and 308 | black coated rod, `matte`, with bright end caps, `polished` | one long glint per rod, a contact shadow on the sheet | the lying-axis helper (see Gaps) | a thin wire at each end, no metal from stage to stage |
| Capacitors, 12 | 54 px along the arch, 44 px across, radius 268 to 312 | two turned end plates 8 px thick, `machined_alu`, rims `polished` at .15, a brass stud; between them a barrel of smoked clear resin that the charge lights from inside. The benchmark's barrel is brown and opaque: a departure to log | the rims gleam and go dark round the plate | the helper | two plates and a body, not one coloured tile |
| Gap balls, 11 pairs | 28 px, 9 px apart, across the arch, the gap on radius 260. On 05 the gap is 5 to 10 px between balls of 45; here it is wider, so that 2 px of black are left at 960 x 540 | `polished(metal::CHROME)` | on 05 each ball mirrors the gap before it, the gap after it and the main arc: two dots and a streak; under them a dark horizon | `Part::lathe` with a round `Profile` | the dots and the streak can be counted; black between the balls |
| Stems and leads | a stem with a nut behind each outer ball, inner balls bolted through the sheet; leads 4 px thick from each end plate to its ball | stems brass; leads white silicone, as on 01 | soft and round, inside the caps | the helper | no ball floats |
| Output ball | 28 px, centre at radius 236 under stage 12, 62 px from the sphere | as the gap balls | the main arc and the limiter's spark start on it | as the gap balls | nothing stands between it and the sphere |
| Supply lead | a cable from below to stage 1, the left foot | white silicone with a bare lug | a small light on the lug while the supply is on | the helper | it ends at stage 1 only |
| Sphere | radius 160, behind the gear | `metal::STEEL`, satin, grain round a lying axis from left to right, as on 16: `brushed` turned by 90 degrees. `spun` would put its bright wedge behind the numeral | one band of light that crosses the grain and ends on the ball, a horizon, a lit far rim. On 16 the band lies at 23 % of the height; here at 3 to 16 %, above the numeral | `Part::dome` | beside 16: a ball in a hall, no ellipse; the gear at 7:1 |
| Hall panorama | 4096 x 2048 px | `hv_hall_pano`, on a cyclorama round the scene | seen in the sphere, the balls and the rims | copy the cyclorama of `recipes/liquid_glass.rs` and the seam repair of `recipes/vision_spatial_glass.rs` | the two rows of lamps can be named in the sphere; no seam |
| Light groups | sprites of one bay, of the output ball and of the sphere | charge, gap spark and main arc rendered at once as red, green and blue in one `Passes { emission: true, .. }`, then split | a bay's own light does not depend on the key, so one sprite turned by 20 degrees serves all bays; what a key lights may not be turned | `git show ec65a6fa:tools/asset-forge/src/recipes/bugatti_tourbillon.rs`, line 109 | on the sphere the arc is a smear, as on 16, not a second arc |

## Motion plan

There is no code yet. Every row is a proposal until board r4 passes.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Light of each stage | raw `rpm`, `idle_rpm`, `shift_rpm` | no spring: light has no inertia. f = (rpm - idle) ÷ (shift - idle), held 0 to 1. The clock is 59.047 RC x f; the front p is k when stage k stands at half charge (RESEARCH.md 4.3); light of stage k = p - k + 1, held 0 to 1. So the stages are full at 1.9, 7.5, 16.8, 29.8, 45.2, 60.0, 72.3, 82.1, 89.5, 94.8, 98.3 and 100 % of the range. An upshift shows the new revs on its own frame (ruled) | the bay's charge sprite, turned by 20 degrees a step, `BlendMode::Add`, tinted by zone | full at half charge is ruled (item 1 of TASK.md); the rest is a proposal |
| Level of the ladder | raw `rpm` ÷ `shift_rpm` | at most 0.50 up to 0.75 (token `revStages.stage1`), then rising, full at the shift; with `no_shift_cue` it stays at 0.50 | the same sprite | proposal |
| Boost in the light | `boost` | level x (0.7 + 0.3 x boost over the highest boost seen); 0.7 without boost; `Smoothed`, 0.10 s; no effect in the shift and limiter states (RESEARCH.md 5) | the same sprite | proposal |
| Supply lug | `clutch` | dark with the clutch in; the stages keep their light. The packet byte (317) is not confirmed in the real game | `Painter::glow` at stage 1 | ruled (item 1 of TASK.md) |
| Shift corona and sphere rim | `shift_rpm`, off when `no_shift_cue` | on the exact frame, steady; off 120 rpm below it (token `revStages.hysteresisRpm`) | `Painter::glow` along the plates' rims and the lugs, never on a ball; light pass on the sphere | proposal |
| Limiter spark | `on_limiter` only | leaves the output ball, 28 px long, and ends 34 px short of the sphere; box 42 px with its glow; a new shape each time it lights; `Strobe::LIMITER` with a `StrobeClock`. Nothing else changes on the limiter, so the kit's `limiter_held` (PR 183) has no reader here | `Shape::Polyline`, `Painter::glow` | proposal |
| Cascade | rising edge of `gear`, forward gears only | at 0 ms gaps 1 to 3 burn, at 17 ms 1 to 7, at 33 ms all eleven and the main arc from the output ball; at 50 ms it is out. By time, not by frames. New jagged lines per shift; again after 333 ms at the earliest | gap lights 10 px, main arc 10 px core, blue halo: about 2,900 px² at half peak | the 10 px core is ruled (item 1 of TASK.md), the rest is a proposal; r2's arc from the crown goes |
| Its light on the metal | the cascade | on with its gap; off by decay, 25 ms (`RELEASE_TAU` in `common/mod.rs`), 0 under 1e-4 | gap and arc sprites, `BlendMode::Add` | proposal |
| Shift log | the revs on the frame before the upshift, minus `shift_rpm` | bar height 0.04 px per rpm, 2 to 20 px; in the window: within 150 rpm, or half the way to the limiter if that is less. A new bar enters at the right, the row moves 36 px on the token `fast` spring (0.168 s) | kit | proposal |
| Light on the metal | `g_lat` | one light, token `light` (0.150 s, critically damped) | three keys, cross-faded by `common::VirtualLight` | proposal |
| Gear, speed | `gear`, `speed` | `HeroGear::update`, never `update_on_limiter`: that one draws a 2 Hz pulse on the gear, which may not stand beside the strobe. `TabularSpeed` with 0.6 hysteresis | kit text | proposal |
| Start-up | first race start | the ladder charges once in 0.35 s and falls back to the live revs in 0.30 s (token `ignitionSweep`) | kit | proposal |

## Reuse

- `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::VirtualLight`, `common::label::{micro_label, logo_zone}`.
- `fh6_kit::{Hysteresis, Smoothed, Strobe, StrobeClock}`. With the row of lamps gone, `common::ShiftLights` has no use here.
- `fh6_kit::noise` with a fixed seed for the arc's path; `Painter::glow` for the corona.
- `chrome_matcap.png` and `chrome_fresnel.png` in `assets/clusters/kinetic_liquid_metal/prebuild/computed/`: a fallback for the sphere and the balls when a sprite is missing.
- Not suitable: AmgMbuxSupersport's `fuse_sparks` (embers, not an air arc).

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters arc_ladder_cascade
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters arc_ladder_cascade build --set arc_ladder_cascade
cargo run --release -p preview-export -- --cluster ArcLadderCascade --out D:\FH6\dashes\arc_ladder_cascade\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\ArcLadderCascade\sequence --frames 40-50
cargo run --release -p visual-review -- flash <render folder>\ArcLadderCascade\held_sequence --frames 45-71
```

## Gaps

- The hero library turns a body only round the viewing axis (`Part::lathe`). Rods, capacitors, stems and cables lie in the plate: one helper in this dash's recipe turns a `Profile` round a lying axis into a `Part::mesh`. Name it in the handover.
- `Rig` takes no panorama, and one emission pass holds all lamps. Both ways round are in the table above.
- `mat::metal` has no brass: use [0.910, 0.778, 0.423] from [physicallybased.info](https://physicallybased.info/).
- The kit has no spark shape: a jagged `Shape::Polyline` plus glow, in the dash's own folder.
- Not tried: whether the grain of `brushed` follows a part turned with `rotated(90.0)`. Look at it on the first render.
- Not read yet: Kuffel's high-voltage textbook, for the real erection time. The 50 ms is stylised either way.
- Gear glyphs at cap 210, measured on `SairaCondensed-ExtraBold.ttf` on 2026-12-22: digits 97 to 149 px wide, R 152, N 160, `10` 194 at 0.8 scale. The corner farthest from the centre is at 132 px, not at the 146 px that RESEARCH.md 11.6 estimated.
