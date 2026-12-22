---
name: instrument-motion
description: Designs and builds the motion of an FH6 WheelDash cluster so that every part moves like the real instrument, from needles, turning bezels, drums, meshing gears, shutters and digit changes to lamps, light over metal, start-up, gear change, limiter and idle. Gives each movement its telemetry driver, model, sourced constants and kit type or KIT GAP, the split between Blender sprites and live drawing, and tests that need no GPU. Use when you write or change a dash's motion plan, when a board, a Blender recipe or a cluster module gains a moving part, when a part moves wrong (reads past the data, buzzes on the limiter, slips, crawls backwards, carries its highlight round), or when the flash audit flags a moving part. To audit a finished dash, use driver-glance-and-motion-audit.
---

# Instrument motion

Every moving part is driven by the car, through a mechanism you could build, and never at the cost of the reading.

| Word | Meaning here |
|---|---|
| token `needle` | an entry of the `motion` block of `data/design_tokens.json` |
| 0.070 s, ζ 0.75 | a spring's period and damping, as `fh6_kit::SpringSpec` takes them |
| `porsche_analog/…`, `common::…` | under `crates/fh6-clusters/src/clusters/` and `crates/fh6-clusters/src/common/` |
| `anim.rs`, `cluster.rs` | under `crates/fh6-kit/src/`; `fh6_kit` exports `Spring`, `Smoothed`, `Hysteresis`, `Easing`, `Tween`, `Strobe`, `StrobeClock` |
| CLUSTER_PROMPT | `program/phases/07-cluster-factory/CLUSTER_PROMPT.md` |
| Branch | code that is not on `main`; section 5 of the reference names the branch and the command that reads it |
| the shared rules | `crates/fh6-clusters/src/clusters/AGENTS.md`, what holds for every dash |
| KIT GAP | the shared code lacks it. Build it in the dash's own folder and name it in its `HANDOVER.md`; a dash thread does not edit shared files (CLUSTER_PROMPT, "Edit nothing outside them"). One exception: a missing Blender part or material may go into `tools/asset-forge/src/hero/`, named in the handover too |
| private | the function is not public. Copy it, with its test, into the dash's own folder |

**The reference** is [references/gears-and-measurements.md](references/gears-and-measurements.md). Read it before you draw two parts that touch, choose a gear ratio, or write a mover from scratch. For the OSD, take its springs, its own movements and its commands from `crates/fh6-osd/SKILLS.md`; the review frames below are a dash's.

## 1. The reading comes first

A reading is **late** when it is more than one display frame behind the telemetry (root `AGENTS.md` rule 7). It is **false** when it shows a value the car never had, or a state that is over. The table holds all the smoothing a reading may have. Only the start-up sweep lifts the hands off the data, for 0.65 s, while the gear and speed figures stay live.

| Value | Smoothing it may have | Source |
|---|---|---|
| Gear, shift point, limiter, race flag | None. The raw `Signals` value on its own frame. Motion may follow the change, never delay it | CLUSTER_PROMPT closing review line 7, and RL7 to RL10; token `shiftLights.attackMs` 0 |
| Rpm or speed on a hand or ribbon | The token spring. Rpm adds feed-forward, which keeps it under one 60 Hz frame behind at 6,000 rpm/s. It may rest on the peak of a limiter bounce. It never passes the data | `anim.rs`, test `feed_forward_removes_ramp_lag`; `porsche_analog/readout.rs`; `common/tach.rs`, `approach` |
| Rpm on a lit scale | None needed: light has no inertia. A limiter hold is allowed | six built dashes draw it raw (reference section 3) |
| Digits | `Hysteresis` on the raw value: speed 0.6; rpm 100; power 1%, at least 3 hp; boost 0.3 psi | token `speedDisplay`; CLUSTER_PROMPT, "Hold every readout's digits" |
| A figure that follows a pedal or another raw input | At most four readings a second; 0 and 100 show at once | SimInputTrace, 2026-12-22: a brake figure that changed on nearly every frame could not be read, and it flashed |
| Power and boost on a hand or arc | `Smoothed`, 0.10 s. The figure beside it holds the raw value, as the row above says; PorscheAnalog's figure takes the smoothed one, so do not copy that | `porsche_analog/mod.rs`; `valkyrie_lmp1/mod.rs`, `POWER_TAU` |
| G, slip, rpm rate | 60, 80 and 40 ms, already applied in `Signals`. Add no second filter; a G ball has its token spring on top | `cluster.rs`, `SignalSmoother` |

## 2. Order of work

1. **List the moving parts** in the motion plan of the dash's `SKILLS.md` (what moves, driven by, model and constants, drawn how, status) and in the board's motion notes. Say what each part is fixed to, what it touches and where it rests. Done when every part that moves on the board has its row.
2. **One value per mechanism per frame.** The hand, its gears, the print that turns with it and its shadow all read that one value, so they start, stop and reverse on the same frame.
3. **Take the model from the mechanism.** A light hand is a spring. A motor runs at constant speed between two short ramps. A gear is a ratio. A lamp lights at once and decays. A hanging part is a pendulum (`common::charm::Pendulum`). A heavier part starts slower and overshoots less.
4. **Take the constant** from section 3 or from the dash's `RESEARCH.md`. A constant with neither is a guess: list it there under "Gaps (not verified)".
5. **Write the mover as its own type, in a file with no `Painter`.** It takes `dt` and this frame's values, never reads a wall clock and allocates nothing. Pattern: `porsche_analog/readout.rs`. Write its tests (section 6) before you draw it.
6. **Snap** every mover to the live value on the first frame, when `race_on` changes, and when `dt` is 0.09 s or more, because the dash was hidden (the host caps `dt` at 0.1 s). A view change also rebuilds the dash in mid-race (`common/hero_gear.rs`, `snap`). Pattern: `RESUME_DT` in `porsche_analog/mod.rs`. KIT GAP: no shared rule; seven dashes repeat it.

## 3. Movements

| Movement | Driven by | Model and constants | Build with | Looks wrong when |
|---|---|---|---|---|
| **Needle** | `rpm` with `rpm_rate`; `speed` | Spring, 0.070 s, ζ 0.75, feed-forward (token `needle`), with three rules. (1) Within 200 rpm of the limiter it rests on the peak: a smaller drop than that is held for 0.1 s, then sinks at 400 rpm/s. (2) No feed-forward for 0.15 s after a gear change (both `porsche_analog`). (3) What it shows stays between its last place and the data (`common/tach.rs`, `approach`). A speed hand runs without feed-forward: `Signals` has no speed rate, and the lag of 16.7 ms is half a mph at 30 mph/s (computed) | `Spring::update_tracking`, with `LimiterHold` (`porsche_analog/readout.rs`) and `approach`, both private. `feed_needle` in `porsche_analog/mod.rs` shows rules 1 and 2 at work, but has rule 3 only for the 0.15 s after a gear change: apply it on every frame. KIT GAP: `common::needle_dial::NeedleDial` has none of the three rules and reads 467 rpm low after the review upshift (computed, reference section 3) | It reads ahead at the top of a pull, dips under the new rpm after an upshift, or buzzes on the limiter |
| **Bar or ribbon** | `rpm` with `rpm_rate` | Lit segments can take the raw rpm with no spring, as six built dashes do. A liquid or a ribbon: spring, 0.070 s, ζ 0.9, feed-forward (token `ribbon`), with the same three rules | `common::tach::{TachArc, TachBar, TachChevron}` with `update_split`; no built dash uses them yet. KIT GAP: they have rule 3 only; `common::ribbon::PathRibbon` and the liquid tach `common::liquid::LiquidChannel` have none | Its end and the printed scale disagree |
| **Turning bezel or scale** | A new shift point or mode | Critically damped, 0.9 s, the short way round (`porsche_analog`, `TURN_PERIOD_S`). `Signals` holds a new shift point back until a gear change, a car change or low rpm, so a scale never turns under a pull (`cluster.rs`) | `Spring`. KIT GAP: `shortest_turn` is private to `porsche_analog/scale.rs` | Its highlight turns with it; the hand and its scale turn apart |
| **Drum** | `gear` | Critically damped, 0.080 s. The new gear starts 0.35 of a place out, so it reads on its first frame; a skip rolls one place (Branch `drum.rs`) | `Spring`. KIT GAP: no drum type | Two half numerals stand in the window; a skip spins through every gear |
| **Gear train** | The hand it is geared to | `turn2 = -turn1 * z1 / z2`, from the hand's angle each frame, with no spring of its own. Blur from a quarter tooth pitch a frame, always before half a pitch (Branch `porthole.rs`) | Arithmetic in a tested file. KIT GAP: no gear type or gear shape in the kit, and no wheel, pinion or rack in `asset-forge`. Two recipes on branches have a wheel, `toothed_rim` (reference sections 1 and 5) | Teeth slip, overlap or crawl backwards; both wheels turn the same way |
| **Shutter or carrier** | A mode, view or race event | A motor: constant speed between two short ramps. The McLaren branch gives each ramp 15% of the time, its own proposal (Branch `fold.rs`). A reversal starts from where the part stands. It reaches its seat without crossing it | KIT GAP: no ramped profile (formula: reference section 3) and no reversible move (`Tween` only restarts) | It glides like a menu, bounces on its seat, or leaves its bolts behind |
| **Digit change** | The held value | The new digit is whole on its frame, the gear's too (`Reveal::Instant`). `Reveal::Sequence` lights the segments in turn over 80 ms, so the gear would read late; no built dash uses it. `docs/design/families/sci-fi.md` still asks for it: ask Lead · Design before you follow that line | `common::speed::TabularSpeed`, `common::seg7::Seg7Number`, `Hysteresis` | A number rolls, cross-fades or flickers between two values |
| **Lamp** | A state in `Signals` | Full on its first frame. Off by decay, time constant 25 ms: 26% left after 2 frames, 7% after 4 (token `shiftLights`; `RELEASE_TAU` in `common/mod.rs`). End it on 0 once it is under 1e-4 (the shared rules, section 5). Only a boot warms a lamp up, over 0.15 s (`retro_cyber`) | `common::ShiftLights::update_split`; `common::race::AlarmColumn`, which ends at 1e-3; `common::shift::LimiterCue` for slow heat. KIT GAP: no public lamp type. The decay in `ShiftLights` never lands on 0, so its `animating()` stays true: leave it out of yours once the lamps have been off for 0.23 s, when 1e-4 is left (computed) | It fades in, so the cue is late |
| **G ball, liquid** | `g_lat`, `g_long` | They show the felt force: right G pushes the ball left, braking pushes it up. Nobody has checked the game's sign on a real lap (reference section 7). The ball: token `gBall`, 0.168 s, ζ 0.9. A liquid's surface tilts on token `fluidSlosh`, 0.62 s, ζ 0.35, under-damped on purpose. Both rest when the G does | `common::gball::GBall`, `felt_force`; `common::liquid::LiquidSurface` with `update_split`, so that drops hop on the limiter only | It moves with the acceleration instead of against it; a filter of its own makes it lag; a liquid moves at a standstill |
| **Light over metal** | `g_lat` | One light for the whole dash: −135° plus up to 25° at 1.5 g, critically damped, 0.150 s (`docs/design/TOKENS.md`, `light`). A sweep for an event starts at its cause, on its frame, and travels, for example at 4,000 px/s on an upshift (token `upshiftGlow`) | `common::VirtualLight` into `common::bezel::Bezel`, or into `OpticalGlass::metal` with `Brushed` and `aim` (`docs/specs/optics.md` section 7). Rendered metal: section 4. KIT GAP: a baked plate cannot be relit from its normal map | The highlight is painted on, runs on a timer, or moves on one part only |
| **Start-up** | The first `race_on` 0 to 1 the dash has seen | Hands sweep up in 0.35 s and back in 0.30 s (token `ignitionSweep`), never under the live value (Branch `needles.rs`). All of it ends within 1 s; the gear and speed figures are live from the first frame (token `boot`) | `Tween`, `Easing`; pattern `Boot` in `retro_cyber/mod.rs` (0.52 s). KIT GAP: `ignitionSweep` is not bound in `Tokens`; no shared boot clock | It replays after a pause; a review still catches it half-way; the gear waits for it |
| **Shut-down** | The host | None: the host hides the dash within one frame (root `AGENTS.md` rule 9; token `visibility`) | Nothing to build | The dash tries to fade out |
| **Gear change** | `gear` | The new numeral reads on its first frame and comes in from 24 px out at 1.12 scale on the token `fast` spring (0.168 s, ζ 0.9); a one-frame rim flash; one flourish of the dash's own on top (token `gearChange`). The hand falls when the rpm does, and its wheels run back with it | `common::hero_gear::HeroGear`. It does not draw the token's 50 ms outgoing numeral. Keep it out: two gears must not show (`driver-glance-and-motion-audit`, DGM5) | Several flourishes compete; a flourish moves the numeral |
| **Limiter** | `on_limiter` | Strobe at 10 Hz, half on, lit on its first frame (token `limiterStrobe`). The dark half keeps a fifth of the light, so a still does not look like idle (`docs/kit/README.md` section 13). Everything else: section 5 | `ShiftLights::update_split`, or `Strobe::LIMITER` with a `StrobeClock`; `LimiterCue` for heat, rising in 0.12 s (`retro_cyber`) or 0.25 s (`liquid_glass`). KIT GAP: `ShiftLights` falls back to its unlit ink in the off half; five dashes keep a private `STROBE_FLOOR` | It strobes from the shift point; a hand, hub or digit flickers with it |
| **Idle** | Telemetry only | Still: nothing moves while the telemetry holds (token `idle`). Life comes from the rpm, the G and events, and settles | `animating()` is false. The host already orbits the picture and dims a parked dash | A glow breathes; a light drifts on a timer |
| **Depth under G** | `g_lat`, `g_long` | Critically damped at 12 rad/s: numerals 0, tach 2, bezel 4 px per g (token `parallax`) | `Spring` with the period of `SHEAR_PERIOD` in `vision_spatial_glass/mod.rs`; that dash's px per g are its own. KIT GAP: the token is not bound | Numerals swim; a hand leaves its scale |

## 4. Sprite or live drawing

**Bake** what never changes its place against the light or its neighbours. **Turn or slide a sprite** for hands, wheels and shutters. **Draw live** what carries a reading or a palette colour, and every moving part's shadow. `blender-hero-assets` has the sprite frame, the light rig and the swing renders, `film-grade-hardware` the realism bar; this is what motion adds.

- **Draw order:** the plate rendered without the moving part, the part's shadow, the turning sprite, the parts fixed above it, the glass. A plate that still holds the part shows it twice.
- **Pivot:** the centre of `Frame::square`, the part pointing up, turned with `Painter::rotate_about`. Unroll the sprite with `visual-review unwrap` round that pivot: an off-centre part draws a wave.
- **Sprite frames** are for a part whose outline or depth changes, such as a folding shutter. Index them by position, not by time: `common::liquid::atlas_cell(cols, rows, frames, 1.0, index as f32)`, with the index held at `frames - 1`, because the function wraps.
- **Shadows of moving parts are live:** drawn before the part, offset on the screen away from the light, not turned with the part. The hero key throws them 1.28 px for each px of height, because it stands 38° up (`tools/asset-forge/src/hero/rig.rs`). A higher part has a softer shadow. Needle: 3 px, σ 2 px, 40% (`common/needle_dial.rs`). Wheel: (2, 3.5) px, σ 2.2 px, 80% (Branch `bugatti_tourbillon/draw.rs`). Baked contact shade (`ao.png`) goes only under parts that never move.
- **Fallback:** the vector drawn when a file is missing uses the same pivot and angle.
- **Cost:** a wheel blurred with six copies is six draws. The Pagani branch draws twelve while the light swings, because it fades in a second light key; an evenly lit wheel looks the same in each key, so draw only the first. The whole dash has 0.5 ms of GPU and 0.3 ms of CPU a frame (root `AGENTS.md` rule 7).

The highlight stays on the light's side while the part turns:

| Part | Render | Draw |
|---|---|---|
| Does not turn | 3 light keys: −160°, −135°, −110° | cross-fade by `VirtualLight` |
| Hand | 8 renders, the light every 45° round it | cross-fade the two nearest to light angle − turn (`porsche_analog/hardware.rs`) |
| Wheel that turns many times | lit evenly from all round: 12 soft lights every 30°, 50° up (Branch `ring_rig`). KIT GAP: no such rig in the hero library; write it in your recipe | turn it freely |
| Shiny hub or jewel on a turning part | its own sprite | leave it unturned |

**Gears that touch** (maths, helpers and a worked example: reference section 1):

1. Count the teeth on the rendered picture, not in its name: `$VR unwrap <sprite.png> --center CX,CY --radius IN,OUT --ppd 4 --straight` (`$VR`: section 6). A sprite named `wheel24` had 30 teeth, and a ratio read from the name slipped 0.94 of a tooth in 135 frames (reference section 4).
2. The pitch radii stand in the ratio of the tooth counts, and their sum is the distance between the centres.
3. Meshing wheels turn opposite ways. Wheels on one shaft share one angle.
4. A tooth faces a gap at rest. The right ratio then keeps it so.
5. Work out every angle from the hand's angle each frame. Added-up steps drift.
6. In the review upshift a hand on a 270° scale to 9,000 rpm moves 31° in one frame, and a 30-tooth wheel must stay under 6°. So its ratio is under 0.19, or it blurs on the frames over the limit (reference section 2).
7. A train that turns lights the same area all the time, so it counts as static for the brightness caps (the shared rules, sections 5 and 8): 0.20 linear luminance; baked highlights 0.35, with their p95 at 0.20, on every light key. Only Lead · Design lets a recreation go above them.

## 5. Flash and exposure

**The limit** (token `limiterStrobe`; `tools/visual-review/src/flash.rs`): flashing faster than 3 Hz covers at most 25% of any 10° field (331 px across at 0.60 m and scale 1.0), and no large saturated red area flashes. A change counts from 0.10 in relative luminance when the darker state is under 0.80. What strobes on the limiter also fits a box of 42 px on its longest side, glow included; a ring counts its stroke's width, and two symmetric beads may be 42 px each (RL13 in `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, newer than CLUSTER_PROMPT's "42 px tall"). `flash` tests only the height: `diff` in section 6 prints the box.

**A moving bright mark is a flash.** Every pixel it crosses goes dark, light, dark. `flash` prints which kind it found: `3 on / 3 off` is the 10 Hz strobe; `1 on / 1 off` (30 Hz) is a part that follows the limiter bounce. In the same 12 frames a held hand left 0 px at 30 Hz, and two hands that followed the bounce left 451 and 479 px (reference section 6).

**Remedies, in this order.** The film's worst field went from 55.61% to 20.23% with the first two (reference section 4).

1. Hold the part: for a hand, rule 1 of section 3. Slow the fastest step of a flourish, never of a reading.
2. Dim the marks it crosses, in linear light.
3. Spread the change: ramps at both ends, a wider band along the edge.
4. Lower the opacity last. Alone it leaves the burst where it was.

The fix is done when the flagged area is gone. If it moved to another part, change the movement.

**Staging, so that only the limiter strobes:**

| Part | At the shift point | On the limiter |
|---|---|---|
| The dash's own rev cue | steady, at its brightest | strobes |
| Hand, ribbon | follow the rpm | rest on the peak |
| Wheels, drum, shadows | follow the hand | rest with it |
| Digits | held | held |
| Gear | a steady cue | steady, or the 2 Hz pulse after 0.5 s when no strobe sits beside it (RL20) |
| Rim, hub, wash | steady | one steady rise (`LimiterCue`) |
| Sweeps, glints, flourishes | none | none |

**Reduced flash** (`FrameInput::reduced_flash`): the strobe becomes a 2 Hz breath 40% deep (`Strobe::breath`), and flourishes are left out (`liquid_glass`).

## 6. Check it

**Unit tests, no GPU** (`cargo test -p fh6-clusters --lib <snake_name>`, on the build lane). Step each mover at 60, 120 and 144 Hz, and once with the review telemetry: `review::sequence_frame(i)` and `held_sequence_frame(i, limiter_rpm)` through a `SignalSmoother`, at `SEQUENCE_DT`. `dash_gates` already covers allocation and hostile telemetry.

| Test | Copy the shape of |
|---|---|
| A climb, a hold and an upshift drop never read past the data | Branch `needles.rs`: `the_needle_never_reads_past_the_data_on_a_climb_a_hold_or_an_upshift_drop` |
| A bounce holds the hand still; an upshift or a lift lets go at once | `porsche_analog/readout.rs`: `a_bounce_off_the_limiter_holds_the_needle_still_and_an_upshift_releases_it`, `a_lift_out_of_the_band_ends_the_hold_at_once` |
| Wheel angle is hand angle times ratio; the mesh phase stays 0.5 over a full pull | Branch `porthole.rs`: `each_wheel_turns_at_its_hand_angle_times_its_ratio`; `mesh_phase` in the reference |
| Teeth blur before they alias, and never for one frame | Branch `porthole.rs`: `the_teeth_fade_before_they_alias`, `an_uneven_needle_step_never_flicks_the_teeth_for_one_frame` |
| A new gear reads on its first frame and settles in six | Branch `drum.rs`: `an_upshift_rises_from_below_readable_at_once_and_settles_within_six_frames` |
| A reversal starts where the part stands | Branch `fold.rs`: `an_unfold_runs_the_motor_then_settles_and_a_reversal_starts_from_the_current_angle` |
| A carrier never crosses its seat, stepped at an eighth of a frame | no test to copy: write it. The ruby's gaps in reference section 4 show the shape |
| The two nearest light renders are picked for every turn | `porsche_analog/hardware.rs`: `needle_weights_pick_the_two_nearest_renders` |
| The boot runs once, on a start the dash saw | `retro_cyber/mod.rs`: `boot_runs_only_on_the_first_observed_race_start` |

**On the renders.** `preview-export --cluster <Name>` writes `sequence/` (60 frames) and `held_sequence/` (96). It is a GPU job: run it through `gpu-lock` (root `SKILLS.md` section 5). The review tool is CPU only and needs no GPU lock; from source it is `cargo run --release -p visual-review -- <command>`, on the build lane.

```bash
VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
R=mockups/ValkyrieLmp1        # your renders: mockups/<Name>, or <folder>/<Name> after preview-export --out <folder>
$VR key                                          # gear, speed and rpm of all 60 frames
$VR motion $R/sequence                           # change per frame: stalls, spikes, strobe edges, the idle
$VR flash  $R/sequence --frames 30-41            # the short limiter hold
$VR flash  $R/held_sequence --frames 12-41       # held at the shift point: no 3 on / 3 off
$VR flash  $R/held_sequence --frames 45-71       # 27 limiter frames: every rate above 3 Hz
$VR flash  $R/held_sequence --frames 45-71 --scale 1.4 --out $R/review/flash_large.png   # the largest user scale
$VR diff   $R/sequence/frame_30.png $R/sequence/frame_32.png --delta 12 --anchor cockpit --region X,Y,W,H   # lit and dark at one rpm: "changed area" is the strobe's box
$VR sheet  $R/sequence/frame_{39..50}.png --anchor cockpit --region X,Y,W,H --cols 6 --out $R/review/gear_change.png
```

The sequences show the dash's first view: the cockpit, also for a raised HUD, which is drawn in the cockpit layout. Write `--anchor hood` for a hood-only dash.

| Frames of `sequence` | What happens | Look for |
|---|---|---|
| 0–9 | idle in N, 900 rpm | every hand, drum and wheel at rest; only the dash's own entry may still run (LiquidGlass's glass grows in) |
| 10 | 3rd gear, 2,600 rpm at once | the hand arrives without passing it |
| 11–26 | the pull, up to 480 rpm a frame | the hand never ahead of the rpm that `key` prints; wheels in mesh; no wheel that seems to stand still |
| 27, 28 | over the shift point, then on the limiter | the steady cue on 27, the lit strobe on 28; nothing else jumps |
| 30–41 | the bounce, 8,690 and 8,640 rpm; the strobe is lit on 28–30, dark on 31–33, and so on | hand, wheels, shadow and digits the same on every frame |
| 42 | 4th gear, 8,600 rpm | the new gear whole; the hold let go |
| 43–46 | rpm falls to 6,420 in two frames | the hand stops on it and does not dip; the wheels run back, blurred where they are too fast |
| 47–59 | the next climb | the hand is on its way up by frame 48 |

`held_sequence_frame` in `crates/fh6-clusters/src/review.rs` describes the 96 frames.

## 7. Checklist

Answer `yes`, `no` or `NOT ASSESSED` with the evidence (frames, px, a test name), in the dash's `HANDOVER.md` beside the `DGM` lines. Findings only, no scores. Answer IM1 on the board, IM6 and the tooth count of IM4 on the sprites, the rest on the code and the sequence.

- **IM1 Planned:** every part that moves has its row in the motion plan, and each constant there names its source or is marked as a guess.
- **IM2 One value:** everything geared to, printed on or fixed to a part takes that part's one value of the frame, and starts, stops and reverses with it.
- **IM3 Rest:** through a limiter bounce the hand and all it drives stay the same from frame to frame; a gear change or a lift lets go on its own frame.
- **IM4 Mesh:** for each touching pair the teeth counted on the render match the code, the wheels turn opposite ways, and a tooth faces a gap at rest and after a full pull.
- **IM5 No crawl:** in frames 11 to 59 every wheel turns less than half a tooth pitch a frame or is blurred, and none flips between sharp and blurred for one frame.
- **IM6 Pivot:** unrolled round its pivot, the rim of every turning sprite is a straight line.
- **IM7 Light:** at 0°, 90°, 180° and 270° of turn the highlight of every turning part stays on the light's side, or the part is lit evenly all round.
- **IM8 Shadow:** every moving part has a live shadow that goes with it, away from the one light, and no baked shadow is left where it rested.
- **IM9 Seat:** no part crosses its stop or rebounds unless its board asks for it, what is bolted to it moves with it, and a reversal starts where it stands.
- **IM10 Start-up:** it runs once, on a race start the dash saw, ends within 1 s, and the gear and speed figures are live under it; after a gap of 0.09 s or more no hand sweeps to catch up.
- **IM11 Flash named:** each area `flash` flags in `held_sequence` 12–41 and 45–71 is named with the part that causes it, only the strobe is `3 on / 3 off`, and the strobe's box is at most 42 px on its longest side.
- **IM12 Rest and calm:** `animating()` is true while any part moves and false at rest, and `reduced_flash` leaves out every flourish.
