# BugattiTourbillon: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board | `automotive-hardware-parity` (AHP3, AHP5, AHP11), `instrument-motion` (gears reference, section 1, for each mesh), `penpot` MCP on one writer | Dials, scales and figures from references 02 and 04 at 5x; all hardware from the film's stills, first of all `al-0900.png` (path in [RESEARCH.md](RESEARCH.md) section 12). Every compare sheet in both orders, at true 1:1, at one exposure and at the dash's own size on the screen |
| Textures | none | Every finish of the film's set is Blender's own. `comfyui-hero-textures` comes back with the later skins (stone, ice, carbon) |
| Plate and sprites | `film-grade-hardware`, `blender-hero-assets` | The table below: one set, taken in layers. The film's stills are the bar |
| Code | `rust-best-practices`, `instrument-motion` | `draw.rs`, `train.rs`, `zone.rs`, `art.rs` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blind read of the code render, held limiter, hands against the cross |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

The approved reference set is `masters/blender-5k/Tourbillon-5K/index.html` in this dash’s folder. Inspect the eight 16-bit PNG masters at 5760 × 2240. The aluminium comes from job 6 at −3 EV. The five material variants use the original v4 skin recipe. Digital Obsidian uses the original optical groups for cruise and shift. Its packed Blender scene holds the unlit hardware. Keep its optical passes and compositor in `masters/design/Tourbillon-5K-Sources-20261223.zip` with the scenes. The archival PNGs have fixed readings. Only the separated layers below can drive telemetry.

One set, the film's own scene: 103 still parts, five kinds of turning parts, nine lamps, a parallel camera straight above, three stops down. The recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs` takes it in layers: 299 pictures in one Blender run (about 14 minutes on the card), and three more for the dash without its outside frame. A picture is skipped when the script has not changed since it was taken. For each layer the other parts stay in the scene unseen, so their shadow and their reflection are in it.

The light has three places: the whole rig turned 25 degrees to the left (the film's shot, at rest), 50 to the left and straight. Lateral G fades between them. After the render: a knee at the top of the metal (from 0.12, at most 0.345), the hands times three (from 0.60, at most 0.75), nothing else.

| Part | Material and finish | How it stands | Its pictures | Check at 1:1 |
|---|---|---|---|---|
| Housing | satin aluminium milled from billet, roughness 0.30; a polished edge all round, 0.15 | a sculpted casting 20 px over the dials' floors, higher round the pods; four openings with dark milled bevels, black behind them | `plate_cockpit` | the light runs over the swell and thins out to black; no even line along an edge |
| Rims in its place | the same metal, half round, with the same polished edge inside | 9 px wide round the centre dial, 10 round the others, as high as the housing's swell; 4 and 9 px apart | `plate_open` | three finished dials, not three cut-outs |
| Floors, scale rings, small dials | gunmetal; turned rings in black lacquer and grey steel; matt black paint on the small dials | sunk under the rev ring; springs and small wheels cross the open gap and stand still | in both plates | parts under the ring are dark, not empty |
| Left dial's carrier, lettering | spun steel with three bevelled windows, six screws; 1/250 and CRAFTED BY TJX cut in; 99 – ∞ stands proud at the right | | in both plates | a cut has a lit and a dark wall |
| Cross, hub plate, cocks | grained steel, polished bevels, dark walls; the right dial's cross in dark brushed titanium | over the wheels, with their shade on them | `bridge`, `bridge_right` | hands read over it at 4.5:1 |
| Rev ring, tabs, the right dial's inner ring | turned steel, dark where no lamp reaches; its lip polished; four screwed tabs lie on it | the ring's heat and the lit lip are light on this metal, drawn by the dash and run under the tabs | in the same two | the ring stays steel under its colours |
| Rubies | pressed glass balls in black seats, radius 7.8 and 5.4 px | dark at rest; the light of each is the picture with it lit minus the one without, on itself and on the metal round it | `ruby_glow`, 5 pictures | a stone with depth and one small glint |
| Wheels | turned steel, two crossed spokes, a bearing in the middle | under the cross | `wheel_hub` 8 angles over 90 degrees, `wheel_side` and `wheel_right` 16 over 180; one more each with the teeth in a blur | the light stays still while the teeth move |
| Hands | satin steel frame, white lacquer inlay, arrow tail, turned cap; the rev hand open up to its white | each at its height, 20 to 30 px over the floor | `hand_rpm`, `hand_speed`, `hand_power`, `hand_torque`: 48 angles each; `_shade`: a contact and a cast shadow | crisp edges; the highlight does not go round with the hand |
| Needles of the small dials | faceted steel, cream tip, polished pin | | `hand_sub`, 48 angles, and its shade | |
| Cap over the centre hands | turned steel collar, bored, with a pin | | `hub_cap`, 4 px to one | the bore is dark and the pin stands in it |

**Before you change the set:** `parity.py` beside the order (`look\tjx_2026-12-22\scripts\`) lists every part, metal and lamp against the film's own scene.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev hand | rpm with its rate | the token needle spring; no lead for 0.15 s after a gear change; at rest on the limiter's peak; held between its last place and the data. Computed for the review's pull: 0 rpm over instead of 241, worst error after the upshift 44 | two neighbours of 48 pictures, turned; the light's swing picks another pair | built |
| Speed hand | speed | the same spring, held to the data as well | the same | built |
| Boost, fuel, tyre, power and torque hands | packet values | the token default spring; power smoothed over 0.10 s | the same | built |
| Shadows of the hands | the hand's place | two each, by the hand's height: one close by, one thrown by the key light; they swing with the light | sprites under the hand | built |
| Wheel on the centre arbor | the rev hand's angle; in a bounce off the limiter it rests at the peak (`light_deg`) | 40 teeth: blur from 2.25 degrees a frame, full at 4.5 (half a tooth) | two neighbours of 8 pictures; at speed the blurred one | built |
| Wheels at 12 and 6 o'clock | the rev hand's angle x -40/30 | 30 teeth; a tooth faces a gap: at rest they stand 6 degrees turned | the same, 16 pictures, under the cross | built |
| Wheels at 3 and 9 o'clock | the speed hand's angle x -40/30; they stand clear of the arbor's wheel, their drive is out of sight | the same teeth | the same | built |
| Right dial's four wheels | the power hand's angle x -20/18 | 18 teeth, on a hidden arbor's wheel of 20 (from their size and distance): blur from 4.5 degrees a frame, full at 9 | the same | built |
| Springs and small wheels in the open gap | nothing | they stand still, as in the film | in the plate | |
| Heated ring | revs against the shift point | tempered steel, straw to blue, up to the hand; on the limiter up to `light_rpm()` | kit | built |
| The ring's lip and its figures | the revs | the polished lip lit from 0 up to the hand, at the shift 8 px wide and full white; a figure lights up once the hand has passed it (levels in [AGENTS.md](AGENTS.md), The rev limiter) | kit | built |
| Limiter | the flashing 28 px read `limiter_light_on`; ring, line and gear read `limiter_held`, the kit's 0.5 s hold | ring steady red, 28 px of the line at 10 Hz (dark between two bounces), the gear white and steady | kit | built |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `ShiftLights` (its latch only), `VirtualLight`, `label` for the logo row.
- `toothed_rim` in the recipe makes every wheel here: only its radii and tooth count change.
- New here and worth lifting out: a turning part under still lamps (`shots` in the recipe takes the angles, `Strip` in `art.rs` draws them), the light of one lamp as lit minus dark (`glows`), and a hand's two shadows (`shades`). Name them in the handover for the coordinator.
- PaganiHorologerie's branch (`claude/laughing-goldwasser-e3ac26`) has a hand held to the data (`Needle` in `needles.rs`). `approach` in `common/tach.rs` does the same and is private: copy it with its test.
- The seven skins' plates and ComfyUI masters are in `D:\FH6\dashes\bugatti_tourbillon\skins\` and `D:\FH6\dashes\bugatti_tourbillon\masters\comfyui\`. The obsidian and glacier ice there carry the seam step's shards: make them again before use (Project Lead, 2026-12-22).

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters bugatti_tourbillon
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon
cargo run --release -p preview-export -- --cluster BugattiTourbillon --out D:\FH6\dashes\bugatti_tourbillon\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\BugattiTourbillon\sequence --frames 30-41
```

## Gaps

- No cover glass over the dials: reference 02 shows no reflection, and one would lie over the figures.
- The hood view does not exist, by design.
- The kit has no gear train, and the hero library no toothed wheel or cock. They stand in this folder and this recipe; name them in the handover, so that the coordinator can lift them out.
