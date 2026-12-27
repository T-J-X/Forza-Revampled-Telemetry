# RackFocus: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r7 | `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate`, `driver-glance-and-motion-audit`, the `penpot` MCP on one writer | Every open point in one round (TASK, item 1). Measure the on/off box and the soft tyres before you ask |
| Plate v2 | `film-grade-hardware`, `blender-hero-assets`, `comfyui-hero-textures` | The table below, all views from one recipe; bar stills 03 and 06. A cleaner obsidian texture only if the present one still reads as slate without its bump |
| Code | `rust-best-practices`, `instrument-motion` | `rack.rs`, `revs.rs` and `tiles.rs` hold no `Painter`; `mod.rs` draws what they say |
| Direction check | `fh6-visual-review`, `automotive-hardware-parity` | A sharp and a soft frame with the same data, beside r7, `ref_03` and `ref_08` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter; the ring's step per frame; the focus change must not draw the eye |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by Orchestrator · Motorsport |

## Blender plan

`rack_focus.rs` on the dash's branch made v1, the cockpit plate that passed on 2026-12-15. v2 is there too since 2026-12-22 (`3e70d971`): `plate.rs` (the hardware), `stone.rs` (the obsidian) and `studio.rs` (the light), with one layout table per view, 256 samples, a straight-down camera, an exposure 3 stops down and highlights rolled off from 0.12 to 0.35. Each view is one scene, cut into one picture per focal plane. The rows run from the stone up. "v2" is look test 4 of 2026-12-22; its luminances are measured on the posted picture.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Stone, plane 1 | polished obsidian: black, under a smooth clear coat of 0.03 | it shows only what it mirrors: one crescent under the rail that fades out above the numerals. The face falls away to the rail on a radius of 980 px | ComfyUI obsidian, seed 580001, in the colour only: `relief_bump` 0, tile 2600 px | v1 read as scratched slate, because its bump rippled the coat. v2 has that right, but the face is at 0.0005: no crescent yet | smooth glass with one soft light, beside still 03 and a real photo |
| Struck edge | the same stone, broken | each shell is a hollow with a crisp ridge, lit on the side away from the light | none | v2, up to 0.09; on no board | hollows, not scales |
| Rev bar slot, 1336 x 24 px, plane 1 | milled into the stone with a lip of 3.6 px; 60 smoked caps, 18 x 14 px | near wall dark, far wall lit | none | v1 was a strip on top; v2 reads as a channel | the caps sit below the face |
| Seats, plane 2: four tyres 74 x 40 px, two pedals 26 x 94, four telltales of radius 15 | smoked cabochons that start below the face, in a milled lip | lip, ledge, wall | none | v2: lips at 0.07 to 0.12, under the lamps' 0.17, which is the right order | second rank: no lip as bright as a lamp's |
| G dish, radius 60 px, plane 2 | black enamel, turned lip, painted engraving at half and one g | the lip rolls over into a shallow dish | none | v2: the paint is at 0.12 | the live dot is the brightest thing in it |
| Barrel, radius 41 px, 1,320 px long, plane 0 | aluminium, hard anodised and bead blasted; a brushed insert, 796 x 52 px, in a milled flat | a broad light on one side that dies before the middle, a thin rim on the other; grooves 7 px apart | grain `bead` and `linear` | v2: the round body is at 0.001 to 0.004, so only its edges show | a tube, beside the maker's photos |
| Iris ring, radius 43 px, and gear ring, plane 0 | the same anodise, turned round the barrel | a groove on each side; the witness line is on the fixed collar | the scale is painted live, ticks only | v2 has 36 teeth and needs a blurred ring for the pull (motion plan) | the ticks crowd towards the edges |
| Name ring, 206 px long, plane 0 | the same anodise, left blank | the logo is lit like paint on a tube: it dims towards the top and bottom edge | the car's logo, drawn live | v2: in the recipe, outside the posted picture | the logo sits in the barrel, as the maker's name does in its photos |
| Ten lamp windows, 62 x 38 px, plane 0 | smoked caps, 52 x 28 px, in a lip of 5.6 px | lip, ledge and wall in three tones; on the cap one small sharp glint inside a wide soft glow | none | v1 had grey pills. v2: the lips are right; the caps rise 5.2 px and look flat. The film's stones rise 0.62 of their half height: 8.6 px here | a lens with a curve, not a pill |
| Limiter jewel, window radius 19 px, plane 0 | a clear dome in its own window, 8 px from lamps 5 and 6 | white core; its light ends inside 42 px, so that nothing else strobes | none | v2: unlit, it reads as part of the row | the same when lit |
| Lamps, jewel, cells and telltales, lit | white light sprites, brighter in the middle, tinted live: a pod takes four colours | the light spills onto its own lip | none | v2: in the recipe, not seen | the glass is still visible when lit |
| Hood | the same parts from the same table, a ribbed grip at each end of the barrel, slot 857 x 22 px | a rim lit from the same side | the same | v1 has no hood; v2: in the recipe, not seen | the same metal and stone as the cockpit |
| Compact parts | the same parts at the sizes of the 1200 x 540 box | the same | the same | v2: in the recipe, not seen. The panel round the box is Orchestrator · Scrim & dash fit's | the same lamps as the cockpit |

To lift it: keep the real colour of the chrome and lower the exposure (3 stops on the film's plate), rather than darkening the material, so that the edges stay bright while the body stays dark.

## Motion plan

The pull, the revs, the tiles and the two rings are on the branch (`rack.rs`, `revs.rs`, `tiles.rs`, `barrel.rs`; `3e70d971`, 2026-12-22). Nothing is on screen yet. "Change" corrects that code or board r6; every other row is a proposal from r6, `RESEARCH.md` and the tokens.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The iris ring, the one value of the pull | combined G at 0.85 or brake at 0.35; a crash (over 3 g for under 0.05 s, read from the raw G) is ignored | a motor: even speed with ramps of 15% of the time at both ends, over 93 degrees from T22 to T2 in 0.30 s. That is 115 teeth a second on average, 136 at its fastest, on the lens's 134-tooth iris gear; [ARRI's cforce MAX](https://www.arri.com/cforceMAX) does 400 | `rack.rs`. KIT GAP: no ramped move | change: `rack.rs` eases the blur, so its ring would jump 30 degrees in one frame; this way 6 |
| Blur | the ring: sigma = 16 / T on plane 2, 4.4 / T on plane 1 | 0.7 px at T22, 2.4 at half time, 8 at T2; light to 70% with it | `Painter::layer(LayerOptions::blurred(sigma))`; under 1.4 px cross-fade with the sharp layer, at T22 the sharp layer alone. The plane's own plate picture goes into the same layer. Correct sigma for the kit's steps (`RESEARCH.md` 11.2, K2) | proposal |
| Focus back in | under 0.5 g and 0.35 brake for 0.4 s, 1.2 s after the start | the same ring back in 0.50 s; at 0.25 s the blur is down to 2.4 px. A new trigger turns it from where it stands | the same layers | proposal |
| Parallax between planes | lateral G: an iris shifts nothing, the driver's head does | plane 1 0.5 px, plane 2 4 px at 0.85 g; critically damped at 12 rad/s (token `parallax`) | layer offset | change: r6 and `rack.rs` tie it to the focus |
| Light discs | the ring | the G dot's radius r is 4 + 24 / T (5 px at T22, 16 at T2), its brightness falls by (5 / r) squared; flat, no outline | `Painter::fill` with a circle; shapes wider than 32 px take the blurred layer | change: r6 draws a bright outline, and its disc filter leaves 6 px round the pedals where 16 are needed, so they end square |
| Hood wings | the same ring | on the same frame as the centre | the same layers | change: `rack.rs` has a 0.05 s lead |
| Per-car threshold | the car's own G over a drive | 75% of its 95th percentile, between 0.6 and 1.2 g; 0.85 until 30 s are learned | none | in `rack.rs` |
| Rev bar | rpm | raw rpm, no spring; held at the limiter's peak | 60 cells | in `revs.rs` |
| Pods and jewel | rpm against shift; the limiter flag | full on the first frame, then a 25 ms decay that ends on 0; 120 rpm hysteresis; the jewel at 10 Hz | light over the baked lenses | in `revs.rs` |
| Gear | gear | the new one is sharp and whole on its first frame, on the token gear spring (0.168 s, damping 0.9). The board also lets the old one blur out in 0.05 s: leave that out, two gears must never read at once | `HeroGear` | proposal |
| Light on the metal | lateral G | the shared virtual light cross-fades the three keys | `plate_0` to `plate_2`; in v2 one such set for each plane | proposal |
| Pause, stale data, reduced flash | the host's flags | sharp at once after a pause; with reduced flash 0.50 s each way and 85% light | none | in `rack.rs` |
| Start-up | first race start seen | the ring turns from T2 to T22 over 0.50 s, once; gear and speed live throughout | the same layers | in `rack.rs` |
| T scale and gear, if r7 passes the barrel | the iris ring, by the same angle | a tick at angle a stands 43 sin(a) px from the witness line and narrows by cos(a). At 6.1 degrees a frame a 10-degree tooth moves 0.61 of its pitch and seems to run backwards; with 28 teeth it is 0.47 | live ticks, lit by the recipe's paint curve; the gear from its strip of 12 steps | in `barrel.rs`: 36 teeth, blurred from a quarter of a tooth a frame, fully from half |

## Reuse

- `common::ShiftLights` fills from the outside in; with ten pods it ends on the centre pair.
- `common::tach::TachBar::with_segments(60, gap)`, `HeroGear`, `TabularSpeed`, `gball`, `signed_bar`, `race::DataTile`, `label::logo_zone`.
- `common::tyre_slip::TyreSlipQuad` fills each tyre with its temperature colour, which is what the soft state needs.
- The kit's `Hysteresis` and `Strobe` do the states.
- SPIN and LOCK can use `race::tc_condition` and `race::abs_condition`: since 2026-11-28 their limit is 1.0, the grip limit of the game's normalised slip. Feed them the largest slip of the driven wheels and of all four, and hold them 0.1 s.
- The edges in `tyre_slip` (0.04, 0.08, 0.18) are still raw ratios: multiply the normalised slip by 0.08 first, as `tiles.rs` does.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters rack_focus
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters rack_focus build --set rack_focus
cargo run --release -p preview-export -- --cluster RackFocus --out D:\FH6\dashes\rack_focus\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\RackFocus\held_sequence --frames 45-71
```

## Gaps

- The kit blurs with a Gaussian only; a lens makes flat, hard-rimmed discs, so the dash draws those itself.
- The kit has no ramped move that can turn back half-way; `Tween` only restarts.
- The hero library has no turned ring with teeth, no crowned pill and no struck edge; the chat builds them as `Part::mesh`.
- No shared store for the G each car reaches.
