# SimPitWall: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Learning logic | `rust-best-practices`, `instrument-motion` section 6 | Each part in a file with no `Painter`, with tests. Written: `session.rs` and its five parts |
| Board r5b, full and compact | `fh6-hmi-design-rules`, `automotive-hardware-parity`, `penpot` MCP on one writer | R0 passed on 2026-12-22. The answers that go beyond it are in board r5c, on Penpot too. Import a compact zone at scale 2 and double its stroke widths afterwards: Penpot scales the shapes, not the strokes |
| Stone | `comfyui-hero-textures` | One picture of lapped black diabase, `GRANITE` in the recipe: satin, not polished, crystals 1 to 2 px on screen. The beds are cut from the inside of its 4096 px, so it needs no seamless edge. Two SDXL etches failed here before (seam cross, dot grid, cracks): look at 4x and at 8 times the gain |
| Plates round 4 | `film-grade-hardware`, `blender-hero-assets` | The table below. Compare at 1:1 with `03-black-titanium-G04621.png`: a thin line of light on the top edge, one soft pool, the rest nearly black |
| Visual code | `rust-best-practices`, `instrument-motion` | Light and print may be written while the plates wait, on the four terms of `D:\FH6\orchestrators\BRIEFING.md` section 2; no look check, P6, goldens or panel before the plates pass |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | A limiter hold of 21 frames or more with the pen in the picture |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Benchmark crops: refs 05, 10, 12 and 14 |

## Blender plan

The recipe `tools/asset-forge/src/recipes/sim_pit_wall.rs` on the branch was rewritten on 2026-12-22, for r5b (`4e383a16`) and then for r5c (`50801512`): both layouts, the moving parts as sprites, keys at -135, -160 and -110 degrees. Blender renders each key one lamp at a time and the recipe adds the ten layers up, so a new balance of the light costs no render. Nothing of it has been seen yet; the first look test waits for the card. The plates of round 3 (`9ce54c96`), made for r4, passed, and at 1:1 they read as two black rectangles with a grey outline. Every row below is for r5c, from the bed up, with the sizes of its generator; "vector" is what the board shows. The rulings are Lead · Design's of 2026-12-22.

The plate stays blank where the kit prints: the rpm scale ends at each car's own limit, the g scale steps to 3 g, and the rail's title follows the player's unit.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Beds of both plots | black granite (diabase), lapped satin, on a rim 12 px wide with milled hold-down slots, 9 x 3 px at a pitch of 29.6 (`ref_14` scaled to this bed) | light falls off from the edge: rim p50 0.02 to 0.05, specks at most 0.20; inside the plots p99 at most 0.002 | ComfyUI stone | vector (rim 0.022, 0.0003 under the data) | stone and slots on the rim, black under the data |
| Light pipe | smoked diffuser in a milled channel with a polished land | lit: a bright core that falls off, with 5 px of spill on the channel's lips | none | vector | a pipe in a groove, not a strip |
| End cheeks | brushed black titanium, grain upright; each screw in a dark seat | polished lip; the left cheek's inner edge stays plain, so that two power ticks fit there | none | vector | the grain turns where a cheek meets the beam |
| Lower rail, 28 px tall | straight-brushed titanium, bare face p50 at most 0.045, with a black window let into its right half | the grain breaks the light up along the rail | none | vector (face p50 0.038) | the widest metal of the dash, brushed along its length |
| Top beam | brushed black titanium, grain along the beam (07:09 UTC, not bead-blasted as the r5 draft said) | polished rolled lip; its light is a pool that fades, never one line from end to end | none | vector | metal with a face, not an outline |
| Ruler in the beam | matte black scale tape, baked blank; the kit draws the numerals at cap 31 and the ticks (thousands 11 px, halves 20, tenths 9) | the tape sits lower than the lip | none | vector | the tenths can be counted; print 2.5:1 at the glance |
| g-g rulers, and the clamp bar of the report | as the beam, their tapes blank too; spun screws on the bar | as the beam | none | vector | no frame round the rows |
| Rev arm, two rods | polished steel, ending on the channel's upper lip; a top shoe with an index that touches the ticks, a bottom shoe on that lip | one thin streak on each rod | none | vector | the limiter piece stays one block |
| g-g arm | one steel rod of 4 px, 16 px beside the tip; its bracket holds the index over the tip | as the rods | none | vector | the braking trail stays visible |
| Pen carriages | beaded aluminium, spun bronze bush, clear tip | bright upper edge; a black bed shows no shadow, so the height shows where the carriage covers its rod | none | vector | a small part with thickness |

- Values from `film-grade-hardware` section 3: black titanium [.085, .086, .096] at .36, here with `mat::brushed`; its lips `mat::polished` [.24, .24, .265] at .15; carriages `mat::machined_alu`; rods `mat::polished(metal::STEEL)`. The library has no bronze: measure it on a photo and log it.
- Rails, cheeks and the channel are `Part::mesh` with one material per band. A rod that lies in the picture is `Part::extrude` with a bevel of half its width, because `Part::lathe` turns round the view axis; bush and screws are `Part::lathe`.
- Two parts that touch never share both finish and grain direction. Keep each metal's real colour and lower the exposure instead of darkening the material.
- One run holds the full and the compact layout, the three keys and every sprite (arm, rod, shoes, carriages), at double size (`Frame::envelope(..).scaled(2.0)`, then `img::box_down`). Asset check and stage 4 then see one request.
- The round 3 plate has one pixel at 0.362 in the -160 key: the next plate rolls it off to 0.35 or less with a knee (`img::cap_highlights`, commit `2e3b1a14`, not on `main`).

## Motion plan

Values are from `RESEARCH.md`, board r4 and Lead · Design's r5 answer unless the row names another source. "Written" means a type with its tests on the dash's branch.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev light, arm, index, hairline and pen in x | `rpm` | one value for all, no spring (RL2, RL8): the raw revs on the way up; on the way down a dip under 1% of the ruler and 0.1 s does not move it, because an arm that shakes from packet to packet is a 30 Hz flash; on the limiter it rests on the peak of the bounce. A real X axis covers 45 px a frame on this ruler (HP 7045A: 76 cm/s on 38 cm) and the review upshift (8,600 to 6,420 rpm in two frames) asks about 170: a deliberate departure, because the reading comes first | light in the pipe; arm sprite | written: all of them read `Revs::fill` (`revs::Crest`; `Signals::light_rpm` on the limiter) |
| Power pen on the arm | `power_watts` | a recorder's servo: 3 full scales a second, dead stop, no ease, no overshoot (HP 7045A, 76 cm/s on 25 cm; link in AGENTS.md). Held on the limiter, as a recorder's servo mute does. At no power it parks above the pipe | carriage sprite | written (`motion::PowerPen`), tested at 60, 120 and 144 Hz; at rest on the limiter for 0.6 s, then it sinks |
| Power curve | `rpm`, `power_watts` at full throttle | bands of max(250, max rpm / 48); learns at throttle 0.95 or more, gear 1 or more, over 3 m/s, from 0.15 s after a gear change; no line and no area where no band is known | kit line, 8 px | written. A slipping clutch (over 0.1) teaches nothing; the pedal counts only once it has been seen let go, because its byte is not yet seen in the real game |
| Raised bands | the pull that raised them | the curve's own colour at no more than half the pen's light, never the shift colour; steady for 1.5 s, out in 0.15 s, as the grown edge of the g-g; only a band that gains 1% or more is new | kit line on the curve | written (`curve::NewInk`) |
| g-g pen, arm | `g_lat`, `g_long` | the 60 ms smoothing that `Signals` already has; no spring on top | rod and carriage sprites | written; on the limiter it adds 0.25 s fore and aft |
| Trail and scatter | the same, coloured by speed | 32 points over 500 ms; 256 points at 64 Hz, 4 s | kit marks | written |
| Limit outline | the best g per sector | 24 sectors of 15 degrees; grows after 3 samples in a row, ignores more than 3.5 g, waits 0.5 s after a crash | kit line 1.5 px; the new edge 3 px for 1.5 s with its tag | written |
| Landing mark | an upshift | placed when the revs land, held 1.5 s, out in 0.15 s; the tag gives the power left and the power found. Where the window is too narrow it drops `LANDED`, then the powers | kit mark, and text in the rail's black window, in place of the peak figure | written |
| Shift cursors | `rpm` at or over `shift_rpm` | on and off on the exact frame | two 8 px lines | written |
| Limiter piece | `on_limiter`, also for a car with `no_shift_cue` (RL17, answered 2026-12-22) | `Strobe::LIMITER` on a `StrobeClock`: 10 Hz, half on, lit on its first frame; reduced flash is a 2 Hz breath. Pipe and curve read `sig.limiter_held`, which the kit keeps for 0.5 s after the last limiter frame and ends at once on an upshift (RL13) | kit rectangle, 39 x 27 px with its spill | written (`3c6c97df`) |
| Gear, LIVE and MAX figures, rpm flag | `gear`; the seven channels; `rpm` | `HeroGear` with no pulse; beside it nothing, the cursors of the shift, or the index marks of the limiter (`Revs::beside_gear`); `Hysteresis` on the raw value; a new maximum shows on its frame. The rail's peak and POWER MAX come from one source, and the rpm flag changes side with hysteresis (orch-motorsport, 07:46 UTC) | text | figures written |
| Light on the metal | `g_lat` | `VirtualLight`: up to 25 degrees at 1.5 g, 0.150 s | cross-fade of the three plates | plates of r5 to come |

## Reuse

- `common::HeroGear`, `common::speed::TabularSpeed`, `common::VirtualLight`, `StrobeClock`, `Hysteresis`, `common::race::draw_fixed` for the figures with decimals, `common::label` for the logo or name.
- `Signals::clutch` (0 to 1), not the raw clutch byte. `Signals` has no power or boost: take `power_watts` and `boost_psi` from the packet and check them for finite values.
- The dotted grid is about 1,650 dots. `Shape::Bar(SegmentedBar)` draws a whole dotted line as one primitive (`dashes` in `mod.rs`).
- Not `common::gball::GBall`: it plots the felt force. `PathRibbon` holds a fixed path of 129 points, so check it before you use it for the curve.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters sim_pit_wall
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters sim_pit_wall build --set sim_pit_wall
cargo run --release -p preview-export -- --cluster SimPitWall --out D:\FH6\dashes\sim_pit_wall\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\SimPitWall\held_sequence --frames 45-71
```

## Gaps

- No shared part for a lipped, milled rail: the recipe has its own `Block` (a rolled edge and one cut pocket). SimInputTrace's recipe (PR 186) has `moulding`, `cap_part` and `smoked`. Name both in `HANDOVER.md` for one shared part.
- No shared mover with a constant speed: `Smoothed` is an exponential and `Spring` a spring. `motion::PowerPen` is the pen's servo; name it in `HANDOVER.md`.
