# T50Floodlit: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v5's open points | `automotive-hardware-parity`, `fh6-hmi-design-rules`, `penpot` MCP on one writer | One picture for Lead · Design, the dial beside photos 01 and 08 ([TASK.md](TASK.md), "While you wait"); `MEASURED.md` holds each part's place and size |
| Suede | `comfyui-hero-textures` | Seamless, 4096 px, nap one way, local lane, seeds recorded. One master serves two places, black and the car's blue: make it neutral grey and let the material colour it |
| Plate | `film-grade-hardware`, `blender-hero-assets` | The table below. Plate v3.7 is one of that skill's two "ours" examples of what still reads flat |
| Motion | `instrument-motion`, `rust-best-practices` | `motion.rs` is on the branch since `81ca538b`, with its tests; the drawing still has to use it |
| Code | `rust-skills`, `optical-oled-physics-audit` | The lamp layers with `BlendMode::Add`; the logo zone; the compact box |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | A held limiter, the static map with the new plate, the live bench |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

The recipe of plate v4 is on the branch since `81ca538b` (2026-12-22 09:34 UTC; `t50_floodlit.rs` with `plate.rs` and `sculpt.rs` in its folder), and nothing of it is rendered yet. Plate v3.7 has near-black paints, so 20% of it is lit where the film has 80%. The new plate keeps each metal's real colour, 3 stops down, in one scene at true heights, lit twice:

- **The housing under the studio** (rows 1 to 7): `Rig::hero` with the four soft lights of `film-grade-hardware` step 3, three keys.
- **The dial under its lamps alone** (rows 8 to 14): no studio light, no swing. Each lamp is `Light::soft(name, dial angle - 90, 4.1, 222.6, 24.0, power)`, 16 px over the face at radius 222, with the rig `at` the dial centre. Board v5 turns each lamp amber on its own, so each of the six needs its own layer. Two renders give all six: three lamps at a time, `.tint` red, green and blue, split by channel (`film-grade-hardware`, "LIBRARY GAP"). Neutral metal keeps the split clean. The dash tints each layer with the live lamp colour. The recipe renders one white pass per lamp, which is as clean. But it has the face and the cap in the studio plate too, and gives blocks and needle no lamp at all: compare with photo 01 on the look test.

Rows run from the back to the front. "To do" follows board v5, passed on 2026-12-22, and means not rendered: the recipe has a part for each such row.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| 1 Hood underside, vents | black suede roof, `mat::alcantara`; three thin vanes; a satin bar below, `mat::brushed` | the vanes catch a thin light; black behind | black suede, nap one way | to do; v3.7 has a row of dots | the opening has a depth; the nap does not repeat |
| 2 Lower dash | the car's blue suede with one stitched seam, `part::stitches` | the darkest part of the housing | the same nap in blue | to do | even stitches |
| 3 Screens | black glass in a thin satin frame | no reflection over live data | none | built | black at rest |
| 4 Brows | smooth navy leather, about 45 px thick, rolled, gathered inside the outer bend, no stitching (photo 09), `mat::leather` | one soft broad highlight along the crest | none if `mat::leather` holds beside photo 09, else one ComfyUI nappa | to do; v3.7 has flat black strips | beside photo 09: the roll has a light and a dark side |
| 5 Rail and struts | satin aluminium, turning up to the tube's foot, `Part::extrude` | a lit top edge, a shadow under it | none | to do | the tube stands on something |
| 6 Switches | three black knobs a side with straight flutes, not a diamond knurl, `mat::knurled(base, pitch, true)`, on a bead-blasted carrier | a glint per flute; a thin white-lit ring at each base | none | to do | flutes can be counted at 3x |
| 7 Tube and lip | satin black, `Part::lathe` with one material per band; fine teeth that show on the top arc; one small flat at 12 o'clock | the tube runs from dark to light | none | near-black paint, reads as a cut-out: to do | a third tone between black and the lip |
| 8 Inner wall | a cone 20 px wide all round; its wide right side on photo 01 is the camera's place | about 6 times brighter at the lip than at the face | none | to do; v3.7 has a thin line | beside photo 01, same step from lip to foot |
| 9 Redline land | raised on the wall behind the rail, both ends chamfered, 1,000 rpm long on the car | lit like the wall, one step brighter | none | asked of Lead · Design (the passed board has a red patch on the rail); its length follows the car, so the kit draws it | reads as metal, not as paint |
| 10 Dial face | turned, circular grain: `mat::spun`, neutral, R, G and B within 10%. `mat::sunray` in RESEARCH.md is wrong here | one streak to each lamp and one opposite, straight or bent as Lead · Design answers | none | many thin even rays (`sunburst.png`): to do | unrolled: streaks in pairs, each pair on its lamp |
| 11 Rail, figures | matt white, two thin rings, rungs each 100 rpm in the first two and last two thousands; an open 4 | one level all round, no halo: 0.62, at Dim 0.35, at Dark 0.195 | none | kit; Michroma's 4 is closed: draw the 4 as `Shape::Polyline` | the 4 beside photo 01 |
| 12 Thousand blocks | steel bars from the wall across the rail | top dark (0.03), end and flanks lit, a short shadow toward the hub | none | 7 x 28 px, so try four kit tones from the lamp table first, as `gen5.mjs` does; an atlas only if that fails | they stand up from the face |
| 13 Oil lens | `Part::dome` with `mat::jewel` in a metal seat | a glint when off, red-orange when lit | none | built | a dome, not a disc |
| 14 Needle, gear cap | a milled blade, tip at 179 px once Lead · Design agrees (197 on the board), sides about 6 px apart; the red tip its own layer; cap `mat::spun` | both flanks alike (0.92 to 0.97 on photo 01) with a dark ridge (0.37); the cap's side lit, its top dark | none | built with one lit flank and a tip at 205: to do | straight edges at 3x; same look at four angles |

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Needle | rpm with its rate | token `needle` (0.070 s, ζ 0.75) through `Spring::update_tracking`, with the three rules of `instrument-motion` section 3 on every frame: it rests on the limiter, drops the feed-forward for 0.15 s after a gear change, and never passes the data | one sprite, `Painter::rotate_about` | `motion.rs` has all three (`Needle`); the drawing still runs without rules 2 and 3 |
| Two shadows | the needle's angle | place: lamp + (point - lamp) x H / (H - h), H 40 and h 7 in code, 46 and 8 on board v5, whose streaks use a lamp height of 16: pick one; depth: that lamp's share of the light there, E = w H / (H² + d²)^1.5; core blur 1.5, outer blur 5 | `Painter::shadow` on a `Shape::Line`, clamped to the face | built with a constant depth, as on the board: asked of Lead · Design |
| Lamps | rpm against `shift_rpm` | code: all from cool to amber from 0.9 of the shift point; level 0.4 to 1.0, 1.2 at the shift, 1.0 on the limiter. Board v5: from the top down, starting at 0, 0.12, 0.28, 0.34, 0.60 and 0.72 of the ramp, each over 0.28; level 0.62 to 1.02, 1.25, 0.80; at the shift the rim is 1.35 times brighter and the ground between the rays stays black. No spring: light has no inertia | the six lamp layers, tinted live | `motion.rs` has board v5's (`Flood`); the drawing still turns two lamps together |
| Streaks | nothing | lamps and driver do not move, so G never swings them | lamp layers | with the plate |
| Gear ring | the same ramp | closes clockwise from 12, shut from the shift point on | kit | built |
| Strobe | `on_limiter` only | 10 Hz, lit first, `Strobe::LIMITER`; the window at 12 o'clock, 34 x 9 px at radius 242 to 251, dark until the limiter; 36 x 10 px with its glow | kit | `motion.rs` has the one window, lit in top gear too; the drawing still has v4.1's two crescents |
| Red arc | shift point and limiter | turns only when `Signals` gives a new shift point; steady, brighter on the limiter | kit, untinted | built; as the land: asked of Lead · Design |
| Print level | the Face light setting | 0.62, 0.35 or 0.195, constant: it follows neither the revs nor the floodlight | kit | to add, with the shared setting from `KoenigseggGyro`'s branch |
| Gear | gear | `HeroGear`: whole on its first frame | text | built |
| Speed | speed | hysteresis 0.6 | text | built |
| G dot | lateral and longitudinal G | `GBall`, then a filter of 0.08 s on top: `Signals` already smooths the G, so drop one | kit | built; to check |
| Power and peak | `power_watts` | steps of 3; the peak of a pull holds until the next one (throttle 0.9 or more) | kit | built |
| Tyres, fuel, oil lamp | packet values | cold under 50 C, hot over 100 C; dark when the game sends nothing | kit | built; the unit the game sends is not confirmed |
| Light on the housing | lateral G | `VirtualLight` cross-fades the three studio renders, on rows 1 to 7 only | sprites | built for plate, needle and cap: take the dial out |
| Start-up | the first race start | none: no needle sweep is on record for the car (RESEARCH.md section 3); snap when `dt` is 0.09 s or more | nothing | built (`RESUME_DT`) |

With both flanks alike, the needle needs one render, not the eight that `porsche_analog/hardware.rs` cross-fades. Check it at four angles before you drop the keys.

## Reuse

- `common::{HeroGear, GBall, VirtualLight}` and `common::label::logo_zone`, in use. `common::needle_dial` cannot start its scale at 4:40, so the dash draws its own.
- `img::cap_highlights` and `img::box_down` came with the branch; the first is not on `main`. Try a knee of 0.12 and a ceiling of 0.35 with the glint's p95 at most 0.20: today 243 px pile up at 0.19 to 0.195.
- `porsche_analog/readout.rs`: the tests for a needle that rests on the limiter and lets go at once.
- The slate sunburst in `assets/classic/` has rays from the hub. The real grain is circular, so do not use it for this face.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters t50_floodlit
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters t50_floodlit build --set t50_floodlit
cargo run --release -p preview-export -- --cluster T50Floodlit --out D:\FH6\dashes\t50_floodlit\renders\<date>_<label>
cargo run --release -p visual-review -- unwrap <lamp layer>.png --center <x,y> --radius <in,out> --ppd 4 --straight
cargo run --release -p visual-review -- flash <render folder>\T50Floodlit\sequence --frames 30-41
```

## Gaps

- The hero library has no rig of hidden rim lamps and no pass per lamp: the recipe builds both.
- The shared dial logo shrinks a wide wordmark to a few pixels in a square zone.
- The OSD's Housing row does not list this dash yet (`crates/fh6-clusters/src/housing.rs`, shared code): asked for in the handover.
- The review data sends no tyre temperature and no fuel, so the left pane looks unfinished in every still.
