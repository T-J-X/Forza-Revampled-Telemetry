# SimInputTrace: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r5.2, what the moving chart shows | `fh6-hmi-design-rules`, `instrument-motion` (IM1, IM11), `penpot` MCP on one writer | One generator writes all three layouts: `node sit_board_r5_2.mjs <out> <porsche_dial.png> stills`, or `motion` for 78 frames at 60 a second, cropped to the instrument. Run `visual-review flash` on those, not on stills. In Penpot, export through the page's root children: `export_shape` hangs the tab |
| Hard-coat macro | `comfyui-hero-textures` | One seamless 4096 px surface, `HARD_COAT` in the recipe. SDXL makes this metal pillowy (Tools · ComfyUI, 12-09), so test prompts and seeds first and look at them at 1:1 and at 4x |
| Plates and light sprites | `film-grade-hardware`, `blender-hero-assets` | The table below. FG4, FG7 and FG9 are the lines this plate can fail. Look tests without a build: `D:\FH6\orchestrators\tools\BLENDER.md` |
| Trace and code | `rust-best-practices`, `instrument-motion` | The trace first: measure its cost before anything else is drawn |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Flash audit on a full second of moving chart and on a hold of 21 frames or more, both views; a seeded blind read |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Benchmark crops: refs 01, 02 and 10 |

## Blender plan

The recipe `tools/asset-forge/src/recipes/sim_input_trace.rs` renders one scene per layout (cockpit, hood, compact) in Cycles at 256 samples and 2 px per 4K px, with three light keys, exposed 3 stops down, then graded to half with a knee at 0.12 and a ceiling of 0.33. z is in px; the rail's face is at 6. It compiles and its tests pass; it has not been rendered yet (2026-12-22).

| Part | Material and finish | Light and edge | Texture | Check at 1:1 |
|---|---|---|---|---|
| Face, z -8 | none: unshaded black | none | none | `#000000`, so the panel is off there |
| Trace glass, z -1 | etched cover glass, anti-reflection coated (about 0.5%), roughness 0.34 | one broad, dim veil; shade from the frame on the lit side | none: its pits are far below one pixel | no dot, weave or grid at 8 times the gain; 0.004 at most |
| Glass frame, 4 px wide, 2.6 px high | black chrome, polished | an outer cut, a flat face, an inner bevel down to the glass | none | a lit side and a dark side; no live dot lies over it |
| Two pedal light bars, cockpit and compact | half-round smoked rods in black-chrome frames, 2.4 px wide | a thin streak along each rod | none | an unlit rod reads as glass, 0.20 at most |
| Rev channel, floor at z -3 | the rail's metal, darker, roughness 0.44, drawn along the rail | a black wall, a 3 px cove, a polished lip 1.3 px wide and 0.7 px proud | hard-coat macro | a groove cut into the rail |
| Rpm thread, 14 px high; hood 12 | half-round clear light pipe | unlit: a thin line of light along the pipe | none | a glass rod, not a bar |
| 16 lens caps, 22 x 22 px; hood 18.5 x 20 | smoked polycarbonate, crowned 1.6 px, under a satin clear coat; a black-chrome collar of 1.9 px | one small window of light in each cap | none | a cap with depth when it is off, 0.20 at most |
| Red-zone cap and limiter fin | a smoked cap in the same collar; a thin fin 2 px over the rail | as the lenses | none | part of the same row |
| Frame: rim 4 px and rail 46 px, one piece | bead-blasted hard-coat anodise [.090, .090, .094], roughness 0.46 | a diamond-cut outer edge of 1.2 px, an inner cut of 0.8 px, a black wall down to the face | hard-coat macro, one repeat in 341 px | four tones across the edge at 3x, lit side bright, other side dark; the flat metal's p95 clearly above its p5 (the build prints both) |
| Divider fin, 1.6 px | black chrome | one streak that fades | none | a part, not a line |
| Light of the lit parts | the same scenes with only one group lit | the real spill on collars, lips and channel, cut out as sprites, drawn with `BlendMode::Add` | none | the glass still shows when lit |

- The rail falls off in light along its length: a small soft box over the lens end (`POOL`), so its two ends differ (FG4). RackFocus lost its first plates to flat dark faces.
- No screws and no end cheeks (Lead · Design). What makes it read as built is the lip, the cove, the collars and the bevel at the glass.
- The compact scene has the rev channel in a slim carrier, the window frame and two pedal slots, and no rim: its housing is orch-scrim's (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`).
- The steering rail stays a kit drawing.

## Motion plan

`trace.rs`, `revs.rs`, `geom.rs`, `line.rs`, `shade.rs` and `reading.rs` hold the movers, the layout and their tests, without a `Painter`. Sources: `RESEARCH.md` sections 4, 6 and 12, and the tokens `shiftLights`, `limiterStrobe` and `rev_stages`. "Guess" marks a value no source gives.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The paper: traces, marks, brackets, zones | `dt`, on the trace's one clock | 125 px a second; 64 Hz bins, interpolated, in a ring of 1024; x = the live end - age x 125, to a fraction of a pixel | straight lines between the bins, cut off exactly at the window's edge and drawn in pieces of at most 24 segments, each in its own whole columns, so that no seam shows; a level stretch is one piece | bins in `trace.rs`, pieces in `line.rs` |
| The glass: 0 to 100% lines, second lines, frame, print | nothing | stands still | 1 px lines, dashes 4 on and 4 off | in `geom.rs` |
| Live end and dots | raw `throttle`, `brake`, `steer` | this frame's value at age 0, 6 px inside the glass | a dot in each trace's form; none for a pedal that is up | point in `trace.rs` |
| Standstill and breaks | speed, inputs, `dt` | stops after 1 s under 0.5 m/s with no input; a step of 0.09 s or more leaves 94 ms of empty paper; a change of `race_on` clears it | nothing joined across it | in `trace.rs` |
| Shift mark | `gear` | drops on the frame of the change, then scrolls; neutral between two gears is no change | line of 2 px and number; the number fades out over its last 40 px (Lead · Design); a notch up or down | in `trace.rs` and `geom.rs` |
| Gap and overlap | both pedals, pressed above 2% | gap: brake within 0.5 s of the lift, read to 10 ms; overlap: both for 62 ms or more | a bracket on the floor; the same bracket turned over under the 100% line | in `trace.rs` |
| `COAST` | both pedals under 2% above 5 m/s | named once it has lasted 0.15 s, or 0.5 s after a lift | a 3 px line and the word on the floor | in `trace.rs` |
| Trail braking | brake over 2% and steering over 0.08 | on by bin | lines of the brake's own red along the travel, 3 px every 9; each ends where the brake's line crosses it, so none shows above the edge | in `shade.rs` |
| Pedal bars and steering tick | the raw values | no spring: they must agree with the trace's live end | light on the rods; a tick on the rail | not built |
| Numbers over the pedal bars | the raw values | at most four readings a second; 0 and 100 at once, and then for 0.34 s, so that a pumped pedal never makes more than three flashes a second | text; a pedal's 0 in the print's grey | in `reading.rs` |
| Rpm thread | `rpm` | raw rpm, no spring: a lit scale has no inertia | light in the pipe | in `revs.rs` |
| 16 lenses | `rpm` against `shift_rpm` | even steps from 0.75 of the shift rpm to the shift rpm; on at once, out a third of a step lower, decay 25 ms, 0 under 1e-4; the shift look ends 120 rpm under | lit sprite over the unlit cap | in `revs.rs` |
| Red zone, caret, limiter mark | the same stage | switch on the frame of the stage, no fade | sprite; triangle; fin | in `revs.rs` |
| Limiter lens | `on_limiter` | 10 Hz, lit on its first frame; reduced flash is a 2 Hz breath, Steady stays lit | the last lens only | in `revs.rs` |
| Limiter lane | time with `limiter_held` | on the paper; ends at the frame the engine left the limiter | two violet lines along the travel in an outline | spans in `trace.rs` |
| Gear, speed | `gear`, speed | `HeroGear::update(gear, 0.0, dt)`; speed through `Hysteresis` 0.6 | text; the speed right-aligned | not built |
| Light on the metal | `g_lat` | `VirtualLight`: up to 25 degrees at 1.5 g, 0.150 s | cross-fade of the three plates | not built |

## Reuse

- The recipe models its own caps and frame, so the prebuild kit's carrier and LED sprites are a fallback only.
- `Signals`, `StrobeClock`, `Strobe::LIMITER`, `LimiterStyle`, `HeroGear`, `common::label` (keyline text), `VirtualLight`, `logo::draw`; `Shape::Polyline` and `Shape::Polygon` for the traces.
- ValkyrieLmp1's private trace draws its ring in pieces of 8 with round ends, which thicken the line at each joint; `line.rs` gives each piece whole columns of its own instead. `PathRibbon` cannot hold a scrolling line.
- `common::ShiftLights` fills from the outside in and this rule from left to right, so `revs.rs` stages its own lenses.

## Commands

Checks run on GitHub at each push (`bash ~/Documents/Dash_Tools/bin/gh-check.sh --wait 40`). On the PC, each through its lane:

```
cargo test -p fh6-clusters sim_input_trace
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters sim_input_trace build --set sim_input_trace
cargo run --release -p preview-export -- --cluster SimInputTrace --out D:\FH6\dashes\sim_input_trace\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\SimInputTrace\sequence --frames 0-59
cargo run --release -p visual-review -- flash <render folder>\SimInputTrace\held_sequence --frames 45-71
```

## Gaps

- Shared code of this dash's making, on its way to `main`: `keeps_over_view_change` (PR 179) and the driven run-up for the review states (PR 182).
- The recipe's `moulding`, `cast` and `frame_part` are not in the hero library; SimPitWall's beam needs a lipped edge too.
- No shared trace ring in `common/`, and no kit API for the compact layout yet.
- `instrument-motion` has no line on stripes or texture that scroll; asked for as a row in `D:\FH6\orchestrators\SKILL-AGENTS-UPDATES.md`.

## Main review constraints preserved during reconciliation

Main records r5.2 R0 PASS on 2026-12-22 at 11:17 UTC (all three layouts);
use moving frames, not stills, for flash evidence. The compact scene shares
the scrim owner's housing. No render, plate PASS or hardware look test is
implied by the above implementation table. Test the hard coat at 1:1 and 4x,
inspect seams, and grade the real geometry before full renders. The branch
material values, repeat size, and line segmentation describe its implementation
rather than approval; check them against the recipe and r5.2 actual visuals.
Main's older eight-segment proposal and 96 px tile repeat are historical,
not automatic overrides of the unvalidated branch plan. Retain the three
layouts, original plates, and both shared-code gates. Inspect the steering
rail in the actual view; every hardware verdict remains in TASK.md.
