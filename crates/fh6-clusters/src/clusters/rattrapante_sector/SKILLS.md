# RattrapanteSector: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Logic and movers | `instrument-motion`, `rust-best-practices` | `catchup.rs`, `motion.rs`, `geom.rs`, `lights.rs`: no `Painter` in them, no plate needed |
| Texture | `comfyui-hero-textures` | `hero::sdxl::Job` and `hero::texture::make_texture` at 4096 px: the thin-ply carbon of the main plate (the recipe's `ply.rs`), after the RM 50-03: SDXL draws it over a map of the plies, 4096 px, and Blender lights it by the direction of its fibres. Lead · Design said yes on 2026-12-22, for the main plate only. Asset check has not seen it |
| Plate v2 | `film-grade-hardware`, `blender-hero-assets` | The table below. Stills 02, 03, 04 and 07 are the bar for rail, levers, gold and wheel; photos 03, 06 and 12 for wheel, batons and clamp |
| Board v4 | `penpot` MCP on one writer, `automotive-hardware-parity` | The plate at 1:1, the logo zone, mph, the lens, the housing, the compact box and the catch-up strip, in one round |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` and `art.rs` to the board |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter over 21 frames or more, the catch-up sequence, tooth aliasing |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs` with its folder `rattrapante_sector/` (`metals.rs`, `parts.rs`, `ply.rs`, `shape.rs`): Cycles at 256 samples, masters at 2x in 16 bit, then `img::box_down(&im, 2)`. The committed runtime files are still v1.4, which came back; v1.5 is dropped. The recipe is v2 as redrawn on 2026-12-22 (`f3f271ea`), after photos 03, 06 and 12. The real colour of each metal stays, the exposure is lowered, and a knee holds the caps: metal 0.30 at p95 and 0.75 at the peak, Lead · Design's terms of 2026-12-22 for a part that copies a named photo. Still parts share one `Scene` at their true heights.

The rows run from the deepest layer to the top.

| Part | Material and finish | Light and edge | Status | Check at 1:1 |
|---|---|---|---|---|
| Main plate, round the wheel | thin-ply carbon, broad soft dark grey bands on black (Lead · Design, 2026-12-22) | polished bevel at the opening, a sink round each screw | in the recipe, rendered in the test | the wheel lies deeper and takes the plate's shadow; no stripes |
| Split-seconds wheel | hardened steel, one flat ring 0.146 of its radius wide, spun; two steel pins side by side in polished sinks, one pair on the whole wheel (Lead · Design, ruling 273) | 180 teeth of 2 degrees cut into the ring; even light all round | in the recipe, rendered in the test | beside photo 03: a broad flat ring; no black between it and its teeth; no tooth longer than its pitch |
| Column wheel | steel ratchet of 14 teeth; seven columns stand on it with flat polished tops; a still blued screw | each column's shadow falls on the ratchet | as above | you see two heights and two tooth counts |
| Clamp arms, two | hardened steel, flat and grained along the arm, one curved piece each; the right one with a tail under the bar | polished bevel all round; 26 px or more wide at the jaw; a plain square nose as on photo 03 | as above | the bevel is a clean bright line at 3x, the grain follows the curve |
| Clamp springs | thin polished steel blades, one to each arm (photos 03 and 12) | 2 to 3 px, high over the plate, each with its own shadow | as above | a bright hairline that presses on the arm |
| Movement bar | brushed titanium with a hump for the ruby, blued screws | polished bevel; its shadow lies on the wheel; it fades to black at the envelope's edge | as above | it stands above the wheel and covers the hands' roots |
| Ruby in its chaton | clear red dome, gold cup, three blued screws; it sits still in the bar (Lead · Design, 2026-12-22) | the studio's lights mirrored in the stone, its red on the cup's edge | as above | you can name the light in the stone |
| Track | plain satin black flange, sloped, as on the RM 50-03 itself (Lead · Design, 2026-12-22) | a soft sheen; the rail's shadow falls on it | in the recipe | the slope and the step under the rail are visible |
| Red sector | oxblood in the flange's material, in a sunk cell | a thin metal lip, darker at the edge | in the recipe | a filled cell, not a painted stripe |
| Batons, double baton | rose gold, a roof: two long facets on a sharp ridge, hipped ends, upright walls, no flat top; the double one is two bars of 12 px, 4 apart (hood 10 and 4), the outer 8 px of each lume, then a dark seam (photo 06: gap 0.36 of a bar, lume 0.28 of its length) | lit facet about 7 times the dark one, fading along its length (photo 06: 0.71 to 0.10); a contact shadow | in the recipe, rendered in the test | beside photo 06 and still 04: one ridge line, a copper reflection |
| Rail | grade-5 titanium with a satin crown and a polished lip, polished end cuts | a core that breaks up along the spun grain and fades to dark on both sides | in the recipe, rendered in the test | beside `02-natural-aluminium-G04351.png`: no even taupe band |
| Lens setting | titanium frame as one satin bevel, a dark rebate inside | thin polished inner edge | in the recipe | the crystal reads as set into it |
| Main hand | rose-gold lance, lume in a sunk surround | 21% of the width in gold on each side at the widest place (photo 06: 18%); its shadow follows the light | in the recipe | gold edge beside photo 06 |
| Split hand, on top | blued steel | one thin blue-white line | in the recipe | blue at a glance, never black |

- **Light:** a still part has three renders, keys at -135, -160 and -110 degrees. A part that turns has five, with the key at five angles in its own frame, blended by `art::turning`. A wheel turns less than one period under an even ring of lights.
- **The film's ruby:** `Part::dome` with `mat::jewel([0.42, 0.004, 0.022], 3.2, 7.8)` and `emit` [1.0, 0.006, 0.005]; without `emit` it glows white. Render it with `Passes { emission: true, .. }`.
- **The lamps' own light:** `lamps_`, `inlay_` and `lume_` are the same parts lit by nothing but a lamp, cut into the pictures the code lays over the metal with Screen.
- **Shadows:** a part h px above a surface throws its shadow about 1.28 h px away from the key light.

## Motion plan (IM1, 2026-12-22)

One value per part per frame. "Token" is `data/design_tokens.json`, "spec" REV-LIMITER-SPEC section 4, "skill" the `instrument-motion` skill, "board" board v3 (R0 PASS); a constant marked *guess* has no source yet and is judged on the sequence.

| Part | Driven by | Model | Constants and their source |
|---|---|---|---|
| Main hand (`motion::MainHand`) | `rpm` | spring with feed-forward; shown value always between its last place and the data | `needle` 0.070 s, zeta 0.75 (token); rests on the peak of a bounce within 200 rpm of the limiter, 0.1 s still, then 400 rpm/s; no feed-forward for 0.15 s after a gear change (skill) |
| Split hand (`catchup::CatchUp`) | the angle it had on the last frame in the gear that was left, then the main hand | held 1.2 s to the pixel, also while the scale turns under it; the jaws open one frame before it leaves, then a snap onto the main hand, no overshoot | 1.2 s (board); `snap` 0.102 s, zeta 1.0 (token) |
| Split-seconds wheel: teeth and pins | the split hand's angle, 1:1 (hand and wheel are one piece) | none of its own; the teeth blur at speed and are sharp from the capture's own frame | 180 teeth, pitch 2 degrees (Lead · Design, 2026-12-22); blur from a quarter to half a pitch a frame, speed smoothed over 0.1 s (skill); one pair of pins, 14 degrees ahead of the split hand. The ring under the teeth stands still: turned steel looks the same at any angle |
| Clamp arms | the clamp state: shut on the capture's own frame | shut at once, open on the `snap` spring | open by 5 degrees left, 3.2 right, about 9 px of daylight at the nose (*guess*, judged on the film strip) |
| Blade springs | their arm's opening | bend with it: turned about their foot by a fixed ratio | -6.4 degrees left, 7.6 right, so the tip stays on the arm's back (computed from the two pivots) |
| Column wheel | captures and catch-ups counted | `snap` spring, one tooth a step | 360/14 degrees: 14 ratchet teeth, seven columns |
| Scale: ticks, batons, numerals, coach marks, light on the track | idle, shift point and limiter of the live car | critically damped, all on one spring; at once for another car | 0.9 s (skill) |
| Shadows of the hands, arms and blades | their part's angle and the light | drawn live, thrown away from the light | 1.28 px for each px of height (film-grade-hardware): main hand 9 px, split hand 13 px and softer on the dial and 4 px on the main hand, arms 11, blades 6 |
| Light on every metal part | `g_lat` | `VirtualLight` spring; keys cross-faded, a turning part by its own angle | -135 degrees, 25 degrees of swing at 1.5 g (token) |
| Shift light: track, lume, lens setting | rpm at or over the shift point | whole on the crossing frame, off by decay; at 0.4 while the red sector is lit, so the shift stays the brightest state (RL11) | time constant 25 ms, 0 under 1e-4 (skill; token `motion.shiftLights` wants it gone in about 50 ms); lets go 120 rpm under (token `revStages`, RL10) |
| Red sector | `on_limiter` | as above | in at 98.5 %, out at 97.5 % of the limiter (shared Signals) |
| Double baton's inlay | `on_limiter` | dark until then (Lead · Design, 2026-12-22: the limiter lights one piece that is dark at the shift point); 10 Hz, lit on its first frame, its dark half at a fifth of the light | spec, RL13, RL14 (reduced flash: a 2 Hz breath 40 % deep) |
| Start-up sweep, both hands | none | none: a hidden dash is not updated, so no dash sees the race start (Gaps) | token `motion.ignitionSweep` |
| Speed digits | `speed` | hysteresis | token `speedDisplay` |
| Coach marks and the split hand's verdict | the capture's distance from the shift point of the gear that was left | on from the frame that confirms the shift to the end of the catch-up | go within 100 rpm, caution within 300, warning beyond (board) |
| Ticks between the shift point and the limiter | the live car's red sector | redrawn with the scale | one per 20 rpm where that leaves 12 px, else per 50 or 100, every 100 longer (Lead · Design, 2026-12-22) |
| Shot group | each upshift's distance from the shift point | a dot lands on the frame that confirms the shift | board |

Every mover snaps on the first frame, for another car, on a change of the race flag and after a gap of 0.09 s or more.

## Review states beyond the board's car (RL15, RL16, RL22)

Held states, both views: cruise, build-up, at the shift under the limiter, on the limiter, a held catch-up.

| Car | Idle, shift, limiter (rpm) | What it must show |
|---|---|---|
| Board's car | 900, 7,760, 8,000 | the red sector's 240 rpm at 83 px for each 100, a tick per 20 |
| Low revs (a diesel) | 700, 4,200, 4,500 | five numerals with room between them, no tick closer than 12 px in the red sector |
| High revs | 2,000, 11,600, 12,500 | the red sector's 900 rpm at 22 px for each 100: a tick per 100; no numeral hangs over the envelope |
| EV or a car with no shift cue (`no_shift_cue`) | 0, none, 16,000 | no build-up, no shift light, no coach; the limiter still lights its one piece |

Rev-limiter lines that need no render:

- **RL8** yes: `lights.rs` and `catchup.rs` read the raw `rpm`, `shift_rpm`, `on_limiter` and `limiter_held`; no spring decides a stage.
- **RL9** yes: `Lights::update` puts a stage's light on whole on the frame of the crossing; the strobe's first frame is lit (tests in `lights.rs`).
- **RL10** yes: the shift stage lets go 120 rpm under its threshold and on an upshift's own frame (tests).
- **RL15** yes in code: 12 o'clock is `shift_rpm` and the stop is `limiter_rpm` of the live car, on no rounded scale end (tests in `geom.rs`).
- **RL16**: the places of the numerals are tested; whether they read is answered on the renders of the four cars above.
- **RL17** yes: with `no_shift_cue` neither the stages nor the coach run, and the limiter still lights (tests).

## Reuse

- `common::VirtualLight`, `SpeedReadout`, `label::logo_zone` and `housing`; the kit's `Strobe::LIMITER`, `Spring`, `Smoothed` and `History`. In the recipe: `hero::mat`, `hero::geom`, `hero::part` and `hero::rig`; no script of its own.
- `common::face_light` (the driver's brightness for print and still metal) and `Strobe::limiter_light` (the driver's limiter style).
- From `porsche_analog` on `main`: `readout.rs` (rest on the limiter), `feed_needle` and `RESUME_DT` in `mod.rs`, and `hardware.rs` (blend of the two nearest light renders).

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters rattrapante_sector
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector
cargo run --release -p preview-export -- --cluster RattrapanteSector --out D:\FH6\dashes\rattrapante_sector\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\RattrapanteSector\held_sequence --frames 45-71
```

## Gaps

- `img::cap_highlights` is on this branch but not on `main`, and eight other branches hold it too: the merge must keep one version.
- The hero library has no flat part whose chamfer has its own finish (`Part::extrude` has one material), no toothed ring and no ridged bar. This dash's v2 recipe has its own in `shape.rs` (`zoned`, `roof_bar`, `facet_bar`); other dashes with levers and wheels need the same.
- The kit has no alpha mask. Code v2 covers the hands' roots with the movement bar and fades only what lies outside it.
- `OpticalGlass` has no sector outline: the lens is a rendered sapphire whose reflection is added.
- KIT GAP, the start-up sweep: the app updates no dash while it is hidden, so the first race start would have to come with the frame input.
- KIT GAP, figures on an axis: `Painter::number` centres a row of tracked figures half a tracking off (5.5 px here). `Face::onto_axis` makes up for it; it goes out when the kit does it itself.
