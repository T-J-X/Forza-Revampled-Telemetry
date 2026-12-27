# CarplayIsland: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). The numbers behind the dial rows are in [AGENTS.md](AGENTS.md), "Who you are".

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| A change to the board | `fh6-hmi-design-rules`, `penpot` MCP on one writer, `film-grade-hardware` | Board first, then code; the sources of R8.3 are in `D:\FH6\dashes\carplay_island\boards\R8_3\src\` |
| Plates | `blender-hero-assets`, `film-grade-hardware` | The cabin plate, the four dials with their light and their crystals, pane and bar lamp by lamp, and the car, in one visit to the 3070 |
| Code | `rust-best-practices`, `instrument-motion` | `geom.rs` holds the sizes, `light.rs` the light and the ink, `motion.rs` the movers, all without a `Painter`; `draw.rs` and `hardware.rs` draw |
| Second direction check | `fh6-visual-review`, `automotive-hardware-parity`, `driver-glance-and-motion-audit` | The same lines as on r3, so that each no can be seen to turn |
| Verify | `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `rust-profiling` | GPU p99 over a sequence and on the held limiter; a low-rev car, a high-rev car, an EV; the flash audit |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-apple-vision |

## Blender plan

The bar is TJX's own film render of the Bugatti Tourbillon (TJX, 2026-12-22, about this dash: "for sim dash this is whet we aim for"). It stays a screen, but the objects round it are real: wells, rims, crystals, pane and bar come out of one studio with the film's light, and mirror three places of the virtual light. What tells the driver something is drawn live between those pictures. No letter is in any of them, so a new typeface costs no new render.

Recipe: `tools/asset-forge/src/recipes/carplay_island.rs` with `carplay_island/scene.rs` (the studio), `dial.rs`, `glass.rs` and `car.rs`, Blender scripts as Rust string constants, because the repo takes no Python. Every lamp of the glass is a picture of its own, so a new balance (`LAMPS`) needs no card. The rows run from the back to the front.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Housing | none: a screen without a case. The dash stands on the shared black glass (`pane` in `binnacle.rs`) where the car's own cover asks for it | none | none | in code | no grey round the dash |
| Dial track | the face of the well where no light stands: turned black metal 44 px under the rim | in the rim's shadow | turning marks | in the bodies, `dial_*.png` | reads as deep without a zoom |
| Light in the ring | white light with a trace of blue, under a thick ring of clear glass, 132 to 204 px | a live conic of 8 stops, from the dark at 40.5 degrees through the foot to a cut at the front: 0.50 there at idle and in cruise, the revs up to 0.75 at the shift point (RL18) | the coverage of the four `dial_*.png`: what the glass and the rim's shadow keep back of the live light under the picture. No ramp is baked in, so one picture is right at every reading | look passed (Lead · Design, 2026-12-22) | no curve in it that reads as a scratch; the head is the brightest spot of the dial |
| Ticks, comb, numerals | flat ink, black on lit; white on dark, at a constant 0.45 or more | `TickRing` (speed 111 ticks, long every 5; a comb of 111 fine ones inside) and `TextStyle::paint`, all with the conic hard stop | none | in code | the numeral at the head has two inks |
| Accent ring | thin ring in the car brand's colour at its own depth (blue without a brand), 115 to 120 px: the only full colour in the dial | ends at the same angle as the band; closes round the gear in violet at the shift point; on the limiter eight steady violet blocks, 105 to 120 px, clear of every gear by 10 px (RL20) | none | in the prototype, board R8.3 | a second, colour reading of the value |
| Foot gauge | the lowest 82 degrees of the ring at the rim: fuel on the speed dial | a lit part on a dark track, its value in the foot | none | in code | reads as part of the dial |
| Two dial crystals | clear sapphire, no tint, radius 220.6 (compact 205.7) | `cover_*.png`: what the crystal mirrors and the shadow the rim throws on the print, over the figures. Not the key lamp: in the crystal's rim it read as a scratch. In the compact layout at 0.55 of its light, for the gear's 7:1 at the smallest size | none | look passed (Lead · Design, 2026-12-22) | the figures stand behind glass and stay as clear as before |
| Lens seat | dark land, polished foot, turned cone, polished lip, a turned ledge in the rim's shade | the film's key from the upper left, soft boxes, ceiling, studio and the cabin plate | turning marks | in the bodies; look passed with the dials | the light runs round the rim as often as on the film's |
| Pane | a slab of clear glass, squircle corners, 426 x 396 px, with a rolled edge 15 px wide and 13 deep | `pane.png`: one long soft box over the upper left corner, a fainter one over the lower right; the light is brightest round the corner and dies away along both sides. Added over what stands behind it | none | mixed from look test 3, at Lead · Design; final render in the card's line | thick glass in front of the dials, not a drawn outline; at most .010 of light over the lower tyre figures |
| Car from above | liquid metal paint (roughness 0.16) under a clear coat, black glass, no maker's shape, no badge; 146 x 310 px picture, car 292 px long | a broad, dim key over bonnet and roof, two strips 0.28 m wide over the flanks that draw the crests, four edge boxes; three light positions, 0.35 m apart; highlights to 0.35, p95 0.192 in every key | none | `car.rs`; final, passed Asset check | reads as a car at 1:1; no panel in one even grey (the plate gate allows 0.25 %) |
| Light bar | a rod of the same glass, 40 px (compact 54), 184 px at rest and 800 px at the shift point | `bar.png`, its middle drawn out | none | as the pane | one unbroken edge at rest and at 800 px |
| Light in the bar | one round light guide, 12 px, brighter along its middle | `bar_light.png`: how it glows in the glass round it, tinted live; at the shift a halo dies out before the glass ends | none | as the pane | one piece with round ends at 3x, all light inside the glass |
| Cabin | black, a few warm practical lights | out of focus in the rims, the pane and the crystals | ComfyUI cabin plate | final, passed Asset check; it hangs in the scene, `studio_env.png` is no longer needed | no cabin line in a rim at 2x |

## Motion plan

As in `motion.rs`, which has no `Painter`; every mover is tested at 60, 120 and 144 Hz. The constants' sources are in RESEARCH.md 10.9. All movers show the live value at once on the first frame, when a race starts or ends, after `dt` of 0.09 s or more, and after a gap of more than 250 ms in the packets' own clock.

| What moves | Driven by | Model and constants | Drawn how |
|---|---|---|---|
| Rev light's front, the ring round the gear off the shift, the marks that turn dark in it | `Signals::light_rpm`, `rpm_rate` | token `ribbon` (0.070 s, damping 0.9) with feed-forward; the kit rests it on the peak of a limiter bounce; no feed-forward while the limiter look holds and for 0.15 s after a gear change; never past the data | conic hard stop on the rendered channel |
| Speed light's front and its ring | `speed` | token `ribbon`, no feed-forward (`Signals` has no speed rate) | the same |
| Level of the light | the front's share of the scale | 0.20 of its rise at zero, all of it from half the scale on | stops set again every frame |
| Speed, rev and tyre figures | `speed`, the rev front's target, tyre temperature | `Hysteresis`: 0.6, 100 rpm (shown to the nearest 50), 0.6 °C; the rev figure rests with the light through a bounce | digits |
| G figure | `g_lat`, `g_long` | `CalmFigure`: a band of 0.02 g, and every number stands for at least 0.2 s | digits |
| Gear | `gear` | `HeroGear` (shared), its entry motion only; steady on the shift and the limiter | numeral |
| Word under the gear | `drivetrain` | none: FWD, RWD or AWD, nothing for any other value | label |
| Island's light | raw `rpm` against `shift_rpm` | none: on its frame, 0 at 75 % of the shift rpm, full at the shift point, released 120 rpm lower | one bar under the glass |
| Island's glass | the light inside it | opens with the light; closes behind it, critically damped at 14 rad/s | the bar's picture, 184 to 800 px, its middle drawn out |
| Centre piece on the limiter | `Signals::limiter_light_on(style)` | 10 Hz strobe, 2 Hz breath or steady, as the driver chose; lit on its first frame; runs on through a bounce | one bar, 36 x 14 px |
| Brake lamps of the car | `brake` | full on the first frame, off with 25 ms | rendered pass, added |
| Light under each tyre | `g_lat`, `g_long` | weight transfer of a rigid car (RESEARCH.md 10.8) | glow inside the card |
| Card and island against the dials | `g_lat`, `g_long` | token `parallax`, 2 and 4 px per g; the dials hold still | position |
| Studio light on glass, metal and car | `g_lat` | `VirtualLight`; every part cross-fades three rendered lights in linear light | metal and glass hold the three lights in one picture (the kit's `Relight`), the car in three |
| Top-speed mark | the highest speed since the dash came up | the exact value, upwards only | a light mark on the speed scale |

## Reuse

- `common::HeroGear`, `VirtualLight`, `logo_zone`; `Relight` of the kit for the pictures under three lights.
- The kit's limiter: `Signals::{light_rpm, limiter_light_on, limiter_held, shift_look_holds, no_shift_cue}`, `StrobeClock`, `LimiterStyle`. No threshold and no strobe of its own here.
- `Signals::trip` for the distance; `Palette::with_family_shift` for the violet.
- `common::face_light::{chosen, print}`: how bright the driver wants the lit scales, the white marks and the labels. Live light never follows it.
- The shared tests in `no_gpu.rs`: `assert_follows_the_limiter_style`, `assert_holds_through_a_bounce`, `assert_rev_light_stays_through_a_bounce`.
- The plate gate `hero::gate` in asset-forge: the recipe holds every still picture to it.
- `keeps_over_view_change` is on: the dash is not built again when the camera changes.
- Do not use `common::glass_plate::GlassPlate` (a tinted slab), nor `LayerOptions::bloom()`: the real edge has no glow, and a glow must end inside its glass.

## Commands

Run each through its lane (shared rules), from the branch's worktree. `unwrap` needs no lane: it unrolls a dial, so that ticks can be counted and radii read. Use a PNG copy of reference 01; its dial centres are (623.7, 551.7) and (1335.8, 552.1), radius 168.

```
%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe unwrap <reference 01>.png --center 1335.8,552.1 --radius 84,176 --ppd 4
%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe unwrap <render folder>\CarplayIsland\02_mid_cruise_cockpit.png --center 2393.5,1805 --radius 112,234 --ppd 4
cargo test -p fh6-clusters carplay_island
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island
cargo run --release -p preview-export -- --cluster CarplayIsland --out D:\FH6\dashes\carplay_island\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\CarplayIsland\held_sequence --frames 45-71
```

## Gaps

- KIT GAP: no shared ring scale with the ramp, the ink swap and a hard head. It stands in `geom.rs` and `light.rs` here; name it in `HANDOVER.md`.
- The kit's text atlas (64 px per em) nicks numerals built from overlapping contours at large sizes; here only the 4, which `geom.rs` draws from the font's outline (`four`). Name it in `HANDOVER.md`.
- Fuel, tyre temperature and cylinder offsets need one run in the real game before their gauges count as proven, and so do R8's new readings, tyre load and trip.
