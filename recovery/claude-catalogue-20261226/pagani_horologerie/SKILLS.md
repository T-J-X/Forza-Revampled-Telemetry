# PaganiHorologerie: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). Sizes are px on our board, hub radius 29. A1 to F1 are the photos in `references\views_2026-12-22\`, E1 is reference 01.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Needle, porthole, compact board | `penpot` MCP on one writer, `automotive-hardware-parity`, `driver-glance-and-motion-audit` | Beside A2, C2 and E1 at one size, in mph. `visual-review glance` on the needles and the screen figures, over the light silver |
| Milling texture | `comfyui-hero-textures` | One macro for the crescent, 4096 px, seamless: `MILLING` in the recipe, seed 34216. Its prompt asks for no grooves, so it serves the upright lines as it stands; it varies their depth by 20% at most. The lines stay procedural, because SDXL cannot hold an exact pitch |
| Plate v7 and its sprites | `film-grade-hardware`, `blender-hero-assets` | One job in the light finish of R0, built from the numbers in the board's `hw50.mjs` |
| Code | `rust-best-practices`, `instrument-motion` | The needle in two parts and its hold on the limiter, `no_shift_cue`, the live speed figure, the lamps |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Squint measure of the needles, `held_sequence` for the flash audit |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar after the hardware gate |

## Blender plan

Plate v7 follows board v4.0, which passed R0 on 2026-12-22, and replaces v6.2, which was coded and never rendered. The parts stand from the back to the front; the status column is about v6.1. Put every still part in one `Scene` at its true height, with `Rig::hero` and four `Light::soft` at 30 degrees round it. Three light keys are blended by lateral G. R0 sets the levels: body 0.22 to 0.30, silver centres a step above it, lips, bevels and crossbar up to 0.75 through a knee (`img::cap_highlights`). The recipe's knees, 0.10 to 0.195 and for the silver 0.20 to 0.35, were made for the dark plate: change both. v6.1 used a steel of about 0.09 reflectance, so its glints were dark too: give each part the colour of its real metal and set the level with `sc.rig.exposure` (FG2).

| Part | Material and finish | Light and edge | Status | Check at 1:1 |
|---|---|---|---|---|
| Crescent: side wall and face | `Part::extrude` in the colour of real aluminium; upright machined lines 8 px apart, varied by the macro. The recipe still has `mat::guilloche` with the pattern `flute`: diagonal, 3.54 px apart, reflectance 0.03 | edge rolled over 6 px, a visible side wall; the light runs across the lines and moves with the key | diagonal flutes passed; edge and wall flat | median 0.22 to 0.30; a thick plate, not a ribbed sheet |
| Carbon brow, two screws | `mat::carbon` under a clear coat; both ends round over and drop down beside the screw (A1, A4) | one strip of light that fades before the ends | new; board v4.0 cuts the ends off square | the weave reads, darker than the face; no square end |
| Screen and window openings, crossbar | the recipe's `bored`: rolled lip, dark ledge, bright land, black wall; bar `mat::polished` | dark on the light's side, lit on the other | reads as a plain rectangle | four tones from lip to wall at 3x |
| Button lobes, LIFTER and SOFT | turned caps, `mat::spun`; letters cut into the face on the collar's curve | light in the cut's far wall | letters nearly invisible, lobe corner has straight steps | letters read, lobe round at 3x |
| Dial collar and lip | `Part::bezel` with `BezelSpec::ring`: light satin aluminium that falls away to the face, thin polished lip, dark only on the inner bevel down to the ring (A2, A3, B1) | lip, ledge and wall, bright toward the light | ribbed, reads as black plastic | the lip's brightest 10 degrees 7 times its darkest (FG7) |
| Chapter ring | `Part::lathe`, black `mat::spun` of roughness 0.42, in two bands: ticks outside, numerals inside, a fine step between them, just inside the ticks' r 142 (C2, E1) | fine even rings | passed, as one band | both bands seen, no moiré |
| Silver centre | `Part::lathe`: a flat raised disc of `mat::spun` in the colour of silver, polished bevel, a step at r 82, slotted screws at 3 and 9 o'clock. It is turned, not a mirror: on A8 the angle alone explains 85% of the light in its lower part. So the polished dome of v6.2, roughness 0.04, goes | a fan of light that turns with the key; out of the two sky lights | BACK: an even grey disc | its median a step above the crescent's, a fan that moves with the key, no wedge at the porthole |
| Almond plate, if Lead · Design takes it blank | `Part::extrude`, 1 px proud, pointed ends, 93 x 17 px, 45 px over the centre | its rim catches the key | an oval that carries the unit; left out on board v4.0 | seen on both dials, no name on it |
| Porthole wheel | the recipe's `toothed_rim`: 30 square-cut teeth, radius 32, with four spokes, spun steel over a `mat::matte` floor | `ring_rig`, even from all round, so the light stays still as it turns | five spokes, radius 44 | count 30 teeth and 4 spokes; depth beside `07-gear-train-wheels.png` |
| Cap on the wheel's axis | `Part::dome`, `mat::polished`, radius 9; its own sprite, never turned. It stands about one wheel radius over the wheel (our reading of C2) | panes of light in the ball, its shadow on the wheel | new; takes the place of the bar, the gold seat and the blue stone | a polished ball with a light you can name (FG9) |
| Porthole cover | `Part::extrude`, dark satin: outer radius 52, hole 37, its sides run down to two slotted screws (C2, D2) | chamfer, ledge and wall at the hole | new | a band 15 px wide, both screws seen |
| Needle fork and counterweight | two polished steel rails, 8 to 12 px apart at the hub, that close to the blade's width at r 110; behind the hub an open loop 25 px across and 29 px long (A8, C2, C3) | eight light renders, one every 45 degrees, so that the glint stays on the light's side | one lit spike, three keys | the silver shows between the rails |
| Hub | `Part::lathe`, `mat::spun` with a polished bevel, in place of polished gunmetal; its own sprite, never turned | a fan toward the key | passed on the sprite; reads as a dark ball in the render | turned metal, no plastic |

The blade of the needle is a lamp, so the kit draws it, with `Painter::glow` round it: from r 110, 8.5 px wide, to the outer end of the ticks, about 5 px. The code has one `Shape::needle` from the centre, 7.2 px at its root and 3.2 at its tip: it goes.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev and speed needles | rpm with its rate; speed | token `needle`, 0.070 s, but critically damped: its 0.75, which the R0 request names, rang 10 and 15 degrees past the data (`needles.rs`, DGM4). Feed-forward for rpm only, and none for 0.15 s after a gear change | fork sprite, live blade and live shadow on one angle | built as one spike; its shadow (sigma 4, 3 px wider than the lume, black 0.8) is coded, never compiled |
| Rev needle on the limiter | the bouncing rpm | today it jumps with every bounce; rest on the peak: hold a drop under 200 rpm for 0.1 s, then sink at 400 rpm/s, as `porsche_analog/readout.rs` does | as above | to build |
| Porthole wheels | the needle's angle x 28/30 (revs) and x 48/30 (speed); no source says what turns the real one | 30 teeth; teeth fade from 3 to 6 degrees a frame into a soft toothed ring, never a flat disc. The cap and the cover stand still | sprite, 6 copies over 2 pitches | built |
| Gear drum | gear | 0.080 s, critically damped, starts 0.35 of a place out; readable on its first frame | kit | built |
| Speed figure over the crossbar | speed | `Hysteresis` 0.6 on the raw value; the new digit whole on its frame. The 0.25 s refresh would make it late. Right-aligned 16 px before its unit, 0.38 of its height as on D2, so that the gap holds with three digits | `common::speed::TabularSpeed` or kit text | to build; the gap is 8 px at 187 mph on board v4.0 |
| Other screen figures | packet values | refresh every 0.25 s, whole digits; the R0 request plans a hysteresis of 1% for torque and power | kit | built with the refresh |
| Boost and fuel bars | boost, fuel | `Smoothed` 0.10 s for boost; fuel raw, hidden at 0 and from 0.995 | kit | to build, new on board v4.0 |
| Face light: Real, Dim, Dark | the driver's setting | `common::face_light` on `claude/face-light`, not yet on `main` at 07:36 UTC on 2026-12-22: put this dash on its `supported` list. Real is the level of R0, Dark 0.195 or less with the print still on, Dim the square root of Real x Dark (`D:\FH6\orchestrators\mail\coordinator.md`, 07:16) | plate and print together | to build |
| Light on the metal | lateral G | keys at -135, -160 and -110 degrees | three plates blended | built |
| Start-up | the first race start the dash has seen | 600 degrees a second, the top speed of an X27 gauge motor (link in [AGENTS.md](AGENTS.md)): 0.47 s up and 0.47 s back over 280 degrees, 0.94 s in all. No source shows that the Utopia sweeps | sprite | built at 0.35 s and 0.30 s, which is faster than the motor |
| Chapter ring, lines round the gear, hub lamp | the four rev stages | steady; tip at 10 Hz | kit | built with the drum's lip in place of the lines |

## Reuse

- `common::HeroGear` and `TabularSpeed` were left out on purpose while the dash had a drum and no speed figure; the reasons are in [RESEARCH.md](RESEARCH.md). Board v4.0 has a speed figure again.
- `porsche_analog/readout.rs` for the needle hold and its two tests; `porsche_analog/hardware.rs` for the two nearest of eight light renders.
- `assets/clusters/pagani_horologerie/prebuild/`: black anodised aluminium and the polished-steel matcap. The two guilloché maps stay unused.
- BugattiTourbillon is to take this dash's even wheel light (`ring_rig`) and tooth blur (`porthole.rs`): change them with that in mind.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters pagani_horologerie
cargo test -p asset-forge pagani_horologerie
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie
cargo run --release -p preview-export -- --cluster PaganiHorologerie --out D:\FH6\dashes\pagani_horologerie\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\PaganiHorologerie\held_sequence --frames 45-71
```

## Gaps

- No tool times a dimmed frame, so the dimmed GPU cost stays NOT ASSESSED (gate round 2, item 7).
- Not in the golden packets: fuel, tyre temperature, trip distance and the handbrake. They need a check in the real game. After it the two dark windows could carry a handbrake and a low-fuel lamp, as on C4.
- No source for what turns in the real porthole, for a start-up sweep, or for the typeface.
- `visual-review unwrap` takes a true circle only. A photo taken from the side has to be rectified first, by hand.
