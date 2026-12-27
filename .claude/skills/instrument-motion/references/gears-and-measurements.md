# Gears, measurements, branch code and credits

Reference for `../SKILL.md`. Section 1: mesh two wheels. 2: choose a ratio. 3: choose a spring, or a rule for the rpm hand. 4: what the film measured. 5: movers that a branch already has. 6: flash figures to compare yours with. 7: what nobody has confirmed. 8: credits.

"Computed" means worked out on 2026-12-21 from the formula or the source named beside it. "Film" paths are under `E:\SimDash-r05-Finish\r05F\` on the PC. Cluster paths are under `crates/fh6-clusters/src/clusters/`.

## 1. Gear maths

Angles here are degrees, clockwise on the screen, from 12 o'clock. The kit's angles are radians from 3 o'clock: take 90 off and convert. `z` is a tooth count. `phi = atan2(dx, -dy)` points from the centre of wheel 1 to the centre of wheel 2, with y down. A wheel's angle is the angle of one of its tooth centres. The wheel recipes of the Pagani and Tourbillon branches (section 5) put a tooth centre at 12 o'clock at rest (`toothed_rim`).

- **Ratio.** `turn2 = -turn1 * z1 / z2`. Each mesh changes the direction. Wheels on one shaft share one angle. For a chain, multiply the ratios (`bugatti_tourbillon/RESEARCH.md` section 4, "Gear chain").
- **Size.** Both wheels have the same tooth size, so the pitch radii stand in the ratio of the tooth counts, and their sum is the distance between the centres.
- **Rack.** It moves `r * theta` along its length (same source), with `theta` in radians and `r` the pitch radius of the wheel on it. Its tooth pitch is `2 * pi * r / z`.
- **Phase.** A tooth of one wheel faces a gap of the other when `mesh_phase` is 0.5. With the right ratio it stays 0.5 however far the wheels turn (computed: within 1e-13 of a tooth over ten turns, six tooth pairs).

```rust
/// Rest angle (degrees) of wheel 2 that puts its tooth in a gap of wheel 1.
fn mesh_rest_deg(rest1: f32, z1: f32, z2: f32, phi: f32) -> f32 {
    phi + 180.0 - (0.5 - z1 * (phi - rest1) / 360.0) * 360.0 / z2
}

/// 0.5 while the pair meshes. The distance from 0.5 is the slip, in teeth.
fn mesh_phase(a1: f32, z1: f32, a2: f32, z2: f32, phi: f32) -> f32 {
    (z1 * (phi - a1) / 360.0 + z2 * (phi + 180.0 - a2) / 360.0).rem_euclid(1.0)
}
```

Example (computed): a 40-tooth wheel to the right of a 30-tooth wheel (`phi` 90), both with a tooth at 12 o'clock, gives 0.5. They mesh as drawn. The same 40-tooth wheel straight above (`phi` 0) gives 0: tooth on tooth. Turn it by half its pitch, 4.5°.

A right phase does not prove clearance. Look at the mesh at 4x through one whole tooth. A design review sent back a rack whose teeth "only touch the wheel's tips" and asked for 2 to 3 px of overlap (`D:\FH6\dashes\bugatti_tourbillon\boards\v2.1\review_orch-reviewers\FINDINGS.md`).

## 2. Speed limits by tooth count

A wheel that turns half a tooth pitch or more in one frame seems to stand still or to run backwards (`bugatti_tourbillon/RESEARCH.md` section 4, "Aliasing limit"). The table is for 60 frames a second, the rate of the review sequence. Keep the same limits on a 120 Hz screen: a late frame shows two steps at once.

| Teeth | Pitch | Starts to blur (a quarter pitch a frame) | Limit (half a pitch a frame) | Turns a second at the limit |
|---|---|---|---|---|
| 10 | 36° | 9° | 18° | 3.0 |
| 12 | 30° | 7.5° | 15° | 2.5 |
| 18 | 20° | 5° | 10° | 1.67 |
| 24 | 15° | 3.75° | 7.5° | 1.25 |
| 30 | 12° | 3° | 6° | 1.0 |
| 40 | 9° | 2.25° | 4.5° | 0.75 |
| 60 | 6° | 1.5° | 3° | 0.5 |

**The hand steps to design for** (computed from the rpm that `visual-review key` prints; degrees for a hand that sweeps 270° over 9,000 rpm):

| Moment in the review sequence | Largest step in one frame | Ratio that keeps a 30-tooth wheel under 6° |
|---|---|---|
| The pull in 3rd, frames 19 to 21: the rpm itself | 480 rpm, 14.4° | below 0.41 |
| The upshift, frame 44: the hand under all three rules of section 3 | 1,024 rpm, 31° | below 0.19 |
| The same frame, the `needle` spring with feed-forward and none of the rules | 1,297 rpm, 39° | below 0.15 |

A wheel with a larger ratio must blur in those frames. The 13.5° a frame that the Tourbillon branch calls a typical upshift (`train.rs`) is less than half of the review upshift, so do not size a wheel by it.

**The blur.** The Pagani branch draws the sprite 6 times across two tooth pitches, copy `k` (from 0) at opacity `1 / (k + 1)`, so that all copies weigh the same (`draw.rs`, `draw_porthole`). It fades in from a quarter pitch a frame and is full at half a pitch. A flat disc in place of the teeth read as fake in its review. The raw speed made the teeth flick between sharp and flat for single frames, so the speed is smoothed over 0.1 s (`porthole.rs`; the dash's `RESEARCH.md`).

## 3. What each token spring does in frames

A step from 0 to 1 at 60 frames a second, no feed-forward (computed from the closed form in `crates/fh6-kit/src/anim.rs`; T and ζ from `data/design_tokens.json`, `motion.springs`).

| Spring | T (s), ζ | Overshoot | 90% there | Within 1% |
|---|---|---|---|---|
| `needle` | 0.070, 0.75 | 2.8% of the step | frame 2 | frame 5 |
| `ribbon` | 0.070, 0.90 | 0.15% | frame 3 | frame 4 |
| `snap` | 0.102, 1.0 | none | frame 4 | frame 7 |
| `fast`, `gBall` | 0.168, 0.90 | 0.15% | frame 6 | frame 9 |
| `light` | 0.150, 1.0 | none | frame 6 | frame 10 |
| `default` | 0.237, 0.90 | 0.15% | frame 8 | frame 12 |
| `slow` | 0.363, 0.90 | 0.15% | frame 12 | frame 18 |
| `expressive` | 0.322, 0.80 | 1.5% | frame 10 | frame 20 |
| `fluidSlosh`, for liquids only | 0.62, 0.35 | 31% | frame 12 | frame 69 |
| scale turn (`porsche_analog`, `TURN_PERIOD_S`) | 0.9, 1.0 | none | frame 34 | frame 58 |

- **Needle overshoot.** 2.8% of a 2,000 rpm drop is about 55 rpm past the data (`porsche_analog/mod.rs`, `feed_needle`).
- **Lamp decay.** With a time constant of 25 ms the light left after 1 to 6 frames is 51, 26, 14, 7, 4 and 2% (computed).
- **Motor.** Position of a move from 0 to 1 at time share `u`, with ramps of share `r` (0.15 in the McLaren branch's `fold.rs`) and `w = 1 / (1 - r)`: `w * u * u / (2 * r)` while `u < r`; then `w * (u - r / 2)`; then `1 - w * (1 - u) * (1 - u) / (2 * r)` from `u = 1 - r`.

### Rules for the rpm hand

The larger error of a hand comes from the feed-forward, not from the spring. `Signals::rpm_rate` is smoothed over 40 ms. When the slope changes, as at the top of a pull or on a gear change, it still carries the old slope and pushes the hand past the data.

On the review sequence (computed: the spring, the rate smoothing and each rule rewritten in a scratch script and fed with the rpm of `visual-review key`; the Rust was not run):

| Rule | Reads above the engine in the pull, frames 13 to 29 | Largest error after the upshift, frames 45 to 59 | Moves on the limiter, per frame |
|---|---|---|---|
| Token `needle` spring with feed-forward and nothing else, as `common::needle_dial::NeedleDial` | 241 rpm | 467 rpm | 17 rpm |
| `ribbon` the same way, as `common::ribbon::PathRibbon` | 250 | 422 | 20 |
| `ribbon`, held to the data, as `common::tach` | 0 | 142 | 20 |
| ζ 1.0, held to the data, as the Pagani branch's `needles.rs` | 0 | 122 | 17 |
| Limiter hold, and no feed-forward for 0.15 s after a gear change, as `porsche_analog` | 241 | 48 | 0 |
| **All three:** limiter hold, no feed-forward after a gear change, held to the data; ζ 0.75 | 0 | 44 | 0 |

No built dash has all three yet. The review pull climbs at up to 28,800 rpm/s.

Checked on a render: LiquidGlass puts a 60 rpm backlash in front of the `ribbon` spring. With that rule the script lands within 50 rpm of the bead measured on its sequence of 2026-12-16 (worktree `admiring-cray-fd889f`; frames 18 to 26 and 42 to 59). The bead reads about 210 rpm above the engine at frames 25 and 26, and about 140 rpm below it at frame 49.

A lit scale has no inertia. ValkyrieLmp1, BoschDdu, TeslaAdas, Gt7CockpitPro, Gt7HoodPro and RetroCyber draw the revs from the raw rpm with no spring, some of them with a limiter hold.

## 4. Measured on the Tourbillon film

| What | Result | Film path | Use on a dash |
|---|---|---|---|
| A carrier onto its seat, by Blender handle type, 60 fps | Automatic crosses the seat by 1.138 px and turns back. Vector strikes with a last step of 0.537 px. Auto Clamped ends with a step of 0.021 px, the chosen curve with 0.010 px | `mechanism\application.md` | Auto Clamped for a baked carrier. Two equal keys do not prove a still hold: measure it |
| Two carriers of one assembly | They stop 4 frames (66.67 ms) apart. The driven centre wheel turns on through the stop, 0.367° a frame | `mechanism\application.md` | Separate parts stop on separate frames. A driven wheel keeps its phase through a stop |
| A ruby onto its backing, every eighth of a frame | Gap 12.732, 7.936, 4.366, 1.974, 0.626, 0.084, 0 drawing units | `ceramic\motion02\production.md` | A damped seat: each step smaller than the last, none past zero |
| A pair whose ratio came from the file name `wheel24` | The wheel has 30 teeth. At 24:40 the pair slipped 0.936 of a tooth on the picture in 135 frames. A dry run at 30:40 slipped 0.000 | `Research\expansion\mechanism\Findings.md` | Count the teeth on the picture |
| Bright dial marks crossing the frame in a push-in | The worst field reached 55.61%, with 105 warnings in a row. The speed digits added less | `pipeline\motion02\challenge\measurements.md` | A moving bright mark is a flash |
| The cure for it | Largest step a frame cut from 0.003559 to 0.001761 of zoom, outer faces at 38% of their linear light: 20.23%. Dimming without slowing: 26.25%, on another bright part | same file | Slow it first, then dim |
| A light contact that rose too fast | Less opacity alone left the rise concentrated. 58% opacity, phase width 0.24 to 0.40 and 7 frames more at both ends cleared the 73 warnings of the bounded check | `bevel\motion02\production.md` | Spread a sweep in time and along the edge |
| Start-up light along a rim | Its crests span 35 frames (0.58 s). One shared trigger misses the local crests by 9.5 frames at best | `Research\expansion\score\Findings.md` | Light starts at its cause and travels |
| Light on touch-down | Two reflections leave the contact in opposite directions and come back softer on the bounce. A band that rides the part all the way down does not show contact | `optics\motion02\selection.md`, `sources.md` | The light belongs to the contact, not to the part |
| A dark band across a thin letter | A deeper band would risk cutting the T in two | `Research\expansion\optics\Findings.md` | Read the numeral on the crossing frame |
| The shadow of a raised part | Its edge gets softer as the part gets higher | `mechanism\mechanism.md` | A wider blur while a part is lifted |

## 5. Movers on branches

None of these was on `main` on 2026-12-21. The code was read, not run. Check before you use one:

```bash
B=origin/claude/laughing-goldwasser-e3ac26
git merge-base --is-ancestor $B origin/main && echo "on main now"
git show $B:crates/fh6-clusters/src/clusters/pagani_horologerie/needles.rs
```

| Branch `origin/claude/…` (head) | File | What it holds |
|---|---|---|
| `laughing-goldwasser-e3ac26` (`241bf232`) | `pagani_horologerie/needles.rs` | `Needle`: the shown value stays between its last place and the data; ζ 1.0, because the token's 0.75 rang past the data in that dash's review. `Sweep`: the start-up sweep |
| same | `pagani_horologerie/drum.rs` | `Drum`: the gear drum |
| same | `pagani_horologerie/porthole.rs` | `wheel_angle`, `Spin`: a wheel at its hand's angle times its ratio, with the blur. `ring_rig` in `tools/asset-forge/src/recipes/pagani_horologerie.rs` lights it evenly |
| `admiring-cray-fd889f` (`ec65a6fa`) | `bugatti_tourbillon/train.rs` | `wheel_deg`, `alias_limit_deg`, `aliases`. Three faults to correct if you copy it: `Z_WHEEL` is 24, but the sprite `wheel24_k0.png` has 30 teeth (counted; its recipe also says 30), so the limit is 6° and not 7.5°; the wheel turns 0.297 of its hand and the same way, where the car's hub of about 32 teeth turns it 32/30 the other way; and it is lit from one side, so its highlight turns with it. The dash's own `AGENTS.md` has the counts |
| `dash-mclaren-slim-display` (`a9ff648f`) | `mclaren_slim_display/fold.rs` | `trapezoid`, `Fold`: the motor profile, a reversal from where the part stands, the fold in perspective, a 4% overshoot that its board asks for |
| `dash-rattrapante_sector` (`5e9ff56a`) | `rattrapante_sector/catchup.rs` | `CatchUp`: a split hand that holds the rpm of an upshift for 1.2 s and then runs down on `snap`; a column wheel that moves one step per event |
| `dash-vernier_loupe` (`ff0b7a3c`) | `vernier_loupe/mod.rs` | A moving tape, smeared over one 60 Hz frame of exposure and drawn sharp under 1.5 px |
| `dash-koenigsegg_gyro` (`f36a44fb`) | `koenigsegg_gyro/mod.rs` | A whole frame that tilts with the steering: 4° at most, critically damped at 12 rad/s |

## 6. Flash figures to compare yours with

`visual-review flash`, run on 2026-12-21 on renders that were already on the PC, in `mockups\<Name>\` and not in git: PorscheAnalog in the main checkout; ValkyrieLmp1 and BugattiTourbillon in the worktree `admiring-cray-fd889f`; PaganiHorologerie in `laughing-goldwasser-e3ac26`; Gt7CockpitPro in `orch-sci-fi-71e8bb`.

**On the limiter** (`sequence`, frames 30 to 41; the rpm jumps between 8,690 and 8,640). All four pass the area limit.

| Render | `3 on / 3 off` (10 Hz) | 30 Hz | Why |
|---|---|---|---|
| ValkyrieLmp1, 2026-12-16 | 22,479 px | 0 px | only its ten lenses change |
| PorscheAnalog, 2026-11-27 | 4,637 px | 0 px | the hand rests on the peak (`readout.rs`) |
| PaganiHorologerie, 2026-12-16 | 313 px | 451 px | the hand and its wheel follow the bounce |
| BugattiTourbillon, 2026-12-16 | not listed | 479 px | the hand and its wheels follow the bounce |

**At the shift point** (`held_sequence`, frames 12 to 41; the rpm jumps between 8,470 and 8,530). Nothing may strobe here.

| Render | `3 on / 3 off` (10 Hz) | 30 Hz | Why |
|---|---|---|---|
| ValkyrieLmp1, 2026-12-16 | 22,474 px | 94 px | a render from before its strip was split: it strobes from the shift point |
| PaganiHorologerie, 2026-12-16 | not listed | 695 px | the hand and its wheel follow the wobble |
| Gt7CockpitPro, 2026-12-09 | not listed | 174 px, and 186 px at 20 Hz | small parts that follow the wobble |

## 7. Not confirmed

- **The McLaren motor.** Its 0.6 s in `fold.rs` is a placeholder until a film of the real screen is measured, and its 15% ramps are the dash's own proposal (`mclaren_slim_display/RESEARCH.md` section 4).
- **A start-up sweep on the real Bugatti Tourbillon or Pagani Utopia.** Neither `RESEARCH.md` found a source for one.
- **What turns in the real Utopia's porthole.** No source shows it (`porthole.rs`).
- **How long a real dashboard lamp takes to warm up or cool down.** The 0.15 s in `retro_cyber` is that dash's own boot.
- **The sign of the game's lateral acceleration in the cabin** (`ACCEL_X_CABIN_SIGN`, `crates/fh6-clusters/src/common/charm.rs`). Check it on a real lap before a part leans.
- **The slide time of the LFA's ring.** Not in `lfa_v10_nurburgring/RESEARCH.md`. That file also gives the needle spring a lag of 105 ms without feed-forward (section 4.2), which is `2ζT`; the kit has ω = 2π / T, so the lag is 16.7 ms.

## 8. Credits

Ideas in our own words. No text or code was copied.

- [iart-ai/motion-design-skills](https://github.com/iart-ai/motion-design-skills) (MIT), `animation-principles`: heavy parts start slowly and overshoot less; attached parts settle a little later than the main one; no more than about a third of the elements move at once.
- [heygen-com/hyperframes](https://github.com/heygen-com/hyperframes) (Apache 2.0), `motion-doctrine`: an effect starts on the frame that causes it; no idle loops.
- [scenario-labs/skills](https://github.com/scenario-labs/skills) (MIT), `scenario-blender-animation`: the handle type is a timing decision; measure the drift of a hold; the limit on roll per frame.
- [EL4CTEO/blender-skills](https://github.com/EL4CTEO/blender-skills) (MIT), `blender-animation`: when the last frame of a cycle repeats the first, leave it out.
- [remi-kailli/blender-procedural-animation-skill](https://github.com/remi-kailli/blender-procedural-animation-skill) (MIT), `procedural-blender-animation`: right end poses do not prove a clear path between them. Its file on mechanical motion is not in the film's copy.
- [ifBars/blender-agent-studio](https://github.com/ifBars/blender-agent-studio) (MIT), `blender-animation-workflow`: list the moving parts, the pairs that touch and the pairs that must not.
- [elvarofficial/teardown](https://github.com/elvarofficial/teardown) (MIT): one input drives everything.
- The film's own skills: `skills\simdash-animation` and `skills\simdash-motion-exposure`.
