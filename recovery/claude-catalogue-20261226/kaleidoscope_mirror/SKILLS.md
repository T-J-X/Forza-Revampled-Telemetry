# KaleidoscopeMirror: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). "Brewster" is the book linked in [AGENTS.md](AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Figure script | `fh6-hmi-design-rules`, `instrument-motion` | One cell and two mirrors at 4K, gears 1, 2, 3, 6 and 10, before Penpot |
| Test pieces | `film-grade-hardware`, `blender-hero-assets` | One Blender job: a cut stone, a twisted cane, an ampoule and the ring. The review wants cut glass shown on the board, not promised |
| Board round 2 | `kit-and-prebuild-reuse-gate`, `fh6-hmi-design-rules`, `penpot` MCP on one writer | Place the figure as one PNG with `import_image`; gear, speed, force and scale are live Penpot shapes |
| Board check | `fh6-visual-review`, `driver-glance-and-motion-audit` | A blurred sheet beside VisionPetals and FaradayMandala, never done so far |
| Ground glass | `comfyui-hero-textures` | One 4096 px seamless master, at most 3% light and dark |
| Code | `rust-best-practices`, `instrument-motion` | `figure.rs` (cell, cut at the mirrors, copies) and `swing.rs` (springs), both without the painter |
| Verify | `optical-oled-physics-audit`, `fh6-visual-review`, `driver-glance-and-motion-audit` | Gear 10 at 1 g, a gear change frame by frame, held shift, held limiter |

## Blender plan

Recipe `tools/asset-forge/src/recipes/kaleidoscope_mirror.rs`: registered, still empty. The rows run from the light to the eye. Masters of at least 2x reduced with `box_down`.

**Clear glass.** `mat::jewel` is opaque by design, and `mat::glass` (IOR 1.5) comes out transparent in a sprite. So give each piece a round lit card inside the scene, a little below it: `Part::face` with `mat::emissive([1.0, 1.0, 1.0], 1.0)`, the front lights off with `Rig::power(0.0)`, exposure 0. The picture is the light that the glass lets through. It is the same at every turn of the piece, so one render does; draw it with `BlendMode::Multiply`. Render the glint apart, without the card, in the three light keys, for `BlendMode::Add`. Try all this on one stone first.

**Depth.** An object cell is at most an eighth of an inch deep (Brewster, p. 64 and 68). If R 210 stands for a mirror 1.25 in broad, that is 21 px: no piece is thicker, and no more than two lie over each other.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Ground-glass disc, the outer plate | frosted on its outer face | it is the light: lit from behind, falling off to the edge, 0.20 at most | ComfyUI master | missing | an even glow with no pattern |
| Canes, three shapes or more: an S, an 8 or 3, a ring | clear drawn glass with one or two coloured threads twisted in, ends melted round | a bright core line between two dark edges | none | missing; `hero/geom.rs` has no swept tube, so the recipe writes the `Mesh` | the thread winds round the cane, no flat faces |
| Cut stones: round and lozenge | clear cut glass, a flat table, front facets near 30°, back facets at 45° | each facet another grey, the back facets dark round the rim, one small glint | `chip_glass_inclusions` (seed 510001) for bubbles and streaks | missing; `Part::jewel` has a flat back, so no dark rim: use `Part::mesh` | a stone with depth beside film still 07; bubbles still visible after reduction |
| Round beads and flat fragments | `Part::dome` in clear glass; sheet glass with a broken edge | a bead gathers the light in one half and has a dark rim; a fragment is even, its edge bright | the same | missing | the bead stands beside the blue beads of reference 10 |
| Two sealed ampoules | thin clear tube with melted ends, a coloured liquid, a bubble or a second liquid | a dark meniscus and one glint | none | option, from Bush's patents | the bubble runs to the inside of the corner at 1 g |
| Thickness maps | front minus back of the same meshes, computed in the recipe | none | none | missing | the palette colour deepens where the glass is thick |
| Mirror seam strip, for the crown's two seams only | polished front-surface metal, seen edge on (`mat::polished`) | drawn at the shift, never at rest (TASK.md, item 1): a line of light 1 to 2 px wide that fades toward the core and is never brighter than the ground beside it | none | missing | the seam reads as an edge of a mirror |
| Eyepiece ring | knurled black steel (`mat::knurled`), a polished inner lip, then a smooth black cup as on Bush's eyepiece (reference 14, photo 07) | glint on the light's side only, black opposite; teeth in relief | none | `eyepiece_ring_380` exists for Ø380; with the larger core of TASK.md, item 1, the layout needs about 484 px | teeth at 1:1, no scaled, soft copy |
| Index ring | black ring with cut graduations, the same on both halves, and a thin index mark for each; own lit pass | light in the far wall of each cut | none | missing | the scale reads dark at rest and sits in the ring, not on it |

## Motion plan

All live constants here are a proposal until the code has them.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Pieces' lean | `g_lat`, with `g_long` in the clamp: the vector stops at 1 g, not each axis, or 1 g on both runs the shortest piece at 1.09 Hz | rest is straight down; eight springs, L 0.36 to 1.0 m, shared by the 35 pieces; target atan(g_lat), period 2π√(L / g_eff) set each frame, damping 0.3 (RESEARCH.md 4.4) | sprites, cut and copied by the mirrors | to build |
| Pieces' slide along the arm | `g_long`, `g_lat` | drawn arm × √(1 + lat²) / √(1 + lat² + long²), 0.707 at 1 g; the same under power and braking | sprites | to build |
| Mirror angle | gear | both mirrors turn about the junction and the middle of the direct wedge stays at 6 o'clock. Constant speed between two short ramps, about 250 ms, ending on exactly 180° / n; fallback a 150 ms fade. The first seam moves 45° from first to second, 3° from fifth to sixth | the copies follow the live angle; a new pair enters at 12 o'clock | R0 chooses |
| Quick shifts through neutral | gear | 80 ms wait before neutral opens the mirrors | none | to build |
| Light behind the glass | throttle | smoothed over 0.10 s, inside the caps of the glass (AGENTS.md, settled decisions) | disc and chips | to build |
| Light round the circle | mirror angle | R^k for a copy that has met k mirrors, with R = 0.40^(1/gear), never less than 0.73: the light steps at each seam (TASK.md, item 1) | copy by copy, by `Multiply`: one smooth `Gradient::conic` has no step | to build |
| Bubble of an ampoule | `g_lat` | against the pieces, to the inside of the corner; critically damped, 0.6 s, a guess | its own sprite | with the ampoules |
| Index ring, both halves from one value | rpm to `limiter_rpm` | the token ribbon spring, 0.070 s, damping 0.9, with feed-forward and the three rules of `instrument-motion` section 3 | kit over the plate | to build |
| Shift | `shift_rpm`, `no_shift_cue` | on and off on the exact frame, raw rpm | lit pass | to build |
| Limiter piece of the ring, at the crown | `on_limiter` | dark until the limiter, also at the shift; then white-hot at 10 Hz, 3 frames on and 3 off at 60 Hz, lit on the first frame; a 2 Hz breath with reduced flash; simply lit in Steady (Lead · Design, 2026-12-22) | lit pass | to build |
| Dark star on the limiter | `limiter_held` (on `main` since 2026-12-22) | out for 0.5 s after the last limiter frame, back at once on an upshift; no timer of your own. Test bounces of 3, 5 and 8% at 8 Hz | disc and chips | to build |
| Glint on ring and chips | `g_lat` | `VirtualLight` between the three keys. In a mirrored copy the light side is mirrored too | sprites | after the plates |

A 0.3 damped chip overshoots by 37% and settles in 2.5 to 4.2 s. At constant speed the glass hangs still and `animating()` is false.

## Reuse

- `common::HeroGear`, `TabularSpeed`, `PathRibbon`, `VirtualLight`, `logo_zone`, and `ShiftLights` for its latch only.
- `common/type_sets.rs`, the Abstract set, for all type; `Painter::measure` to test that a "10" and three digits stand inside the core.
- `Palette::with_family_shift()` for the shift colour, `#FF5A1F` on every car, and not `with_distinct_shift` (shared rules, section 4).
- `fh6_kit::Spring` for the swings: its `spec` is public and it solves each step in closed form, so no substeps. Not `common::charm::Pendulum`, which is fixed at 1.1 Hz with a clamp of 28°.
- The studio plate `assets/clusters/liquid_glass/studio_env.png` as the dim room in the mirrors.
- VisionPetals' branch (PR 58) for a figure that carries the revs without lamps, and to stay apart from it.
- The prebuild kit in [assets/clusters/kaleidoscope_mirror/prebuild/](../../../../../assets/clusters/kaleidoscope_mirror/prebuild/README.md).

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters kaleidoscope_mirror
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters kaleidoscope_mirror build --set kaleidoscope_mirror
cargo run --release -p preview-export -- --cluster KaleidoscopeMirror --out D:\FH6\dashes\kaleidoscope_mirror\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\KaleidoscopeMirror\sequence --frames 30-41
```

## Gaps

- `Painter::clip` cuts to a rounded rectangle only, and pieces must cross the mirrors. Way round it: cut the piece's square by the two mirror lines, six corners at most, and fill that `Shape::Polygon` with the sprite as `ImagePaint`.
- A mirrored sprite works in the kit: AmgMbuxSuperscreen draws its right crescent with `Affine::scale_xy(-1.0, 1.0)` (`hardware.rs`, `draw_crescents`). A sprite cut by a polygon under that transform is not proven: test one before anything is built on it.
- Two cut edges leave an antialiasing hairline at each seam. No strip may cover it at rest, where no line is drawn (TASK.md, item 1), so the same test has to find a join without it.
- Coloured glass by `BlendMode::Multiply` needs light under it: draw the lit ground-glass disc first, then the chips. On bare black they would vanish. Multiply leaves alpha alone, so the disc must be opaque or the game shows through the star.
