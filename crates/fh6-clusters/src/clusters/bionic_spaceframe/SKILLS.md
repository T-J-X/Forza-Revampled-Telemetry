# BionicSpaceframe: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Skin texture | `comfyui-hero-textures` | Bead-blasted, laser-sintered aluminium, seamless 4096 px, seed 68021: `texture::make_texture`, evened out with `img::neutral_luma`, pressed into the casting by `RELIEF`: 0.02 px in the recipe since 2026-12-22, 0.10 before. By a simple model 0.04 gives the car's 2 % of grain: measure the look test, then choose |
| Plate v3 | `film-grade-hardware`, `blender-hero-assets` | The table below, and FG1 to FG12 answered on it. FG7 asks for a ledge or land in every opening; the printed ones have none on the car (photo 05), so show the photo with that answer. Photo 25 is the master for skin and bolts, 05 for windows and bond line. Measure with `D:\FH6\dashes\bionic_spaceframe\masters\measure_plate.mjs` |
| Compact layout | `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate` | Another frame of fewer, thicker struts, drawn over the GT-R at 1:1 and the Subaru |
| Code | `rust-best-practices`, `instrument-motion` | Five files on the branch, not compiled yet |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter over 21 frames or more, the glint, the light half-way between two keys (0.75 g), the logo at 1:1 |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/bionic_spaceframe.rs` on the branch: one lit assembly (`Scene`), Cycles at 256 samples, masters at 2x and `img::box_down`, three keys by `Scene::swing`, exposure 3 stops down (`sc.rig.exposure`), two broad soft lights 30 degrees up (`Light::soft`), above at 0.45 and left at 0.20: lit evenly from all round, a satin casting shows no light side and no dark side; highlights through `img::cap_highlights` from 0.12 to 0.30. That cap runs on the master after Cycles, so another cap costs no render. The runtime files on the branch are still plate v2. Plate v3 is written; its finish and light were chosen in a preview on the CPU, and Blender has never rendered it. From the lowest part to the highest (z in px):

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Walls and gaps, down to z -10 | `mat::matte` [.012, .012, .014] | near black, so an opening has depth | none | v3 | no grey floor in an opening |
| Ten window lenses at z 25, four lamp lenses at 16 | smoked glass, `mat::piano_black` at .10, a 2.4 px pillow (`Part::mesh`) | one soft reflection; the lip's shadow on its upper left | none | v3; in v2 a flat dark fill | reads as glass when unlit |
| Two pad plates at z 19 | black anodised, `mat::brushed` [.075, .076, .082] at .38 | the milled edge round it is the bright line | fine straight brushing | v3; not in v2 | logo and text on one even face |
| Four tyre sockets, floor 8 px under a rim at 27 | `Part::lathe`: rim `mat::polished` at .15, floor `mat::spun` [.085, .086, .092] at .42 | lip, ledge, land, wall | turning rings | v3; in v2 the code covered the face with black | the rim is a real edge round the number |
| Struts, axis at z 10 to 14 | printed aluminium, `mat::machined_alu` [.84, .88, .95] at .58; round, waisted, 1.45 times as thick at the ends; widths in [TASK.md](TASK.md), item 1 | each turns from a lit crest to near black at its side | the ComfyUI skin through `RELIEF` | v3, still 18, 16 and 14 px wide: change; v2 is one mid-grey | 8 to 1 from crest to underside, as on photo 25's strut; grain 2 to 3 % on a flat face |
| Webs in the crotches | the same print, bridges 8 px wide at the middle that grow into the struts (`WEB_R`), fillets of up to 16 px that begin without a crease (`fillet`); their ends thin away inside the struts (`WEB_TIP`) | soft rolled lip, own wall in view, no cut edge | the same | v3 | the opening behind is a rounded triangle, never a jagged slit |
| Fourteen bond joints (`JOINTS`) | collar cut to size, `mat::machined_alu` at .26; seal `mat::matte` [.24, .036, .014] | a dark gap with one lit side | none | v3; in v2 a jagged groove | 1 px of brick, at most 0.05 luminance, no pixel with R over 150 and over 1.8 times G. The car's seal is .30, .08 and .08 of the skin beside it in R, G and B: the recipe's is more orange |
| Hub ring, z 2 to 24 | the casting outside, bore turned: `mat::spun` [.72, .74, .78] at .24 | a bright land at z 15, a polished inner lip | fine turning lines | v3 | the light moves along the ring between keys |
| Hexagon frames at z 22, lamp bars 20, pads 23 | the casting, corner bosses and lugs 26 to 27 | soft shoulder, no fold line | the skin | v3; v2's pad had a hard fold | the pad is one swelling face |
| Beam, z 5 to 30 | the casting, lower chords bowed 14 px (photo 02), ends rounded like lugs | the lips catch the light, not the whole beam | the skin | v3; v2 was a square bar | Warren webs of one width between the windows |
| Milled edges, 3 to 5 px wide | `rim` swept round each lens, lamp, plate and hexagon: polished lip, dark ledge, bright land, black wall | bright on the lit side, dark on the other | none | v3 | four tones at 3x |
| Thirty-one bolts, on bosses at z 26 to 35 | a turned spot face .9 px proud, a steel washer, a zinc flange and hex head, `mat::polished` [.80, .76, .68] at .20, no two clocked alike | a dark ring on the seat, two or three glints | none | v3; v2's looked sunk | median a third of the skin's, glints above it |
| Strobe lens in the hub's top boss, z 28 | `Part::dome` in smoked glass, a turned bezel 34 px across | dark at rest | none | v3 | nothing else on the frame looks like it |

A part h px above a surface throws its shadow about 1.28 h px away from the key light. The frame's own shadow never falls on a reading.

## Motion plan

A printed frame has no moving part: what moves is the light on it, and the frame as one stiff piece. `motion.rs` on the branch holds the movers, with tests at 60, 120 and 144 Hz. GitHub ran them green at `f883c5c0` (2026-12-22); no frame of the dash has been rendered yet.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Light over the casting | lateral G | up to 25 degrees at 1.5 g, 0.150 s, no overshoot (token `light`) | `common::VirtualLight`; `hardware::Casting` cross-fades the keys at -135, -160 and -110 | written. The satin crest is about 85 degrees wide (plate v2's hub ring), so it slides; a polished lip is narrow: at 0.75 g look for two glints side by side |
| Casting shift | lateral G | 4 px per g, 4 px at most, critically damped at 12 rad/s (token `parallax`), not rounded | `Painter::translate` round the plate, lenses, lamps, rings and pad text | written; the tyre numbers still stand while their sockets move: take them along (IM2) |
| Beam windows | raw revs against the shift point | outside-in, lit at once, 120 rpm hysteresis (token `revStages.hysteresisRpm`), out in 25 ms (the tokens allow 50); they hold through a bounce off the limiter (`Signals::limiter_held`), and so do the hexagon, the hub ring and LIM | `ShiftLights::update_split` with ten steps, in `motion::Rev` | written |
| Strobe lens | the limiter, in the driver's style (`LimiterStyle`) | 10 Hz, lit on its first frame; a 2 Hz breath that never falls under 0.6 (token `limiterStrobe`); or steady | two circles, 32 px across | written |
| Load-path glint | a change between two forward gears | 4,000 px a second (token `upshiftGlow`): 290.8 px in 73 ms, both sides at once, front 16 px, tail 120 px; hub to pads up, back down; it waits up to 0.25 s for the strobe to end | two `Shape::Polyline` (14 and 5 px) under one `Gradient::radial` round the hub | written; it paints over the metal. Proposal: `BlendMode::Add`, and the 5 px line 3 px towards the key, where the strut's own crest lies (measured on plate v2) |
| Gear, speed | gear, speed | `HeroGear`, `TabularSpeed` | kit | written |
| Tyre numbers | tyre temperature | 0.6 degree hysteresis; hot at 100 °C, 1.5 either side | kit | written; the packet's unit is not confirmed |
| Tyre light | combined slip, temperature | two brackets when hot or from 0.8 of the grip limit, a closed red ring past 1.0, a worse one held 0.35 s so that chatter cannot flash three times a second (WCAG 2.3.1) | `Painter::stroke` | written |
| Lamps | their condition | on at once, held 0.35 s after the cause, out in 25 ms, ends on 0; LIM goes out with the rev display | `motion::Lamp` | written |
| Start-up | the first race start the dash waited for | the light comes in from 25 degrees off in 0.6 s, slowing; a glint from the pads to the hub; the readings live from the first frame; none with reduced flash (`RESEARCH.md` 3, our own design; Lead · Design's third term) | `motion::Boot` | written |
| Return after a pause | a gap of 0.09 s or more | everything jumps to the live value | `snap` | written |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `ShiftLights` (ten steps), `VirtualLight`, `label::logo_zone`, `lap::RaceFields`, `face_light` for metal and print ([TASK.md](TASK.md), item 2), and `race::tc_condition` and `abs_condition` for SPIN and LOCK.
- `BoschDdu`'s race module is the pattern for tyre units and lap fields.
- The pre-build swatch `brushed_titanium_strut` is for brushed struts; this casting is blasted, so it is not used.

## Commands

Run each through its lane (shared rules).

```
cargo test -p asset-forge bionic
cargo test -p fh6-clusters --lib bionic
cargo clippy -p fh6-clusters --all-targets -- -D warnings
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters bionic_spaceframe build --set bionic_spaceframe
node D:\FH6\dashes\bionic_spaceframe\masters\measure_plate.mjs <plate.png>
cargo run --release -p preview-export -- --cluster BionicSpaceframe --out D:\FH6\dashes\bionic_spaceframe\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\BionicSpaceframe\held_sequence --frames 45-71
```

## Gaps

- The library has no smooth-union casting in three dimensions, no as-printed skin, no hex flange bolt and no milled opening. This recipe has all four (`Casting`, `PRINTED_SKIN`, `Bolt`, `rim` with `sweep`): ask Tools · Blender to take them in once plate v3 has passed.
