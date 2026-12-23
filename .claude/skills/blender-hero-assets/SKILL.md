---
name: blender-hero-assets
description: Hero-grade Blender renders for FH6 WheelDash clusters through asset-forge's hero library - studio light rigs, camera matching to the 4K binnacle, the PBR material cookbook (machined, anodised, brushed and sunray metal, guilloché, polished and knurled bezels, carbon, piano black, sapphire, enamel, lume, LED caps, leather, alcantara), Cycles settings, colour management, render passes, G-swing light variants, sprites and glTF. Use whenever a cluster needs rendered physical hardware (bezels, dials, needles, crystals, housings, surrounds) or any Blender asset, and whenever a render "looks like vector UI" or the materials are invisible.
---

# Blender hero assets

The rule TJX set: **the rendered hardware dominates the frame.** Penpot boards are layout and
intent only; the render must look far richer than the board. Vectors are for live data
(ticks, numerals, needles' angle, digits, bars); everything physical is a full-strength
rendered plate.

Code lives in `tools/asset-forge/src/hero/` (Rust; bpy is a Rust string constant in
`hero/bpy.rs`). Never write `.py` files into the repo. Run Blender through `asset-forge` with
the **Bash** tool, never PowerShell. One 8 GB RTX 3070 Ti is shared with every thread: one GPU
job at a time, holding `%USERPROFILE%\Documents\Dash_Tools\gpu.lock` for the job through `gpu-lock` (root
`SKILLS.md`, section 5), and `Scene::render` already retries once on failure. Every render runs on
this card, through `gpu-lock run` on the local lane: the rented cloud lane closed on 2026-12-08 (root
`AGENTS.md` rule 15), so never put `--lane cloud` before an asset-forge command. The 8 GB rules here
apply to every render.

The realism bar, the steps that reach it and checklist FG1 to FG12 are in `film-grade-hardware`: read it before you light a plate.

Where it sits (TJX, 2026-11-27): the order for every dash is R&D on the web → Penpot → ComfyUI →
**final 3D in Blender**. Blender is the last image step. The ComfyUI textures are made first and
come in as material inputs (`.set("texture", path)`); nothing repaints a finished Blender render.
All assets are 4K: write each master (16-bit PNG or EXR) to the dash's folder in
`D:\FH6\dashes\<snake_name>\masters\` on the FH6 drive (the Google Drive folder `FH6 WheelDash v2 - 4K Masters` when the disk is absent), and commit
only the compressed runtime file. A 3840×2160 Cycles OptiX render of glass at 128 samples takes
about 15 s on this card and peaks near 4 GB (measured 2026-11-27).

## Why earlier attempts were invisible (don't repeat these)

1. **Luminance maps added at 10–12 % over vector shapes.** That is a tint, not a material. Render
   the part itself and composite it at 100 % (`BlendMode::Normal`, premultiplied).
2. **Top-down ortho of a flat face reflects only what is straight above it.** With only a 40°
   key, metal faces render black. The hero rig carries a broad overhead "sky" softbox; keep it.
3. **AgX/Filmic tone curves** grey out exact colours. Beauty plates use the **Standard** view.
4. **Tiny bevels.** A machined edge needs a fillet of ≥ 0.6 px and a 45° chamfer of ≈ 0.28 × the
   bezel width to catch a highlight at 4K. `BezelSpec::ring` has these proportions built in.

## The workflow

```rust
use crate::hero::{frame::{self, Frame}, geom::BezelSpec, mat::{self, metal}, part::Part, Scene};
let mut s = Scene::new("my_cluster_hw", Frame::envelope(&frame::COCKPIT).scaled(2.0));
s.add(Part::face("tach_face", [0.0, -14.0], 0.0, 228.0, mat::sunray([0.30, 0.31, 0.33])));
s.add(Part::bezel("tach_bezel", [0.0, -14.0], 0.0, BezelSpec::ring(226.0, 18.0), [
    mat::polished(metal::TITANIUM), mat::spun(metal::TITANIUM),
    mat::brushed(metal::GUNMETAL), mat::knurled(metal::TITANIUM, 5.0, false)]));
let out = s.render(&ctx.paths, &dir)?; // beauty_0..2.png, normal/height/depth/ao/rmh/emission
let rows = ship::ship(ctx, &s, &out, &Ship::new("my_dash", "plate_cockpit", "the cockpit plate"))?;
```

`ship` is the export: it stores the masters on the FH6 drive, brings each light key to 1:1, rolls
its highlights off (0.20 towards 0.34), dithers it, holds it to the limits Tools · Asset check
reads, writes `assets/clusters/my_dash/plate_cockpit_k0.png` to `_k2.png` and a `_1to1.png` sheet
beside the masters, and returns the rows for the dash's `ASSETS.md`. When a key would come back it
writes nothing and gives the numbers. Don't write your own roll-off or export.

- A part that moves (needle, hand, lit lamp): `.level(Level::Live)`. It is measured, not capped.
- A plate lit with `Rig::film`: `.film()`, the film's own roll-off (0.12 towards 0.34).
- Static print measured off the real car (numerals, marks), once Lead · Design's yes stands in the
  dash's `FINDINGS.md`: `.level(Level::Print)`, up to 0.75. Metal, glass and leather are held to the
  normal limits on every dash: 0.35, and 95 % of the part under 0.20.
- Files that already exist: `asset-forge gate <png or folder>... [--level normal|print|live]
  [--rim cx,cy,inner,outer]` (no GPU, a second per file). Run it before you file the plate in
  `INBOX.md`. An "ok" is not Asset check's PASS: it cannot see the material, the shape or the real photo.
- **The film's numbers are on every line:** the lit part's median (film 0.034 at 1.5 stops more than the
  caps allow), its share over 0.20 (film 7 %) and "even faces", the share of the lit part in long faces
  whose light does not travel (film 1 %, a pod that reads as drawn 14 %; over 8 % is refused). `ship`
  also prints each round rim: its brightest 10 degrees against its darkest (the film under
  our cap 6, at least 4).

### Try a look without a build

`asset-forge hero-scene` changes numbers in the scene of your last render and draws it again, with
the same Blender script and in the recipe's own units (px, degrees, power). Several trials go into
one turn on the card:

```
asset-forge hero-scene <worktree>/target/asset-forge/blender/hero_my_cluster_hw.json <a new folder> \
  --samples 64 --scale 0.5 --set rigs.sky.power=0.2 \
  --try satin --set materials.lip.rough=0.3 \
  --try bright --set materials.lip.rough=0.15 --set rigs.key.az=-120
```

- Run it with `--check` first: it draws nothing, and names every number it would change (`old ->
  new`) or the slip in a name. Then queue the same line, without `--check`, behind `gpu-lock run
  --lane local --minutes 5 ... --`.
- What it can change: `rigs.<light>.power|az|el|dist|size|color`, `rigs.hdri|hdri_rot|exposure`,
  `materials.<name>.<setting>`, `parts.<name>.at|z|rot`, and `bevel|thick` of an extrusion. A name may
  end in `*`. A lathe's or a mesh's shape is in the recipe, so that takes a build.
- `--crop x,y,w,h` (local px) draws one spot at full scale, to judge grain; `--scale 0.5` draws all
  of it smaller, to judge the light; `--only part,part` leaves the other parts out.
- Each trial prints what `gate` reads on the finished key, and leaves it at 1:1 in `look.png`.
- A look never ships. Put the numbers into the recipe, build once, and render the plate there.

Draw the files in the cluster with `ImagePaint { rect }` where `rect` = the frame's rect in local
px. A shared asset outside a dash folder goes through `ctx.image(...)` instead.

Reference implementation: `hero/demo.rs` (PorscheAnalog proof:
`cargo run --release -p asset-forge -- hero-demo [--preview]`). The demo rewrites three tracked
files, `docs/handover-shots/asset-pipeline-v2-{after,passes,materials}.png`, also with
`--preview`: after a test run, restore exactly those three files with `git checkout --` and
their paths. Don't restore the whole folder: other threads keep their shots there.

## Camera matching (`hero/frame.rs`)

- Units are **local 4K px** round the anchor, x right, y **down**. Blender gets `PX = 0.01` BU per
  px with y flipped; the library does the conversion — never convert by hand.
- Cockpit anchor (1920, 1835), envelope (−720, −320, 1440, 560). Hood anchor (1920, 1760),
  envelope (−880, −220, 1760, 400). `Frame::envelope(&frame::COCKPIT)` renders the whole cluster.
- **Ortho** (default) is pixel-exact: `ortho_scale = res_x / scale × PX`, so a plate drops into
  `ImagePaint { rect }` with no fitting. Use it for everything the kit composites.
- **Persp** (`.persp(lens_mm, tilt_deg)`) only for hero stills and turntables; the z = 0 plane
  stays registered at tilt 0, proud parts get parallax.
- **Tilted, without perspective** (`.ortho_tilt(tilt_deg)`) for a dial the cluster draws tilted: a flat
  part shows squashed by the cosine of the tilt, exactly as the cluster draws it, and what stands on it
  shows its height. The frame stays a rectangle on the screen, so the plate drops into its rect.
- Sprites (needles, LED caps): `Frame::square(0, 0, size)`, pivot at the image centre, pointing
  **up** (−y). The kit rotates them.
- `.scaled(0.5)` for previews: same coverage, half the pixels.

## Light rigs (`hero/rig.rs`)

- Azimuth = degrees clockwise from 3 o'clock on screen (the kit's `VirtualLight` convention);
  −135° = upper-left = the kit's rest key. Elevation in degrees above the dial plane.
- Power is calibrated: power 1.0 straight above a white diffuse plane ≈ 0.8 linear, at any
  distance (energy = power × 10 × d²). Think in stops, not watts.
- `Rig::hero(span, key_az)`: hard key (el 38°, power 1.6), overhead sky softbox (el 76°, power 0.14, 2.0 ×
  span), second smaller sky opposite (sheen gradient), cool low rim strip opposite the key, warm
  low kicker at +95°, dim `studio.exr` HDRI (camera-invisible) for curved reflections.
- `Rig::surround(span)`, on top of `hero`: four big soft lights round the plate. Rolled edges, rims
  and lips mirror only what stands round them; without it they go black.
- **`Rig::film(span)`: the light of TJX's Tourbillon film, for every new plate.** The hero rig and its
  surround, 2.2 times as far and as large, at -4.5 stops. Give each part the colour of its real metal
  and leave the exposure alone. Finish with `Ship::film()`, or with `ship::film(&master, seed)` when
  the recipe puts layers together itself.
- `Scene::eye = Some([x, y, distance])`: the camera is parallel, so a flat face mirrors one spot of the
  room and reads as paint. With the driver's eye set (the middle of the dash, about 1300 px away) every
  flat face shows its own piece of the room, under its clear coat too.
- `Part::unseen()`: there, but not in the picture. It shades the others and they mirror it, so a
  moving part rendered by itself is lit as it is in the car.
- `Rig::raking(span, az)`: one low light for relief proofs (guilloché, leather grain).
- `rig.with_env(path)`: metal and glass mirror a 360° picture (2:1) of the dash's own in place of
  `studio.exr`, as bright as the rig's `hdri` and turned by `hdri_rot`. A new picture under the old name
  renders the plate again.
- **G swing:** the kit has no normal-map relighting. `Scene::swing` (default −160°, −110°)
  renders extra beauties with every light turned; the cluster crossfades `beauty_0/1/2` by
  `VirtualLight` azimuth (RetroCyber's pattern). Normal/rmh passes are rendered for the day the
  kit gets a lit-sprite pass.
- **Lights that stand still** in the swing (a lamp of the car, a window): name them in `Scene::still`.
- Lights are invisible to camera; nothing but the hardware ever lands in the alpha.

## Material cookbook (`hero/mat.rs`)

Colours are **linear**. Metals use measured F0 (`mat::metal::{ALUMINIUM, TITANIUM, CHROME,
STEEL, NICKEL, GOLD, COPPER, BLACK_CHROME, GUNMETAL}`), never eyeballed greys. Patterns are
procedural in object space round the part's own centre — no UVs.

**Every new plate: add `.set("across", true)` to `brushed`, `sunray` and `spun`.** Real grooves
scatter light across themselves: a turned ring shines in line with the light, a sunray dial at
right angles to it. Without `across` the shine is a quarter turn off, because the older plates
were lit for that.

| Builder | Use | Key settings |
|---|---|---|
| `machined_alu()` | housings, bead-blasted parts | rough 0.28, isotropic grain bump |
| `anodised(tint)` | coloured alloy (red calipers, blue trims) | metal + tinted coat (Coat Tint), coat rough 0.18 |
| `brushed(base)` | linear grain plates | anisotropic 0.85, tangent +x, streak noise |
| `sunray(base)` | dial faces | radial tangent, aniso 0.95, rough 0.17 — **full strength, it is the dial** |
| `spun(base)` | lathe-turned bezel tops | concentric tangent, aniso 0.9 |
| `polished(base)` | chamfers, needles, hubs | rough 0.05 + 0.02 variation |
| `knurled(base, pitch, reeded)` | bezel outer chamfer, knobs | diamond / reeded bump round the axis |
| `guilloche(base, "clous"/"rose"/"wave", pitch)` | horology dials | bump depth 0.2 × pitch |
| `carbon(tow)` | 2×2 twill | tangent switches per tow, metallic 0.6, mirror coat |
| `piano_black()` | visors, wells, trims | albedo 0.004, coat rough 0 |
| `sapphire()` | crystals | IOR 1.77, 120 nm thin film at IOR 1.38 (AR sheen) |
| `glass(tint)` | lenses | IOR 1.5 |
| `enamel(color)` | grand-feu dials, badges | coat + subsurface 0.15 |
| `lume(color, glow)` | needle inserts, indices | emission strength `glow` (0 = daylight) |
| `led_cap(color, glow)` | shift-light jewels | PMMA IOR 1.49, transmission 0.85, emission |
| `leather(color, grain)` | hoods, surrounds | Voronoi crease grain + sheen; `.set("texture", path)` for a ComfyUI plate |
| `alcantara(color)` | suede trims | rough 0.92, sheen 1.0 |
| `matte`, `ink`, `emissive` | rubber, printed ink, backlit graphics | |

`hero-demo` renders `docs/handover-shots/asset-pipeline-v2-materials.png`, one puck per
builder — check a new material there first.

## Parts (`hero/part.rs`, `hero/geom.rs`)

`Part::bezel` (4 slots: inner chamfer, top, walls, outer chamfer), `face`, `chaptered_face`,
`ring`, `crystal`, `dome` (hub caps, jewels), `extrude` (housings, leather hoods; outline in
absolute px, pillow bevel), `mesh` (needles via `geom::blade`, stitching via
`part::stitches`). Lathe profiles take fillets (`Profile::round`); shapes from
`Outline::rrect` or `Outline::circle_union` (smooth union of gauge pods — a binnacle shroud).

### The machined edge (`hero/edge.rs`)

One round bevel in one metal reads as a drawn line. A cutter leaves four bands: a rolled lip, a
dark ledge, a fine land at the hole and a wall. Give metals per slot (lip, ledge, land, wall, face)
and sizes in px; the look stays your dash's own.

```rust
let plate = Plate::new(outline, 20.0)                         // border rolled 7 px, face crowned 4 px
    .opening(Outline::rounded(&traced, 9.0), EdgeSpec::opening(10.0)); // the hole one sees through
s.add(Part::machined("casting", 0.0, &plate, &[satin.clone(), ledge, satin.clone(), wall, satin])?);
s.add(Part::rim("tach_rim", at, 12.0, Rim::new(226.0, 250.0), rim_metals));
s.rig = Rig::film(span);
```

- Lip, land and face: the body's own satin (roughness 0.30) or a polish at 0.15; ledge: `brushed`
  [.16, .165, .18] at 0.34; wall: `matte`. A thin screen frame: `EdgeSpec::lip()` in a metal at 0.20.
- `Part::machined` refuses an edge that does not fit (too wide, too deep, into its neighbour) and
  says which one.
- `geom::cast` sculpts any other body from a distance field and a height; it is not for cut edges.
- Proof: `asset-forge hero-proof machined_edge <dir>`.

### The film's build (`hero/film.rs`): start here

The metals and parts of TJX's Tourbillon film, each at its own height over the dial plane. Put them into
**one** scene under `Rig::film`: they shade and mirror each other, and most of what reads as real is that.

```rust
let m = Metals::black_titanium(); // aluminium, burnt_titanium, rose_gold, white_ceramic, forged_carbon(..)
let (dial, bar) = (Well::open(205.0), Well::closed(124.0));
let screen = Screen::new(Form::Rect { w: 310.0, h: 200.0, corner: 22.0 });
let plate = Plate::new(outline, HOUSING)
    .domed(3.6, 26.0)                                   // level, and falls 3.6 px to the border
    .border(EdgeSpec::railed())                         // the fine rail along the outer edge
    .opening(Outline::circle(at, dial.r), EdgeSpec::rolled(3.0))          // the main dial: one crisp line
    .opening(Outline::circle(pod, bar.r), EdgeSpec::opening(6.0).raised(4.0, 9.0))   // a pod swells
    .opening(screen.hole(there), EdgeSpec::rolled(1.4).raised(4.0, 12.0)) // a frame's seat
    .opening(window, EdgeSpec::opening(8.0));           // a milled hole: lip, dark ledge, land
s.rig = Rig::film(span);
s.eye = Some([0.0, -40.0, 1300.0]);
s.add(m.shell("housing", &plate)?);
s.parts.extend(dial.parts("tach", at, &m));                     // rings, gap, raised inner ring
s.parts.extend(screen.parts("info", there, &m)?);               // frame, joint, cover glass
```

- **Look before you queue:** `asset-forge --sketch <folder> <the usual command>` draws the first scene that
  would render, in half a minute and without the card, at 1:1 and with the gate's reading. On the example it
  foretold the render with a correlation of .98 and 0.2 stops. Settle outline, heights, layout, the angle of a
  hand and the balance of the lamps there; grain, bounced light and clear glass only show in the render.
- **Slim metal.** The film has 12 to 27 px of metal between two openings, and that decides more than any light.
  With the same edges on webs of 60 px a cold reviewer called the housing inflated and its face a grey card.
  Hug the dials, and open the arms with windows that follow their neighbours: `Outline::pocket(&[(dial, 221.0),
  (pod, 150.0), (arch, 31.0 - arch_r)], 10.0, near)` keeps 16, 26 and 31 px of metal on its three sides.
- **The housing is a shaped body, not a plate with holes.** `raised` lets a ring swell 4 px round each pod and
  `domed` lets the face fall to the border, so light runs round the pods and along the arms. Round the main
  dial the film has one crisp line: the face rolls over 3 px, bright up to the corner, and drops into the dark.
  A lip, a ledge and a land there are two soft lines instead. At `domed(6.5, 34.0)` an arm shines like a chrome
  tube. Curve the outline too: an arch over each arm, a hollow under it. Small holes stay plain: a thin crisp
  lip in a calm face (under `crowned` the face sinks towards every hole, which looks soft and blown up).
- **Light without another render:** `ship` prints "room for 0.9 stops more light" when a plate lies under
  the caps; add `Ship::gain(0.9)` and export again. Same number for every part that stands in one light.
- `Outline::traced(origin, reach, n, field)` makes a housing out of circles and boxes joined with `smin`.
- **Hands are broad steel**, not sticks: `HandSpec { from, shoulder, slot, .. }` with `m.steel`, 11 to 15 px wide
  on a 205 px dial. One flank has to face the key: at rest a hand that points along the light (upper left or
  lower right) is dark on both.
- Small parts: `m.hub`, `m.screw`, `m.stone` (flush in the metal, its light on the metal beside it), `m.knob`,
  `m.wheel` (round teeth 4 px tall, 6 px apart; it belongs deep in a gap, under a bridge, on an `m.axle`),
  `m.cock` (the tongue of the bridge over a wheel's axle; the stone sits in its end, as in a real movement).
  Lay wheels in two layers, the lower one in half as bright a metal: one layer reads as flat black shapes.
  And
  `slab` (one thick piece of glass). A red arc lies on a bed of `void()`, 0.6 px wider than itself.
- Numerals and ticks: `print(name, &words, well.numbers_top(), 2.0, &lacquer())`. They stand 2 px high and
  show the side turned away from the key, 1.2 px of it. Seen straight from above a letter has no side, and
  without one it reads as a sticker.
- Three layers come out of the same scene, so they fit: `print_pass(names, stops)` is the numerals alone,
  white and with real sides, cut where a hand lies over them; `shadow_pass(z)` is the frame's shadow on a
  live picture; `light_pass()` is what the lamps throw.
- `Well::open` is the film's main dial, `Well::closed` a plain one. `numbers_top()`, `ticks_top()` and
  `inner_top()` are the heights for raised lettering.
- Proof and example: `hero/film_proof.rs`, `asset-forge hero-proof film <dir>`: a housing with an open dial, a
  screen, a plain dial, stones, hands and lamps, out of these calls alone. `film.png` there is the picture to lay
  beside the film (`D:\FH6\orchestrators\reviewers\film-bar\beside_film.py`).

### Lettering and scales in the metal (`hero/lettering.rs`)

Text laid over a finished render reads as a sticker. Cut it, or let it stand proud:

```rust
let face = Face::new("Barlow Semi Condensed", 600)?;           // a family and weight of assets/fonts
let dial = Dial { at, from: -120.0, to: 120.0 };               // degrees clockwise from 12
let mut marks = dial.ticks([108.0, 116.0], 1.6, 40);
marks.extend(dial.numerals(86.0, 17.0, &["0", "50", "100"]));
marks.push(Mark::ring("CRAFTED", at, 110.0, 180.0, 11.0));     // curved, upright on both halves
let plate = plate.engraved(face.draw(&marks)?, Cut::Vee(1.1)); // then a sixth material: the ink
let raised = face.draw(&[Mark::word("KM/H", at, 30.0)])?.raised(|x, y| plate.face(x, y), 1.6, 0.5);
```

- `Cut::Vee` is a graver's cut: its flanks mirror `Rig::surround`, so light draws the letters.
  `Cut::Flat` has a floor and upright walls: give the ink an enamel for a filled letter. `Cut::Milled` is
  the film's: a dark floor and a broken upper edge that gleams, for words of 11 to 25 px.
- `size` is the font size; words are centred on the middle of their capitals. Read the size and the
  place off the real part at 4x, not by eye.
- A family, a weight or a letter that the pack lacks is refused, never replaced.
- Proof: `asset-forge hero-proof lettering <dir>`.

### Lenses and the light they throw (`hero/lens.rs`)

```rust
let lamp = LensSpec::new(Form::Round(20.0), Glass::Smoked); // or Rect, Hex, Drop; Clear, Stone(rgb)
plate = plate.opening(lamp.hole(at), lamp.seat);
for p in lamp.parts("lamp_0", at, 20.0, OFF) { s.add(p); }  // 20.0: the height of the plate's face
```

- **Light adds up.** Render the plate once with every lamp `OFF` (three keys), then the same scene with
  its lamps lit as `scene.light_pass()`: studio off, exposure 0, neutral white. The kit adds that layer
  in the lamp's colour, and it is right at every light angle.
- **Lamps that switch on their own** are groups, three to a pass: `channel(group, pass)` as their
  light, then `img::split_groups` gives one neutral picture per group.
- Unlit glass is clearly darker than its metal (about 0.016), with one highlight and a thin catch at
  the rim that moves with the key. A disc in the metal's own tone reads as a sticker.
- A lamp that is not in a plate: `lens_set` renders it in a collar of its own.
- Proof: `asset-forge hero-proof lens_set <dir>`.

### Hands and needles (`hero/hand.rs`)

`hand_set(paths, out, name, &HandSpec { .. }, &all_round(8))` gives a sprite per light azimuth and
`shadow.png` for the contact shadow. Take the two sprites on either side of (the light's azimuth - the
hand's angle) and mix them. `HandSpec::new(tip, width, metal)` is a plain needle; `from` gives it a
stem, `slot` an opening, `inlay` fills it, `tip_colour` paints the tip. For a hand inside a plate:
`HandSpec::parts`. Proof: `asset-forge hero-proof hand_set <dir>`.

Stack heights in px above the dial plane: hood top ≈ −14, faces 0, wells/bearings 0.6, bezels
0..10, crystals 10–14. Keep crystals in a **separate glass scene** (reflections only, drawn by
the kit after the needle), as `hero-demo` does.

## Cycles and colour

- `gpu_cycles`: OptiX → CUDA → CPU, OptiX denoise, 16 bounces, caustics on, indirect clamp 20.
- Samples: 256 is a scene's default, 384 for a final 4K beauty, 64 for `--preview`, 16 for data passes (no denoise).
- View transform **Standard**, look None, exposure 0 (the swatch rig sits at −0.8 stops); never AgX for plates that must hit exact
  colours. Display sRGB.
- Film transparent + `film_transparent_glass` (roughness ≤ 0.1): glass over nothing stays clear,
  so crystals contribute only their reflections.
- PNG output is **straight (unassociated) alpha**, 16-bit, sRGB-encoded. The kit premultiplies on
  load; never premultiply twice.

## Passes (`Passes`)

| File | Content | Use |
|---|---|---|
| `beauty_0.png` | rest key (−135°) | the plate |
| `beauty_1/2.png` | swing keys | crossfade by lateral G |
| `normal.png` | tangent normal, OpenGL (+G = up the screen) | future relight, ComfyUI |
| `height.png` | 16-bit height (range from the parts) | parallax, bump |
| `depth.png` | 8-bit near = white on black | ControlNet depth |
| `ao.png` | ambient occlusion | contact darkening under vectors |
| `rmh.png` | roughness, metallic, height | kit material masks |
| `emission.png` | lights off, emitters only | Add layer for lume / LEDs at night |

## Baking, sequences and glTF

- **Bake** = render the ortho data pass; there is no UV unwrap step because every pattern is
  object-space procedural. For a tiling texture, render a `Frame::rect` over a flat part and run
  `img::make_seamless`.
- **Flipbooks / turntables**: render N scenes with `rot` stepped (`Part::rotated`) into
  `frame_###`, then `img::atlas`; check `img::loop_seam_score`.
- **glTF** for the kit's mesh pass: build the parts the same way, then export with
  `bpy.ops.export_scene.gltf(export_format='GLB', export_apply=True)` from a recipe body (see
  `recipes/adas.rs`). Keep triangle budgets in the ledger QA line.

## What plates came back for

Each of these cost a dash at least one round.

**Light**
- Metal shows what surrounds it. Chrome or satin with one lamp in a dark world comes out as a
  black ring: give it a lit surround (skill `film-grade-hardware`; in a script of your own,
  `studio_world` at 0.9 or more).
- A flat glossy face under the straight-down camera mirrors the overhead sky as a grey veil
  (0.06 all over the first scrim plate). Lower `sky`, `sky2` and the HDRI there, to 0 for black resin.
- A strip and its mirrored twin cross as an X in every cap and lens. Keep one strip, or give the
  coat a roughness of 0.25 or more, and look at the caps at 4x.
- Softboxes laid exactly on each other in one plane count once in polished metal, because a mirror
  ray sees only the first; rough faces add all of them and hide it (a crown at 0.0017 instead of
  0.0196). For a soft fall-off give each step its own distance (20 px apart) with fewer than eight
  lamps to a ray, or lay thin slats side by side.
- Everything that stays put counts for the brightness caps, sprites on top of the plate included:
  bridges, screws, jewels. Mirror gold and blued screws at roughness 0 reach 0.5; satin gold at
  0.4 x `metal::GOLD` with roughness 0.35, and 0.3 on screws, stay under.

**Materials**
- A gap, slot or socket is `matte(..).set("spec", 0.0)`. Rough black still reflects the key at
  0.035, as grey as the part beside it.
- Frosted: roughen the base itself (0.9 for forged fibre). A rough coat over sharp metal still
  flashes like gloss. At 1:1 the 95th percentile is 3.5 to 5 times the median; the real matte
  cover measures 3.7.
- Forged carbon is an unlit layout plus a fibre-direction map (`forged(..).set("direction", ..)`),
  never a texture with its shine painted in. Start at roughness 0.42 without an overhead sky, and
  move `origin_px` to keep a landmark flake off a part.
- Guilloché and flutes turn with their part (`Part::rotated`). Give no two faces the same pitch at
  the same angle, or they read as one striped sheet, and turn a clous face 45 degrees so that both
  sets of grooves catch the key. No flutes without a photo of the real part that has them.
- A thin clear pane (combiner, visor): a Fresnel mix of Transparent and Glossy, because Glass
  makes the film opaque; emissive meshes, because a perfect mirror does not see area lights; flat
  shading with a tiny bevel; and a perspective camera, because a straight-down one mirrors a
  single direction.

**Work**
- Settle light and finish on small, quick renders, judged at runtime size, and render the master
  once (`D:\FH6\orchestrators\tools\BLENDER.md`, "Look tests without a build").
- Never run `build --force` on a finished set: it writes over masters that have passed. Set
  `FH6_MASTERS_DIR` to a new folder with the date in its name.
- A test on the size of a chamfered or lofted part allows for the inset: the top edge lies one
  chamfer inside the outline.

## Done means

- The hardware reads at arm's length on the full-frame shot, with no zoom.
- Before/after and Penpot-vs-render images in `docs/handover-shots/`.
- Every output goes through `ship::ship` (a dash's plates and sprites) or `ctx.image` (shared
  assets), so a ledger records recipe, seed and licence. A dash recipe writes the rows `ship`
  returns into its own `assets/clusters/<snake_name>/ASSETS.md`, as `recipes/bosch_ddu.rs` does.
  A dash thread never commits the shared ledger files that
  `asset-forge build` rewrites (`assets/ASSETS.md`, `assets.json`, `forge.lock.json`,
  `contact-sheet.html`, `assets/_thumbs/`).
