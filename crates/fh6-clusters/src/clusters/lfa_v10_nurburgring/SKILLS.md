# LfaV10Nurburgring: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). Sizes are px on board v4, whose ring is 540 across. `ref_01` to `ref_20` are the photos that AGENTS.md points to; sections 11 and 12 of RESEARCH.md are on the branch.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v4 | `automotive-hardware-parity`, `kit-and-prebuild-reuse-gate`, `fh6-visual-review` | `gen_v4.mjs` writes one SVG for each state and `compose_v4.py` lays the ring over it: no lane. The `penpot` MCP and a seat only to put the finished board on the page |
| ComfyUI plate | `comfyui-hero-textures` | The cabin that the ring mirrors in `ref_15` ([TASK.md](TASK.md), item 2). Not a paper grain, and no more grain seeds: the real face is a lit screen |
| Ring | `film-grade-hardware`, `blender-hero-assets` | The table below; answer FG1, FG4, FG6 and FG7 before Asset check |
| Code | `rust-best-practices`, `instrument-motion` | Replace the scaffold in [mod.rs](mod.rs). `scale.rs`, `revs.rs`, `motion.rs` and `readouts.rs` hold no `Painter`; keep it so |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | A flash audit of 21 frames or more on a held limiter; the three Face light levels; a 4,500 rpm diesel, a 12,000 rpm car, an EV |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

The pattern is board v4's look-dev script, `ringgen2.py` in `D:\FH6\dashes\lfa_v10_nurburgring\boards\v4\ring\`: the ring as one lathe, the lugs, seams and pipes as meshes. It makes a picture for the board. The plate comes from the recipe `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs` on the branch. Since `60880293` (2026-12-22) it draws the measured ring with the metal and lights of look test 2; the winner of look test 3 replaces those numbers. Keep `MASTER_SCALE` 2.0, 256 samples and the three light keys.

Render three things: the metal in three keys, mirroring the cabin picture of [TASK.md](TASK.md), item 2; the pipes alone as lamps, with their spill on the metal; the ring lit by the screen alone. The code tints the last two with the colours of the frame and adds them to the first. That is what makes marks and mirror live.

The first ring measured p95 0.91 and a maximum of 1.0 in every key. v4 has its yes for a metal base of 0.30 and highlights of 0.75 through a knee, and Lead · Design confirms it with the R0; without that the caps are 0.20 and 0.35. Keep the metal's own colour and lower the exposure. For the low caps `film-grade-hardware` tested two pairs: -4.5 stops with `img::cap_highlights` (commit `2e3b1a14`) from 0.12 to 0.35, and -4 stops from 0.10 to 0.195. The script renders at -3, the film's own. A knee works on linear light, not on encoded values (`055a0c1a`). The plate has to measure what R0 passed on the board.

| Part, from the glass outwards | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Face, to r 227 | drawn by the kit: flat, neutral white | no gloss and no shade at the rim | none | the grain master of 2026-12-16 shows numerals, ticks and a bezel: refused | one even level right up to the lip |
| Lip, r 227 to 229 | `mat::polished(metal::TITANIUM)` at 0.15 | rolled, one thin bright line | none | in the script | the line is whole at 3x |
| Barrel, r 230 to 241 | `mat::spun`, neutral grey | climbs outwards; takes the screen's light | six pale steps in the mesh, 1.9 px apart, luminance 0.10 to 0.17, parted by thin lines at about 0.07 (`ref_13`) | look test 2 draws them too dark | they can be counted, and do not shimmer when the ring slides |
| Inner bevel, r 242 to 250 | smooth satin titanium, no turning lines | faces the display and rises to the crest at r 250, one crisp edge and the highest line of the ring. 0.79 at 125 degrees, 0.17 to 0.58 from 75 to 155, 0.01 to 0.06 elsewhere (`ref_13`) | none | look test 2: the spun grain breaks it into lines | an even slope, brightest across from the window |
| Outer bevel, r 250 to 270 | `mat::machined_alu` (it carries the `bead` finish) in titanium's colour, at 0.19: a fine sandy grain | falls outwards at 34 degrees; 0.58 to 0.99 from 255 to 300 degrees with hard edges, near black elsewhere (`ref_13`) | none | look test 2: too warm; the photo is neutral to cool | you can name the light; two heights are seen without zoom |
| Outer edge, r 270 | `mat::polished` at 0.15 | rolled; the recipe's flat 45 degree chamfer mirrors only the horizon and breaks into white pieces | none | in the script | the line is whole at 3x |
| Twelve lugs, r 249 to 274 | beaded top, polished facets | 4 px past the rim; bright top, dark side | none | 10.8 px wide on `ref_13`; look test 2 gives them a hard black outline that the photo has not | they break the ring's outline, as in `ref_15` |
| Twelve light pipes, r 246 to 264, 4.5 wide, round ends | a milky rod, unlit, with a dark seam round it | a low dome | none | in the script | brown-grey when dark, like the one at 4 o'clock in `ref_01` |
| Lamp plate | the pipes as white emission, nothing else lit | spills on lug and outer bevel | none | scene `ring2_lamps` | the spill fades out, no hard edge |
| Screen-light plate | the face (r 152 to 227) as white emission | the mirror in lip and barrel | none | scene `ring2_screen` | the barrel wakes, the outer bevel stays dark |
| Needle | drawn by the kit: long, tapered, no hub, no outline | widest at the disc's edge, dark blue near the gear | none | to build in code | tip crisp at 3x |

Not modelled: the side gauges (screen graphics), a cover glass (nothing may reflect on live data), a shadow on the face (a lit screen shows none), and the housing, a flat black panel that belongs to Orchestrator · Scrim & dash fit (RESEARCH.md 12).

## Motion plan

Nothing draws yet. `scale.rs`, `revs.rs`, `motion.rs` and `readouts.rs` are on the branch with their tests, not wired in; rows without a file are proposals. The maker's two patents say how the ring moves: [US 7,586,404](https://patents.google.com/patent/US7586404B2/en) (twelve LEDs in the ring; motor, belt, pinion and rack) and [US 7,573,377](https://patents.google.com/patent/US7573377B2/en) (a stepper motor through gears, with the picture in step).

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Needle | rpm with its rate | the token needle spring with feed-forward: 0.07 s, damping 0.75. The car revs from idle to 9,000 in 0.6 s (evo): about 222 rpm or 6.7 degrees a frame, so without feed-forward it trails by 16.7 ms. A drop under 200 rpm is held 0.1 s, then sinks 400 rpm/s; no feed-forward for 0.15 s after a gear change; never past the data | kit polygon, under the digits | `motion.rs` |
| Rev band and pipes | rpm over the shift point | steps at 0.75, 0.85 and 0.93 (board); full on in the first frame, off by a 25 ms decay that ends on zero | kit; twelve pieces of the lamp plate, each with its own level | `revs.rs` |
| Marks at rest | the face and the end of its scale | white, red at the end, dark beyond; they change in the frame in which the face does | the lamp plate | pattern on `ref_01`, `ref_03` |
| Red bath | the shift point | one step in one frame, held until the revs fall clear of it. Only the ground and the mirror change; the print stays | kit | `revs.rs` |
| Mirror in the barrel | the face's colour in this frame | no spring, no fade: white, steel blue or red | the screen-light plate, tinted and added | proposal |
| Keystone | `on_limiter`; what else changes on the limiter reads `sig.limiter_held` (PR 183) | 10 Hz, half on, lit on the first frame; 2 Hz breath with reduced flash; simply lit in the Steady style (PR 177) | kit | `revs.rs` |
| Rev Peak ghost | an upshift, or a fall of over 300 rpm | freeze, 0.5 s, 150 ms fade (board) | kit | `motion.rs` |
| Gear | gear change | the new digit whole on its first frame, settling from 1.12 scale in 0.168 s; steady on the limiter (general rule D) | text | proposal |
| Face, AUTO to SPORT | the setting, or the fall back | a cut: no fade and no turning scale. In the booth video it takes one frame of about 67 ms (RESEARCH.md section 3) | kit | proposal |
| Ring and dial | the OSD opens or closes | the side gauges go out first, then ring and dial travel as one, and the menu comes up when they stand still (both patents). 124 px to the right at one speed, 15% ramps, no overshoot, one value for both. The 0.9 s in the code are chosen, not measured. The ring's edge stops 394 px right of the centre and the right-hand gauge ends at about 381: left lit, it would be run over | ring and dial move, the gauges do not | `motion.rs` |
| Ring over the face | nothing | it does not shift with G: at 4 px per g (token `parallax`) a mark would leave its tick, which is 3.6 px wide. Only the light swings | none | proposal |
| Start-up | the first race start | the side gauges come out from the centre of the dial (press release), within 1 s; gear and speed live from the first frame. Time not recorded | kit | proposal |
| Ring's highlights | lateral G | three keys cross-faded by `VirtualLight` on the token light spring | sprites | proposal |
| Side fills, speed | packet values | token default spring; speed digits held by 0.6 | kit, text | proposal |

## Reuse

- `titanium_ring_480` and the `spun_titanium` swatch in the prebuild folder: 480 across where v4 needs 540, three keys, no marks. Good for grain, not for shape.
- `common::HeroGear`, `common::TabularSpeed`, `common::VirtualLight`, `common::lap`; `fh6_core::oled_care` for orbit and idle dim.
- The peak-power rpm has no shared learner (`shift_learn` never reads power): learn it in the dash from `power` against `rpm`. The trip computer (PR 178) keeps the peak power, not the rpm it came at.
- [bugatti_tourbillon](../bugatti_tourbillon/SKILLS.md)'s recipe has the knee and the lip, ledge and wall of a cut opening. `Part::lathe` takes one material per band of a round profile.
- `common::needle_dial` has a hub, one linear scale and four ghosts: take its spring, not its look.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters lfa_v10_nurburgring
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters lfa_v10_nurburgring build --set lfa_v10_nurburgring
cargo run --release -p preview-export -- --cluster LfaV10Nurburgring --out D:\FH6\dashes\lfa_v10_nurburgring\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\LfaV10Nurburgring\held_sequence --frames 45-71
```

## Gaps

- No ring in the hero library with steps, lugs and light pipes; this dash's recipe has to build it. The heights of its surfaces are on no photo: choose them by eye at 1:1.
- `common::needle_dial` cannot draw a hubless needle or a scale with a knee. A request for that is planned in the records; that it was sent is not recorded.
- No motor profile in the kit, so the ramped slide lives in `motion.rs`.
- No owner's video on file for the slide and the start-up; no photos of the NORMAL and WET faces.
