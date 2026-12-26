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
| Rev band | rpm | raw on its frame. On the limiter it rests on the peak: a drop under 200 rpm holds for 0.1 s, then sinks 400 rpm per second (`rev.rs`) | kit arc in the plate's track, cut straight at its end | written |
| Speed band | speed | raw, the value the digits show; GT7's band ends within 0.1 of its figure | the same | written |
| Speed scale's end | the car's class, then its gearing | 160 to 280 mph by class; a gear whose speed per rpm holds within 1.2% for 0.5 s gives the real top speed; it only grows, on the default spring (`gauges.rs`). Numerals that slide in a pull are hard to read: let it grow at a stop, or at once when the band is within 5% of its end | ticks and numerals follow | written; the last sentence is a proposal |
| Tick strip | rpm, from the alert start to shift | raw, each lens whole; start 0.86 of the shift point, the constant all three GT7 dashes share, 120 rpm to let go; dark while the engine idles in the range | lit body and core over the baked caps, 5 px of spill | written from 0.93 (the token `stage3`) |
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
