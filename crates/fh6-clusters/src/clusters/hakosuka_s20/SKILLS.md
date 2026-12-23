# HakosukaS20: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r6 (drawn), the compact one later | `kit-and-prebuild-reuse-gate`, `penpot-uiux-design`, `automotive-hardware-parity` | The measures in [RESEARCH.md](RESEARCH.md) 11.9, the places in r6's `NOTES.md`. `visual-review unwrap` round the pivot gives a photo's radii |
| Parts, one round | `film-grade-hardware`, `blender-hero-assets` | The table below, in one scene. `ref_13`, `ref_21` and the film's stills are the bar |
| Grains | none | Worked out, not painted, since 2026-12-23: `grain.rs` of the recipe makes the vinyl's height map (soft cushions between creases that open and close, 120 to a tile of 384 px, no seam: a test holds it with `tile::vet`). No ComfyUI, no card. The two SDXL grains (seeds 4812, 4803) are not used: `asset-forge tile-vet` refuses both, and the card stock is the wrong material |
| Code | `rust-best-practices`, `instrument-motion` | Scale, needles, drum, counters, zone and jewel each in a file without a `Painter` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter over 21 frames or more; a car with no shift cue; a car that passes 240 km/h |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run with orch-retro |

## Blender plan

Recipe on the branch: Cycles at 128 samples, seed 4801, two light keys (l160, l110), one key light and a studio world at 0.9, highlights rolled off from 0.22 to 0.34. Its own script renders the parts one by one. Four changes before the next render:

1. **One scene.** Move the parts to the hero library's `Scene`, each at its real height: `Part::lathe` with a `Profile` for hood, ring and cone, one material slot per band; `Part::face`, `Part::jewel`, and `Part::mesh` for plates and wells. Alone, a cone has no print to mirror and a face no hood to shade it.
2. **Grain at its real size** (`grain.rs`). On `ref_21` a pebble is about 6 px at our size on the flat panel and about 3 on the lip of a hood; ours is 3.2. Blender's own Voronoi pebble at 5.6 px read as stone (look test 2), because every pebble caught the lamp as one white speck.
3. **Light** (`light()` in `scene.rs`, settled on 2026-12-23). The film's rig at its own exposure leaves a black cabin at a tenth of the film's light, for a matt sheet returns a fiftieth of what falls on it. So: exposure -1.0 instead of -4.5, and the key as a tall window, 20 to 60 degrees up, fainter than the film's and wide enough for one broad gleam on a lip. It stays low, or the hood throws no shadow on its face: a soft sky from 60 degrees, tried first, lifted the shade to two thirds of the lit sheet. Skies at 0.3, the big soft lights at 0.12 on the key's side and 0.02 on the other, studio at half. Worked out by hand and on the sketch: the lit sheet at 0.02, a quarter of it in the hood's shade, the lip's brightest 10 degrees 6 to 11 times its darkest, the ring's 8 to 10 times.
4. **The zone's light.** `Passes { emission: true, .. }` with the zone as the only emitter gives the colour it throws on cone and wall.

| Part, from the back | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Counter wheels: trip 3 + 1 in a well of 95 x 32, odometer 5 in 98 x 36; in the compact layout also the speed | `mat::matte` black, figures in `mat::ink`, white, and yellow for the tenths; grey plates 0.6 of a wheel wide between the trip wheels, a thin white line between the odometer's | fade to black at the top and bottom of the well | none | not started | gaps, plates and lines as on `ref_13` at 3x |
| Gear drum, 12 faces, figures 134 px high | the same; radius 338 px for r5's step of 177 px | tilts only 18 degrees at the window's edge, so shading must show the curve | none | not started | the numeral darkens at top and bottom |
| Gear slot, 98 x 218 | the hood's vinyl rolled round the edge, black sloped throat | two amber lamps behind its ends (shift), a line of light round the drum (limiter), each an emission pass of its own | PVC grain | the 112 x 224 one is rendered; r6 replaces it | the drum sits behind it, not in it; light reads as light through glass, not as a drawn frame |
| Dial faces (344, 110) | matt black plastic sheet, `mat::matte`; print in `mat::ink`, a little glossier | wells roll over about 4 px into black, no frame; hood shadow on the top (on `ref_13` 120 to 160 keep a twentieth of the light on 40; ours stays r5's narrow lip shadow, which Lead · Design accepted because the top numerals keep 2.5:1) | a fine even matt grain, no fibres | 0.024 at roughness 0.75 for look test 3 (0.042 at 0.52 came out as an even mid grey) | sheet and print told apart by their sheen, top darker than bottom |
| Face screws, two on each large dial | black cross-head, 13 px, 56 px left and right of the pivot and 7 above it | one glint in the cross | none | missing; r5 has grey dots at 88 px | a screw, not a dot |
| Limiter jewel, lens 28 px in a collar of 35, no label | a clear stone, dark when off and white when lit, `Part::jewel` | panes of light in the stone; colour on the collar | none | off and on rendered | a stone, not a dot |
| Label plates of the small gauges | the face's black, raised | a curved edge that throws a line of shadow on the scale | none | missing | the pointer goes under it |
| Pointers: two of 129 x 8, four small, 5.6 wide | orange `mat::enamel`, a slight ridge, blunt tip | live shadow on the face; 8 light renders | none | in the scene as `HandSpec` with a ridge of 0.30 of the width; look test 2 | a painted hand with thickness, its tail behind the hub |
| Hub, 35 px | `mat::polished` collar 3 px wide on a black skirt, round a flat matt cap | a glint on the collar, the skirt dark | none | in the scene, a low satin dome in a rolled collar; look test 2 | collar, skirt and cap told apart |
| Cone round the face, r 172 to 206 | gloss black, `mat::matte` with `.rough(0.12)` to start | mirrors print and zone | none | missing | numerals upside down in it, faint |
| Ring, at the cone's outer edge, r 206 to 209 | polished, .70, roughness .16 | broken where the hood shades it | none | in the scene, half round, roughness .18; look test 2 | brightest 10 degrees at least 7 times the darkest |
| Large hoods (496 round 344) | black padded PVC, .012; throat glossier, roughness .30 | rolled mouth lit on one side; a long reflection that ends before the cone | PVC grain | in the scene since 2026-12-22: steep dark throat, lip as one padded roll 23 px wide; grain of its own for look test 3. Before: curved throat rendered 2026-12-16 (`a4023cc9`): a wide soft grey ring, no grain; the reflection at the top leans green (OKLCH hue 173, chroma 0.008), and on `ref_13` none does (hues 82, 271 and 301, chroma 0 to 0.009) | beside `ref_13`: near-black wall, one crisp window reflection, pebbles on the roll |
| Small hoods (160 round 110) | the same | the same | PVC grain | as above | reads as a tube at its real size |

Glass only as a weak layer of light of its own, on cone and rim: no reflection falls on live data (shared rules). The glasses are flat in the middle and rolled down 13.4 degrees at the rim, so the one window in front of them stands as a crescent over the upper left of the cone, outside every sheet (`glass()` in `scene.rs`; a test holds it). The window is brightest right of its middle and nearly gone at its lower end: as one even light (look test 2) the crescent was a grey sticker with a hard end.

## Motion plan

"Code, tested" means the model and its tests are in this folder. `print.rs` (ticks, bands, figures, words), `wheels.rs` (gear drum, counters) and `lights.rs` (jewel, BRAKE, slot ends, line round the gear) draw it with the kit, at board r6's sizes and levels; no `Cluster` calls them yet. `drawn.rs` checks the place of all of it without the card. The other rows are proposals from `instrument-motion`, the design tokens or RESEARCH.md.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Tach needle | `rpm` with `rpm_rate` | token `needle`, 0.070 s, damping 0.75, feed-forward; no lead for 0.15 s after a gear change; rests on the peak at the limiter; never past the data | sprite in 8 light renders, live shadow | `needles.rs`: code, tested |
| Speed needle | `speed` | the same spring without feed-forward: `Signals` has no speed rate. Lag 16.7 ms (`instrument-motion`, section 3). Past the end of the scale it rests on the last mark | the same | `needles.rs`, `scale.rs`: code, tested |
| Figures of both faces, single, doubled or (revs) tripled | the limiter; the fastest speed this car has shown, until its top speed is stored | change only at a standstill or with the next car; another unit shows at once, with the same doubling | the printed face, `print.rs` | `scale.rs`: code, tested |
| AMP and OIL pointers | `g_long`; torque | AMP: 0.10 s, damping 0.75, the quick one of the four (the modern plan, 2026-12-23). OIL: token `default`, 0.237 s, on torque smoothed over 0.10 s and worked out from power, because the packet value is not verified | sprite | `needles.rs`: code, tested |
| TEMP and FUEL pointers | tyre temperature; fuel | critically damped, 0.6 s (a guess, no source): a heated strip creeps and does not overshoot | sprite | `needles.rs`: code, tested |
| Gear drum, 12 faces (R, N, 1 to 10) | gear | critically damped, 0.080 s; the new gear starts 0.35 of a face (62 px) out, so it reads on its first frame; a skip rolls one face. RESEARCH.md section 4 has the older 0.102 s | live figure, bent over the drum and cut at the slot, `wheels.rs`; the drum is in the plate | `drum.rs`: code, tested |
| Trip's yellow wheel | the shared trip counter, `Signals::trip` | turns smoothly, 3.6 s a figure at 100 km/h | live figures, bent over the wheel, `wheels.rs` | `counter.rs`: code, tested |
| Every other counter wheel | the wheel on its right; the odometer's last one a hidden wheel of tenths, from `distance_traveled` or, where that is smaller, the trip | one figure, only while that wheel passes 9 to 0 | the same | `counter.rs`: code, tested |
| Zone heat | rpm against the live shift point | rises with rpm, no spring; about 40 ms lamp decay (Our reading), ended on 0 below 1e-4 | kit light under the print | `lamps.rs`: code, tested |
| Colour on cone and wall | the zone's heat | the same value on the same frame, at most a tenth of the zone's level | emission pass, `BlendMode::Add` | new with r6 |
| BRAKE lens | the handbrake | on the exact frame; BEAM and CHG stay dark | kit light on the lens, `lights.rs` | `lamps.rs`: code, tested |
| Lamps at the ends of the gear slot | rpm past the live shift point, dark on the limiter | on the exact frame, no spring; steady | kit light in the slot, `lights.rs`; on the metal round it the emission pass, `BlendMode::Add` | `lamps.rs`: code, tested |
| Line round the gear, and the zone's step to 55 % | `limiter_held` | on the exact frame; ends with the hold of 0.5 s, on an upshift at once | the same | `lamps.rs`: code, tested |
| Jewel | `on_limiter` only | 10 Hz, half on, lit on its first frame; the driver's limiter style decides (breath, steady) | kit light in the lens, `lights.rs`; the dark lens is in the plate | `lamps.rs`: code, tested |
| Reflection in the throat | lateral G | the two keys cross-faded; board: 28 degrees for each g from -40 | sprites | sprites exist |

Left out on purpose: a start-up sweep, because the pointers of 1971 had no motor; the idle tremble and the cable flutter of RESEARCH.md section 3. The last two would show values the car never had.

## Reuse

- `common::VirtualLight`, `common::label` for the logo zone, `common::shift::LimiterCue` for the zone's heat.
- `porsche_analog/readout.rs` for the held needle and `porsche_analog/hardware.rs` for the 8 light renders of a hand: the code, not the look.
- PaganiHorologerie's gear drum has the 12 faces, both constants and the tests: `git show 241bf232:crates/fh6-clusters/src/clusters/pagani_horologerie/drum.rs`.
- r6's board generator is `boards\r6\src\` in the dash's folder: `digits.json` and `print.js` hold the car's own ten figures as outlines, ready for the face's print. r5's is `gen_r5.js.txt` in the r5 folder; r4's is `D:\FH6\orchestrators\orch-retro\board-generators\hako_board_r4.mjs`.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters hakosuka_s20
HAKOSUKA_LOOK=<folder> cargo test -p fh6-clusters --lib the_live_parts_on_black -- --ignored   # the live parts alone, five states at 4K; gpu-lock on --lane light
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters hakosuka_s20 build --set hakosuka_s20 --only plate   # one layer for each turn on the card
cargo run --release -p asset-forge -- --masters hakosuka_s20 build --set hakosuka_s20                # last: draws what is missing, writes ASSETS.md
cargo run --release -p preview-export -- --cluster HakosukaS20 --out D:\FH6\dashes\hakosuka_s20\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\HakosukaS20\held_sequence --frames 45-71
```

## Gaps

- The kit has no drum type and no counter with a carry. The hero library has no recessed instrument (hood, ring, cone, face with wells) and no preset for a bright surround.
- No OFL face with the car's print has been found: digits 0.43 as wide as high, stems 0.09 of the height, a 7 with a curved stem. Barlow Condensed 400 is the closest so far. r6 traced the ten digits off `ref_20` instead (at most 0.5 % of their height off the photo); R, P, M, H, N and X are drawn by hand to match, the other letters are Barlow. These 16 are now a font of the dash's own, `figures.ttf`: `recipes/hakosuka_s20/font.rs` writes it, `--only figures` alone and without the card. In the kit a stroke grows by e px with `weight` 11.2 e / cap (`print.rs`, `stroke`).
