# Gt3RsApogee: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v10.5 | `automotive-hardware-parity`, `fh6-visual-review`, `penpot` MCP on one writer | The car's edges from the Blender plan, the constant yellow ring, the logo zone, mph and the compact layout, all in one round |
| One texture | `comfyui-hero-textures` | The pillar's moulded grain, made before the render |
| Plates and sprites | `film-grade-hardware`, `blender-hero-assets` | The table below. Photos 01 and 02 and the film's stills beside every render |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` is the scaffold on `main` and on the branch |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blind read of the gear, held limiter, the yellow ring's static brightness |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs` on the branch (`68c77d11`): five scenes at 2x, three light keys, the needle with eight. Its tests passed on 2026-12-16. Nothing of it is rendered, and its edges are those of board v10.4.

The edges below are the car's, measured on photo 01 on 2026-12-22, good to 0.015 R. R is the counter's outer radius, 268 px on the board. To repeat it: in the photo the scale's centre is at (1966, 914), and the bright hairline on the outer edge fits a circle round (1969, 918) with a radius of 715 px (22 points, 1.2 px rms). Average left and right: parts at another depth shift sideways. They go on board v10.5 first, then into the recipe. The table runs from back to front.

Turn everything from the rolled edge in to the chrome ring as one `Part::lathe`: one `Profile`, one material slot per band. Put counter and pillar in one scene. Keep the true metal colour and lower `rig.exposure`; do not darken the metal. Then walk FG1 to FG12.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Pillar, 348 px wide at the top, 390 at the foot | moulded dark plastic: `Part::extrude` over a four-point `Outline` | soft edges; the counter's shadow falls on it | fine moulded grain from ComfyUI, fed in as `hero-demo` feeds its leather: `.set("texture", ..)`, `.set("tile_px", ..)` | in the recipe as a plain 568 x 500 block | black shows left and right of the dial |
| Side screens, 840 x 456 | black cover glass in a satin black frame 6 px wide | one soft reflection; bevel p95 at most 0.20, peaks at most 0.35, only on the side that faces the key | none | in the recipe | black glass at an angle, no navy |
| Rolled edge, 0.96 to 1.00 R | gloss black, `mat::piano_black`, ending in a polished hairline 2 px wide | the hairline lights on one side and dies on the other | none | in the recipe as a black-chrome chamfer, no hairline | one bright line, on the outside only |
| Bezel band, 0.88 to 0.96 R, 22 px high | blasted anthracite, the film's black titanium: `mat::machined_alu().color([0.085, 0.086, 0.096]).rough(0.36)` | one soft lobe 45 degrees wide; the far side is about 100 times darker | bead, grain 1.2 | in the recipe as `mat::spun`, too narrow, with a polished inner chamfer | beside photos 01 and 02: a wide dark dish, not a hoop of black plastic (the v8 plate) |
| Wall, 0.84 to 0.88 R | gloss black, `mat::piano_black` | mirrors batons and ticks | none | matte in the recipe | a soft streak of light in it, not flat black |
| Tick floor, 0.80 to 0.84 R | matte black, deep below the bezel | the bezel darkens its outer edge | none | in the recipe | the floor sits lower than ring and bezel |
| Ledge, 0.73 to 0.78 R | the satin of the bezel band | bright on the same side as the bezel | bead | missing | a second satin ring shows inside the ticks |
| `baton` sprite, 28 x 11 px, 0.73 to 0.835 R | milky light guide bent over the ledge: `Part::mesh`, `mat::enamel([0.86, 0.86, 0.84])` | eight keys, as the needle; its lit state in `emission.png` (`Passes { emission: true, .. }`) | none | missing: the board draws flat bars | the bend shows at 3x |
| Numeral ring, 0.585 to 0.71 R | satin lacquer, light grey, tinted one constant yellow in code ([TASK.md](TASK.md), item 1); stands 2.5 px proud | soft shade on both edges, a slow sheen | fine grain; ten turned grooves 4.5 px apart in the lower half, clear in the empty foot (photos 01 and 02) | in the recipe, 60 px wide, no grooves; wider than 48 px it covers the ledge | the tint reads as lacquer, not as a flat fill |
| Chrome ring, 0.545 to 0.55 R | polished chrome | breaks into short glints | none | in the recipe | no even grey line all round |
| Face, to 0.54 R | smoked gloss black, `mat::piano_black`, with the unlit tell-tales as dark print ([TASK.md](TASK.md), item 1) | one faint reflection | none | matte in the recipe | the mirrored needle belongs on it |
| Window cover | glossy black, straight top edge at +38 (the car: +54), its two upper corners cut at a slant over the last 16 px | one soft reflection that ends above the figures | none | in the recipe, corners not cut | the edge is a step in the glass, not a drawn line |
| Needle, 10 px wide, tip 206, tail 29 (the car: 60; the recipe's assert keeps it more than 8 px off the window at +38) | light guide: a white core 5 px wide with a dark edge on each side ([TASK.md](TASK.md), item 1), black from 188 px to the tip, black tail | the core does not change with the light; a live shadow | none | in the recipe as a faceted lacquer blade, tip 246, tail 22 | edge, core, edge: three lines at 3x; at 960x540 it reads where it crosses the yellow |
| Hub, r 22 | flat aluminium cap cut in rings: `Part::lathe`, `mat::spun(metal::ALUMINIUM).rough(0.20)`, a 1 px chamfer | a fan of light that stays put; no collar shows from the front | turned rings | in the recipe as a brushed dome, r 19 | bright metal as in photo 02, not a grey ball (board) |

## Motion plan

No code yet: every constant is a proposal from the skill, the tokens or photo 01 until `mod.rs` has it.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Needle | rpm with its rate | token `needle`: 0.070 s, ζ 0.75, feed-forward. It rests on the peak of a limiter bounce, has no lead for 0.15 s after a gear change and never passes the data | sprite, the nearest two of eight keys | proposal |
| Its mirror image and its shadow | the needle's shown value | same angle, same frame. Mirror: 10 px straight up the screen, because the eye sits above the counter; a third of the light, inside the face only (photo 01). Shadow: 3 px, σ 2 px, 40% (`common/needle_dial.rs`), on ring and ledge | the sprite again under `Painter::clip`, radius 145; `Painter::shadow` | proposal |
| Batons and their repeat in the wall | rpm against each 1,000 | white at once on the crossing frame, grey 120 rpm lower: a steady 3,000 rpm, or a limiter at 8,000, must not flicker | `emission.png` with `BlendMode::Add`; a streak outwards at 0.3 to 0.6 of it (photo 01) | proposal |
| Yellow ring | nothing | stands still: one constant yellow, no fill with the revs ([TASK.md](TASK.md), item 1) | kit tint over the plate | proposal |
| Tick stages | rpm against `shift_rpm` | on at once on the crossing frame, off 120 rpm lower; not on the next 100 rpm tick. At 85% the light runs inwards over the ledge, as the batons do: 11 px becomes 28 | kit | proposal |
| Limiter sector | `on_limiter` | 10 Hz, half on, lit first; reduced flash is a 2 Hz breath. No repeat of it in the wall: the flashing box stays within 42 px | kit | proposal |
| Gear, speed | gear, speed | gear whole on its frame (`HeroGear`); speed held by 0.6 | kit text | proposal |
| Speedometer pointer | speed | token `needle` without feed-forward: `Signals` has no speed rate, so it runs 16.7 ms behind. Clipped to the screen, not shortened | kit | proposal |
| Tyre figures and bars, fuel, lap | tyre temperatures, fuel, lap time | figures held; fuel row hidden at 0.995 and above; "No lap" at 0 (`common::lap`) | kit | proposal |
| G dot | felt lateral and long G | already smoothed in `Signals`, add none | kit | proposal; the sign is not confirmed in the game |
| Light on the metal | lateral G | `VirtualLight`: up to 25 degrees at 1.5 g, 0.150 s | plates, 3 keys | proposal |
| Start-up | the first race start the dash has seen | token `ignitionSweep`: up in 0.35 s, back in 0.30 s, gear and speed live. No source shows the car doing it (RESEARCH section 3) | needle sprite | proposal |

## Reuse

- `porsche_analog/readout.rs` holds the needle on the limiter, and `porsche_analog/hardware.rs` picks the two nearest renders: use it for needle and batons. Take the method, not the look.
- `common::needle_dial::DialScale`, `common::gball::felt_force`, `common::lap`, `VirtualLight`, `HeroGear`, `TabularSpeed`, and `label` for the logo zone.
- `assets/clusters/gt3_rs_apogee/prebuild/` belongs to the dropped idea. Use none of it.

## Commands

Run each through its lane (shared rules).

```
cargo test -p asset-forge gt3_rs_apogee
cargo build --release -p asset-forge
cargo run --release -p asset-forge -- --masters gt3_rs_apogee build --set gt3_rs_apogee
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p preview-export -- --cluster Gt3RsApogee --out D:\FH6\dashes\gt3_rs_apogee\renders\<date>_<label>
```

## Gaps

- The recipe is Blender only, but every cluster owes one ComfyUI asset of its own (CLUSTER_PROMPT). The pillar's grain is the one organic surface here.
- `geom::blade` makes a ridged blade with a lume strip from 45 to 90%: the light guide needs its own `Part::mesh`. No kit pass mirrors a part, so the two mirror images are second draws.
- The hero library has no bright-surround light preset, and this branch has no highlight knee. Add four soft lights in the recipe and take `img::cap_highlights` from commit `2e3b1a14` (film skill, steps 1 and 3).
- `common::needle_dial::NeedleDial` lacks the three needle rules above: build the needle in the dash's own folder.
- The scale is drawn for one car. A limiter above 9,500 rpm needs another top: keep the 240 degrees and take the first whole thousand at least 500 above the limiter (RESEARCH sections 4 and 6).
