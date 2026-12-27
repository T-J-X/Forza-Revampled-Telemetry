# SkylineR34Mfd: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v4.2 | `fh6-hmi-design-rules`, `automotive-hardware-parity`, `fh6-visual-review` | Drawn offline as SVG; every point beside the photo at one size |
| Recipe and plates | `film-grade-hardware`, `blender-hero-assets` | The table below. Panel and wells in one scene, so that they shade each other |
| Dial face texture | `comfyui-hero-textures` | No new job. The v4.2 recipe uses smooth printed film, brushed metal and plain moulded plastic |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs`, `dials.rs`, `mfd.rs` and `model.rs` draw board v4.2; `hardware.rs` holds plain bodies until the plates come |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Glance figures to hold: gear 14.7:1, speed 7.1 to 8.2:1, rev print 3.1:1 |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by orch-retro |

## Blender plan

The table records the earlier Blender plan from back to front. “Seen” refers to the 2026-12-16 render of v4.1, whose dial radii were 240 and 200 px. The source photos are `stock_cluster_*_qest.jpg` and `mfd_bezel_buttons_s30shiro.jpg`. Keep those references for comparison.

Board v4.2 passed R0 on 2026-12-22. The signed recipe in `tools/asset-forge/src/recipes/skyline_r34_mfd.rs` gives the layer order and its `scene.rs` controls the geometry. Both holes are R207, matching `dials.rs`. Use the accepted 200 mph face. In `mod.rs` the print level is 0.45 and the white face level is 0.30. The older 0.197 print note predates R0. Plate approval is still open.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Dial wells | gloss black wall, `mat::matte([0.006, 0.006, 0.007]).rough(0.25)`; `Part::lathe`, 8 px deep | the wall leans 7 px inwards (0.03 R), because an upright wall has no width from straight above. The far wall is lit; the wall on the light's side is dark and shades the face | none | seen: none, `binnacle()` is one solid plate | the face lies below the panel, never a bump |
| Window glass | black glass, 3 px below the face | the face's edge shades its upper left | `lcd_backlight_mura` from the prebuild kit, faint (sign-off F43) | new use | something lies behind the opening |
| Dial faces | matte black print, paint of .018, roughness .42 (`scene.rs`) | soft, almost none | none since 2026-12-22: the car's faces are a smooth printed film, and no grain shows at their brightness | `dial_print_v3` is dropped: it had blotches 5 to 10 px across, contrast 8.0 %; the car's face has 3.5 % at our size, photo noise included | smooth and even, no blotches |
| Face screws | gloss black pan heads with a cross, two on each face at 3 and 9 o'clock, 0.29 R out (69 and 57 px), radius 9 and 7 px; `Part::dome` | one small glint each | none | new, not in the recipe | the cross reads at 2x |
| Gear window | a cut in the face with the face's own edge, no frame | dark upper lip, bright lower lip, 2 to 3 px | none | seen: a thin frame laid on the face | an opening, not an outline |
| Odometer frame | satin black, stands proud, both ends pointed (the car: 1.16 R by 0.36 R); ours 136 x 60, v4.2 | bright upper edge | none | seen: a thin plain outline | the only frame on a face |
| Lamp bay | the car's black bay between the two dials, from `stock_cluster_straight_on_lit_qest.jpg`; it replaces the V between the two arches of v4.1 | as on the photo | none | new, not in the recipe | beside the photo at one size |
| Binnacle panel | aluminium in its true colour, `mat::brushed(metal::ALUMINIUM)`, roughness 0.34 to 0.44; the exposure holds it down (-4 stops, then a knee), not the darker colour in the recipe (FG2) | upright grain; a band of light across the panel that frays into the hairlines; rolled outer edge | none | seen: grain on its side, a soft fall and no band, bumps of about 6 px in both flanks near y 0 to +15 (`PANEL_BLEND`) | beside the tach close-up and film still 02 |
| Bezels | none: each dial is a plain hole with a black wall, and the black chrome chamfer of v4.1 goes | none | none | rendered for v4.1; to be taken out | no ring round a dial |
| Needle caps | flat satin black discs, 0.13 R (31 and 26 px), edge rounded by 2 px; `Part::lathe`, not `Part::dome` | a slow fall of light across the flat top | none | rendered as domes of 28 and 22 px | flat, with the red bar over it |
| Needles | red light pipe in a black carrier: 0.047 R wide at the tail, 0.044 R at 0.30 R, 0.021 R at the tip (both close-ups by qest, 2026-12-23; before that 0.033 R half-way, about 1 px too thin), from 0.23 R behind the centre to 0.85 R; the carrier shows as a black block round the tail only, 13 px wide, no dark line along the bar (55 to 204 px, 46 to 170 px) | the bar's light is its own: `Passes { emission: true, .. }`, rendered white, tinted by the needle key, drawn with `BlendMode::Add` | none | rendered as enamel paint, tail 42 px | the bar crosses the cap unbroken and is crisp over the red zone |
| MFD housing | matt charcoal moulded plastic, roughness 0.55 | soft top light, a shadow under the hood lip, a ledge for the keys that leans forward | none: drop `pod_plastic_v3`. The seam at mid-height is its tile border and goes with it (F30) | seen: a leathery grain, contrast 5.8 to 7.7 %; the car's skin 2.2 % at our size | plain skin at 4x |
| MFD screen | black glass, unlit `#000000`, in a sloped recess | one faint slanted reflection | none | seen: flat dark grey | black beside the lit bars |
| MFD keys | four flat keys in two joined pairs, DISP with RETURN, MENU with MODE: v4.2 | a 1 px gap inside a pair | none | seen: four separate pills, as on v4.1 | labels centred on the keys |
| Joystick | satin silver ring, smooth, 37.4 px out and 23.2 in: a rim that rolls over, then a wide cone falling inwards; four black slots at N, E, S and W on the rim; in it a matt black dome with a raised button of 12 px; round it the fascia swells into a soft collar 5 px wide (measured ring by ring on the photo by s30shiro, 2026-12-23). `Part::lathe`, `mat::machined_alu().rough(0.36)` | bright on one side, dark inside the dish | none | seen: a knurled ring, which neither the car nor v4.1 has; its light is the level for the rest | no teeth, four slots |
| REV. LED | smoked red lens in a black seat, `mat::led_cap([0.09, 0.006, 0.008], 0.0)` | dim catch unlit; white-hot core lit | none | rendered | a lens, not a disc |
| Cover lens | no plate: the kit draws one soft streak over panel and dials | at most 0.11 white over black, none over live data, moved by `VirtualLight` | none | v4.1 has an arc on each dial: v4.2 | one reflection, not two |

## Motion plan

Check the v4.2 motion against `model.rs`, `mod.rs`, `dials.rs` and `tests/v_spec.rs`. Sprite descriptions below describe the finished plate target. The current hardware is a stand-in.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev needle | `rpm` with `rpm_rate` | the token `needle` spring (0.070 s, ζ 0.75) runs on the rpm, and the scale comes last: on the bent scale a degree is worth 200 rpm up to 500, 67 from there to 3,000 and 33 above, so a spring in degrees reads false where the scale bends. Three rules: hold on the limiter, no lead for 0.15 s after a gear change, never past the data | sprite at 8 light angles, live shadow | in code since 2026-12-22, scale and rules (`model::RevNeedle`) |
| Speed needle | speed | the token `needle` without a lead: 16.7 ms late (`instrument-motion`, section 3). Past the last mark it rests there and the digits go on | sprite at 8 light angles | new with v4.1 |
| Needle light | the dash shows | steady in time; along the bar it falls from tail to tip (night photo: red 231 to 72) | the emission sprite | new |
| Red ticks in the wall | the red zone's light | the tick's own value on the same frame, times 0.04 (measured in the tach close-up) | kit: short strokes at 0.97 to 0.985 R | v4.2 |
| Gear digit | gear | one whole digit on the change frame | text in the window | in code |
| Speed digits | speed | 0.6 step hold | text in the window | in code; new place |
| MFD bars | boost, throttle, torque | token needle spring; a figure changes at most 5 times a second; torque load against the most this car has given at full throttle (`model::TorqueLoad`) | kit | in code |
| History | boost | 600 samples, one each 50 ms, 30 s | kit line | in code |
| F-TORQUE | wheel speeds, throttle, lateral G | model: floor 0.10, ceiling 0.5, slip gain 0.03 past 3 degrees, lag 0.08 s, from 3 m/s; the white hand stays on the peak (RESEARCH 16.2) | kit dial with a peak hand | in code |
| G dot | lateral and longitudinal G | token spring | kit | in code |
| Red ticks, amber frame, red bow | live shift point and limiter hold | 120 rpm shift hysteresis at default settings. The bow replaces the frame on the limiter. With no shift cue the ticks stay at print level and the bow still shows the cut | kit | in code |
| Limiter mark | `limiter_light_on(limiter_style)` | black before the cut, then a 10 Hz strobe starting lit, a 2 Hz breath or steady light. In a held trough only the strobe drops out | kit | in code |
| REV. LED | shift cue | steady through the hold, suppressed in top gear and by a profile veto | lens and light | state in code, plate check open |
| Panel and wall light | lateral G | `VirtualLight`, three keys blended | sprites | in code for the old parts |
| Start-up | a car change | logo, then rows in turn (RESEARCH M10). Total 1.0 s with 0.5 s logo (IM10). Gear and speed live at once | kit | in code |

## Reuse

- `fh6_kit::logo::draw` for the logo zone, `SkylineR34Mfd::update_rev` for the shift latch and mark, `VirtualLight`, `fh6_kit::Hysteresis`.
- `FTORQUE_SCALE` with `ftorque_deg` in the branch's `model.rs` already walks a table of knots. The bent rev scale stands in `TachScale::angle` since 2026-12-22 (RESEARCH.md 21); print, red zone and needle all read it, so they cannot disagree.
- Use `img::cap_highlights` in the current Forge and the machined panel in `scene.rs`. Both are on signed main.

## Recheck

The restored v4.2 source is in `recovery/claude-catalogue-20261226/skyline_r34_mfd/boards/v4.2/`. Consult `review_lead-design/FINDINGS.md` first. For an archival comparison, run `node gen42.mjs` only in a separate copy with `art/porsche.svg`. The script writes to its own `svg/` folder. That logo belongs to the old comparison. Follow the current TJX logo rule in TASK for the film sheet.

```
cargo test --locked -p fh6-clusters --lib skyline_r34_mfd
cargo test --locked -p fh6-clusters --test dash_gates
```

After proof approval and in the assigned build lane, use the Forge recipe's `build --set skyline_r34_mfd` procedure. The later review uses `preview-export --cluster SkylineR34Mfd` and `visual-review flash` on the held sequence, frames 45–71. Keep the original pictures and use a fresh output folder.

## Gaps

- `scene.rs` turns the panel outline and both openings back by a quarter turn in `upright`, then rotates the machined part 90° in `panel`. This puts the brush lines upright and the highlight across them. Keep the output images in register. Check the current `streak` of 2 against the 8–12% target.
- `Part::extrude` has one bevel, one material and no holes, so the panel needs a sculpted mesh (named as a library gap in `film-grade-hardware`). `leather` has no tile origin; only `forged` has (`origin_px`).
- `common::needle_dial` draws an even 270 degree scale only.
- No period LCD in the kit: the slow negative display is drawn by this dash alone.
- The car's meter movement (coil or stepper) has no source: RESEARCH section 13 only assumes a stepper.
