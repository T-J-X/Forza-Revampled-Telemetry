# Gt7CockpitPro: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r14: compact and full | `penpot` MCP on one writer, `automotive-hardware-parity`, `driver-glance-and-motion-audit`, `fh6-visual-review` | Compact first, over the GT-R at 1:1 and the Subaru. `visual-review sheet` with GT7's still 01, `glance` for the type, `cvd` for shift against limiter |
| Panorama | `comfyui-hero-textures` | One 4096 px ComfyUI panorama for the chrome, glass and lenses to mirror, as VisionPetals does: Lead · Design allows no dash without a ComfyUI asset (2026-12-22, row B). Proposal: a pit garage at night with long strip lights. The carbon v3b and its fibre map exist |
| Plate | `film-grade-hardware`, `blender-hero-assets` | The table below, both frames in one job |
| Code | `rust-best-practices`, `instrument-motion` | `geom.rs`, then `mod.rs` and `hardware.rs`, from a `main` that holds PR 177 |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift and limiter, both layouts, RB to the hood dash |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-motorsport |

## Blender plan

One scene, rendered at 2x with Gt7HoodPro's rig (`band_rig`), the dash's own panorama round it, and three light keys (rest at -135 degrees, 25 to each side), blended by lateral G. The next job renders two frames of it: 1440 x 560 and the compact 1200 x 540. "Seen" is the golden of 2026-12-09 and plate v11, measured on 2026-12-22.

**Exposure first.** Every key of v11 clips at 1.0, with 1,168 to 1,933 px over 0.35, most of them on the arch. The 16-bit master clips too and there is no float file, so a knee alone would leave flat tops. Render again with `s.rig.exposure` at about -4 stops, which keeps the shape of the glints, and give each metal its real colour (`film-grade-hardware`, step 1). Today's carbon and lip, with medians of 0.02 to 0.05, would turn black at that exposure: lift them with a gain in the recipe, before the knee from 0.12 to 0.35.

| Part, bottom to top | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Arch plinth | polished black chrome, `black_chrome()` | rolled lip, dark ledge, wall: `Part::mesh` with one material per band | none | built 4 px high; one crisp line, the rest black | three tones from lip to wall |
| Arch ends | the same chrome, cut straight like the ends of GT7's strip | a small chamfer that turns the corner | none | built as blunt round caps with an even white line (`arc_band`) | no outline round the end |
| Arch rim lip, 14 px | steel brushed along the arc: `mat::spun` on a `Part::mesh` placed at the arch's centre (0, 846) | the reflection breaks up along the grain and fades to the ends | brushed grain | built with `mat::brushed`: the grain runs level and crosses the lip near the feet | the grain follows the curve at 3x |
| Carrier | black glass, `black_glass()`, 8 px high | rounded 6 px, one long streak that ends before the feet | none | built; nearly black | a glass edge between chrome and lenses |
| 95 LED lenses | smoked glass, `smoked_lens()`, each a barrel about 5 px high in a dark seat, 9 or 11 px wide as the board decides | one thin glint each on the light's side, visible when lit | none | built 2 px high with flat tops; seen as outlined bars | a light behind a lens |
| Pod face | forged carbon, `mat::forged` with the fibre map, no coat of its own | crowned over its outer 30 px; a strip light whose band crosses the face and ends on it; flakes flash one by one | v3b layout and fibre map | built flat; one grey, medians 0.020 to 0.027 from end to end | beside `01-forged-carbon-G04083.png` |
| Pod glass | clear slab, `mat::glass`, 5 px, frost 0.15, smoke 0.45 | rounded 2.5 px, bright on the light's side, dark on the other | none | built; seen as a hairline of one grey all round | thickness shows at 3x |
| Land for the unit | a plain black recess in the pod under `mph` | one dark edge | none | new; the board decides | the unit reads 2.5:1 at the glance |
| Steering rail | a black-glass groove between two black-chrome lips, a notch and two stops | an arc of radius 1,142 round (0, 846), light on the lower lip | none | built as a straight raised bar, 3 px high; seen as a printed line | depth at 3x, the same distance to the arch all along |
| Pedal slots | a black-glass channel sunk in a black-chrome base | one streak along the length, broken by the rim's shadow | none | built as rounded bars that stand 3 px over the base | reads as a groove |
| G puck | satin black-glass dish, 14 px deep, in a 4 px gunmetal ring | a soft sheen low in the bowl | none | built; the best part of the plate | the ring keeps an edge under the knee |
| Slide lamp | domed lens, 64 px, in a 4 px ring, dead-front | none at rest | none | built; at rest it is nearly lost | reads as a lamp when off |
| Tile, a sprite | enamel in GT7's red, `mat::enamel`, on a black-chrome base | deep face, thin lip | none | the hood dash's sprite; seen pink, (239, 86, 94) against GT7's (243, 4, 8) | the black digit reads 4.5:1 |

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev run | raw rpm, 0 to the limiter | none: on its own frame; ink at 0.32, head at 0.5, the most RL18 allows a live fill in cruise (2026-12-22) | `Arch::lens`, one `Shape::Line` per cell | built |
| Alert | 0.86 of `shift_rpm`, the constant all three GT7 dashes share, then the shift point | red at once, core 0.25 warm, then 0.45 hot; held until 120 rpm under | the same cells, a core line in each | built from 0.93 |
| Limiter, today | `on_limiter` only | 10 Hz, dark phase keeps 0.2; 2 Hz breath with reduced flash | `Strobe::LIMITER`, `Strobe::breath` | built on the whole arch; PR 177 adds Steady |
| Limiter's piece | `on_limiter` and the driver's limiter style | lenses 94 and 95 white-hot, 4.5:1 or more: 10 Hz and lit on the first frame, 2 Hz breath, or steady. The run stops at lens 93 until `on_limiter`; at most 3 px of glow. In the compact layout they use the full 46 local px | the same two cells | ruled 2026-12-22; item 1 of [TASK.md](TASK.md) |
| Run on the limiter | `limiter_held`, not the bouncing rpm | the whole strip turns pale and stays steady, at 60% of the shift frame's level | the same cells | ruled 2026-12-22; item 1 of [TASK.md](TASK.md). Built: red, and it does not follow the rpm while `on_limiter` holds (`RevArch::update`) |
| Light on the lip | the lit count | takes the run's colour at a low level, ends where the run ends, never strobes | short lines at radius 1,087; one large ring cost over 0.5 ms | proposal for the board |
| Gear | `gear` | `HeroGear`; its 2 Hz pulse on the limiter goes, in every style (row D) | text | built with the pulse |
| Tile | shift state, gear change | pops 8% on the token snap spring, folds in 0.10 s, fades with 0.01 s, slides into the gear at 55%. The old digit must be gone before the new one is within a digit's width, so that no frame reads 44 (row 2, ruled for the hood dash's same part) | sprite and glyph | built; the overlap has to go |
| Steering dot | `steer` / 127 | `Smoothed`, 0.03 s; an angle of up to 9.7 degrees round the arch's centre, not 193 px along x | `draw_steer` | built straight; steer is 0 in every review state |
| G puck | lateral and long G | `GBall`, the token spring; the figure waits for 0.04 g | kit | built |
| Slide lamp | body slip | on at 8 degrees above 8 m/s, off under 5 | kit | built |
| Power, speed | packet values | hysteresis: power 3; speed from `TabularSpeed` | text | built |
| Run timer | speed and the game's clock | starts under 0.5, dropped on a rise over 3 g | text | built |
| Light over the plate | lateral G | `VirtualLight`, three keys | plate cross-fade | built |
| Return after a pause | `dt` of 0.09 s or more | snap (`RESUME_DT`) | none | built |

## Reuse

- `common::HeroGear`, `common::gball::GBall`, `common::speed::TabularSpeed`, `common::VirtualLight`, `common::label` for the logo zone.
- From PR 177: `FrameInput::limiter_style` for Strobe, Breath and Steady.
- The wide face for speed and gear: "Reuse" in [gt7_modular_tripod](../gt7_modular_tripod/SKILLS.md) says how to draw it.
- Forged carbon: `D:\FH6\orchestrators\scrim\forged_carbon\` (v3b layout and direction maps).
- The readout, tile and steering code is a copy of the hood dash's. Ask the coordinator to move it to `common/` before either dash changes it.
- Lens sprites in the dash's `prebuild` folder are not used: try them for the lit lens, or drop them.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters gt7_cockpit_pro
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters gt7_cockpit_pro build --set gt7_cockpit_pro
cargo run --release -p preview-export -- --cluster Gt7CockpitPro --out D:\FH6\dashes\gt7_cockpit_pro\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\Gt7CockpitPro\held_sequence --frames 45-71
```

## Gaps

- The carbon v3b maps come from a Python script, `fc3.py`. The repo is Rust only, so it needs a port into asset-forge before the maps can be made again.
- No review state steers, so the dot was never judged moving (shared request).
- The knee `img::cap_highlights` is not on `main` (commit `2e3b1a14`), and asset-forge keeps no float master, so a clipped glint cannot be graded back.
- `arc_band` has only round ends, and no finish brushes a `Part::extrude` along an arc.
