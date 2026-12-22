# CarplayIsland: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). The numbers behind the dial rows are in [AGENTS.md](AGENTS.md), "Who you are".

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| A change to the board | `fh6-hmi-design-rules`, `penpot` MCP on one writer, `film-grade-hardware` | Board first, then code; the sources of R8.2 are in `D:\FH6\dashes\carplay_island\boards\R8_2\src\` |
| Plates | `blender-hero-assets`, `film-grade-hardware` | The cabin plate and studio, the dials' bodies with their light, and the car, in one visit to the 3070; the glass stays live |
| Code | `rust-best-practices`, `instrument-motion` | `geom.rs` holds the sizes, `light.rs` the light and the ink, `motion.rs` the movers, all without a `Painter`; `draw.rs` and `hardware.rs` draw |
| Second direction check | `fh6-visual-review`, `automotive-hardware-parity`, `driver-glance-and-motion-audit` | The same lines as on r3, so that each no can be seen to turn |
| Verify | `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `rust-profiling` | GPU p99 over a sequence and on the held limiter; a low-rev car, a high-rev car, an EV; the flash audit |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-apple-vision |

## Blender plan

The real cluster is a flat panel, so its print and its light are drawn live. Blender makes what has a body: the car, the light channel, the studio the glass mirrors. R8's two studies (`car_study.py`, `dial_study.py` in `D:\FH6\dashes\carplay_island\boards\R8\src\`) are in the recipe since `994db548` as Rust string constants, `car.rs` and `dial.rs`, because the repo takes no Python. Recipe: `tools/asset-forge/src/recipes/carplay_island.rs` on the branch (LiquidGlass's studio script with one long key strip and a horizon ring, and a ComfyUI cabin plate, seed 18203, very soft on the cyclorama). The rows run from the back to the front.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Housing | none: a screen without a case. The dash stands on the shared black glass (`pane` in `binnacle.rs`) where the car's own cover asks for it | none | none | in code | no grey round the dash |
| Dial track | dark ring from 132 to 204 px, luminance 0.0105 | both edges hard; live | none | in code | black between track and rim |
| Light in the ring | white light with a trace of the palette's blue, in a clear channel | a live conic of 8 stops, from the dark at 40.5 degrees through the foot to a cut at the front, 0.75 there | the coverage of `dial_speed.png`, `dial_rev.png` and `dial_compact.png`: what the channel, lit evenly all round, keeps back of the live light under the picture. No ramp is baked in: a bevel moves light only along the radius, so one picture is right at every reading | in code; the picture passed Asset check | no curve in it that reads as a scratch; the head is the brightest spot of the dial |
| Ticks, comb, numerals | flat ink, black on lit; white on dark, at a constant 0.45 or more | `TickRing` (speed 111 ticks, long every 5; a comb of 111 fine ones inside) and `TextStyle::paint`, all with the conic hard stop | none | in code | the numeral at the head has two inks |
| Accent ring | thin ring of the palette's blue, 115 to 120 px: the only full colour in the dial | ends at the same angle as the band; closes round the gear in violet at the shift point | none | in code | a second, colour reading of the value |
| Foot gauge | the lowest 82 degrees of the ring at the rim: fuel on the speed dial | a lit part on a dark track, its value in the foot | none | in code | reads as part of the dial |
| Two dial crystals | clear sapphire, n 1.768, no tint | a ring of radius 220.6 (compact 205.7) with a cut 3.5 px wide; the cut mirrors the studio at half strength over an even light, so the hairline has no steps; twelve tiles along the edge, not a square | none | in code; passed at stage 4 | one unbroken hairline; beside the lit scale the rim is bright, beside the dark scale it is dark |
| Lens seat | satin turned aluminium cone; inside it a dark nickel lip (reflectance 0.42 to 0.48, roughness 0.13) with a flat 51 degree bevel, 1.6 px wide | bright towards the key, dark opposite; the bevel mirrors the lit floor at 0.37 of its light, so the ring shines only beside the lit part of the scale | turning marks, pitch 2.3 px | `dial.rs`; final, passed Asset check | four tones from lip to wall at 3x; the lip dark beside the dark part of the scale |
| Card | the same glass, squircle corners, 426 x 396 px with a cut 4 px wide | `edge.rs`: one peak of light on each side, towards the lamp, running on round the lit corner and dying away towards the others; the peaks slide with the light. Its level middle is one faint black fill, which dims by the same 8 % as the glass and costs far less | none | in code; passed at stage 4 | a piece of glass in front of the dials, not a drawn outline |
| Car from above | liquid metal paint (roughness 0.16) under a clear coat, black glass, no maker's shape, no badge; 146 x 310 px picture, car 292 px long | a broad, dim key over bonnet and roof, two strips 0.28 m wide over the flanks that draw the crests, four edge boxes; three light positions, 0.35 m apart; highlights to 0.35, p95 0.192 in every key | none | `car.rs`; final, passed Asset check | reads as a car at 1:1; no panel in one even grey (the plate gate allows 0.25 %) |
| Island | the same glass and the same cut of 4 px (compact 5), liquid when it moves | as on the card, from `edge.rs` | none | in code: 184 px at rest, 800 px at the shift point; passed at stage 4 | one unbroken edge at rest and at 800 px |
| Island light | one bar of light under the glass, as long as the pill | its fall-off reaches zero before the glass ends | none | in code | round ends at 3x, and all light inside the glass |
| Studio map | black, softbox strip, horizon ring, faint cabin | ends of the strip soft | ComfyUI cabin plate, blurred, 12% colour | final, passed Asset check (`studio_env.png`) | no cabin line in a lens rim at 2x |

## Motion plan

As in `motion.rs`, which has no `Painter`; every mover is tested at 60, 120 and 144 Hz. The constants' sources are in RESEARCH.md 10.9. All movers show the live value at once on the first frame, when a race starts or ends, after `dt` of 0.09 s or more, and after a gap of more than 250 ms in the packets' own clock.

| What moves | Driven by | Model and constants | Drawn how |
|---|---|---|---|
| Rev light's front, the ring round the gear, the marks that turn dark in it | `Signals::light_rpm`, `rpm_rate` | token `ribbon` (0.070 s, damping 0.9) with feed-forward; the kit rests it on the peak of a limiter bounce; no feed-forward while the limiter look holds and for 0.15 s after a gear change; never past the data | conic hard stop on the rendered channel |
| Speed light's front and its ring | `speed` | token `ribbon`, no feed-forward (`Signals` has no speed rate) | the same |
| Level of the light | the front's share of the scale | 0.20 of its rise at zero, all of it from half the scale on | stops set again every frame |
| Speed, rev and tyre figures | `speed`, the rev front's target, tyre temperature | `Hysteresis`: 0.6, 100 rpm (shown to the nearest 50), 0.6 °C; the rev figure rests with the light through a bounce | digits |
| G figure | `g_lat`, `g_long` | `CalmFigure`: a band of 0.02 g, and every number stands for at least 0.2 s | digits |
| Gear | `gear` | `HeroGear` (shared), its entry motion only; steady on the shift and the limiter | numeral |
| Word under the gear | `drivetrain` | none: FWD, RWD or AWD, nothing for any other value | label |
| Island's light | raw `rpm` against `shift_rpm` | none: on its frame, 0 at 75 % of the shift rpm, full at the shift point, released 120 rpm lower | one bar under the glass |
| Island's glass | the light inside it | opens with the light; closes behind it, critically damped at 14 rad/s | glass capsule, 184 to 800 px |
| Centre piece on the limiter | `Signals::limiter_light_on(style)` | 10 Hz strobe, 2 Hz breath or steady, as the driver chose; lit on its first frame; runs on through a bounce | one bar, 36 x 14 px |
| Brake lamps of the car | `brake` | full on the first frame, off with 25 ms | rendered pass, added |
| Light under each tyre | `g_lat`, `g_long` | weight transfer of a rigid car (RESEARCH.md 10.8) | glow inside the card |
| Card and island against the dials | `g_lat`, `g_long` | token `parallax`, 2 and 4 px per g; the dials hold still | position |
| Studio light on glass, metal and car | `g_lat` | `VirtualLight`; metal and car cross-fade three rendered lights in linear light | live glass; the metal's three lights in one picture per dial (the kit's `Relight`), the car's in three |
| Top-speed mark | the highest speed since the dash came up | the exact value, upwards only | a light mark on the speed scale |

## Reuse

- `common::HeroGear`, `VirtualLight`, `logo_zone`; `studio_glass` from `liquid_glass`, which sets up `OpticalGlass`.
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
