# HANDOVER: Dash · SimPitWall (catalog row 65): draft

Kept here until the gate: a `HANDOVER.md` in the dash's folder counts as a finished dash. State of 2026-12-22, head `48a41751` (125 tests of this dash pass on the PC; GitHub's last run, 51189585221 on `11e1aa4e`: all green). "Later" waits for the new plates. The limiter lines (46 to 67) are in `handover-draft_limiter.md`.

## What was built
- A dash that learns while you drive: the engine's power curve from full-throttle pulls, the car's own limit in the g-g diagram, and the best value of each channel. Two X-Y recorders draw it; gear and speed stand between them.
- Code: `crates/fh6-clusters/src/clusters/sim_pit_wall/`, 15 files, about 4,500 lines and 2,800 lines of tests. The learning logic never draws; the drawing never learns.
- Recipe: `tools/asset-forge/src/recipes/sim_pit_wall.rs` (Blender hardware for both layouts, moving parts as sprites, one ComfyUI granite).
- Shared places touched: its row and its scenarios in `docs/TELEMETRY_USAGE_MATRIX.md`, its entry in `DASH_SCENARIOS` of `dash_gates.rs`. No new dependency.

## Changes from the brief and from the real display
| Brief or real display | Here | Why |
|---|---|---|
| 14 shift LEDs in a row | none; the recorder's light pipe and the learned curve carry the revs | rev limiter law, "built into the dash's own form" |
| Cockpit and hood | cockpit only | the hood view was retired with board r4 (Lead · Design, 2026-12-16) |
| i2 and ATLAS are software | an X-Y recorder on a bench draws the same plots | "rendered hardware dominates"; Lead · Design's R0 of 2026-12-22 |
| A recorder's X axis covers about 45 px a frame on this ruler | the arm follows the raw rpm, up to 170 px a frame in an upshift | the reading comes first (RL2, RL8) |
| Tyre circles, lap delta | left out | their packet fields are not checked in the real game |

## Closing review
| Line | Answer | Evidence |
|---|---|---|
| 1 | yes | No button, mask or gamepad name in the module (search of 2026-12-22, 22:55 UTC) |
| 2 | yes, one field named | No `todo!`, stub or stand-in. `clutch` (packet byte 317) is not covered by the golden packets: it only stops the curve from learning, and only once the pedal has been seen let go |
| 3 | yes | No `unwrap`, `expect`, `panic!` or `unsafe` outside tests |
| 4 | yes | Hits only in `make` and in loading (`hardware.rs`); the two `push` calls in `gg.rs` write into rings of a fixed size. `warm_frames_do_not_allocate` passes on GitHub |
| 5, 6 | later | `preview-export` and the live bench on the final plates |
| 7 | yes | rpm, speed and gear are raw or the shared signals'; the arm leaves out dips under 1% and 0.1 s; the dash's own motion is the power pen (a recorder's constant speed) and 0.25 s on the g pen, on the limiter only |
| 8 | yes | Draws only in `draw`; `the_first_frame_and_the_end_of_a_gap_are_at_rest` |
| 9 | yes | bpy as Rust strings in the recipe |
| 10 | yes so far | All commits TJX, no co-author line; no name, path or mail address in the module. Again at the gate |
| 11, 12 | yes | Nothing copied to the game; no dependency added |
| 13 | yes on GitHub | Run 51189585221. The real output goes in at the gate |
| 14, 15 | yes | `dash_gates` hostile telemetry; `broken_numbers_…` tests in each learning file; `hostile_packets_leave_the_sheet_finite` |
| 16 | yes | `hardware.rs` draws the bench as plain shapes when a plate is missing; loading happens once in `make` |
| 17 | yes | Kit text; `face(…, host)` gives the driver's own font first place (`ink.rs`) |
| 18 | yes | No full fill; black glass is the app's pane (`binnacle.rs`) |
| 19 | yes | No clock in the module; `a_practice_lap_fills_the_sheet_for_every_review_picture` |
| 20 | yes, with a list | Palette roles for everything that has one. Nine colours of its own in `ink.rs`: five speed bands close to one brightness and four channel swatches (side G, fore and aft G, speed, boost). They are data, the same for every car; power takes the curve's palette colour |
| 21 | NOT ASSESSED | No glass or refraction in the dash |
| 22 to 24 | later | On the renders. Places: `everything_stands_inside_the_cockpit_envelope` |
| 25 | yes | `RESEARCH.md`: MoTeC i2 Pro, checked against McLaren ATLAS |
| 26 | yes | Four zones in `geom.rs`; the black glass is the app's |
| 27, 28 | later | Plates; sequence |
| 29 | later | The logo zone takes the car's logo or the name; review pictures need TJX's logo (2026-12-22, 21:52 UTC) |
| 30 | yes | Research, Penpot, ComfyUI, Blender. Each later change went to the board first (`HISTORY.md`) |
| 31 | yes | Sixteen frames on `07 · SimPitWall`; ids in `README.md` |
| 32, 33 | later | Granite (ComfyUI) and bench (Blender) |
| 34 | yes so far | All card work through `gpu-lock`, no cloud |
| 35 to 40 | later | |
| 41 | yes for the board | KPR1 to KPR5 in `RESEARCH.md` section 11 |
| 42 to 45 | later | |

## Motion (IM1 to IM12)
| Line | Answer | Evidence |
|---|---|---|
| IM1 | yes | Motion plan in `SKILLS.md`, twelve rows, constants with their sources |
| IM2 | yes | Light, arm, index, hairline and pen take one x from `Revs::fill`; on the g-g the rod, the tip and the upper index take one x (`pen.x`), the tip and the side index one y (`pen.y`) |
| IM3 | yes in the tests | `a_bounce_off_the_limiter_moves_nothing_but_the_strobe`, `the_power_pen_rests_on_the_limiter`, `the_power_pen_follows_a_lift_and_a_long_cut` |
| IM4 to IM6 | NOT ASSESSED | No gears and no turning sprite: every part slides |
| IM7 | later | The three light keys on the final plates |
| IM8 | yes in the code | `a_shadow_falls_away_from_the_light`; each sprite has a live shadow. On the renders later |
| IM9 | yes in the tests | `the_power_pen_crosses_its_scale_in_a_third_of_a_second_and_never_passes_the_value` |
| IM10 | yes | No start-up sweep; `the_first_frame_and_the_end_of_a_gap_are_at_rest` |
| IM11 | half | Limiter holds and breath: yes (`renders\motion_2026-12-22\`). Held shift: the arm shook at 30 Hz, mended in `48a41751`; audit of the new pictures is running |
| IM12 | yes | `a_still_dash_asks_for_no_frames`, `a_parked_car_stops_asking_for_frames` |

## Requests for shared code
- A mover with a constant speed and a dead stop (a recorder's servo). `Smoothed` is an exponential and `Spring` a spring; this dash has its own `motion::PowerPen`.
- A milled rail with a lip and a pocket in the hero library. The film library's `Plate` covers it once `claude/tools-blender-film` (PR 268) is on `main`.

## What sibling dashes must know
- A dash that draws what it has learned is empty on its first frame. `Cluster::history` lets its review pictures start after a drive of its own; the overlay never calls it.
- `Signals::limiter_held` keeps a large area calm through a bounce, but it lasts while the old gear's revs are still on the limiter. A dash whose look belongs to the gear ends it on the upshift itself (`Revs::update`).
- Two index marks that point at the gear are the limiter's sign here. Brackets and heavier bars were tried and read as the shift's cursors.
- Penpot scales shapes, not strokes: double the stroke widths of a zone that comes in at scale 2.
