# HANDOVER: Dash · CymaticResonanceField (catalog row 28)

**Chat / branch:** `claude/dash-cymatic_resonance_field`, pull request #57 (draft)  **Date:** 2026-12-23  **Result:** ◐ partial, a draft: the plates wait for the card

"Open" means not settled yet, with what settles it. At the merge every line is yes, no or NOT ASSESSED.

## Exit criteria
| Criterion (from `CLUSTER_PROMPT.md`) | Met? | Evidence |
|---|---|---|
| Introduction posted, chat not archived | yes | this dash's chat |
| `RESEARCH.md` with sources, five-golden notes, reuse inventory | yes | sections 10, 15, 17 and 20 |
| Penpot page with 4 states a view, ids in `README.md` and here | yes | `07 · CymaticResonanceField`, 6 states a view; ids below |
| One ComfyUI and one Blender asset visibly used, each with a row; before and after pair | open | the sand's grains (ComfyUI) are in the recipe since `19d1660e`; the plate (Blender) waits for its second render and Asset check |
| `HISTORY.md` and `TASK.md` current | open | at the merge |
| Module complete, no TODO, goldens pass | open | the goldens are the scaffold's (F31) |
| Stills, 60 frames and product page in `mockups/CymaticResonanceField/` | open | the final build's |
| Live bench report, GPU under 0.5 ms | open | GPU p50 0.198, p99 0.230 ms on `a90aa5e4`, an older build |
| Direction check posted and answered | yes | "Direction check" below |
| Closing review, visual review, three audits | open | after the plates |
| Every 4K master passed Asset check; RL1 to RL22 answered | open | sand macro b PASS on 2026-12-16; the plates have not been asked for |
| Six-lead panel on the final build | open | run by the category orchestrator |
| Merged, `MERGED` posted | open | |
| Draft pull request since the first push | yes | #57 |

## What was built
- The cluster, `crates/fh6-clusters/src/clusters/cymatic_resonance_field/`:
  - `plate.rs`: the free plate's modes and which figure an engine speed sounds, tuned to the car's own limiter.
  - `sand.rs`, `flight.rs`: the settled sand as pictures out of the recipe, and 2,400 grains that fly at a gear change and hop at a band change.
  - `tint.rs`: the light of the ring on the ends of the bars. `pane.rs`: the hood's pane of black glass.
  - `lip.rs`: the rev ring in the plate's glass lip, its four states and the jewel at the seam, which alone strobes.
- The recipe, `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`: `sand.rs` settles the sand on each mode (no card), `quartz.rs` gives each grain the face of a grain of ComfyUI's sand macro, `compose.rs` joins the plate's lamp groups.

## Verification output
```
GitHub `check`, run 51214905179, head e8cade3d: ALL GREEN (check, clippy, fmt, parity, all tests, dash_gates)
cargo test -p fh6-clusters --lib cymatic   44 passed; 0 failed   (code of e8cade3d)
cargo test -p asset-forge cymatic          29 passed; 0 failed   (code of 19d1660e)
```

## Visuals
- Board r1.3, both views: `D:\FH6\dashes\cymatic_resonance_field\boards\r1.3\`.
- The program's own render: `D:\FH6\dashes\cymatic_resonance_field\renders\2026-12-23_r1.3_code_d\`.

Penpot page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`), board ids after `7b8e2e5e-8173-80ab-8009-`:

| State | Cockpit | Hood |
|---|---|---|
| 01 idle | 233e2fc1a72c | 233e4ac15f07 |
| 02 cruise | 233e34b19ece | 233e4d041c6a |
| 05 build-up | 233e38ed2569 | 233e4f686817 |
| 06 shift | 233e3d49c0fb | 233e51cd0e13 |
| 03 limiter, jewel on | 233e41b89358 | 233e54212dfe |
| 07 limiter, jewel off | 233e46406386 | 233e567ab152 |

## My calls
- The sand is settled in the recipe, not in the cluster: the images made at load got new ids on every build and three gates failed.
- A flying grain stays under a luminance of 0.095, in the sand's own colour, and its light never adds up with another's. A new figure begins at most every 0.35 s. Before that the plate flickered at up to 30 Hz, and the flash audit said no twice.
- On the limiter the sand leaves a band change at once and takes the limiter's figure. Otherwise a fast pull reached the limiter under the figure of 4,900 rpm.
- The ring's glow has strength 0.3 instead of the tokens' 0.8. That is the board's glow, and it ends inside the envelope.
- Each grain has the face of a ComfyUI grain. The macro had passed Asset check and nothing drew it.

## Changes from the real display and from the brief
`RESEARCH.md` section 19 has all of them with their reasons. The four that show most: 20,000 grains instead of 14,000, no bow mark, no change with the throttle, and white gear and speed on a page whose base colour is blue (F28).

## Direction check
The self-review of the first build is issue 106: six reviewers and a checker on `ef7ace8b`, 34 findings confirmed. Their answers are in `D:\FH6\dashes\cymatic_resonance_field\review\`. `RESEARCH.md` section 22 has a line for each finding; still open are F1, F10, F16 and F17 (the second plate), F31 (the goldens). Lead · Design passed board r1.3 on 2026-12-22 with ten points for the code; `TASK.md` has them.

## The closing lines so far

This is not the closing review yet. That one is written on the final build together with its review panel, and only then does this section take its name (`review_panel_gate.rs`).

| Line | Answer | Evidence |
|---|---|---|
| 1 | yes | nothing in the folder names a button, a mask or XInput |
| 2 | yes | no `todo!`, no stand-in value; the inputs are the matrix row's seven (`rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `g_lat`, `race_on`) |
| 3 | yes | the workspace lints deny them; no hit outside tests |
| 4 | yes | `vec!`, `collect` and `std::fs` only at load; `dash_gates` green in run 51214905179 |
| 5 | open | the final build's numbers |
| 6 | open | live bench of the dash and of a scaffold dash |
| 7 | open | read once more at the closing review: gear and speed are the shared `HeroGear` and `TabularSpeed`, the ring reads the raw revs |
| 8 | yes | no code for hiding; `a_pause_replays_no_throw_…` and `a_dash_that_comes_back_replays_nothing` |
| 9 | yes | Rust only; the recipe uses the hero library's parts |
| 10 | open | the last diff is scanned before the merge |
| 11 | yes | nothing was copied |
| 12 | yes | no new dependency |
| 13 | open | the final head's run |
| 14 to 21 | open | the closing review |
| 22 to 29 | open | the plate look |
| 30 | no | the plate recipe was first written before the board had its ring; every change since went board first |
| 31 | yes | the ids above |
| 32, 33, 45 | open | Asset check |
| 34 | open | at the merge; no job ran in the cloud lane since 2026-12-08 |
| 35 | yes | "Direction check" |
| 36, 37, 39, 40 | open | the final build |
| 38 | yes | findings and yes or no only |
| 41 to 44 | open | the four audits on the final build |

Rev-limiter law. The ring is the plate's own glass lip, so the golden rule holds: no strip or row was added.

| Line | Answer | Evidence |
|---|---|---|
| 46 RL1 | yes | the lip carries build-up, shift and limiter |
| 47 RL2 | yes | one ring; the sand's tint reads the same stage |
| 48 RL3 | open | the lit cells of the second plate render |
| 49 RL4 | yes | `the_four_states_are_four_pictures` |
| 50 RL5 | yes | `the_shift_is_steady_and_only_the_jewel_strobes`; flash audit on the held shift, frames 12-41: worst field 205 of 21,526 px², tallest area 8 px |
| 51 RL6 | yes | `the_limiter_implies_the_shift_at_every_osd_shift_point` |
| 52, 53 RL7, RL8 | yes | the ring reads `Signals` only |
| 54 RL9 | open | the first frames past each threshold in the new sequence |
| 55 RL10 | yes | `the_shift_releases_under_its_hysteresis_and_never_shows_without_a_cue` |
| 56 RL11 | yes | `the_shift_is_the_brightest_ring`; summed light in the cockpit 27.8 thousand on the shift, 25.2 on the limiter |
| 57 RL12 | open | glance and blind read |
| 58 RL13 | yes | flash audit on the held limiter, frames 45-71: worst field 647 of 21,526 px²; the jewel alone, 28 x 18 px in the cockpit, 10 Hz, white; on the quick limiter, 30-41, 820 px². To be run again on the final build and on the hood |
| 59 RL14 | open | a `reduced_flash` render |
| 60, 61 RL15, RL16 | yes | `the_zone_follows_the_car_at_any_limiter`, `every_engine_climbs_the_ladder_one_figure_at_a_time` |
| 62 RL17 | yes | `…_never_shows_without_a_cue`; the limiter still shows in the jewel |
| 63 RL18 | open | `the_quiet_parts_stay_under_the_static_cap`; `static` on the plate look |
| 64 RL19 | open | `cvd` on build-up, shift and limiter |
| 65 RL20 | yes | the two arms meet under the gear, where the jewel sits |
| 66 RL21 | yes | the ring's stages are the family's; `RESEARCH.md` section 19 |
| 67 RL22 | open | the held sequence and a low and a high limiter |

## Assets and masters
| Runtime file | From | Licence | State |
|---|---|---|---|
| `sand_cockpit.png`, `sand_hood.png` | the recipe's solver and ComfyUI's sand macro b, seed 280202 | CreativeML Open RAIL++-M | not asked for yet |
| `grains.bin` | the recipe's solver | own work | in git |
| `plate_<view>_0..2.png`, `cells_<view>.png`, `jewel_<view>.png` | Blender, Cycles, lamp by lamp | own work | second render waits for the card |

Masters: `D:\FH6\dashes\cymatic_resonance_field\masters\`.

## Shared places touched
- The dash's own row in `docs/TELEMETRY_USAGE_MATRIX.md`.
- Still to come: its row in `crates/fh6-clusters/src/binnacle.rs`, for the cockpit's pane, once it has goldens.

## Requests for shared code
- `scrim::from_key` and the stops of the pane's chamfer are private, so `pane.rs` holds a copy of both.
- An `ImagePaint` chooses its smaller copy from the square root of the area's scale. A round picture laid down as a flat ellipse gets one that is far too small. The sand is drawn as polygons in unsquashed space for that reason.
- `preview-export` lays every still on black, so no glance test of a hood dash over a white bonnet is possible with the tools.

## What sibling dashes must know
- Flying particles flash. Light of crossing streaks adds up, and a grain that slows down at the top of its hop blinks. Keep each under a step of 0.10 in luminance, draw them solid under what is settled, and run the flash audit on the motion before the look check.
- Upright glass seen at a low angle mirrors what lies under the plate. A lamp above it lights only its round top.

## Known issues
- The limiter's rings of sand read 2.8:1 in front, 2.0:1 at the side and 1.6:1 at the back, against Lead · Design's 2.9:1. At 40 degrees of hue more light would turn them pale. Goes to Lead · Design with the plate look.
- The small box of 1200 x 540 comes after the merge.

## Review findings
Open: step 10, on the final build.

## Visual review
Open: V1 to V26, on the final build.

## Before and after pair
Before: `D:\FH6\dashes\cymatic_resonance_field\review\states_cockpit.png` (the first build, `ef7ace8b`). After: the final build.

## Review panel
Open: once, on the final build.
