# AmgOneF1: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). The plan is v8's ([RESEARCH.md](RESEARCH.md), "v8 (2026-12-21)"), corrected by what was measured on its second and third looks, "look 2" and "look 3", on 2026-12-22.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Look renders | `film-grade-hardware`, `blender-hero-assets`, `automotive-hardware-parity` | One scene with every lamp as its own pass, so that a change of light is a new mix and not a new render. Reference 13 lies under each look at one scale |
| Reuse gate | `kit-and-prebuild-reuse-gate` | Answered for v8 in `RESEARCH.md`; answer it again if a part is added |
| Board | `penpot` MCP on one writer, `fh6-hmi-design-rules`, `driver-glance-and-motion-audit` | The looks at 1:1 beside the real screen, all states and the compact box in one round, then R0, then TJX. The room is a picture made from Blender passes; every digit, line and colour on it is live text and vectors in Penpot |
| Haze plate | `comfyui-hero-textures` | The dash's one ComfyUI asset in v8, before the final Blender render. Prompt for even, thin haze: no clouds, no wisps, and never a stage or a dash |
| Plates and sprites | `film-grade-hardware`, `blender-hero-assets` | The table below. Look at every plate in 1:1 tiles over its whole area: crops missed a stray line on v6 |
| Code | `rust-best-practices`, `instrument-motion` | v7 is one file of 2,710 lines. Split it: `scale.rs` (place and lean of a rev value), `hall.rs`, `lip.rs`, `gear.rs`; the maths has no `Painter` and gets its tests first |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Printed labels at a cap height of 18 px or more: v5's smaller ones failed the glance gate |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

From the back to the front. One scene, one eye: the camera stands 800 px in front of the gear's plane with a lens shift, so that 1 px there is 1 px on the screen and every edge of ceiling and floor runs to one point behind the gear, (0, -64). Each light is a white pass of its own, added in linear light and tinted by the code; the housing has one key light for every highlight. Nothing baked carries a state; thousands, numerals and the red zone follow the car. Frame, plinth and carbon shelf are the housing: they stand outside the black of the cover glass, and the hall is whole without them (item 1 of [TASK.md](TASK.md)).

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Ceiling | black titanium fins with bare edges, 60 light channels between them | the channels as a pass of their own; no fin shades the next channel, or stripes flicker with the revs; the room lamps' mirror images are left out, they make bright patches where the channels are narrow | none | look 2 | each fin has a lit and a dark flank |
| Room light | 12 steps along the ceiling, and the same 12 added up from the left, 720 x 280 px each | linear light; the dark steps stay RGBA8 if BC7 shows bands; the head's own light on the ceiling is cut to about a tenth, because the channels already show it | none | in the looks | no bands in the dark ramps |
| Back of the hall | black, no wall and no lines | none | none | look 3 keeps four upright lines: take them out | nothing crosses a live figure |
| Floor | anodised plates (`mat::anodised`) under dark lacquer, a fine perforation (5.5 px at the gear) that glows a little between the holes too, five seams; coarse dots (11 px) looked like a disco floor. What mirrors the floor sees an even glow (`Is Glossy Ray`), or the gear's edge gets a dotted fringe | a navy pool from below, gone before the walls | none | look 2 | the dots shrink with distance, the seams fan out |
| Floor's lip | two edges with an inlaid channel, cut by the floor's seams | its upper edge catches the ceiling's light | none | look 2 | it reads as a thickness, and it closes the foot when the housing is off |
| Side blades | red anodised, a light channel along the top | straight runs of 53 and 8 degrees, the turn within 40 px; glow on the outside only | none | look 3: one long sweep, redo | the foot of a wall, not a curve |
| Numerals R, N, 1 to 10 | chiselled solids cut from the outline's distance field; a slim satin edge (3.9 px, roughness 0.24), brushed light face; a wide polished bevel looked like stock chrome lettering | rest, face and four light directions per cell of 260 x 330 px | none | look 2 shows the 4 | clean inner corners on 4, 5 and 7 at 3x |
| Contact shadows | under every numeral and both brackets | soft; 0.75 of the figure's width, 0.13 of its height below the foot | none | missing in look 3 | the floor is darker under the foot than beside it |
| Brackets | clear glass (`mat::glass`): a double outer line, a straight inner edge | light gathers in the lower tip only | none | look 3: filled blue; since then the light sits in the rim and the middle is clear, so that the digit stands on black: check it against this row | the room shows through |
| Dial | nine glass blocks, open at the foot | a bright inner edge | none | look 2 | the blocks end crisply |
| Cover glass | polished black, `#000000` where nothing is lit | its edge alone catches light | none | look 3 has no black band: a fault, redo | black on top for 20% of the panel's height, and at each side for 7.5% of its width |
| Frame | `mat::machined_alu`, a lip in `mat::polished` at 0.15, a dark `mat::matte` wall; `Part::mesh` with `Mesh.mats` | a line of 4 px on 1,412, brightest along the top, dark on the far side; ten short strips close to the edges make the hot spots, one broad light turns every edge evenly grey | bead | new in look 3: a slim dark polished edge | the brightest 10 degrees at least 7 times the darkest |
| Plinth | arched, black titanium: `mat::machined_alu` in [.085, .086, .096]; two screws; the logo zone | a polished edge | bead | look 2 | the Porsche wordmark reads |
| Carbon shelf | 2x2 twill under a gloss coat: `mat::carbon(8.5)` with `.set("aniso", ..)` under 0.8 so that the cross tows show | the hall's light falls on it and fades to both sides | the library's weave | look 3: 21 px high, redo or drop | one whole repeat (34 px) shows a diagonal; the two tow directions are two greys, or it reads as brick |
| Haze in the beam | the ComfyUI plate through `hero::sdxl` | white, thin, gone before the floor; amber light in blue haze turns to mud, so only the pointer and the channels at the head are amber | the plate | in the looks | no shape that repeats or reads as smoke |

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Lit channels and the rev line | the channels `light_rpm()`, which is the raw rpm and, while the limiter look holds, the highest revs of the bounce; the line raw rpm | none: light has no inertia (`instrument-motion` section 1). Place: -590 + 1180 (e^(k r) - 1) / (e^k - 1), r = rpm / limiter, k = 1.19 (measured; the plates so far have 1.3). Past the line only the red zone's dim mark | the channel pass in rows 2 px high (`ImagePaint.uv`), each cut where the line crosses it | proposal |
| Room light | raw rpm | the two nearest steps, mixed in linear light with weights that add up to 1, so that the room does not pulse between steps | `BlendMode::Add` | proposal |
| Beam and the light on the gear | raw rpm | from the rev line to the gear, its angle worked out each frame. The gear's face holds 7 to 1 at every angle: measure at idle, 4,000, 7,000, 9,000 and the limiter. The head stays within 0.10 of the lit channels' luminance and the haze under 0.10, or quick upshifts fail the flash audit | beam and haze sprites; the two nearest light directions of the cell | proposal |
| Shift | `shift_rpm` | on its exact frame, then steady; off 120 rpm below it; stays off with `no_shift_cue`; the next gear's bracket and digit light with it, and no digit flashes | the whole room in the shift colour: ceiling, walls and floor | proposal |
| Limiter: the red room and the blades | `limiter_held` | the whole room and the blades turn red on the crossing frame (luminance 0.23, so the shift stays the brightest picture); the kit holds both for 0.5 s after the last limiter frame and ends them on a gear change, so a bouncing limiter flashes no large area (RL13) | the blades' pass, the channel pass | proposal |
| Limiter: the two blade tips | `limiter_light_on(limiter_style)` | the only thing that flashes: 10 Hz, lit first, both together, each in a box of at most 42 px with its glow; in the driver's `limiter_style` a 2 Hz breath 40% deep, or steady | `StrobeClock`, `Strobe::LIMITER`, `Strobe::limiter_light` | proposal |
| Gear change | gear | the new numeral whole on its first frame, its shadow and mirror with it; the light falls back with the revs, nothing else moves | the rules of `common::HeroGear` | proposal |
| Power and brake on the lip | `power`, `brake` | zero in the middle; power `Smoothed`, 0.10 s; brake raw | the lip's channel | proposal |
| Boost rods and peak | boost | `Smoothed`, 0.10 s; the figure held to 0.3 psi (v7's rounding) | kit | proposal |
| Dial | slip (`slip_deg`) in place of G | already smoothed in `Signals`; blocks light at once | the blocks' pass | open question in [TASK.md](TASK.md) |
| Haze | speed, then lateral G | drifts across the beam; stands still when the telemetry holds | sprite | proposal |
| Depth under G | lateral G | token `parallax`, critically damped at 12 rad/s, held at 1.5 g: ceiling 2 px and frame 4 px per g against the numeral | kit | proposal |
| Light on frame and plinth | lateral G | rest at -135 degrees, up to 25 degrees of swing, 0.150 s | three rendered keys blended | v7's constants; no row in `RESEARCH.md` yet |
| Start-up | the first race start seen | ends within 1 s, gear and speed live from the first frame (token `boot`) | kit | no row in `RESEARCH.md` yet |

## Reuse

- For v8: `common::HeroGear`, `common::TabularSpeed`, `common::VirtualLight`, the shared logo zone, the shared rev-limiter API (`b415fadc`), and `mat::carbon` with its `aniso` key (on `main` since `71445df4`).
- From the kit: `ImagePaint.uv` and `tint`, `BlendMode::Add`, pools behind the figures; `common::gball::felt_force` if the dial keeps G.
- From v7, on the branch, with their tests: `shift_point`, `in_hue` and `stage_inks` in `mod.rs` (its own limiter latch goes: the kit's `limiter_held` takes its place; `stage_inks` reads the palette's shift colour: give it the family's, section 4 of the shared rules), the soft knee in the recipe, and the value rounding: torque 5, boost 0.3 psi, rpm 100, power 1%, G 0.05.
- Not used by v8: the bar masters, the suede master (seed 52101), and in `assets/clusters/amg_one_f1/prebuild/` the antiglare grain.

## v8 board inputs

- [Recovered board sources](../../../../../recovery/claude-catalogue-20261226/amg_one_f1/boards/v8/NOTES.md) match all 47 corresponding files in the private copy by SHA-256. Keep `research/references/ref_13_rm_sothebys_2026_display.webp` (RM Sotheby’s, 1920 × 1440) and `boards/v8/src/haze/wisp.npy` (430 rows × 1080 columns, finite float32) private. The haze is study material pending Asset check.
- Missing from both sets is `boards/v8/src/paths.json`. Both `gen16.mjs` and `gen17.mjs` read its ordered `pipe` points for the brake and power strip. None of the 18 recovered JSON files for this dash contains that key. `hall9.py` creates a mesh called `pipe` but does not export those points.
- Before a future board pass, check the projected end of each lit channel against the pointer during build-up. At 8,000 of 8,700 rpm in `st9h.json`, `mix9.py` lights the whole 56th channel at a partial level. Changing the scale constant from 1.3 to 1.19 alone still leaves 25.5 px from the pointer to the far edge at the rail. Only the dim red zone may light beyond the pointer.

## Commands

The build commands below describe the old implementation. The current recipe and preview cannot produce a v8 proof.

```
cargo test -p fh6-clusters amg_one_f1
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters amg_one_f1 build --set amg_one_f1
cargo run --release -p preview-export -- --cluster AmgOneF1 --out D:\FH6\dashes\amg_one_f1\renders\<date>_<label>
cargo run --release -p visual-review -- flash <folder of 60 Hz frames>
cargo run --release -p visual-review -- cvd <the shift frame, and again the limiter frame>
```

Flash: 24 frames of a held limiter, and 90 frames of upshifts at half a second per gear. Glance: draw each zone with background round its glyph, or a sound figure counts as a miss.

## Gaps

- The hero camera has no lens shift, and a one-point room with its point above the middle needs one: `shift_y` on `Frame::persp`. That is a shared file, so it is a request to Tools · Blender; nobody has been asked yet.
- `Painter::clip` cuts upright rectangles only, so a lit sheet with a leaning edge is drawn in rows.
- `Part::extrude` has one round bevel and one material, so a frame with a lip, a ledge and a wall needs its own mesh.
- No source shows the pointer at high revs, the typeface, or the wheel's lamps lit. Each is a reading of stills and game frames.
