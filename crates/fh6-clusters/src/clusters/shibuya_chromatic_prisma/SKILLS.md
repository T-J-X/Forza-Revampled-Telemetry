# ShibuyaChromaticPrisma: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v1r11 | `visual-review render-svg` for the drafts (CPU only), then the `penpot` MCP on one writer for the final; `fh6-hmi-design-rules`, `optical-oled-physics-audit` | Every angle, width and share comes from the light table below, none by eye |
| Kit glass study | `rust-best-practices`; `docs/specs/optics.md` sections 2, 4, 7 and 10 | One render: the rays across the bevel, the gear under a flat face and under a round lens, beside photos 02 and 08 |
| ComfyUI | `comfyui-hero-textures` | The rain plate is done. Nothing new unless Asset check sends it back |
| Blender | `film-grade-hardware`, `blender-hero-assets` | The slit head and the strip lights, in one session |
| Code | `rust-best-practices`, `instrument-motion` | `trace.rs` first, then beam, prism, fan, base ray, ruler, mirror |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blind read of the revs from the fan's tip; the flash audit on a held limiter |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-liquid-glass |

## Blender plan

The prism is drawn live by the kit, not baked. Blender makes what it mirrors and the one metal part, the slit head. The head is 108 x 56 px along the beam, its mouth at (−600, +49): a longer one leaves the envelope. Render it already turned by 19.40°, not turned afterwards, so that the key light stays at −135°. Its six rows are one `Scene`, from the lowest layer up; the sizes are proposals for R0.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Rain-night plate (`rain_night_plate_master.png`, 4096 x 2048) | wet street at night, seen only blurred | none | ComfyUI, seed 260102 | made; accepted by orch-liquid-glass, not by Asset check | no readable sign, no upscaler mosaic after the blur |
| Rain-night environment (`shibuya_env.png`, 4096 px, octahedral) | near-black street, six coloured strip lights. The prism's left edge mirrors the magenta one, the right edge cyan, the base amber | the strips are even bars (`soft` 0.02 in `glint_panel`): give them a hot core and faded ends, and break the two longest, amber and cyan, into two or three tubes | rain plate, blurred 22 px | rendered 2026-12-09, not seen by Asset check | beside `06-white-ceramic-G05692.png`: one small sharp glint inside a wide soft glow |
| Slit head: lamp tube, 74 x 44 px | black anodised aluminium, `mat::anodised` | one long highlight on top that ends before the collar; the lower side near black | fine turned lines across the axis | to model: a lying half cylinder is a `Part::mesh`, because `Part::lathe` turns about the view axis | reads as round beside `03-black-titanium-G04621.png`, not as a grey tile |
| Slit head: collar at the back, 14 x 52 px | natural aluminium, `metal::ALUMINIUM`, a smooth land on each side | teeth bright on top and dark below; a dark groove against the tube | straight knurl, 4 px pitch, cut in the mesh | to model | the teeth can be counted |
| Slit head: slit plate at the front, 8 x 56 px | satin black chrome, `metal::BLACK_CHROME` | a rolled lip, bright toward the key; a step down to the tube with a contact shadow | brushed along its length | to model | a separate plate, not the end of the tube |
| Slit head: two jaws, 12 x 16 px each, 22 px apart | ground steel, `mat::brushed(metal::STEEL)`; the last 6 px sloped to a sharp edge | one slope bright and the other dark; both sharp edges in one line across the beam | grain across the beam | to model, a sprite each, because they part at start-up | beside photo 09 and a photo of a real slit: the gap has depth and is as wide as the beam |
| Slit head: two slotted screws on the tube, 10 px | polished steel, `mat::polished(metal::STEEL)`, a 2 px slot, in a counterbore | a lit rim, a dark wall below it, a contact shadow | none | flat rings on the board | slot, rim and wall show at 3x |
| Slit head: light in the gap | white, `mat::emissive`, in the emission pass only | it runs onto the slopes of both jaws | none | to model | the jaws are lit from inside; no lamp baked into the plate |
| Prism edges | polished glass with a real 16 px bevel | live: short bright runs where the beam, the fan and the base ray cross, 0.03 to 0.08 elsewhere | none, ever | kit study to do | beside photo 08: no even line from corner to corner |
| Wet-road ripple | water film over asphalt, height only | live: the strip lights stretch into long vertical streaks | prebuild `wet_asphalt_ripple`, seed 260001 | made; use at low height only | streaks like references 11 and 12, no tile seam |
| Tyre prisms, four | same glass, small | outline at rest, a small fan when the tyre slides | none | on the board; move all four right of x +45, because in a slide the turned base cuts through the left pair (`v1r10_04_drift.png`) | readable at 1:1, quiet at a glance |

For the head take steps 1, 3 and 4 of `film-grade-hardware`: real metal colours with the exposure lowered and a knee, four soft lights round it, a lip and a wall on each edge. Render it at 4 times its size on screen: a jaw is 12 px wide.

## Motion plan

No dash code exists yet, so every constant below is a proposal, from the design tokens, `RESEARCH.md` or the trace. The prism turns first, and every ray follows from its turn on the same frame.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Prism turn | body slip, already smoothed 80 ms in `Signals` | 19.6° x (1 − (1 − x)²), with x = (slide − 2°) / 28° held in 0 to 1: 4.0° at 5° of slide, 9.6° at 10°, 14.7° at 16°. It holds 19.6° up to 40° of slide and runs on to 20.4° at 50°. Then a critically damped spring at 12 rad/s, about the prism's centre (0, −7.5) | kit transform | to build; R0 rules on the curve |
| The three bands | the turn | angle, width and brightness of each colour from the light table; no spring of their own | three soft wedges, 22 px at the glass times the width factor, `BlendMode::Add` | to build |
| Base ray | the turn | the same trace; it swings twice as far as the prism | one soft line, drawn outside the glass only | to build |
| Colours shut in (`RESEARCH.md` 4.3) | the turn, past 40° of slide | blue goes at 19.66° of turn, green at 20.08°, red at 20.28°, which is 41, 46 and 49° of slide; each lights the base ray on the frame it leaves the fan, and they come back in reverse order. The lit piece of the rev arc stays | kit, one frame each | to build |
| Fan length | rpm against the live limiter | the token ribbon spring, 0.070 s at 0.9, with the rpm rate fed forward; never past the live value. It ends where green crosses the rev arc about (+63.5, −140), a centre that never moves | the same three wedges, and a short lit piece of the rev arc at their end, which does not thin in a slide | to build |
| Fan tip on the limiter | bouncing rpm | rest on the peak while it drops less than 200 rpm for 0.1 s, then sink at 400 rpm/s | kit | to build |
| Gear change | gear | `HeroGear`: 24 px, from 1.12 to 1, 0.168 s at 0.9; the bands join to white for 120 ms | live text under the glass | to build |
| Studio light | lateral G | `VirtualLight`: 25° at 1.5 g, critically damped, 0.150 s | light angle of the glass | to build |
| Light of the beam and the fan | throttle, the rev state and the turn | (0.35 + 0.65 x throttle) of the state's level (`RESEARCH.md` section 5), but never less than the revs need at a glance: 0.20 upright, 0.24 at 10° of turn, 0.33 at 15°, 0.58 at 18°. A lift must not put out the rev counter. Full at once on opening, 25 ms decay on closing, landing exactly on its target | kit | to build |
| Slit jaws | start-up | both jaws part from the beam's line, 0 to 22 px in 0.4 s (`RESEARCH.md` section 3), then rest; a slit whose two jaws move alike keeps its line in place ([US2755707](https://patents.google.com/patent/US2755707)). Section 5 there lets the brake close them to 60%; leave that out, because at 0.20 a 13 px beam reads 3.8:1 | two sprites, each with a kit shadow | to build |
| Mirror strip | wheels in puddles | strength a quarter per wheel, over 200 ms | kit reflection, 1400 x 56 | waits for the packet check |
| Shift and limiter | `shift_rpm`, `on_limiter` | on the exact frame, no spring; the tip at 10 Hz | kit | to build |

The light at each turn, for N-BK7, in degrees below level (exact trace of 2026-12-22, the method of `RESEARCH.md` 4.3):

| Turn | Red, green, blue leave at | Band width, times the beam | Let through: R, G, B | Base ray: share and angle, to the left |
|---|---|---|---|---|
| 0° | 19.16, 19.40, 19.89 | 1.00 | 0.89, 0.88, 0.88 | 5%, 40.6 |
| 10° | 21.02, 21.32, 21.96 | 0.69 | 0.86, 0.86, 0.85 | 9%, 60.6 |
| 15° | 24.34, 24.76, 25.63 | 0.50 | 0.80, 0.79, 0.78 | 16%, 70.6 |
| 18° | 28.48, 29.10, 30.48 | 0.32 | 0.68, 0.66, 0.63 | 28%, 76.6 |
| 19.6° | 33.02, 34.23, 38.20 | 0.15, blue 0.06 | 0.48, 0.43, 0.19 | 50%, blue 73%, 79.8 |
| 20.3° | none | none | 0 | 91%, 81.2 |

Three glasses upright, red to blue at 180, 370 and 560 px of fan: N-BK7 2.3, 4.7 and 7.1 px; F2 5.5, 11.4 and 17.2; N-SF11 13.5, 27.8 and 42.1. For the F2 sheet of the board: red, green and blue leave at 23.73°, 24.28° and 25.50°, the beam climbs at 24.28° from (−600, +102) to the same point of the face, is 24 px wide, and the turn ends at 15°. F2's constants are in the [SCHOTT catalogue](https://refractiveindex.info/?shelf=specs&book=SCHOTT-optical&page=F2), N-SF11's in `RESEARCH.md` 4.1.

## Reuse

- `fh6_kit::OpticalGlass` on a `Shape::Polygon`, `Dispersion::CROWN_BK7.primaries()`, `optics::prism_deviation` for each colour's exit (`None` at total reflection) and `optics::fresnel_dielectric` for the shares.
- `Profile::magnifier(100.0, 1.12, n)` for the round lens of the glass study: a circle of that radius stays inside the bevel at every turn. The gear under it is cap 150, so that its image, 168 px high, fits the circle.
- `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::VirtualLight`, `common::label::logo_zone` and the kit's `StrobeClock`. `ShiftLights` only for its latch, not its strip.
- VernierLoupe and LiquidGlass for how a numeral is drawn under a lens.

## Commands

Run the cargo ones through their lane (shared rules). `asset-forge` ran an old recipe here once: use your own target folder and check the exe for a phrase of the recipe. The first line needs no lane; run it from a checkout root, so that it finds the fonts.

```
%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe render-svg <board>.svg --guide --dash shibuya_chromatic_prisma
cargo test -p fh6-clusters shibuya_chromatic_prisma
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters shibuya_chromatic_prisma build --set shibuya_chromatic_prisma
cargo run --release -p preview-export -- --cluster ShibuyaChromaticPrisma --out D:\FH6\dashes\shibuya_chromatic_prisma\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\ShibuyaChromaticPrisma\sequence --frames 30-41
```

## Gaps

- KIT GAP: nothing gives a band's exit width or the base ray. Both go into the dash's own `trace.rs`, with the light table as its tests.
- No small tool renders one `OpticalGlass` piece for a board. All six boards of this wave need it. Here it is an ignored test in the dash's own folder, on `fh6_kit::testing`.
- Yaw rate, tyre slip, puddles and rumble strips are not checked against the real game. The fallbacks are in `RESEARCH.md` section 5.
- F2 and N-SF11 are not in `docs/specs/optics.md`. If R0 picks one, its row and test there are a request to the coordinator first.
