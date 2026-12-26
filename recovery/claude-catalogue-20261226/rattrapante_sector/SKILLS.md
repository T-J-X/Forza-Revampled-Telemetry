# RattrapanteSector: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Logic and movers | `instrument-motion`, `rust-best-practices` | `catchup.rs`, `motion.rs`, `geom.rs`: no `Painter` in them, no plate needed |
| Texture | `comfyui-hero-textures` | `hero::sdxl::Job` and `hero::texture::make_texture` at 4096 px: thin-ply carbon (the recipe's `ply.rs`), or black enamel if Lead · Design keeps it. The carbon was rendered on 2026-12-22 for the first parts of plate v2; Asset check has not seen it |
| Plate v2 | `film-grade-hardware`, `blender-hero-assets` | The table below. Stills 02, 03, 04 and 07 are the bar for rail, levers, gold and wheel; photos 03, 06 and 12 for wheel, batons and clamp |
| Board v4 | `penpot` MCP on one writer, `automotive-hardware-parity` | The plate at 1:1, the logo zone, mph, the lens, the housing, the compact box and the catch-up strip, in one round |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` and `art.rs` to the board |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter over 21 frames or more, the catch-up sequence, tooth aliasing |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`: Cycles at 256 samples, masters at 2x (`Frame::envelope(&frame::COCKPIT).scaled(2.0)`, then `img::box_down(&im, 2)`). The committed runtime files are v1.4, which came back; v1.5 is dropped. v2 stands in the folder `rattrapante_sector/` beside it, on the branch since `baa8dff2` (2026-12-22): `metals.rs`, `parts.rs`, `ply.rs` and `shape.rs`. v1 darkened each metal by its colour. v2 keeps the real colour and lowers `sc.rig.exposure` by 3 stops, so that the glints stay bright: keep that. Put every still part in one `Scene` at its true height.

The rows run from the deepest layer to the top.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Main plate, round the wheel | thin-ply carbon over a pearled floor, or German silver: asked, see TASK.md | polished bevel at the opening, a sink round each screw | the ply map, if carbon | v2 recipe; not on board v3 | the wheel lies deeper and takes the plate's shadow |
| Chronograph wheel, gilt | brass, circular grain, `mat::spun` | a thin bevel, 15 px under the steel wheel | none | v2 recipe; not on board v3: asked | warm, and darker than the steel above it |
| Split-seconds wheel | hardened steel, one flat ring at least 67 px wide (0.14 to 0.16 of the radius), circular grain, `mat::spun(metal::STEEL)`; steel pins and screws in polished sinks | polished bevel on both rims; 180 V teeth, 2 degrees, 7 px deep, cut into the ring; even light all round | none | v1.4: 400 loose ticks. v2 recipe: cut in, 0.9 degrees, on a 26 px ring with rubies. Ring, teeth and pins: asked | beside photo 03: a broad flat ring; no black between it and its teeth |
| Column wheel | steel ratchet of 14 saw teeth; seven columns stand on it with flat polished tops; blued screw | each column's shadow falls on the ratchet | none | v1.4: a flat cog. v2 recipe: both storeys | you see two heights and two tooth counts |
| Clamp arms, two | hardened steel, flat grained along the arm (`mat::brushed(metal::STEEL)`), one curved piece each; the right one with a tail to the column wheel | polished 45 degree bevel all round; at least 26 px wide at the jaw; a plain square nose as on photo 03 | none | v1.4: grey bars. v2 recipe: curved, 11 to 19 px, no tail on the right | the bevel is a clean bright line at 3x, the grain follows the curve |
| Clamp springs | thin polished steel blades, one to each arm (photos 03 and 12) | 2 to 3 px, high over the plate, each with its own shadow | none | missing | a bright hairline that presses on the arm |
| Movement bar | brushed titanium, lobes with blued screws | polished bevel; its shadow lies on the wheel | none | v2 recipe; not on board v3 | it stands above the wheel and covers the hands' roots |
| Ruby in its chaton | clear red dome, gold cup, three screws in `mat::anodised` blue | the studio's lights mirrored in the stone, its red on the cup's edge | none | v1.4: a flat pink-red disc on the turning wheel. Its place in the bar: asked | you can name the light in the stone |
| Flange | satin black enamel, sloped (approved), or the ply | a soft sheen near the lens; the rail's shadow falls on it | to make | v1.4 passed as satin; reads as flat paint | the slope and the step under the rail are visible |
| Red sector | oxblood in the flange's material, in a sunk cell | a thin metal lip, darker at the edge | the same | built, flat | a filled cell, not a painted stripe |
| Batons, double baton | rose gold, a roof: two long facets on a sharp ridge, a hipped inner end, upright walls, no flat top | lit facet about 7 times the dark one and fading along its length (photo 06: 0.71 to 0.10); a contact shadow | none | v1.4: 2.2 times, thin brown blocks. v2 recipe: a satin flat between two bevels | beside photo 06 and still 04: one ridge line, a copper reflection |
| Rail | spun grade-5 titanium, `mat::spun(metal::TITANIUM)`, polished end cuts | a core that breaks up along the spun grain and fades to dark on both sides | none | v1.4 BACK: flat top 6 px wide; v2 (`0f990a1a`): a satin crown with a polished lip; knee 0.20, broad light under 0.42, small spots under 0.75 | beside `02-natural-aluminium-G04351.png`: no even taupe band |
| Lens setting | brushed titanium frame, a dark rebate inside | thin polished inner edge | none | built | the crystal reads as set into it |
| Main hand | rose-gold lance, lume in a sunk surround | 3 to 4 px of gold each side; its shadow follows the light | none | v1.4 BACK: its gold edge is too thin | gold edge beside `crop_cockpit_02_mid_cruise.png` |
| Split hand, on top | blued steel, `mat::anodised` | one thin blue-white line | none | built | blue at a glance, never black |

- **Light:** a still part has three renders, keys at -135, -160 and -110 degrees. A part that turns has five, with the key at five angles in its own frame, blended by `art::turning`. A wheel turns less than one period under an even ring of lights.
- **The film's ruby:** `Part::dome` with `mat::jewel([0.42, 0.004, 0.022], 3.2, 7.8)` and `emit` [1.0, 0.006, 0.005]; without `emit` it glows white. Render it with `Passes { emission: true, .. }`.
- **Shadows:** a part h px above a surface throws its shadow about 1.28 h px away from the key light.

## Motion plan

"Code v2" is the branch's code since `baa8dff2` (2026-12-22).

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Main hand | rpm with its rate, clamped at 1.02 of the limiter | the token `needle` spring with feed-forward (`Spring::update_tracking`, 0.070 s, damping 0.75); no feed-forward for 0.15 s after a gear change, and never past the data | sprite, shadow under it | in code; code v2 adds the last two |
| Main hand on the limiter | the bouncing rpm | rests on the peak: a drop under 200 rpm is held 0.1 s, then sinks at 400 rpm a second, as `porsche_analog/readout.rs` does. On the board's car a 50 rpm bounce is 61 px at the tip | the same | code v2, `MainHand` |
| Split hand | rides on the main hand; on a forward upshift it freezes at the angle of the frame before | confirmed within 0.5 s; 1.2 s hold; back on the token `snap` spring (0.102 s, no overshoot) | sprite, on top; shadow 4 px away on the gold hand, 13 px on the dial | to change: held as an rpm, so the turning scale moves it |
| Coach arc | captured rpm against the shift point of the gear left | bands 100 and 300 rpm; none above 3 g, in R or N, or when the gear left had no shift cue | kit | to change: it takes the new gear's point, and the shift into top gear is not scored |
| Scale: ticks, batons, numerals | a new shift point at a gear change | critically damped, 0.9 s; hand and scale turn together, the held hand stays | kit and baton sprites | code v2, `ScaleTurn` |
| Shot group | the last five misses | 0.14 px per rpm, ring of five | kit | in code |
| Split-seconds wheel | the split hand's angle, 1 to 1 | blur from a quarter to half a pitch per 60 Hz frame: 2 degree teeth stay sharp up to 3,700 rpm a second, 0.9 degree teeth up to 1,700. Sharp from the capture's own frame | sprite turned within one period; copies over one pitch for the blur | code v2, `Wheel`; its 0.1 s smoothing leaves the held teeth soft for up to five frames: change |
| Chronograph wheel, if it stays | the main hand's angle, 1 to 1 | it runs on while the steel wheel stands; the same blur | one layer down | code v2 |
| Column wheel | each capture and each release | one step of 360/14 degrees on `snap`, from the capture's own frame | sprite | in code |
| Clamp arms | the capture and the release | shut on the capture's frame. On the release they open first and the hand leaves on the next frame; the jaw comes to rest 9 px off, on `snap` | one picture each, turned about its screw | code v2 turns them on `snap` both ways, 63 ms behind the hand at the capture: change |
| Light | lateral G | keys at -135, -160 and -110 degrees, token `light` spring | crossfade of the two nearest renders | in code; code v2 lights each part that turns by its own angle |
| Start-up | the first race start the dash sees | both hands sweep up together in 0.35 s and back in 0.30 s (tokens `motion.ignitionSweep`), never under the live revs | the hands | code v2, `Sweep` |
| Return after a pause | a gap of 0.09 s or more, or a new race | every hand jumps to the live value, no sweep | all | code v2, `RESUME_DT` |

## Reuse

- `common::VirtualLight` and `TabularSpeed`; the kit's `Strobe::LIMITER` and `OpticalGlass`.
- From `porsche_analog` on `main`: `readout.rs` (rest on the limiter), `feed_needle` and `RESUME_DT` in `mod.rs`, and `hardware.rs` (blend of the two nearest light renders).
- From `PaganiHorologerie`'s branch `claude/laughing-goldwasser-e3ac26`: the even light rig for turning wheels (`ring_rig`) and the tooth blur (`porthole.rs`).
- `boards\v3\PLATE-RECIPE-DRAFT.md` holds the prompts and seeds for the enamel (4101 to 4103).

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
- The hero library has no flat part whose chamfer has its own finish (`Part::extrude` has one material), no toothed ring and no ridged bar. This dash's v2 recipe has its own in `shape.rs` (`zoned`, `teeth`, `facet_bar`); other dashes with levers and wheels need the same.
- The kit has no alpha mask. Code v1 drew all the hardware again for every 4 px of the bottom fade; code v2 covers the hands' roots with the movement bar and fades only what lies outside it.
