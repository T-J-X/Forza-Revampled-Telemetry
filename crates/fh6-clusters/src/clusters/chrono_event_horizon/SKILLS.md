# ChronoEventHorizon: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). "The plate" is the passed lit-disk reference. One r_s is 44.26 px at m = 1, and px are at m = 1 unless it says otherwise.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Code, the disk | `rust-best-practices`, `rust-skills` | `lens.rs` and `gas.rs`, by the five steps under "Reuse". No board needed: shape and colours are those of the plate |
| Board r10 | `penpot` MCP on one writer, `instrument-motion`, `driver-glance-and-motion-audit` | Everything that is open on one board, for one R0 |
| The funnel's assets | `comfyui-hero-textures`, then `blender-hero-assets` and `film-grade-hardware` | After the R0: first the sky panorama, then the funnel that mirrors it |
| Code, the motion | `instrument-motion` | One `motion.rs` without a `Painter`, so that each row of the motion plan is tested without a frame |
| Direction check | `fh6-visual-review`, `driver-glance-and-motion-audit` | The frozen list F1 to F15 is in `HANDOVER.md`, F12 is void; compare at 1:1 with the plate and with NASA's still, not only with the board |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` | Gear at 7:1 with the scrim at 0%; rest disk under 0.20 in seven states |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-sci-fi |

## Blender plan

The code draws the black hole; no picture of it ships. Blender's first job, the reference the live disk is measured against, is done: `LIT_DISK` in `tools/asset-forge/src/recipes/chrono_event_horizon.rs` on the branch. Its second job is the G funnel, the one part with a surface. The rows stand in paint order, back to front.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Shadow | nothing, `#000000` | edge at 2.598 r_s, 115 px; no glow inside it | none | built | mean luminance inside under 0.002, as on the plate |
| Second image: a line over the shadow, a bowl under it | the disk's own light | the line is 1 px thick, 116 px out; the bowl 38 px, 141 to 180 px out; at the disk's plane the loop runs out to 2.74 to 2.86 r_s, its feet | the disk's lanes | the code's underside has flat facets | one closed loop, no straight piece |
| Photon ring, lower half | white light | the third image: 1.3 px thick, at 2.62 to 2.65 r_s | none | the code strokes a full circle over the near band | it ends where the near band starts |
| Near band as a cover | opaque, `#000000` | from 14 to 50 px under the hole's centre | none | to write | nothing shines through it |
| Disk body | gas: the Page-Thorne flux, peak at 4.776 r_s, times the beaming; deep primary to `#00F5D4` to white | fades out towards the rim | none | plate passed by Asset check and Lead · Design, 2026-12-16; filled lanes awaiting the 1:1 check | over 90 % of the left half of the lit arch is above 0.02 |
| Lanes | the same light, 43 to 50 % stronger or weaker from lane to lane; none where the gas is white | soft over 0.05 to 0.1 r_s; true width from the tables | uneven: NASA's still has 12 lanes between 3.4 and 8.4 r_s, the plate 19 to 24 | plate passed; two swells per orbit in the filled disk | the light changes by 30 % at most along a lane over the arch; no even grooves |
| Inner edge | white and smooth, with a soft bloom | hard at 3 r_s, then black up to the ring: 31 px over the top, 38 px beside the hole | none | plate passed; check the filled core at 1:1 | one unbroken line |
| Rest disk | the same gas, unlit | highest point 0.171 | the same lanes | plate passed | the whole figure still shows |
| G funnel | Flamm's paraboloid, w = 2√(r_s(r − r_s)), as an open bowl (`lathe` in `hero/part.rs`): black lacquer, `mat::piano_black` | a 3 px rim; three light keys, for G to the left, none and to the right | a ComfyUI panorama of a deep sky, 4096 x 2048, seamless left to right, on the cyclorama as in `recipes/liquid_glass.rs`; the lacquer mirrors it | proposal for r10; board r9 has a flat shaded shell | the sky shows in the wall; it stays rank 4 and smaller than GeodesicWell's |

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Lit share of the disk | rpm share of the frame | no spring: light has no mass. A bounce of 50 rpm on the limiter shakes the end by 8.5 px, so while `sig.limiter_held` it rests on the peak of that hold; more than 200 rpm below the peak it follows at once, or it would hide a lift. No timer of its own (Lead · Design, 2026-12-22) | every lane cut at s | built with Signals::light_rpm and no second lag |
| Edge bead | the same number | no second filter, or bead and light part | 5.5 px disc on the rim | built |
| The hole and its lensing | rpm share | m on the token ribbon spring, 0.07 s, damping 0.9: it overshoots by 0.15 %, 0.04 px on the shadow. Keep it; critical damping gains nothing you can see | a zoom of one table | built |
| Disk turning | speed x time | each radius at its own orbit speed, √(0.5 ÷ r³); 0.25 orbit units per metre, a guess. That is one turn in 185 m at 3 r_s, 371 m at 4.776 and 1.2 km at the rim; still below 0.5 m/s | the lanes' swell travels, the outlines stand still | two long swells per lane, stationary below the motion threshold |
| Bright side | nothing | fixed on the left. The bright side comes towards the viewer, so it and the sense of turning are one thing: a flip would have to reverse the orbit | in the beaming | settled; the flip is an open question |
| Loop at the shift | `shift_rpm` | on the exact frame, open again 120 rpm lower, no spring; not in the last gear | line, feet and bowl of the second image in the shift colour, steady | planned; r9 drew only the ring |
| Limiter | `sig.on_limiter` only | 10 Hz, lit on the first frame, 42 px with its glow; simply lit in Steady | one white-hot piece on the scale, at the limiter mark | to be drawn on r10; the code flashes 15 pods |
| Gear | gear | `common::HeroGear`, steady on the limiter | text in the shadow | built with `update` and no limiter pulse |
| Gear change | gear | proposal: a bright knot leaves the inner edge and falls in, r = 3 ÷ (1 + 12 ÷ φ²) with φ from 7.3 down to 3.5 rad: 0.6 turn, from 2.45 to 1.5 r_s. On that way it dims about ten times by itself, so it needs no fade. 0.4 s is a guess. The brief's step back by one sector of 60 degrees would run the gas against its orbit and sweep the whole arch, which is 21 degrees | one small polygon; the tables need rows from 1.5 to 3 r_s | Lead · Design picks on r10 |
| Photon ring width | boost | 1 to 2 px, `Smoothed` over 0.10 s | stroke | planned; the code draws 1.5 px |
| Funnel particle | `gball::felt_force` | up the wall by G, stopped at the rim at 2.5 g; a 500 ms trail | a dot on the funnel | planned, left out of the first build |
| Start-up | first race start seen | six sectors in turn, within 1 s; gear and speed live at once. Cut the sectors on the rpm scale: on the orbit one of them would hold the whole arch | every lane cut at s | planned |

The falling knot: worked out from the last stable orbit (E² = 8/9, L² = 3 r_s²); [arXiv:2209.03579](https://arxiv.org/abs/2209.03579) treats these plunges exactly.

## Reuse

The disk in five steps. The 22 December estimates below describe the original plan. The third optical study uses 38 primary lanes and 10 inverted lanes. The two sides of the lower image each cross the foreground once. Remove their hidden intervals while building the static tables. Check both edges and three interior fibres of each interval against the actual projected cover. The batch holds 710 polygons and 11,303 points before clipping at the revs. A maximum of 48 cuts gives 11,495 points. The worst measured sag was 0.093 px and the maximum error in the cut was 0.0035 of the active scale.

1. `Disk::build`: on each radius place the points so that no chord is more than 0.1 px off the curve. That takes 64 to 131 points per outline, not 360, and no facet shows. A screen angle a gives the orbit angle by tan φ = tan a ÷ cos i.
2. A lane is the area between two outlines. Cut it into `Shape::Polygon` pieces of 8 chords, 18 points: the shader walks all points of a polygon for each pixel of its box. The 28 lanes and the 8 of the second image make about 470 pieces and 8,400 points.
3. Light each piece with one horizontal `Gradient::linear`. The beaming and the lane's swell both go into its stops, since inside one piece x runs with the orbit angle.
4. `BlendMode::Add` between neighbours, so that a shared edge leaves no dark seam. The near band's black cover goes under them in normal blend.
5. Cut every piece at s = the rpm share: lit on one side, rest on the other.

The kit holds 16,384 points and 2,048 paints in a frame (`crates/fh6-kit/src/scene.rs`) and drops the rest; `dash_gates` fails on one dropped item. At 1702df6e the incomplete strand version exhausted the point buffer. With filled polygons, gas.rs takes 8,192 samples per orbit during setup and releases those dense tables when the contours are ready. The first study used 571 pieces and its upper bound was 9,492 points. An individual piece uses no more than 18 and a horizontal gradient of eight stops. The limiter style comes from FrameInput so Steady stays constant at rest.

- `lens.rs` holds the solver: the disk images, the flux and the outline.
- `common::HeroGear`, `TabularSpeed`, `label::logo_zone`, `gball::felt_force`; `common::glass_plate::dimming_pad` so that the shadow reads with the scrim at 0%. `ShiftLights` goes out with the pods.
- `Strobe::LIMITER` with `StrobeClock` for the limiter, `Hysteresis` for the loop, `Smoothed` for boost, `fh6_kit` bloom layers for the glow.
- Use the shared `Signals::light_rpm()` for the peak hold and the kit's style-aware limiter signal. Both are present at 61c273fc.
- The 16 December recipe `tools/asset-forge/src/recipes/chrono_event_horizon.rs` retains the two rejected `disk_grain` experiments and the independent `lit_disk` plate in `masters/chrono_event_horizon_lit_disk`. No runtime picture of the disk came from that approval. The new panorama belongs in the G funnel.
- A whole 7-point stroke can exhaust the kit after 2,340 such strokes in one pass. Separate rounded caps produce double light at the join even when a stroke fits. Count every point on the complete frame, including bloom and labels. Test the outer radius directly at masses 1 and 1.15, with arch heights near 260 and 279 px. A sampled ring inside the edge cannot prove this.

## Commands

The first line needs no lane: GitHub runs check, clippy, fmt and all tests, `dash_gates` among them, and `--exes <folder>` fetches the tools ready built (`D:\FH6\orchestrators\BUILDS-ON-GITHUB.md`). Run the others through their lane (shared rules).

```
git push && bash ~/Documents/Dash_Tools/bin/gh-check.sh
cargo test -p fh6-clusters chrono_event_horizon
cargo run --release -p preview-export -- --cluster ChronoEventHorizon --out D:\FH6\dashes\chrono_event_horizon\renders\<date>_<label>
cargo run --release -p asset-forge -- --masters chrono_event_horizon build --set chrono_event_horizon --only lit_disk
cargo run --release -p visual-review -- flash <render folder>\ChronoEventHorizon\held_sequence --frames 45-71
```

## Gaps

- The kit has no long strip with a width and a light per point, and a mesh has one colour. The five steps go round that; the seams and the GPU cost of so many polygons are not tried yet.
- `visual-review unwrap` follows circles only. Use `probe_arch.py` under review/codex-20261223. It independently integrates the rays at 64 nodes and reads the untouched full-size frames in linear light. The 30° to 150° sweep has 1,201 rays.
- Two constants are guesses: 0.25 orbit units per metre and 0.4 s for the falling knot. Judge both on the film.
- No capture from the real game proves the sign of the yaw rate or the rear slip angle.

## Checking R10

Rebuild the contours from the same 39 upper and 11 lower boundaries as the live gas. Keep the black foreground ahead of the secondary image. Test the cut, the cap widths and the outline of every printed number on a 3840 by 2160 frame. Use the full kit envelope for spill. Measure the gap radially from the actual gear pixels, including at zero rpm. Compare an otherwise identical pair of held limiter frames. The current board shade on the G funnel is a material proposal.

Run `cargo test --locked -p fh6-clusters --lib chrono_event_horizon::gas::tests` for the optical checks. Section 11.4 of RESEARCH uses positive height above the hole. The screen in `gas.rs` uses positive y below it. At 84° and mass 1 the near band crosses the vertical axis 14 and 50 px below the centre, with the bowl 180 px below. Check the arch above the centre separately. These points are measured before the foreground cuts off the lower image.
