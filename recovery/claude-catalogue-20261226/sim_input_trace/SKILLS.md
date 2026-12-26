# SimInputTrace: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r5.2, what the moving chart shows | `fh6-hmi-design-rules`, `instrument-motion` (IM1, IM11), `penpot` MCP on one writer | The generator writes the states. Before you ask, shift the chart by 125 / 60 px a frame for 60 frames and run `visual-review flash` on it, both views. Seat 4 stalled twice on `export_shape`: export through the page's root children |
| Hard-coat macro | `comfyui-hero-textures` | One seamless 4096 px surface, `HARD_COAT` in the recipe, seed 590031. Look at it at 4x for seams before Blender reads it |
| Plates and light sprites | `film-grade-hardware`, `blender-hero-assets` | The table below. FG4, FG7 and FG9 are the lines this plate can fail |
| Trace and code | `rust-best-practices`, `instrument-motion` | The trace first: measure its cost before anything else is drawn |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Flash audit on a full second of moving chart and on a hold of 21 frames or more, both views; a seeded blind read |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Benchmark crops: refs 01, 02 and 10 |

## Blender plan

The recipe `tools/asset-forge/src/recipes/sim_input_trace.rs` is on the dash's branch, with one scene each for the cockpit, the hood and the compact layout, to the boards' sizes; nothing of it is rendered yet (2026-12-22, 09:19 UTC). It renders one scene per view in Cycles at 256 samples and 2 px per 4K px, with three light keys, exposed 3 stops down, then graded to half with a knee at 0.12 and a ceiling of 0.33. The parts stand in the order of their layers, from the back; z is in px, and the rail's face is at 6. "On the board" is what r5.1 shows.

| Part | Material and finish | Light and edge | Texture | On the board | Check at 1:1 |
|---|---|---|---|---|---|
| Face, z -8 | none: unshaded black | none | none | black | `#000000`, so the panel is off there |
| Trace glass, z -1 | etched cover glass, anti-reflection coated (about 0.5%), roughness 0.34 | one broad, dim veil; shade from the frame on the lit side | none: take the recipe's 2 px `grain` out | a 4 px dot pattern, which goes | no dot, weave or grid at 8 times the gain; 0.004 at most |
| Glass frame, 4 px wide, 2.6 px high | black chrome, polished | an outer cut, a flat face, an inner bevel down to the glass | none | a grey line | a lit side and a dark side; no live dot lies over it |
| Two pedal light bars, cockpit only | half-round smoked rods in black-chrome frames, 2.4 px wide | a thin streak along each rod | none | outlines with a flat fill | an unlit rod reads as glass, 0.20 at most |
| Rev channel, floor at z -3 | the rail's metal, darker, roughness 0.44, drawn along the rail | a black wall, a 3 px cove, a polished lip 1.3 px wide and 0.7 px proud | hard-coat macro | a dark band | a groove cut into the rail |
| Rpm thread, 14 px high; hood 12 | half-round clear light pipe | unlit: a thin line of light along the pipe | none | a flat grey bar | a glass rod, not a bar |
| 16 lens caps, 22 x 22 px; hood 18.5 x 20 | smoked polycarbonate, crowned 1.6 px, under a satin clear coat; a black-chrome collar of 1.9 px | one small window of light in each cap | none | flat squares with a dot | a cap with depth when it is off, 0.20 at most |
| Red-zone cap and limiter fin | a smoked cap in the same collar; a thin fin 2 px over the rail | as the lenses | none | a flat red bar | part of the same row |
| Frame: rim 4 px and rail 46 px, one piece | bead-blasted hard-coat anodise, matte and even, in black titanium's colour [.085, .086, .096], roughness 0.36 | a diamond-cut outer edge of 1.2 px, an inner cut of 0.8 px, a black wall down to the face | hard-coat macro, one repeat in 96 px | an even grey outline and a plain band | four tones across the edge at 3x, lit side bright, other side dark; the rail's p95 at least twice its p5 |
| Divider fin, 1.6 px | black chrome | one streak that fades | none | a grey line | a part, not a line |
| Light of the lit parts | the same scenes with only one group lit | the real spill on collars, lips and channel, cut out as sprites, drawn with `BlendMode::Add` | none | a drawn glow | the glass still shows when lit |

- The rail's face is flat in the recipe (`LAND_Z`, no crown). Roll it 1 to 2 px over its height (a proposal), so that its upper and lower land differ: RackFocus lost its first plates to flat dark faces. Relief on the face fixed them, with the sky light and the surround picture cut for that plate.
- No screws and no end cheeks (Lead · Design). What makes it read as built is the lip, the cove, the collars and the bevel at the glass.
- The compact layout is the recipe's third scene, `COMPACT`; `geom.rs` still has the cockpit and the hood only (2026-12-22): the rev rail with 16 lenses of 30 x 30 units at a pitch of 38, the window frame and two pedal slots. No outer housing: that one is orch-scrim's (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`).
- The steering rail stays a kit drawing in this recipe. Say so on the board, or model it.

## Motion plan

Three files on the dash's branch hold the movers, the layout and their tests, without a `Painter`: `trace.rs`, `revs.rs` and `geom.rs` (`60f3d9d8`, 2026-12-22). The constants are theirs, from `RESEARCH.md` sections 4 and 6 and the tokens `shiftLights` and `limiterStrobe`. A value that no source gives is marked "proposal".

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The paper: traces, marks, stripes, brackets | `dt`, on the trace's one clock | 125 px a second; 64 Hz bins, interpolated, in a ring of 1024; x = right edge - age x 125, to a fraction of a pixel | traces and brake area in straight pieces, at most 8 segments a shape; shift marks 2 px (1.2 on r5.1) | bins in `trace.rs` |
| The glass: lines at 0 to 100%, second lines (since r5.2), frame, labels | nothing | stands still | dashes, 4 on and 4 off | not built |
| Live end and dots | raw `throttle`, `brake`, `steer` | this frame's value at age 0; dots 6 px inside the glass (proposal) | a dot in each trace's form | point in `trace.rs` |
| Standstill and breaks | speed, inputs, `dt` | stops after 1 s under 0.5 m/s with no input; a step of 0.09 s or more leaves 94 ms of empty paper | nothing joined across it | in `trace.rs` |
| Shift mark | `gear` | drops on the frame of the change, then scrolls; neutral between two gears is no change | line of 2 px and number; the number fades out over its last 40 px (Lead · Design); a notch up or down | in `trace.rs`, without the fade |
| Gap and overlap | both pedals, pressed above 2% | gap: brake within 0.5 s of the lift, read to 10 ms; overlap: both for 62 ms or more | a bracket on the baseline; the same bracket turned over | in `trace.rs`; the overlap is on r5.2, state 06 |
| `COAST` | both pedals under 2% above 5 m/s | named once it has lasted 0.15 s, or 0.5 s after a lift | text on the baseline | in `trace.rs` |
| Brake stripes | brake over 2% and steering over 0.08 | on by bin; stripes along the travel, so nothing flickers | striped area | flag in `trace.rs` |
| Pedal bars and steering tick | the raw values | no spring: they must agree with the trace's live end | light on the rods; a tick on the rail | not built |
| Rpm thread | `rpm` | raw rpm, no spring: a lit scale has no inertia | light in the pipe | in `revs.rs` |
| 16 lenses | `rpm` against `shift_rpm` | even steps from 0.75 of the shift rpm to the shift rpm; on at once, out a third of a step lower, decay 25 ms; the shift look ends 120 rpm under | lit sprite over the unlit cap | in `revs.rs` |
| Limiter lens | `on_limiter` | 10 Hz, lit on its first frame; the rest of the limiter look reads `sig.limiter_held`, which the kit keeps for 0.5 s after the last limiter frame and an upshift ends; reduced flash is a 2 Hz breath | the last lens only | in `revs.rs` |
| Limiter lane | time on the limiter | on the paper; stripes along the travel | stripes under the rule | spans in `trace.rs` |
| Gear, speed | `gear`, speed | `HeroGear`; `TabularSpeed` | text | not built |
| Light on the metal | `g_lat` | `VirtualLight`: up to 25 degrees at 1.5 g, 0.150 s | cross-fade of the three plates | not built |

## Reuse

- The recipe models its own caps and frame, so the prebuild kit's carrier and LED sprites are a fallback only.
- `LimiterCue`, `StrobeClock`, `Strobe::breath`, `HeroGear`, `TabularSpeed`, `common::label`, `VirtualLight`; `Shape::Polyline` and `Shape::Polygon` for the traces.
- ValkyrieLmp1's private trace: the pattern for a ring drawn in pieces of 8. `PathRibbon` cannot hold a scrolling line.
- `common::ShiftLights` fills from the outside in and this rule from left to right, so `revs.rs` stages its own lenses.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters sim_input_trace
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters sim_input_trace build --set sim_input_trace
cargo run --release -p preview-export -- --cluster SimInputTrace --out D:\FH6\dashes\sim_input_trace\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\SimInputTrace\sequence --frames 0-59
cargo run --release -p visual-review -- flash <render folder>\SimInputTrace\held_sequence --frames 45-71
```

## Gaps

- Shared code, agreed with the Coordinator on 2026-12-22: a dash that keeps its memory through a change of camera, and a driven run-up for the review states. Both are in [TASK.md](TASK.md).
- The recipe's `moulding`, `cast` and `frame_part` are not in the hero library; SimPitWall's beam needs a lipped edge too.
- No shared trace ring in `common/`.
- `instrument-motion` has no line on stripes or texture that scroll. The finding in AGENTS.md belongs there.
