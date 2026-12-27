# GoldenAngle: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Stone tray, before the board | `film-grade-hardware`, `blender-hero-assets` | One picture with the pointed stone in every turn and size, unlit and lit: the review wants Blender seeds on round 2 |
| Board round 2 | `kit-and-prebuild-reuse-gate`, `fh6-hmi-design-rules`, `penpot` MCP on one writer | Compute the field at 4K from the tray's stones and place it as one PNG with `import_image`; keyhole, rim, gear, speed and power are live Penpot shapes |
| Board check | `fh6-visual-review`, `driver-glance-and-motion-audit` | Arms at +0.5 and −0.21 g on a blurred sheet; one frame in the middle of a turn; cockpit and hood both |
| ComfyUI asset | `comfyui-hero-textures` | The panorama in the last row of the Blender plan, before the plates |
| Code | `rust-best-practices`, `instrument-motion` | Seed field, angle spring, lit order, contrast rule and flash count in a file without the painter |
| Verify | `driver-glance-and-motion-audit`, `optical-oled-physics-audit`, `fh6-visual-review` | Slalom at 60, 120 and 144 Hz, held shift, held limiter |

## Blender plan

Recipe `tools/asset-forge/src/recipes/golden_angle.rs`: registered, still empty. Three light keys, masters of at least 2x reduced with `img::box_down`; exposure −4.5 stops, a knee from .12 to .35 and four soft side lights (`film-grade-hardware`, steps 1 and 3). Every seed moves, so its socket and its shadow belong to its own sprite, never to the plate. From the bottom up:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Dish, the floor under the seeds | turned metal, `mat::spun([0.085, 0.086, 0.092])` at .42, its rings round the gear | crowned, so that the light changes across it | none | missing | between the arms at +0.56 g it shows for about 70 px at the tips: metal, over .002, not a hole |
| Socket, one for each stone | black titanium wall that follows the lozenge, `mat::machined_alu` at [.085, .086, .096] and .36 | polished lip 1 px wide, [.24, .24, .265] at .15, bright toward the key; black inside; a soft shadow ring in the sprite's alpha | none | missing | the lip meets the neighbour's; the stone sits in it with its table level with the lip, it does not stand on it |
| Stone, unlit | clear and neutral, `mat::sapphire`, over the socket's black floor in the same scene: alone it renders transparent in a sprite (`hero/mat.rs`) | a lozenge with rounded corners, its table 55% of the width, eight broad facets, a girdle, eight facets below, as `Part::mesh`; one small glint | none: the facets are the detail. At most the pale streak of reference 01 | missing: `seed_bead_26` is an opaque amber ball that cannot be tinted | a cut stone at 44 x 29 px, not a satin ball |
| Stone, lit | the same stone over an `mat::emissive` lozenge of 75% of its size, in a second scene | that scene's `emission.png` (lights off), its level moved into the alpha: a bright heart of about 33 x 22 px, a dark girdle of 4 px, each facet another level | none | missing | no flat fill; the palette colours it cleanly |
| Turns and sizes | sixteen turns of 11.25°; three sizes about 15% apart, and a stone in between is drawn smaller, never larger | the stone turns under lights that stay | none | missing | every long corner outward; each size is its own reduction from one master, no blur |
| Rim, one for each view | black titanium land with a groove for the light, a dark ledge, a polished inner lip, a wall down to the dish | brightest 10 degrees 7 times the darkest; its own lit pass for shift and limiter | none | missing | four tones from lip to wall (FG7). No baked scale: ticks and figures follow the car's highest rpm, so they are live, at 0.20 or less |
| Keyhole edge | the same titanium, a thin polished lip round gear and speed, a wall down to black | lit only at the upper left | none | missing | a cut-out with depth, not a mask |
| ComfyUI asset | the panorama that dish, lips and tables mirror, on a cyclorama round the scene as in `tools/asset-forge/src/recipes/liquid_glass.rs` | broad shapes only: a low bright horizon on the key's side over dark ground. A lip 1 px wide shows nothing smaller | 4096 px master | missing | the dish has a light and a dark side, and the lips change from light to dark round the head; the same plate without it looks flatter |

The tray is one scene: sixteen turns at the rim's size and three sizes at one turn, each stone in its socket, at four times screen size, then the same lit from under. Dish, rim and keyhole follow as one scene for each view.

## Motion plan

All live constants here are a proposal until the code has them. `Signals` already smooths the G over 60 ms: add no second filter.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Divergence angle | `g_lat`, clamped to ±3 g | ±0.03 g deadband; one critically damped spring, period 0.40 s, 95% there in 0.30 s (RESEARCH 4.5); at most 2 g a second; snaps to the live value after a gap of 0.09 s | sprite positions, always drawn from the highest n down | to build |
| Contrast of a lit stone | its own speed on its circle: r·n times the angle's rate | 0.25 up to 50 px/s, 0.09 from 100 px/s on, a straight line between; the bed between the stones takes up that light, so the lit field keeps its mean | level of the lit pass; the bed is one soft mask of the field under the stones, tinted | ruled, with no cross-fade; the flash count proves the numbers (TASK.md, item 2) |
| Turn of a stone | its place, n·α | the nearest of sixteen baked turns; the rest, at most 5.6°, with `Painter::rotate_about`, so that the long corner never jumps | `ImagePaint` with `uv` | to build |
| Spacing | `g_long`, clamped to ±1 g | the whole spacing times (1 + 0.06·g), on the same spring | sprite positions | to build |
| Lit seeds | rpm | rank among the visible seeds from the highest n down, so the light comes in from the two tips to the gear; one seed of hysteresis; each fades up in 80 ms and lands exactly on its level | each stone whole before the next: its unlit picture, then its light with the level in the alpha, both `BlendMode::Normal`. One `Add` pass over the field would pile up 3 to 4 times on a spoke | to build |
| Seed brightness | throttle | smoothed over 0.10 s, between 20 and 35% of the gear | lit pass | to build |
| Rim fill | rpm to `limiter_rpm` | the token ribbon spring, 0.070 s, damping 0.9, with feed-forward and the three rules of `instrument-motion` section 3 (`LimiterHold` in `porsche_analog/readout.rs` is private: copy it with its test) | kit over the plate | to build |
| Shift | `shift_rpm`, `no_shift_cue` | on and off on the exact frame, raw rpm | rim's lit pass | to build |
| Limiter piece | `on_limiter` | `StrobeClock` at 10 Hz, 3 frames on and 3 off at 60 Hz; a 2 Hz breath with reduced flash | rim's lit pass | to build |
| Seeds dark on the limiter | `limiter_held` | the kit holds it for 0.5 s after the last limiter frame and ends it at once on a gear change: no timer of your own (on `main` since 2026-12-22). Test a bounce of 3, 5 and 8% at 8 Hz | lit pass off | to build |
| Gear change | gear | option: one faint ring of light from the rim to the gear in 250 ms, the way florets open (RESEARCH 3); off with reduced flash | lit pass | proposal, needs R0 |
| Start-up | the first `race_on` the dash has seen | the same ring once, in 0.6 s; gear and speed are live from the first frame | lit pass | to build |
| Power and its peak | power | digits held by `Hysteresis` on the raw value, 1% and at least 3 hp; the peak of a pull stays until the throttle is under 10% for 1 s | text | to build |
| Glint on stones, lips and rim | `g_lat` | `VirtualLight` between the three keys, all of them at once | cross-fade of the keys | after the plates |

At steady speed on a straight road nothing moves and `animating()` is false.

The contrast row comes from a simulation of 2026-12-22 on both fields, with c·√n: 31 px round stones, all lit (the lozenge has 6% more area), this spring and cap, a step to 1 g and a 0.8 g slalom at 0.5 Hz, steps of 0.10 counted in any one second, the worst circle of 331 px. Of that circle 90 to 98% flashed more than three times without a remedy, and at most 4% with this one. The 5 px glint of the unlit stones alone stays at 2%. The spacing that grows makes the rim faster, so count again (TASK.md, item 2).

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `logo_zone`, and `ShiftLights` for its latch only.
- `ImagePaint` with a `tint` for every seed: 210 to 230 stones a view with c·√n, more with the spacing that grows, in three or four images each, far under the kit's limit of 16,384.
- FaradayMandala's branch (PR 25) for a rim that carries the revs and the 42 px strobe after its lamp row was removed.
- The prebuild kit in [assets/clusters/golden_angle/prebuild/](../../../../../assets/clusters/golden_angle/prebuild/README.md): the sparkle map only, and only if the tray looks better with it.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters golden_angle
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters golden_angle build --set golden_angle
cargo run --release -p preview-export -- --cluster GoldenAngle --out D:\FH6\dashes\golden_angle\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\GoldenAngle\sequence --frames 30-41
```

## Gaps

- No review sequence turns a corner: `sequence_frame` holds 0.12 g and `held_sequence_frame` 0.05 g (`crates/fh6-clusters/src/review.rs`), so the flash audit never sees the field move. Ask the coordinator for a slalom sequence; until then the field's own test counts the flashes.
- `Part::lathe` and `Part::bezel` are round only: sweep the rim's profile along the ellipse as `Part::mesh`. `Part::jewel` is round, with too many facets above its girdle and none below.
- `common::PathRibbon` has no public constructor for an ellipse. Ask the coordinator for one, or keep a local copy.
- The Abstract set in `common/type_sets.rs` holds Jost at 400, and live figures need 500 or heavier. The font file is variable and another category's set already takes 500: ask the coordinator for it here, and draw the board in 500.
- The hero library's rig takes no panorama: its `hdri` is only the strength of Blender's own studio picture. Copy the cyclorama of the Liquid Glass recipe.
- The kit cannot relight a sprite by its normal map, so light moves only between the three baked keys.
