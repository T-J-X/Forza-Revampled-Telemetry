# CarplayIsland: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). The numbers behind the dial rows are in [AGENTS.md](AGENTS.md), "Who you are".

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board R8.1, its three corrections | `fh6-hmi-design-rules`, `penpot` MCP on one writer, `film-grade-hardware` | Dials, glass, car, figure sizes, housing and the compact box on one page, beside reference 01 at one scale |
| Plates | `blender-hero-assets`, `film-grade-hardware` | The car from above, the dial's body and a glass preview, in one visit to the 3070 |
| Code | `rust-best-practices`, `instrument-motion` | `geom.rs` holds the sizes, `light.rs` the light and the ink, `motion.rs` the movers, all without a `Painter`; `draw.rs` and `hardware.rs` draw |
| Second direction check | `fh6-visual-review`, `automotive-hardware-parity`, `driver-glance-and-motion-audit` | The same lines as on r3, so that each no can be seen to turn |
| Verify | `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `rust-profiling` | GPU p99 over a sequence and on the held limiter; a low-rev car, a high-rev car, an EV; the flash audit |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-apple-vision |

## Blender plan

The real cluster is a flat panel, so its print and its light are drawn live. Blender makes what has a body: the car, the light channel, the studio the glass mirrors. R8's two studies (`car_study.py`, `dial_study.py` in `D:\FH6\dashes\carplay_island\boards\R8\src\`) are in the recipe since `994db548` as Rust string constants, `car.rs` and `dial.rs`, because the repo takes no Python. Recipe: `tools/asset-forge/src/recipes/carplay_island.rs` on the branch (LiquidGlass's studio script with one long key strip and a horizon ring, and a ComfyUI cabin plate, seed 18203, very soft on the cyclorama). The rows run from the back to the front.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Housing | black glass, off where unlit | only when `housing::shown` says so | none | not designed; RESEARCH.md has no "Housing in the wheel delete" | no grey round the dash |
| Dial track | dark ring from 129 to 212 px, luminance 0.009 | both edges hard; `Shape::ring`, live | none | R8: 129 to 207 px | black between track and rim |
| Light in the ring | white light with a trace of the palette's blue, in a clear channel | even ramp from the scale's end, through the foot, to the head, held at 0.75; live `Gradient::conic`, 8 stops, two at the head for the cut | the channel lit evenly all round, foot included (pass `light` of `dial_study.py`), laid over the live ramp with `BlendMode::Multiply`. Bake no ramp in: a round bevel moves light only along the radius, so one picture is right at every reading, in the rim too | R8.1: `ring2.py`, from the first Blender passes; the light fades out just below the zero mark, in `light.rs` over 38 degrees | the head is the brightest spot of the dial; the foot glows (0.06 at 6 o'clock on the photo's tach) |
| Ticks, comb, numerals | flat ink, black on lit; white on dark, at a constant 0.45 or more | `TickRing` (speed 111 ticks, major every 5; radius 205, long 13 px, short 6 px) and `TextStyle::paint`, all with the conic hard stop: both take the paint per pixel | none | R8 swaps the ink, with speed ticks every 5 mph; `geom.rs` has the fine ones too, 110 over 220 mph | the numeral at the head has two inks |
| Accent ring | thin ring of the palette's blue, 116 to 120 px: the only full colour in the dial | ends at the same angle as the band | none | on R8 | a second, colour reading of the value |
| Rim ring and foot gauges | the lowest 82 degrees of the ring at the rim: fuel on the speed dial; R8 drops the tyre-heat dot, the four tyre figures carry it | a lit part on a dark track, its value in the foot | none | code: 6 px outside the lens, no figure; R8: inside, with its value | reads as part of the dial |
| Two dial lenses | clear sapphire, n 1.768, no tint | `Piece::circle(c, 223.0).section(16.0, 40.0, 30.0)` as a start (r3 has 8, 10, 6): the band's light runs into the rim | none | built as hairlines; R7's Blender preview has the same thin section, so it is not a target for depth | beside the lit scale the rim is bright, beside the dark scale it is dark; content moves outwards, never inwards |
| Lens seat | satin aluminium ring, polished inner lip (`Part::lathe`, `spun` 0.24, lip `polished` 0.15) | bright towards the key, dark opposite | grain 0.8 | 15 px wide, approved on R8 (Lead · Design, 2026-12-22); study in `dial_study.py` | four tones from lip to wall at 3x |
| Card | the same glass, squircle corners | rim light along the top edge and one lower corner; `Painter::shadow` under it | none | code: a flat outline; R8: 430 x 396 px with a cut bevel of 15 px | stands in front of the dials |
| Car from above | silver paint, black windows, no maker's shape, no badge; 121 x 298 px, as 0.27 by 0.67 dial diameters on reference 04 | one soft box over bonnet and roof, flanks falling to black; contact shadow on the card; highlights to 0.35, p95 0.20 (the photo's p95 is 0.92) | none | flat polygon in code; R8's study (`car_study.py`, a sculpted height field 4.62 m long) already reads as a car. Finish that one: `assets/adas/ego_coupe.glb` has 2,148 triangles and serves for proportions only | reads as a car at 1:1; wheels sit beside the four figures |
| Island | the same glass, liquid when it moves | the long key strip runs as one line along the top rim at every width | none | built, the rim line is right; R8 rests at 184 px, so that its edge cuts no seat | one unbroken line at rest and at 800 px |
| Island light | one bar of light under the glass, as long as the pill | r3 cut a fall-off of 32 px with a pill 26 px high, where it still had 91% of its alpha: that was the hexagon. Let the fall-off reach zero before the glass ends | none | R8.1; the code has ten lamps with the cut | round ends at 3x, and all light inside the glass |
| Studio map | black, softbox strip, horizon ring, faint cabin | ends of the strip soft | ComfyUI cabin plate, blurred, 12% colour | built and passed (`studio_env.png`) | no cabin line in a lens rim at 2x |

## Motion plan

Values are those in `mod.rs` on the branch unless marked "R8". One value per dial and frame drives the light, the ink and the accent ring.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev light's head | rpm with its rate | R8: token `ribbon` (0.070 s, damping 0.9) through `Spring::update_tracking`, never past the data. Within 200 rpm of the limiter it rests on the peak: a smaller drop is held for 0.1 s, then sinks at 400 rpm/s (`instrument-motion` section 3) | conic hard stop | written in `motion.rs`, the rest on the peak too |
| Speed light's head | speed | R8: the raw value. `Signals` has no speed rate, and at 1 g the edge moves 1.6 px a packet, so there is nothing to smooth | conic hard stop | `motion.rs` has the `ribbon` spring without feed-forward: compare it with the raw value |
| Ramp behind the head | the same value | stops set again every frame: the shorter the reading, the steeper the ramp, as on the photo's two dials | `Gradient::conic` | R8 |
| Accent ring | the same value; the shift point | closes round the gear in violet on the frame of the shift | ring | R8 |
| Island width | the lit stage, led by the rpm rate | critical spring, 14 rad/s, keeps its speed on a new target, clamped to 200 to 800 px (R8: 184 to 800) | glass capsule | built |
| Island light | the edge of the glass | fills the pill from the centre, full at the shift; the shift switches on the exact frame and goes out 120 rpm below | one bar under the glass | R8.1; the code has ten lamps in four steps |
| Neck to the card | `on_limiter` | dropped on R8 | smooth union | take it out |
| Limiter | `on_limiter`; the bar `limiter_held` | the bar drops to about half its shift level and stays steady; the centre piece alone, 36 x 14 px, goes white-hot and strobes at 10 Hz (`Strobe::LIMITER`, `StrobeClock`) | one bar, one piece | R8, approved with that change; R7 is steady |
| Layers | felt lateral G, limit 1.5 g | smoothed over 0.08 s; dials 0, card 2, island 4 px per g; the dials with their numerals hold still | position | built |
| Rim light | lateral G | the token light spring | studio turns | built |
| G dot | felt G | the token G-ball spring, 40 px per g, ring at 92 | dot on the card | built; dropped on R8, the figure stays |
| Light under each tyre | tyre load; its packet field is not named yet | R8: smoothed over 0.08 s like the layers, a cut-off of 2 Hz, so that kerbs do not make it flicker; amber together with its figure | glow inside the card | R8 |
| Gear pulse | `on_limiter` | 2 Hz; open whether it stays beside the strobe (TASK.md) | numeral level | built |
| Tyre figures | tyre temperature | held within 0.6 °C; orange from 100 °C | digits, tint | built, offset unconfirmed |
| Notice | a new top speed: over by 3, above 60 | shown for 2 s, one at a time | text on the card | built; dropped on R8 |
| Top-speed mark | the highest speed of the session | the exact value, upwards only | a light mark on the speed scale | written in `motion.rs` (`Session`) |
| Every mover after a gap | `race_on`, or `dt` of 0.09 s and more | `Spring::reset` to the live value | none | written in `motion.rs` (`resumes`) |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `GBall`, `VirtualLight`, `logo_zone`; `aim_studio` and `studio_glass` from `liquid_glass`.
- The scale's front at 0.75 needs the Face light setting Real, Dim or Dark (shared rules, section 8) as an option of this dash.
- Six cube faces of the studio in `D:\FH6\dashes\carplay_island\masters\` hold more range than the 8-bit map, if the rims need it.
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
- The car and the dial's body are in the recipe (`car.rs`, `dial.rs`), but no plate of them has gone to Asset check.
- Fuel, tyre temperature and cylinder offsets need one run in the real game before their gauges count as proven, and so do R8's new readings, tyre load and trip.
