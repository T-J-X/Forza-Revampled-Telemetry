---
name: film-grade-hardware
description: The realism bar for the rendered hardware of every FH6 WheelDash cluster, taken from TJX's Blender renders of the Bugatti Tourbillon film, and the steps that reach it through tools/asset-forge - real metal values with the exposure lowered, one lit assembly with real heights, a bright surround with shaped strips, machined edges, a different finish on each neighbour, stones that mirror the lights. Use before you model, light or re-render a plate, bezel, housing, bridge, hand, hub or jewel, when a render reads flat, grey, outlined, plastic or like vector UI, and before a plate goes to Tools · Asset check (checklist FG1 to FG12). Read it together with blender-hero-assets.
---

# Film-grade hardware

TJX on 2026-12-21 about the Blender renders of the Bugatti Tourbillon film: "it looks insane realistic compared to what
you did" (`DASH\FILM.md`). Those renders are the bar for the hardware of every dash.

The film is our own recipe: SCENE loads the parts, materials and lights that the Bugatti recipe hands to Blender (l.919 to
936, 978) and adds its own rubies, cameras and sampling. **Its light, its metals and its parts are ready calls in the
library: `Rig::film`, `hero::film` and `Ship::film` (`blender-hero-assets`, "The film's build"). Start from those; the steps
below say why each one is there and what to look for.** Where a line says LIBRARY GAP you write it in your own recipe. Write
what you choose for each part into the Blender
plan of your dash's `SKILLS.md`, and render through `gpu-lock run` on the local lane (root `SKILLS.md` section 5). To compare
lights or materials without a build, read "Look tests without a build" in `D:\FH6\orchestrators\tools\BLENDER.md`.

`references/settings.md` holds every value with its source. Brightness is linear luminance from 0 to 1, a px is a local 4K
px, "l." is a line number. Where `blender-hero-assets` still says exposure 0, key power 2.6 or sunray roughness .22, follow
this page and the code (key 1.6, sunray .17).

| Short name | Meaning |
|---|---|
| FILM, SCENE | `E:\SimDash-r05-Finish\r05F` (read only, never move it); `FILM\pipeline\source\scene_geometry.py` |
| PAIRS | `D:\SimDash-Tourbillon-v004-Q01\PM\material-pairs` (read only) |
| DASH | `D:\FH6\dashes\bugatti_tourbillon` |
| RECIPE | `git show ec65a6fa:tools/asset-forge/src/recipes/bugatti_tourbillon.rs` (branch `claude/admiring-cray-fd889f`; a stub on `main`) |
| UPDATES, VERDICTS | `SKILL-AGENTS-UPDATES.md` and `asset-check\VERDICTS.md` in `D:\FH6\orchestrators\`, line numbers of 2026-12-21 |
| VR | `%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe` (CPU only); masters need `--straight` |
| the shared rules | `crates/fh6-clusters/src/clusters/AGENTS.md`, what holds for every dash |
| LIBRARY GAP | not in the library on `main`: write it in your own recipe and name it in `HANDOVER.md`. Only a missing part or material may go into `hero/` (CLUSTER_PROMPT, "Edit nothing outside them") |

## 1. The bar: open these pairs side by side at 1:1

| Film, straight from Cycles | Ours | Compare |
|---|---|---|
| `PAIRS\cc15r\arch-r98\al-0900.png` | `DASH\renders\code_v2.9c\02_mid_cruise.png`, the same cluster as a live dash | rims, rubies, hands |
| `FILM\pipeline\frames\9492.png` | `D:\FH6\dashes\t50_floodlit\masters\hero_t50_plate_cockpit\beauty_0.png` | faces, layers |
| `PAIRS\sp14\pairs1728-b01-c14\07900.png` | `D:\FH6\dashes\koenigsegg_gyro\masters\hero_koenigsegg_frame\beauty_0.png` | what gloss black mirrors |

The film's stills are in `D:\FH6\shared\references\film-bar_2026-12-21\`; the `README.md` there says what to look at. The
light of its six finishes was moved in 2D after the render, at 1280x720: judge colour and light on them, not grain.

What the film shows at 1:1 and our plates do not (measured, settings.md sections 5 and 10):

1. **Edges that gleam and go dark.** Round the main dial the brightest part of the housing's lip is about 12 times the darkest
   in the film (al-0900), 2.8 times on the live Bugatti. The Koenigsegg frame's line stays between .07 and .11 on three sides.
2. **Black only where nothing is.** The film's housing and bridge are lit all over (over .002), the housing even in black
   titanium (.008). About 70 % of the Koenigsegg frame's rounded shoulder is black: it has nothing to mirror.
3. **Faces that change.** Round the dial the film's housing runs from .038 to .133, a bridge arm from .024 to .055 (p5 to p95).
   The Koenigsegg frame's top face is one value, .0284 to .0287.
4. **Layers.** In al-0900 the inner bezel shades the bridge's upper left arm for about 10 px, .026 against .042.
5. **Lights you can name.** Panes in each ruby, a rectangle and two strips on the carbon ball. They end before the part does.
6. **Colour that travels.** The ruby's red runs along the polished edge of the bridge (9492, lower right).
7. **Nothing drawn on top gives it away.** The live Bugatti has flat discs for rubies and white hands in an even black outline.

## 2. The steps, ordered by how much each adds (judged from the pairs; no A/B was rendered)

### 1. Keep the metal and its contrast: lower the exposure
- **Do:** give each part the colour of its real metal and lower the exposure until the body is dark (the film: -3 stops,
  RECIPE l.156, shown as rendered). Do not darken the metal instead: aluminium hands on about 90 % of the light to its
  neighbours, Koenigsegg's `polished` [.04, .041, .045] 4 %, T.50's `matte` [.002, .0021, .0024] next to nothing.
- **Do not lift the render afterwards:** our own Bugatti master has a rim of 10.1 times too. Its grade makes it 3 times
  brighter under a ceiling, and 3.3 are left (measured).
- **Under the normal caps** (section 5) start at -4.5 stops with a knee from .12 to a ceiling of .35. On that master the rim
  keeps 8.3 to 13.8 times over the three keys, the body lands at .025 and the highlight is 8 times the body or more (house
  rule: about 7, UPDATES l.160). But the lip's p95 is .21 on two keys: where yours is over .20 too, go to -4.75 stops, which
  gave .19 and 8.7 to 14.7 times. -4 stops with .10 to .195 gives a lighter body, .036, but only 5.1 to 7.8 times.
- **No exception for metal:** the brighter terms for a part that copies a named photo ended on 2026-12-22, for they made plates
  light grey (TJX on the live Bugatti). Print alone may go up to .75: `Scene::print_pass` renders it as a layer of its own.
- **asset-forge:** `Rig::film(span)` starts at -4.5 stops, for the plate and for its sprites; `Ship::film()` (or `ship::film` in a
  recipe that puts layers together) reduces the master and applies the knee. `ship` prints how many stops of light a plate has
  left under the caps: `Ship::gain(stops)` adds them without another render, never past the film's own -3.
- **See:** round a rim the brightest 10 degrees are at least 7 times the darkest (commands in settings.md section 11; by
  `asset-forge gate --rim` at least 4, where the film itself reads 6 once it is under our cap), with no
  flat band at the top. T.50's bezel went back as matte at 2.6 to 3.5 times and passed at 4.6 to 7 on the body with 15 to 25
  on its polished edge (VERDICTS l.16, l.17).

### 2. One lit assembly with real heights
- **Do:** put every still part in one `Scene`, each `Part` at its true `z`, so that the parts shade and mirror each other. Give
  the deepest parts a darker metal. Crystals stay in their own glass scene (`blender-hero-assets`).
- **Value:** px over the floor: springs 1, gap wheels 2, number ring 8 to 13, bridge 8 to 13, rev ring 12 to 18, tabs 16 to
  21, housing face 31 (RECIPE l.1031, l.1427 to 1607). Near wheels [.46, .468, .49], deep ones [.22, .225, .24] (l.851).
- **Moving parts** are sprites, so the kit draws their shadow (`Painter::shadow`; offset and blur in `instrument-motion` section
  4), never an even black outline: in 9492 the bridge is .030 beside the hand and .051 five px away.
- **See:** each raised part darkens the face to its lower right, for about 1.28 px per px of height (hero key, computed).

### 3. Something bright to mirror, in shapes that end
- **Do:** metal shows only what stands round it. Add four large soft lights round the plate for the rims, and keep the hard
  key and the two thin strips of `Rig::hero` for the glints.
- **Value:** `sc.rig.lights.push(Light::soft(name, az, 30.0, span * 2.2, span * 1.3, 0.30))` at azimuth -90, 0, 90 and 180
  (RECIPE l.978; `span` is the frame's longer side). Without it "the pods' rims fell to black". `Rig::film` has all of it.
- **Angles (computed):** from straight above, a face tilted t degrees mirrors elevation 90 - 2t: 26 the key, 36 and 38 the two
  strips, 22 to 38 the surround, on every side. The 45 degree chamfers of `BezelSpec` mirror the horizon, where only the dim
  HDRI stands, and just their thin fillets catch a light: roll the edge, or cut it at about 30 degrees with `Part::lathe`.
- **Flat faces** mirror only what stands straight above them: in `Rig::hero` one even box, so one value, a grey card (Pagani
  v6.1, VERDICTS l.37). Crown them: the housing rises 4 px over its outer 30 px (RECIPE l.1031): `Plate::domed(3.6, 26.0)`, with a
  ring that swells 4 px round each pod (`EdgeSpec::raised`). And keep them slim: the film has 12 to 27 px of metal between
  two openings; on webs of 60 px the same edges look inflated (`Outline::pocket` cuts windows that follow the dials). And set `Scene::eye`: each spot of a flat face then mirrors the room as the driver's eye would see
  it. Under a flat clear coat dim the sky boxes and the HDRI, or they leave a veil of .063 (UPDATES l.78).
- **See:** you can name the light's shape in a polished edge or a stone, and each highlight fades or ends on the part.

### 4. Edges with a lip, a ledge, a land and a wall
- **Do:** build each rim and opening the way a machine leaves it, not as one bevel with an even line.
- **Value:** opening, 10 px wide: rolls down 6 px over 52 %, dark ledge from 50 to 78 %, land up 1.6 px from 76 to 88 %, then a
  black wall (RECIPE l.1055 to 1085). Lip and land are the body's own satin (.30), the ledge `brushed` [.16, .165, .18] at .34,
  the wall `matte` [.012, .012, .014]. Only bridge, carrier, tick ring and hub have a polished edge (.15).
- **Main dial:** one line, not two: the face rolls over 2 to 3 px, bright up to the corner, and drops into black
  (`EdgeSpec::rolled(3.0)`; measured on the still). Lip, ledge and land belong to the windows and the pods.
- **asset-forge:** `Plate` cuts these edges into any outline and `Rim` turns them on a lathe: `EdgeSpec::opening` for a milled
  hole and for the lip round a dial, `railed` for a housing's outer border, `rolled` for a frame that lies flush, `swell` for a
  rim that rises out of the face. A wide soft roll reads as plastic: the film's bright line is 2 to 3 px at 1:1.
  `Part::extrude` has one round bevel and one material: for glass and tabs, not for an edge that should gleam.
- **Mesh step:** .35 px at cut edges. At .6 px "these edges came out beaded" (l.1059); the bridge, at 1 px, has saw teeth.
- **See at 3x:** four tones from lip to wall, bright on the lit side and dark on the other.

### 5. Another finish on each neighbour
- **Do:** let touching parts differ in finish and roughness, not only in colour. Give every variant its own `.named("..")`: a
  `Scene` keeps only the first material of a name, so an unnamed second `spun(..)` renders as the first.
- **Value:** from the outside in: beaded housing .30, spun number ring .42, spun tick ring .36 with a polished lip at .15, spun
  rev ring .24, brushed bridge .38, spun hub .20.
- **See:** crop the middle of each part without its edges. The grain alone tells them apart and frays the highlight's border.

### 6. Stones and lamps that belong to the scene
- **Do:** a stone is a smooth dome under a clear coat. It mirrors the rig, glows in its own colour and lights the metal round it.
- **Value:** radius 7.8 px, height .62 of the radius, glow 3.2, in a dark seat (SCENE l.956 to 1025; settings.md section 6).
- **asset-forge:** `Part::dome` with `mat::jewel([0.42, 0.004, 0.022], glow, 7.8).set("emit", json!([1.0, 0.006, 0.005]))`;
  without `emit` it glows white. A beauty render keeps every emitter lit, so render the plate with glow 0 and the light in a
  second scene, and draw that scene's `emission.png` over the plate with `BlendMode::Add`. `Metals::stone` is the stone flush in
  the metal (a ring of metal round it reads as noise at this size), `LensSpec` a lamp behind glass, `Scene::light_pass` the second scene, and `channel` parts the lamps into groups.
- **See:** panes in the stone, and its colour on the nearest polished edge.

### 7. Smaller gains
- **Two lobes** on ceramic and lacquer: base at .40 under a coat of 1 at .05 (RECIPE l.703), a broad glow with a small sharp
  glint in it. Coat roughness does not blur the base: for a frosted look roughen the base (UPDATES l.79).
- **Forged carbon:** `mat::forged` with an unlit layout and a fibre `direction` map, so that each flake flashes on its own
  (RECIPE l.717). Real gloss carbon measures p95 over median 8.2, matte 3.7 (UPDATES l.74).
- **Heat colour:** one colour per part, from warm to cool (burnt titanium, section 3). LIBRARY GAP: `film_nm` works on glass only.
- **Moving light:** crossfade the three keys (`Scene::swing`, on by default) by the `VirtualLight` azimuth; no glint shows twice.
- **Double size:** `.scaled(2.0)` on the `Frame`, then `img::box_down(&im, 2)`: gate A8 asks for it, the eye gains little.

## 3. Materials

From RECIPE l.696 to 912; more in settings.md sections 1 and 2. Metallic is 1 unless the row says so. Keys for `.set(..)`: `aniso`,
`coat`, `coat_rough`, `metallic`, `grain` (on `spun`, `sunray` and `brushed` under 2 px counts as 2). Add `.set("across", true)` to
these three: a real turned ring shines in line with the lamp, not a quarter turn off. `hero::film::Metals` has the whole table,
every metal under a name of its own: `Metals::black_titanium()`, `rose_gold()` and so on.

| Material | Builder | Colour | Roughness | Coat, its roughness | Anisotropy | Texture | Polished edge at .15 (bridge, carrier, hub) |
|---|---|---|---|---|---|---|---|
| Natural aluminium | `machined_alu` | [.84, .88, .95] | .30 | none | none | bead 1.2 | `metal::ALUMINIUM` |
| Black titanium | `machined_alu` | [.085, .086, .096] | .36 | none | none | bead 1.2 | [.24, .24, .265] |
| Burnt titanium | `machined_alu` | [.52, .36, .21]; rings [.17, .20, .40] | .30; rings .28 | none | none | bead 1.2 | [.30, .36, .72] |
| Rose gold | `machined_alu` | [.80, .45, .33] | .30 | none | none | bead 1.2 | [.96, .60, .45] |
| White ceramic, metallic .55 | `machined_alu` | [.95, .94, .91] | .40 | 1 at .05 | none | bead 1.2 | [.98, .72, .36] |
| Forged carbon, metallic in the fibre only | `forged(layout, 900.0)` | `dark` .0025, `light` .26 | .42 | 1 at .10 | .55 | layout, direction map | [.40, .40, .42] |
| Spun metal, bright and dark | `spun` | [.50, .51, .53]; [.085, .086, .092] | .24; .42 | none | .9 | rings, 2 px | a lip ring of its own |
| Radially brushed bridge | `sunray` | [.342, .3465, .36] | .38 | none | .45 | rays, 2 px | `metal::ALUMINIUM` |

## 4. Lens, camera and finishing: what a flat plate does not take from the film

| Film | On a flat 4K plate |
|---|---|
| Lens: 85 mm on a 36 mm gate, tilted 22 to 34 degrees, f/4.5 | Orthographic and sharp all over, so that it fits `ImagePaint` and the live data: crown flat faces instead (step 3) |
| Samples: up to 40, adaptive, 4 bounces, no caustics | Rendered once: keep the library's 256 or more, its bounces and its caustics |
| AgX on the material balls, 2D relight on the finish stills, 1.31 times enlargement on the gear train | None: they shift colour or add no detail. View Standard, 16-bit straight alpha |

## 5. What stays out of a live dash

- **Film brightness.** What does not change stays at or under .20 (`docs/DESIGN_BAR.md`). Baked highlights reach at most .35,
  each glint's own p95 at most .20, on all three keys and every sprite (UPDATES l.121, l.159). Step 1 names the one exception.
- **Burn-in.** No bright ring or outline that never changes: run VR `static` over the four states and sequence frames 10 to 59.
  A lit chamfer counts as static; needles and lit stages do not.
- **Metal that hides the data.** Keep it dark under hands and numerals. The Bugatti's bridge sits at .10 to .12 so that its
  white hands stand off by 4.5 to 1 (RECIPE l.795).
- **In a plate:** depth of field, motion blur, vignette, bloom, film grain, a lamp baked as lit, or perspective, unless the
  whole dash is a perspective scene (Lead · Design, 2026-12-22, `D:\FH6\orchestrators\mail\TreadSeismograph.md`).

## 6. Checklist, before a plate goes to Tools · Asset check

Answer yes or no at 1:1 (FG7 and FG8 at 3x), with the crop or the number. The answers and the path of the FG1 sheet go into
the plate's row in `D:\FH6\orchestrators\asset-check\INBOX.md`: a row without them waits. Fix each no, for a hardware gap holds
the merge (the shared rules, section 2); where the real part itself says no, show its photo.

- **FG1** Do a film crop, a photo of the real material and our runtime crop stand side by side at one scale on a posted sheet?
- **FG2** Has every visible part the colour of its real metal, and do the exposure and a knee hold the caps, not a darker colour?
- **FG3** Is the middle of every metal part lit (over .002, VR `probe`), and is each black area named: a well, a screen or live data?
- **FG4** Does the light change across every large face, near the film's 2.3 to 3.5 times from p5 to p95, not the Koenigsegg's 1.0?
- **FG5** Were all still parts rendered in one scene, and has every moving part a kit shadow that grows with its height?
- **FG6** Do all touching parts differ in finish or roughness, so that the grain alone tells them apart?
- **FG7** Does every rim and opening show a lip, a ledge or land and a wall, and are a rim's brightest 10 degrees 7 times its darkest (4 by `asset-forge gate --rim`)?
- **FG8** Are cut edges and thin rings free of steps, beads and breaks, and does the grain read as the material, not foil or tiles?
- **FG9** Can you name the light's shape in a polished edge or stone, and does each highlight fade or end on the part?
- **FG10** Do the highlights roll off without a flat band, and hold the caps on all three keys and on each sprite?
- **FG11** Is the master 16-bit and at least twice its size on screen, with a `box_down` runtime copy?
- **FG12** Is the plate free of everything in the last point of section 5, and do hands and numerals read first once composed?
