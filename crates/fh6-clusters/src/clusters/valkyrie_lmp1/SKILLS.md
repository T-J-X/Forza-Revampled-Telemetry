# ValkyrieLmp1: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). P1 to S2 are the photos named in [AGENTS.md](AGENTS.md); "question 1" is in [TASK.md](TASK.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| References | `automotive-hardware-parity` | P1 to P3, R1, R2, S1 and S2; crop the light panel, the counter, the plate and a toggle at 4x |
| Board v4 | `fh6-hmi-design-rules`, `film-grade-hardware`, `instrument-motion`, `penpot` MCP on one writer | Cockpit, hood, compact and housing-off in one round; limiter on and off frames side by side |
| Carbon texture | `comfyui-hero-textures` | A flake layout and a fibre direction map; test the shared pair first (Reuse) |
| Plates | `film-grade-hardware`, `blender-hero-assets` | The table below, both views in one recipe run |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` is one file of 1,485 lines: put the counter, the lights and the tunnel in files of their own with their tests |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Both views, Housing on and off, a held limiter, the Valkyrie's own 0 to 12 counter |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe [valkyrie_lmp1.rs](../../../../../tools/asset-forge/src/recipes/valkyrie_lmp1.rs): one plate per view, three light keys blended by lateral G. The rows go from the lowest layer up; every still part stands in one `Scene` at its true height. "To do" means that the plate of today does not show it. Render at twice the size (`Frame::envelope(..).scaled(2.0)`, then `img::box_down(&im, 2)`), exposure 3 stops down, highlights through a knee.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Frame with its arch | satin dark metal: `mat::machined_alu` [.085, .086, .096] at .36 | outer edge rolled over 7 px; a thin bright line on the inner edge | none | to do: the carbon runs to the outer edge | the frame reads as metal beside the carbon |
| Plate | `mat::forged` with the direction map, at the film's values: dark flakes .0025, light .26, roughness .42, coat 1 at .10 | a scoop round the Start pad, built as `Part::mesh`; its crease carries one long streak | flake layout and direction map; a light contour every 32 to 87 px of P2, scaled to our plate | built flat; reads as matt grey camouflage: to do | beside P2 and `01-forged-carbon-G04083.png`: p95 at least 4 times the median, no repeat, no parallel lines |
| Light panel | `mat::piano_black`, one piece with an arched top, flush in the frame | a hairline gap all round; one faint pane of light that ends on the panel | none | to do: it replaces ten keycaps and their trays | unlit, nothing shows through |
| Ten lights | `mat::led_cap`, 30 px round, each at the foot of a black tube | dark wall, clear core | none | to do | lit: a core, a wall and a soft edge, not a flat disc |
| Lit layer | the same scene, lamps only: `Passes { emission: true, .. }` | drawn over the plate with `BlendMode::Add` | none | to do | the light falls on the tube's wall, not on the kit's drawing |
| Screen | `mat::piano_black`, flush in the plate | a faint pane of light that ends on the glass, never over a figure | none | to do on the board | the screen reads as a part behind the plate |
| Window bezel | anodised aluminium | a lip and a land, bright on the lit side only | none | built; one even line | four tones from lip to wall at 3x |
| Toggles | `mat::machined_alu` in the recipe's gold, bead blasted; pocket `mat::matte` | a stalk with a boss: one facet lit, one dark; contact shadow in the pocket | none | to do, if question 1 says toggles | it reads as a lever you can push; the pocket has depth |
| Paddles, Start pad | the same gold; lettering engraved and dark | the paddle's hollow holds one band of light; the pad's ends are bevelled | none | to do on the board, where the chin has room | the band slides from key to key |
| Rotaries | as on `main`: gold knurl, spun cap, black well | each tooth lit on one side; lip, dark ledge and wall in the well | none | built; the teeth alias to gold sparkle and the well is a flat grey disc. Redo only if question 1 keeps them | teeth can be counted; the ring's p95 at most 0.20 (it was 0.42) |

One lit layer is enough for ten lights: their boxes are 42 px wide and 68 px apart, so the kit cuts each light out of it and draws only the lit ones.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev pointer | rpm | the raw rpm, no spring: it is a picture on a screen and has no mass; held at `limiter_rpm` on the limiter | kit: a red bar turned with `Painter::rotate_about` | today an arc that fills: to do |
| Red zone | `shift_rpm`, `limiter_rpm` | its start follows a new shift point, critically damped, 0.9 s (`instrument-motion`, "Turning bezel or scale") | kit | built as a 5 px line to the end of the scale: to do |
| Lights | rpm against `shift_rpm` | `ShiftLights::update_split`: on at once, off with a decay of 25 ms, let go 120 rpm lower; on the limiter eight are red and steady and a white core flashes in the two over the gear, in the driver's style | `draw_at` with `PodShape::Jewel` over the lit layer; `common::shift::LimiterLamps` | built; the five pairs of the real panel are TASK item 3 |
| Tunnel | rpm | seven rings, unlit 0.06, lit 0.14 to 0.50, limiter 0.42 | kit | built; `REV-LIMITER-SPEC.md` 6.2 asks for 0.75 to 1.0 of the shift point |
| Gear | gear | `HeroGear`: new numeral whole on its first frame, token `fast`; it stands still on the limiter | text | built; crosses "RPM x1000" for two frames |
| Speed | speed | `TabularSpeed` with its hysteresis | text | built |
| Power digits | `power_watts` | Convert nonnegative packet watts to hp or kW. When the difference from the last accepted integer reaches 5 units, round the new value. Clamp the display to 0–9,999. | kit | Live. The limiter peak in TASK 5 is a separate study. |
| Power share | `power_watts` | Smooth watts over 0.10 s. Divide by the highest smoothed value since the peak reset. Show zero below a 1,000 W peak. | right arc | Live. A car change resets the peak and leaves the smoother running. |
| Side bars | Left pedals and right power share | Use raw pedals and the smoothed share above. Each segment is fully on or off. | kit | Arcs round the rotaries today, with throttle outside and brake inside. Bars depend on question 1. |
| Friction circle | lateral and longitudinal G | full at 2.5 g; a trail of 8 samples over 0.5 s | kit | built |
| Trace | throttle, brake, steering | 64 points over 4 s in the cockpit, 3 s in the hood view | kit | built |
| Light on carbon and metal | lateral G | `VirtualLight`, keys at -135, -160 and -110 degrees | cross-fade of three plates | built |
| Face under G | the light's swing | up to 4 px to the side; the panel, its lit lights and the window go with it, the figures stay | one `translate` for all of them | built; the lit lights stay 3 px behind (F29): to do |

Toggles, paddles and rotaries do not move: the game sends no switch position.

## Reuse

- `common::{ShiftLights, HeroGear, TabularSpeed, VirtualLight}` and `common::label::logo_zone_at`, all in use.
- `common::race::AlarmColumn` draws the TC and ABS lamps. `TC_REAR_SLIP` and `ABS_FRONT_SLIP` beside it, both 1.0, are the family's limits.
- `D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_layout.png` and `forged_carbon_v3b_direction.png`: the film's carbon was made with these two maps. Try them on this face before a new ComfyUI job.
- Keep `valkyrie_forged_carbon_restyled.png` as the control. The [asset ledger](../../../../../assets/clusters/valkyrie_lmp1/ASSETS.md) records seed 90002 for the computed flake layout and 90101 for its SDXL restyle.
- For the scoop check, compare [the film recipe](../../../../../tools/asset-forge/src/hero/film.rs) (`Metals::forged_carbon`, 900 px tile, matched fibre directions) with the existing 2,200 px single-texture yoke. Follow the reflection across the crease in P2 and G04083. Check each static glint after the plate gain, with p95 at most 0.20 and peak at most 0.35 in linear luminance.
- `Affine::skew_x` in the kit slants a figure, if the board takes the slanted speed and gear of P3.

## Commands

Run each through its lane (shared rules). 2968 is the 2023 Valkyrie, 3631 the AMR Pro.

```
cargo test -p fh6-clusters valkyrie_lmp1
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters valkyrie_lmp1 build --set valkyrie_lmp1
cargo run --release -p preview-export -- --cluster ValkyrieLmp1 --out D:\FH6\dashes\valkyrie_lmp1\renders\<date>_<label>
cargo run --release -p preview-export -- --cluster ValkyrieLmp1 --car 2968 --max-rpm 11100 --out <render folder>
cargo run --release -p visual-review -- flash <render folder>\ValkyrieLmp1\sequence --frames 30-41
```

## Gaps

- Shared code to ask the coordinator for: a `GBall` whose full scale can be set, a per-dash entry distance for `HeroGear`, a chin label helper, and `preview-export` switches for a tenth gear, over 1,000 hp and the row Outside frame (`--car`, `--max-rpm` and `--logo-zone` exist).
- [`img::cap_highlights`](../../../../../tools/asset-forge/src/img.rs) is available. The wheel recipe does not call it. Measure each glint’s p95 separately after any roll-off.
- Not found in any source: the shape and count of the lights on the road car itself, how fast its red zone moves, and what its thin red line from 5,000 to 7,000 rpm means (P1 and R2 have it).
- Tyre pressure and temperature "pips" wait for the real-game check of those fields.
