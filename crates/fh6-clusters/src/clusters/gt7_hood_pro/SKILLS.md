# Gt7HoodPro: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Strip timing | `automotive-hardware-parity` | [Four stills checked](RESEARCH.md#original-stills-checked-on-28-december-2026). The bounded recording search ended without frame times. Use a new continuous pull only if the numbered dial, strip and held limiter are visible together. |
| Board v4, one round | `automotive-hardware-parity`, `driver-glance-and-motion-audit`, `penpot` MCP on one writer | The bow, 80 lenses, the smoked pod, the rev pictures, the wide face, GT7's sizes, the logo zone, over black and over a white bonnet. Measure the export with `visual-review glance` before you ask for R0 |
| ComfyUI asset | `comfyui-hero-textures` | Every cluster has one, and a surface texture only where a photo shows it (Lead · Design, 2026-12-22). Here: a panorama of a dark studio that the lenses, the lamps and the chrome mirror. Today's asset is the SDXL carbon of the car; the scrim's carbon that replaces it is computed, so it does not count |
| Plate and tile | `film-grade-hardware`, `blender-hero-assets` | The table below, both in one render job. Raise the light, not the tint: today's parts are dark because their material is dark |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs`, `geom.rs`, `hardware.rs`. A test keeps `geom.rs` and the recipe equal |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift and held limiter, a top gear, a white bonnet behind the band |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-motorsport |

## Blender plan

The recipe renders one plate of 1760 x 240 at 2x in Cycles, 192 samples, with three light keys (rest at -135 degrees, 25 to each side) blended by lateral G. "Seen" is the render of 2026-12-01. The strip's rows run from the floor up. Plinth, dam, lenses, rail and the kit's light all take their height from one bow function.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Bar plinth | black chrome in its real colour, `mat::polished(metal::BLACK_CHROME)`: polished lip, brushed ledge, matte wall | on the bow; a rolled edge that catches one strip and fades out. `Part::mesh` with `Mesh.mats`: `Part::extrude` has one bevel and one material | the panorama, mirrored | built straight; seen as an even dark grey frame with a hairline all round | lip, ledge and wall are three tones |
| Light dam between the lenses | matte black, `mat::matte([0.012, 0.012, 0.014])`, walls 3.5 px wide | 2 px under the lens crowns, no glint | none | missing: the lenses stand on the glossy bar | beside a lit lens the wall stays under 0.05 (GT7 0.046, ours 0.137) |
| 80 LED lenses | domed smoked glass, `smoked_lens()`, 6 x 26 px on a 9.5 px pitch | `LENS_H` 3 with `LENS_BEVEL` 2.9: a round top, no flat. A small glint on the light's side that stays visible when lit | the panorama, mirrored | built as 95 of 5 px; seen as flat stripes, and the lit fill hides the glint | a dome with depth, unlit and lit |
| Pod behind speed and gear | one smoked, see-through trapezoid hung from the strip, as on stills 02 and 03 | no outline round the figures | none | new; board v4 sets how dark it is | over a white bonnet the gear reads 7:1 and the rest 4.5:1 |
| Steering rail | machined groove with stops and a centre notch | light on the lower lip; on the bow, or a wedge of 26 px opens between rail and strip | none | built straight; seen as a printed line | depth at 3x |
| Gear tile | red enamel, `mat::enamel(WARNING_RED)`, over a black-chrome base; digit and chevron black, drawn live | deep red face, thin bright lip | none | built; the sprite is red, the bloom layer turns it pink under a white digit | the digit 4.5:1 on every key: the face stays at luminance 0.175 or more (now 0.247) |
| Car, the body stays | real forged carbon from a photo of it: `mat::forged` with a coat of 1 at 0.10, and a black-glass canopy | flakes flash one by one as the light swings | forged carbon v3b with its layout and direction map; flakes under 10 px | built as `mat::leather` with no coat; seen as grey camouflage: flakes of 25 to 40 px on a body of 70 | beside `01-forged-carbon-G04083.png` |
| Four tyre pills | GT7's white pills, 36 x 83 px, that carry the load as light, from inside a cell of `mat::piano_black()` | dark walls, one narrow streak | none | built 22 x 58; seen as plain grey gradients | four white pills as on still 03, brighter than the car |
| Boost dial | gunmetal ring, `mat::polished(metal::GUNMETAL)`, engraved marks, glass groove from 9 to 3 o'clock, a comb of ticks from 6 to 9 | contact shadow under the ring | the panorama, mirrored | built as the fuel gauge's arc; seen as a thin line with four tiny marks and no numerals | -1, 0, 1 and 2 can be read; about 148 px, GT7's 164 |
| Trip box | black glass in a cut frame | one edge catch; crown or tilt the face a few degrees, so that it mirrors the dark and not the sky | none | built; the face is an even grey (35, 35, 36) | the face is `#000000` outside its glint |
| Pedal slots | half-round black glass | one streak along the length | none | built | reads as a groove |
| Two lamps | domed lens, `Part::dome`, in a turned ring, `Part::bezel` | dead-front at rest | the panorama, mirrored | built; seen as small dark discs | the lit limiter lamp differs by shape, not hue |

The rig is `band_rig`: the hero rig with its sky at 0.4 and its world at 0.5, one window, two strips, all at `RIG_POWER` 0.55. For the new plate add the four soft lights of `film-grade-hardware` step 3 and set the brightness with the exposure and the knee of step 1, not with `RIG_POWER`.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev strip | raw rpm against the shift point, with a 2% idle margin | on this frame, 120 rpm hysteresis on the state. The run reads current revs even after an upshift | target 76 red lenses on the bow, four reserved. White only at the limiter | built on 91 + 4 straight lenses with a white core before the limiter. The proposed shared 0.86 start and bow are test inputs only |
| Halo | the lit run | steady, inside the plinth; GT7's strip has none | kit, `ALERT_BLOOM` | built: it reaches the digits; since PR 240 it no longer beats |
| Limiter | `on_limiter` for the light, `limiter_held` for the rest | the last four lenses, dark until then, also at the shift point; then white-hot: 34.5 x 26 px and about 3 px of glow, inside the 42 px box. 10 Hz, lit first; a 2 Hz breath with Breath; held lit with Steady. The rest of the bar turns GT7's red-pink, #C84F70, at 60% of the shift's light and stays steady | `common::shift::LimiterLamps`, `common::gt7::red_pink` | built (PR 240) |
| Tile | shift state | pops 8% on the token snap spring; folds in 0.10 s; fades with 0.01 s when the revs drop | sprite, 3 light keys, outside the bloom layer | built, inside the bloom |
| Tile to gear on an upshift | gear change | slides 159 px, shrinks by 45%, one white frame at 40%. The digit has to be gone by 0.045 s: from 49 ms, still 26% opaque, it stands within its own width of the gear (computed from `HAND_SLIDE`, `HAND_SHRINK`, `FOLD_S`) | sprite and glyph | built; "^4" beside the new "4" can read "44" (frames 42 to 47) |
| Gear | `gear` | `HeroGear`, whole on its first frame | text, in the wide face | built, GT7's own digits |
| Speed | `speed` | `TabularSpeed` with its hysteresis | text, in the same wide face | built, GT7's own digits |
| Steering dot | `steer` / 127 | `Smoothed`, 0.03 s; it runs along the bow | kit | built on a straight rail; steer is 0 in every review state |
| Tyre loads | the smoothed G in `Signals` | 0.5 at rest, 0.35 per g (a display choice, no source); no filter added; light 0.1 to 0.5 | kit fill | built; cruise and braking look alike at the glance: widen `PILL_LIGHT` |
| Boost fill | boost | `Smoothed`, 0.10 s, as `instrument-motion` section 1 has it: the needle spring (ζ 0.75) overshoots a step by 2.8% (computed) and shows boost the car never had | kit fill from 9 o'clock; below 0 the comb lights back towards 6 | built on the token needle spring |
| Light over the metal | lateral G | `VirtualLight`, three keys | plate cross-fade | built; two highlights show half-way through a swing |
| Entry and return after a pause | first sample, then `dt` ≥ 0.09 s or a change in `race_on` | take the new gear, prompt, steering, pressure and lighting immediately. On return discard old latches and animation, keep the trip | no catch-up fold or flash | cloud source in `mod.rs` with regressions in `motion_tests.rs`. A normal 89 ms shift still folds |

## Reuse

- `common::HeroGear`, `common::speed::TabularSpeed`, `common::VirtualLight`, `common::label` for the logo zone; `LogoZone` gives brand, name, both or TJX's own logo, which this dash holds to 0.40 of its light (`QUIET_LOGO_LIGHT`): it is the widest logo of any dash.
- Keylines: PR 176 moves them from this dash to `common/label.rs`, `keyline_text` and `keyline_number` with `Keyline::Hard` or `Keyline::Soft`. They still draw 8 to 12 offset copies. This dash loses its own when the pod comes in (item 4 of [TASK.md](TASK.md)).
- The wide face for speed and gear: "Reuse" in [gt7_modular_tripod](../gt7_modular_tripod/SKILLS.md) says how to draw it.
- PR 177 brings the revs sequence, `preview-export --cluster Gt7HoodPro --revs-motion`: 192 frames with a hold under the shift point, at it, on the limiter and in the top gear.
- `arc_band` in the recipe draws the boost ring, and at a radius of 2,790 px the bowed plinth (computed from 26 px over 760; its ends still need rounding).
- The panorama: `recipes/liquid_glass.rs` hangs its ComfyUI studio plate on a cyclorama (`emit_image`). `hero/` has no function for it.
- Forged carbon v3b, `_layout` and `_direction`: `D:\FH6\orchestrators\scrim\forged_carbon\`. The passed v3c uses the same two files. The sibling's plate already uses v3b. The README there names the photo of real forged carbon that they were compared with.
- [gt7_cockpit_pro](../gt7_cockpit_pro/SKILLS.md) copied this dash's readout, tile and steering code. Ask the coordinator to move them to `common/` before both change.

## Commands

Run each through its lane (shared rules).

```
cargo test --locked -p fh6-clusters --lib gt7_hood_pro
cargo clippy --locked -p fh6-clusters --lib --tests -- -D warnings
cargo test --locked -p fh6-clusters --test review_panel_gate
cargo test --locked -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters gt7_hood_pro build --set gt7_hood_pro
cargo run --release -p preview-export -- --cluster Gt7HoodPro --out D:\FH6\dashes\gt7_hood_pro\renders\<date>_<label>
cargo run --release -p visual-review -- glance <board export without a ground>.png --zone gear:<x>,<y>,<w>,<h>:7 --over "#FFFFFF"
cargo run --release -p visual-review -- flash <render folder>\Gt7HoodPro\held_sequence --frames 45-71
```

### Check the return from a gap

Run `cargo test --locked -p fh6-clusters --lib gt7_hood_pro::motion_tests` and `cargo test --locked -p fh6-clusters --test dash_gates`. The first suite checks the dashboard. The second compares its inputs with the telemetry matrix and exercises the shared limits.

Rehearse several packets on the same dashboard with both clocks zero, as `FrameInput::held()` does while artwork loads. Shift during loading and repeat with the shift first seen on entry. The first visible packet should give the current steering, speed, gear, prompt, boost and light. Count distance once. After the dashboard has gone live, repeating a packet with zero elapsed time must preserve a fold already under way.

In the real host, hide and restore the dashboard during a loaded upshift. The old fold must disappear after a race edge or a gap of at least 90 ms. Preserve an ordinary 89 ms upshift flash and a fresh, valid prompt. A shorter hide without a race edge can still resemble live motion. Steady playback alone cannot establish this result. Check the light with the shipped 150 ms critical spring. Custom spring periods and a previously live thumbnail loading its glyphs again require separate host observations.

## Gaps

- The default review states keep steering centred. Run `preview-export --cluster Gt7HoodPro --stills --layers` with `--steer -127`, `--steer 0` and `--steer 127` in separate outputs. Compare the rail over all six inputs. Repeat the [60 Hz counter-steer probe](RESEARCH.md#f7-steering-and-tyre-load) before changing the rail or accepting the bow.
- Use `preview-export --layers` for `<state>_premul.png`. Check the composite over both black and white for F9. The default black capture alone cannot answer it.
- Issue 100, F21 (a keyline has stepped corners, because the kit's `TextStyle` has no outline) ends here when the keylines go.
- The signed forge already supplies `img::cap_highlights` in `tools/asset-forge/src/img.rs`. Verify the knee against every new key and the plate and tile caps before acceptance.
