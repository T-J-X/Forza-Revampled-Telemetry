# DriftGlass: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Qualification checks

**2026-12-28.** Use [TASK.md](TASK.md) for current holds and [HISTORY.md](HISTORY.md) for control identities. The December 22 plan below records earlier branch capabilities and proposals. Its commands do not exercise the dormant files on current main.

**Approved v8.5 changes.** One kerb streak at speed, no tyre marks. Fade blocks to the streak from 3.9 to 8.9 m/s. Amber within 1.0 m, orange within 0.5 m, red only on contact. Keep the gap at least 40 px clear of the angle at 2.0 m. Over a light bonnet give the gap the same soft shade as the speed and angle. Require 4.5:1 on “0.4 m”. The angle holds 2° while sliding and goes red from 80°. Use cyan if the brand has no hue or falls within 25° of kerb colours or 30° of family violet. Recheck the 14 of 37 historical brand matches at target luminance 0.64.

- **Roof pivot.** [Car geometry](../../../../../tools/asset-forge/src/recipes/drift_glass/development/car.rs) puts the roof at (0,26) car units. Subtract the [plate origin](../../../../../tools/asset-forge/src/recipes/drift_glass/development/mod.rs) (−96,−192) and multiply by 1.25 texels per unit. For 240 × 480 this gives **(120,272.5)** from the texture edges, or (119.5,272) in pixel-centre indices. Use one roof transform for body, reflected ring, brake, cabin and axle positions. Steering then turns about each front hub.
- **Kerb.** Compare [footprints](development/kerb.rs) and [visible motion](development/motion.rs) on both axes at 0°, ±38° and ±60°, inside and outside. Their steering limits differ (60° and 38°). Require the line within 2 px of the nearest tyre. A flag must give 0.0 immediately and release must restore at least 0.1 on the first frame a known gap shows. Test smoothing through both transitions. Hide unknown kerbs.
- **Revs.** Keep seven family violet stages, dark cabin until shift, then a steady bright shift and a half-level white limiter ring. On the hood and compact board, raise the limiter ring 10–15% to reach 3:1 at its weakest point. Shift stays brightest. Check the shift step at 960 × 540 for ≥4,000 pixels changing by 1.5:1. With `no_shift_cue` keep the limiter and suppress build-up and shift.
- **Pops.** Only the two code-drawn exhaust pops strobe. Check each along its own axes with glow, ≤42 px or ≤46 compact local px. [Dormant revs](development/rev.rs) blank Breath on a raw trough and lack Steady. Test 3/5/8% dips against [`Signals::limiter_light_on`](../../../../fh6-kit/src/cluster.rs). Strobe follows the raw cut. Breath and Steady persist through the hold.
- **Score.** Keep white SCORE in the angle position for up to four seconds. Try a fresh 10° slide at 6 m/s one second after a score. [The angle](development/drift.rs) opens above 5 m/s while scoring needs over 25 km/h. Card freshness alone can stay positive. Verify the angle wins on frame one and SPIN takes priority.

## Skills by step · December 22

| Step | Load | For this dash |
|---|---|---|
| Board v8, next pass | `fh6-hmi-design-rules`, `instrument-motion` (IM1), `penpot` MCP on one writer | One round holds every frame of TASK.md item 1. Export with `shape.export` inside the plugin: `export_shape` times out on these boards |
| Kerb paint, road, smoke, flame | `comfyui-hero-textures` | Worn paint on concrete (`kerb_paint`, seed 84211), asphalt with a blurred twin, four puffs, one flame: all in the branch's recipe. The v3 tarmac tile is not used |
| Car and kerb | `film-grade-hardware`, `blender-hero-assets` | The table below. The car is most of the picture, so it gets most of the time |
| Code | `rust-best-practices`, `instrument-motion` | Keep `drift.rs` and `kerb.rs`; replace what `mod.rs` draws |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Three views; bright bonnet `#B9BDC2` behind the hood view; a flash audit with a kerb passing |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Benchmark crops: references 22 and 26 |

## Blender plan

The branch's recipe (`e9f93235`, 2026-12-22; it compiles on GitHub, no render of it is posted) sculpts the car from height fields for a straight-down view: 80 px per metre, 4.41 x 1.94 m, one `Part::mesh` per panel, so that a shut line is a real gap. The rows run from the road up.

| Part | Material and finish | Light and edge | Texture | Board v8, pass 1 | Check at 1:1 |
|---|---|---|---|---|---|
| Road | dark asphalt, a sharp and a blurred tile | only where the car lights it | ComfyUI tile and its twin | yes, luminance 0.032 beside the car | no seam; true black at the rim of the light |
| Contact shadow | soft black on the road, `car_shadow.png` in the recipe | under the sills, away from the light | none | cannot be seen: bonnet against road is 1.05:1 | the outline holds at 960x540 |
| Kerb, a sharp and a blurred plate | ribbed concrete, red and off-white paint, 0.55 m wide, proud of the road | lit long edge, shaded side towards the car | ComfyUI wear and tyre marks | sharp blocks only, at 78 mph too | it reads as concrete; the blurred one has no step along its length |
| Front wheels, own sprites under the body | rubber, `mat::matte` at rough 0.62 (265/35 R18, 21 x 51 px), on a dark rim | sidewall lighter than the tread | none | steered, 1.3:1 against the road | hidden when straight; 10 px stand past the sill at 38 degrees and show |
| Sills, splitter, diffuser | satin black composite, `mat::matte` | one thin line on the lit edge | none | a flat dark rim | a step below the paint, not an outline |
| Car body | metallic lacquer, dark: base rough 0.40 under a clear coat at 0.045 | one long soft strip that breaks at each panel; a thin line on the lit shoulder, dark on the other | none | grey, both shoulders equally bright | shoulders, arches and shut lines show without an outline; a 4 mm gap would be 0.3 px, so cut it 1 to 1.5 px wide |
| Bonnet, boot, wing | forged carbon under clear coat: `mat::forged` with its direction map, coat 1.0 at 0.04 | flakes flash one by one as the car turns | the scrim's v3b carbon; at 400 px a tile a flake is 7 px, 9 cm of car | plain dark grey | beside `01-forged-carbon-G04083.png` |
| Louvres, bonnet pins, wing stays, exhaust | satin black; `mat::machined_alu`; the same at rough 0.24, heat-stained | one glint each that ends on the part | none | drawn flat | no two touching parts share a finish (FG6) |
| Glasshouse | dark glass with the roll cage and the dash top under it | mirrors the light with a sharp end | none | grey panes over the cage | windscreen and rear screen read as glass, not paint |
| Roof | darker, calmer carbon; the gear stands on it | duller than the bonnet | the same | black | the live gear keeps 7:1 |
| Head and tail lamps | lenses over chromed reflectors: `mat::polished`, `mat::jewel` | unlit in the plate; the brake light is an emission plate drawn with `BlendMode::Add` | none | yes: they mark nose and tail at the glance | the lens is there when the lamp is off |
| Light on the road | rev ring, head beams, brake pool: arithmetic in `glow.rs`, no render | brightest at the sill, falls on the asphalt's grain | asphalt tile | yes | no band or step (`visual-review stretch`) |
| Exhaust flame | white-hot, brightness only | behind the tail pipe, over the smoke | ComfyUI | about 15 x 18 px, 0.77 at its peak | up to 42 px with its glow; shows against the smoke |
| Tyre smoke | four grey puffs | dim, under the car | ComfyUI | yes, 0.11 | never over the gap line or the flame |

- The light stays and the car turns: one plate per 15 degrees of yaw, 24 in all, the two nearest cross-faded (`look.rs`). Eight lights, 45 degrees apart, are enough for a needle, not for a bonnet.
- Render at four times the size on screen, 256 samples, 3 stops down; then a knee from 0.12 to 0.34 and `img::box_down`. `main` has no knee: the branch's recipe has its own.
- The car hardly changes on a straight, so its body counts as static: 0.20 at most. Keep the paint's real colour and lower the exposure instead.
- One size and one pivot. `drift.rs` has 4.5 x 1.9 m, the sculpt 4.41 x 1.94, `kerb.rs` 4.6 x 2.04 (the ends of the wing). Between the first two lie 2 px at most; the pivot costs 16 px at 38 degrees, so the gap turns about the roof as the plate does.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Car | slip angle from sideways and forward speed | one value for car, arc, figure and gap: `Drift::side()`, unwrapped past 180 degrees, no spring | the two nearest of 24 plates, `Painter::rotate_about` the roof | maths in `drift.rs`; drawing to do |
| Front wheels | `steer` | full input drawn as 60 degrees, critically damped 0.10 s (both guesses); no claim on real degrees | two sprites under the body | on v8; not built |
| Drift path | lateral acceleration over speed turns the path | 64 points at 1/30 s; no tyre marks on it, as ruled (item 1 of [TASK.md](TASK.md)), and no dashes that scroll | the road runs along it, under the smoke | path in `drift.rs`; on v8.3 as the line of travel |
| Road and kerb strip | speed; rumble flags and world position | with the ground, 80 px a metre; from the sharp to the blurred plate between 2.5 and 3.9 m/s (3 Hz times 1.3 m). The kerb follows its map in 0.05 s and fades in 0.25 s | `Painter::image`, the kerb along its learned points | `kerb.rs` written; the fields are not verified |
| Kerb light and gap | gap and closing speed | colour by gap over closing speed: try amber under 1.0 s, orange under 0.5 s, red on contact (guesses) | light on the road beside the kerb; metres as text in every view | proposal for v8 |
| Rev ring | `rpm` against `shift_rpm`; its white limiter look follows the kit's `sig.limiter_held` (PR 183), never a timer | seven stages from the nose to the exhaust, all in one violet as on v8.4; on at once, no spring; off with 25 ms decay | light plates of `glow.rs`, `BlendMode::Add` | on v8; code to do |
| Limiter flame | `on_limiter` | `Strobe::LIMITER` on a `StrobeClock`: 10 Hz, lit on the first frame, each at most 42 px with its glow; the ring stays steady; reduced flash is a 2 Hz breath | one sprite at each of the two pipes | on v8.3; logic written, not drawn |
| Angle arc and nose tick | slip angle | on from 8 degrees, off only after 0.3 s under 4: judged cars cross plus to minus 4 in 0.08 to 0.11 s, so a change of side does not blink; the peak tick stays 1.5 s | kit arc | constants in `drift.rs` |
| Angle figure | the same | `Hysteresis` of 2 degrees while sliding (now 1), from references 28 and 29 | tabular text | proposal; the closing review decides |
| Spin | over 100 degrees, or 45 under 10 km/h (DriftBox) | the word at once; the figure goes, the run is void, the car turns on | text | rule in `drift.rs`; not on v8 |
| Over-rotation | the angle and its rate | 55 degrees and 30 a second now; 80 lies above both judged peaks (55 and 76) and below the spin | the arc in caution | decide on v8, or drop it |
| Run and score | slip angle and speed | starts at 5 degrees over 25 km/h; ends under 4 degrees for 0.3 s; card for 4 s; swing mark 180 a second, real swings 67 to 92 | text | in `drift.rs`; set the mark anew |
| Smoke | rear slip | 1.0 to 2.0 in `drift.rs`; rear tyres only | puff sprites | on v8; code to do |
| Brake lamps | `brake` over 0.05 | on at once, off with 25 ms decay | emission plate over the lens | on v8; code to do |
| Gear | `gear` | `HeroGear`, no pulse | upright text on the roof | on v8; code to do |

## Reuse

- `drift.rs` and `kerb.rs` with their tests, `common::HeroGear`, `common::speed::TabularSpeed`, `common::VirtualLight`, `common::label` for the logo or name, `Signals` for the revs.
- `porsche_analog/hardware.rs`: how a turning sprite picks the two nearest of eight lights; the car does the same with 24.
- Not from the branch: `hardware.rs` for the bar and frame, and the assets `bar_*`, `frame_*`, `glass_*` and `tarmac.png`.

## Historical branch commands

Run each through its lane (shared rules). In `C:\fh6-targets\slot-8-drift` set `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=line-tables-only` (Lead · Efficiency, 2026-12-22), but never for WSL goldens. On the branch, `--only car` renders one job, and a look file named by `DRIFT_GLASS_LOOK` makes a trial that never writes to `assets/`.

```
cargo test -p fh6-clusters drift_glass
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters drift_glass build --set drift_glass
cargo run --release -p preview-export -- --cluster DriftGlass --out D:\FH6\dashes\drift_glass\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\DriftGlass\sequence --frames 30-41
```

## Gaps

- No chase picture from Forza Horizon 6 on disk: the board uses a Gran Turismo 7 frame as a stand-in.
- `preview-export` has no chase view (its source was searched on 2026-12-21), and no review state holds a kerb, a change of side or a spin.
- The rumble flags and the world position are not checked against the real game, nor which point of the car velocity and position belong to.
- `steer` is the driver's input, not a wheel angle.
