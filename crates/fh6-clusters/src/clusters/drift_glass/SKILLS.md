# DriftGlass: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board, if R0 sends v8.5 back | `fh6-hmi-design-rules`, `instrument-motion` (IM1), `penpot` MCP on one writer | One round holds every point. Export with `shape.export` inside the plugin: `export_shape` times out on these boards |
| Kerb paint, road, smoke, flame | `comfyui-hero-textures` | Worn paint on concrete (`kerb_paint`, seed 84211), asphalt with a blurred twin, four puffs, one flame: all in the branch's recipe. The v3 tarmac tile is not used |
| Car and kerb | `film-grade-hardware`, `blender-hero-assets` | The table below. The car is most of the picture, so it gets most of the time. First question of every look since 2026-12-22: beside TJX's film, at the dash's own size, is it as real? (`D:\FH6\orchestrators\reviewers\film-bar\README.md`, `beside_film.py`) |
| Code | `rust-best-practices`, `instrument-motion` | Keep `drift.rs` and `kerb.rs`; replace what `mod.rs` draws |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Three views; bright bonnet `#B9BDC2` behind the hood view; a flash audit with a kerb passing |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Benchmark crops: references 22 and 26 |

## Blender plan

The branch's recipe (`e9f93235`, 2026-12-22; it compiles on GitHub, no render of it is posted) sculpts the car from height fields for a straight-down view: 80 px per metre, 4.41 x 1.94 m, one `Part::mesh` per panel, so that a shut line is a real gap. The rows run from the road up.

| Part | Material and finish | Light and edge | Texture | Board v8, pass 1 | Check at 1:1 |
|---|---|---|---|---|---|
| Road | dark asphalt, a sharp and a blurred tile | only where the car lights it | ComfyUI tile and its twin | yes, luminance 0.032 beside the car | no seam; true black at the rim of the light |
| Contact shadow | soft black on the road, `car_shadow.png` in the recipe; it still needs v8.5's tight dark ring all round the sills | under the sills, away from the light | none | v8.5: a ring of about 6 car px and the shadow | the outline holds at 960x540 |
| Kerb, a sharp and a blurred plate | ribbed concrete, red and off-white paint, 0.55 m wide, proud of the road; the blurred one is not in the recipe yet | lit long edge, shaded side towards the car | ComfyUI wear and tyre marks | v8.5: one streak at speed, the blocks beside it on one frame | it reads as concrete; the blurred one has no step along its length |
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
- A photo of the real car decides shape, parts and colours; the film decides light, exposure and depth: lit part at a median of 0.034, and at most 7 % of it over 0.20. The stand-in art of v8.5 has 0.040 and 16 %, most of that in the figures. Look at Tools · Blender's branches for `Rig::film` before you keep a light of the recipe's own.
- Render at four times the size on screen, 256 samples, 3 stops down; then a knee from 0.12 to 0.34 and `img::box_down`. `main` has no knee: the branch's recipe has its own.
- The car hardly changes on a straight, so its body counts as static: 0.20 at most. Keep the paint's real colour and lower the exposure instead.
- One size and one pivot. `drift.rs` has 4.5 x 1.9 m, the sculpt 4.41 x 1.94: 2 px apart at most. `kerb.rs` holds the four tyres of the sculpt (track 1.675 m in front and 1.58 m behind, axles 1.35 m either side of the middle) and turns them about the roof, 0.325 m behind the middle, as the plate does (`4befe8dd`).

## Motion plan

One plan since 2026-12-22 (board v8.5). Scale: 80 car px to the metre, times the view's scale. Every mover snaps on its first frame, on a `race_on` change and when `dt` is 0.09 s or more, and is tested at 60, 120 and 144 Hz. Constants marked (G) are guesses, listed in `RESEARCH.md` §17.4. "Logic" means that types without a `Painter` are written (`motion.rs`, `rev.rs`, `smoke.rs`, `kerb.rs`) but not wired in.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The car | slip angle from sideways and forward speed | one value for car, arc, figure and gap: `Drift::side()`, unwrapped past 180 degrees, no spring | the two nearest of 24 plates 15 degrees apart, turned about the roof, so the highlights stay on the light's side; its shadow first | maths in `drift.rs` |
| Front wheels | `steer` | full input drawn as 60 degrees, critically damped 0.10 s (G); no claim on real degrees | two sprites under the body | logic |
| The road | speed times `dt` | with the ground along the line of travel; from the sharp to the blurred plate between 2.5 and 3.9 m/s (3 Hz times 1.3 m) | asphalt tile multiplied onto the car's light, the smoke over it; no tyre marks, no scrolling dashes | logic |
| The kerb | the learned line (`kerb.rs`, MODEL) | follows its map in 0.05 s, fades in 0.25 s; sharp blocks up to 3.9 m/s (9 mph), one streak from 8.9 m/s (20 mph), a soft change between (Lead · Design, R0 of v8.5) | along its learned points, ends before the angle or the speed | logic; the fields are not verified |
| Kerb gap: dot, line, light, figure | `KerbMap::gap` (MODEL) | the tyre's outermost corner, 0.0 on the frame of a wheel's flag and on no other; away from a touch a 60 ms low-pass (G) and 0.06 m of hysteresis | from the tyre to the paint; light on the road beside the paint; metres in every view | logic, tested at 0, 38 and 60 degrees on both kerbs |
| Its colour | the gap, and the gap over the closing speed | ink to 2.0 m in a slide, amber within 1.0 m, orange within 0.5 m, red at the touch; amber and orange come early at 1.0 s and 0.5 s to the kerb (G) | the same colour on dot, line, light and unit | on v8.5; the time rule is for the code |
| Rev ring | `rpm` against `shift_rpm` | seven steps from the nose to the exhaust, all violet; on at once, no spring; off with 25 ms of decay, back 120 rpm lower; dark with `no_shift_cue` (RL17) | light plates of `glow.rs`, `BlendMode::Add`; step 7 once more over the smoke | logic |
| Shift | rpm at or over `shift_rpm` | ring whole with a white core and the cabin lit, on one frame, steady; dark after an upshift until the revs fall under the shift point | the same plates and the cabin plate round the gear | logic |
| Limiter | `on_limiter`, `limiter_held` | the ring steady white at half the shift's light; two pops on `Strobe::LIMITER`: 10 Hz, lit on the first frame, 42 px at most with their glow (46 local px in the compact layout); a 2 Hz breath with reduced flash, simply lit in Steady | flame drawn in code at each pipe, `BlendMode::Add` | logic |
| Angle arc and nose tick | the same value as the car | on from 8 degrees, off only after 0.3 s under 4, so a change of side does not blink; the peak tick stays 1.5 s | kit arc, from the line of travel to the nose | constants in `drift.rs` |
| Angle figure | the same | `Hysteresis` of 2 degrees while sliding (now 1), from references 28 and 29 | tabular text | the closing review decides |
| Over-rotation | the angle | from 80 degrees (55 in the code now): above both judged peaks (55 and 76) and below the spin | arc and figure red, SPIN under them in ink, steady | on v8.5 |
| Spin | over 100 degrees, or 45 under 10 km/h (DriftBox) | the word at once; the figure and the arc go, the run is void, the car turns on | SPIN in the figure's place | on v8.5; rule in `drift.rs` |
| Run and score | slip angle and speed | starts at 5 degrees over 25 km/h; ends under 4 degrees for 0.3 s; the score for 4 s with a 120 ms fade; swing mark 180 a second, real swings 67 to 92: set it anew | the score in the angle's place, SCORE and NEW BEST under it | in `drift.rs` |
| Smoke | the rear tyres' combined slip, 1.0 to 2.0 | 24 puffs; up to 14 a second, each stays where it was born, grows from 26 to 90 px and lives 0.9 s (G) | four ComfyUI puffs, each with its own turn | logic |
| Brake lamps and their pool | `brake` over 0.05 | on at once, off with 25 ms of decay | emission plate over the lens, pool added on the road | code to do |
| Gear | `gear`, raw | whole on its first frame, 24 px out at 1.12 times, spring `fast` (0.168 s, ζ 0.9) | `HeroGear`, upright on the roof over a soft shade | code to do |
| Speed | `Signals` speed | whole numbers, hysteresis 0.6 | `TabularSpeed` | code to do |
| At rest | speed 0 | nothing moves and nothing breathes: `animating()` is false | | planned |
| Race start | the `race_on` edge | every value is right on the first frame; the road light rises in 0.35 s (G) | opacity only | planned |

## Reuse

- `drift.rs` and `kerb.rs` with their tests, `common::HeroGear`, `common::speed::TabularSpeed`, `common::VirtualLight`, `common::label` for the logo or name, `Signals` for the revs.
- `porsche_analog/hardware.rs`: how a turning sprite picks the two nearest of eight lights; the car does the same with 24.
- Not from the branch: `hardware.rs` for the bar and frame, and the assets `bar_*`, `frame_*`, `glass_*` and `tarmac.png`.

## Penpot, on this dash

- Where each board stands on the page: `BOARD.md`. v8.5 is at y 51000 to 59000, v8.4 at y 36300 and 38800, v8.3 at y 27000 to 33900, v7 at y 18000 to 22800, v6 at y 15600.
- `export_shape` often times out on 4K boards. In the plugin, `await shape.export({type:"png", scale:1})` takes about 15 s. POST its bytes as base64 to a small node receiver on 127.0.0.1 that writes `mockups/DriftGlass/board/` (the same CORS route as the large-SVG import). A call over 30 s times out but goes on, so give a long list to a loop that is not awaited, keep its results in `storage` and ask for them later. An export can lose the black outline round a word: three hood frames of v8.5 did, and a second export cured them. So after each pass compare the share of near-black pixels round every word with the same word on the view's other boards, and look at each one that has less. In such a loop set `penpot.flags.naturalChildOrdering = true` before every `appendChild`.
- A writer restart wipes `storage`. Keep the board helpers in a scratch `.js` file that the same receiver serves, and reload them with one `fetch` and `eval`. Wrap them as `(async function(storage, penpot){...})` and call it with both, because the eval'd code does not see the plugin's `storage`.
- Text strokes on figures under 40 px fill the glyphs black in the export. Outline only figures of 40 px and up (the chase view's black ring), and give the small labels opacity instead.
- With no FH chase frame on disk, the stand-in is a chase frame another dash already fetched (`D:\FH6\dashes\gt7_cockpit_pro\research\references\ref_04_04_gt7_chase_view.jpg`). Scale it so its own HUD falls outside the frame, and label it as a stand-in. Downloading a frame needs TJX's yes.
- Measure glyph heights on the export, in every view: on v6 the gear read smaller than the speed (R0, 2026-12-15).

## Commands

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
