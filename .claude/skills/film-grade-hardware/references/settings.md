# Film-grade hardware: settings and sources

Every value was read on 2026-12-21 from the file named beside it and checked again on 2026-12-22. "Measured" and
"computed" mark values worked out from those files. The short names (FILM, SCENE, PAIRS, DASH, RECIPE, UPDATES, VERDICTS,
VR, the shared rules) are those of `../SKILL.md`. "l." is a line number; RECIPE lines are those of commit ec65a6fa, lines
of living files such as UPDATES those of 2026-12-21. WIP is the same recipe at commit 2373af0c, unfinished work of
2026-12-22 on the same branch. Colours are linear RGB. A px is a local 4K px.

## 1. The plate, part by part (RECIPE)

Metallic is 1 and there is no coat unless the row says so. Heights are px over the movement floor.

| Part | Builder and colour | Roughness | Finish keys | Height | Lines |
|---|---|---|---|---|---|
| Housing | `machined_alu` [.84, .88, .95] | .30 | bead, grain 1.2 | 22 at the border, 31 on the face, 36 on the pod rims (computed) | 724, 1031 |
| Polished edges | `polished(metal::ALUMINIUM)` | .15 | none | on the bridge, left carrier, right bridge, tick ring's lip and hub; the housing's lips and lands are its own satin | 769 |
| Ledge in shade | `brushed` [.16, .165, .18] | .34 | linear, anisotropy .85, grain .8 | in every opening | 783 |
| Walls | `matte` [.012, .012, .014] | .75 | metallic 0 | down to -10 | 792 |
| Number ring | `spun` [.085, .086, .092] | .42 | anisotropy .9, grain .8 | 8 to 13 | 809, 1430 |
| Tick ring | `spun` [.16, .165, .175] | .36 | anisotropy .9, grain .8 | 6 to 10 | 819, 1440 |
| Springs | `polished` [.22, .225, .24] | .36 | none | 1 to 2.8 | 851, 1511 |
| Gap wheels | `polished` [.46, .468, .49], every second one [.22, .225, .24] | .32 and .36 | none | 2 to 4.2 | 851, 1492 |
| X bridge | `sunray` [.342, .3465, .36] | .38 | anisotropy .45, grain .5 | 8 to 13.4 | 797, 1548 |
| Rev ring | `spun` [.50, .51, .53] | .24 | anisotropy .9, grain .8 | 12 to 18 | 805, 1576 |
| Inner bezel, round top | as the rev ring | .24 | as the rev ring | 14 to 22 | 1585 |
| Screwed tabs, screws | `machined_alu` [.50, .508, .525] | .34 | bead, grain 1.2 | 16 to 21 | 823, 1558 |
| Hub | `spun(metal::STEEL)` | .20 | anisotropy .9, grain .8 | 14 to 16.5 | 865, 1600 |
| Left carrier | `spun` [.42, .428, .445] | .40 | anisotropy .9, grain .8 | 11.5 to 14.5 | 830, 1635 |
| Right bridge | `machined_alu` [.17, .20, .225] | .36 | bead, grain 1.2 | 7 to 13 | 870, 1756 |
| Engraved letters | `matte` [.010, .010, .012], `spec` .2 | .75 | metallic 0 | cut 2.4 deep | 834, 1635 |
| Raised letters | hand steel | .34 | bead, grain 1.2 | 13.2 to 14.9 | 843, 1719 |
| Hand steel | `machined_alu` [.88, .90, .94] | .34 | bead, grain 1.2 | sprite | 843 |
| Hand inlay | `enamel` [.80, .84, .90] | .30 | metallic 0, coat 1 at .04 | sprite | 838 |
| Gear train | `spun` [.30, .312, .335] | .27 | anisotropy .9, grain .8 | sprite | 911 |
| Wells, movement floor | `emissive([0, 0, 0], 0)` | none | unlit black | 0 | 861, 906 |

The comment on the wells (l.907) gives the reason for unlit black there: a glossy coat mirrors the studio softbox and
reads mid-grey. On `brushed`, `spun` and `sunray` the library takes at least 2 px for the grain, so the .8 and .5 above
act as 2; the bead's grain counts as given (`tools/asset-forge/src/hero/bpy.rs` l.103, l.138).

## 2. The finishes (RECIPE l.696 to 789)

| Finish | Body, roughness | Coat, its roughness | Rings, roughness | Polished edge at .15 | Movement metal times (l.730) |
|---|---|---|---|---|---|
| Natural aluminium | [.84, .88, .95], .30 | none | as the body | [.913, .922, .924] | 1 |
| Black titanium | [.085, .086, .096], .36 | none | as the body | [.24, .24, .265] | .66, .67, .71 |
| Rose gold | [.80, .45, .33], .30 | none | as the body | [.96, .60, .45] | 1.38, .90, .72 |
| Burnt titanium | [.52, .36, .21], .30 | none | [.17, .20, .40], .28 | [.30, .36, .72] | 1.16, .98, .78 |
| White ceramic | [.95, .94, .91], .40, metallic .55 | 1 at .05 | [.93, .66, .30], .28 | [.98, .72, .36] | 1.62, 1.00, .40 |
| Forged carbon | layout and direction map, tile 900 px, `dark` .0025, `light` .26, `aniso` .55, .42 | 1 at .10 | [.13, .13, .14], .32 | [.40, .40, .42] | .80, .80, .82 |
| Obsidian | texture, tile 700 px, `dark` .002, `light` .022, `sparkle` .4, .42 | 1 at .03 | as the body | [.12, .12, .135] | 1 |

Number rings: [.040, .075, .190] on rose gold and [.105, .060, .150] on burnt titanium (l.812). Where the rims have
their own metal, a joint 1.3 px deep parts them from the body (l.1025 to 1030). The carbon maps are
`D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_layout.png` and `_direction.png` (l.164).

WIP has dropped the housing's bead for plain `polished` at the same roughness: "under a narrow light it read as cast grit"
(WIP l.1210). Under the film's broad lights the bead stays.

## 3. Edges and mesh steps (RECIPE)

- Opening, across a band about 10 px wide on its outer side and 4 to 5 px beside the dial (l.1055 to 1085): rolls down
  6 px over the first 52 %, dark ledge from 50 to 78 %, land up 1.6 px from 76 to 88 %, down 3 px from 90 to 100 %, then
  a wall to -10 px.
- Outer border rolled over 7 px, a rail 2 px high, a groove 2.2 px deep at 7 px in, a 1.4 px chamfer into the main dial,
  a swell 8 px high round each pod (l.1017 to 1031).
- Mesh step: letters .2 px (l.1710), openings .35, left carrier .4 (l.1617), housing .6 (l.1034), brackets .8 (l.483),
  bridge and rolled bezels 1.0 (l.448, l.460).
- Library defaults: `BezelSpec::ring(r_in, width)` gives height .55, drop .4, inner chamfer .28 and outer chamfer .18 of
  the width, both cut at 45 degrees, with every corner rolled over .04 of the width, .6 px at least
  (`tools/asset-forge/src/hero/geom.rs` l.200 to 210).

## 4. Lights

`s` is the longer side of the frame in px (1440 for the cockpit envelope). Rows 1 to 6 are `Rig::hero`
(`tools/asset-forge/src/hero/rig.rs` l.124); row 7 is RECIPE l.978.

| Light | Azimuth | Elevation | Distance | Size | Power | Tint |
|---|---|---|---|---|---|---|
| Key | -135 | 38 | 2.2 s | .35 s | 1.6 | 1, .97, .92 |
| Sky | -115 | 76 | 2.0 s | 1.6 s | .14 | none |
| Second sky | 45 | 64 | 2.2 s | .6 s | .06 | .9, .95, 1 |
| Rim strip | 45 | 14 | 1.8 s | 1.4 s by .08 s | 1.2 | .85, .93, 1 |
| Kick strip | -40 | 18 | 1.8 s | 1.0 s by .08 s | .6 | 1, .9, .8 |
| `studio.exr` | turns with the key | none | none | none | .08 | none |
| Surround, four | -90, 0, 90, 180 | 30 | 2.2 s | 1.3 s | .30 each | none |

- The film moves every light to 2.2 times its distance and makes it 2.2 times as large (SCENE l.978). Power as the
  library counts it stays the same, and so does the size of a highlight; the light is more even over a wide cluster
  (computed from the geometry, not tested as an A/B).
- Mirror angles in the straight-down view (computed): a face tilted t degrees mirrors elevation 90 - 2t. That is 7 for
  the sky, 13 for the second sky, 26 for the key, 30 for the middle of the surround, 36 for the kick strip, 38 for the
  rim strip. A surround box reaches from 13.5 to 46.5 degrees of elevation, so it fills tilts of 22 to 38. A 45 degree
  chamfer mirrors the horizon.
- A flat face mirrors only what stands straight above it (`rig.rs` l.13). In `Rig::hero` that is the first sky box, over
  97 % of the cockpit envelope (computed). Two ways to give it more than one value:
  - `sc.eye = Some([0.0, -40.0, 1300.0])` (WIP l.1629; the option is in the hero library of that commit, not on `main`):
    each normal leans by about half the angle at which an eye 1300 px over the plate would see that spot, so a flat face
    720 px out mirrors 59 degrees of elevation instead of 90 (computed). Its author: "A parallel camera alone shows it as
    one flat grey" (WIP l.1628). The clear coat needs the same lean; Tools · Blender has the fix (`mail\BugattiTourbillon.md`
    in `D:\FH6\orchestrators\`, 2026-12-22 09:32).
  - A `Light::strip` at 70 to 85 degrees of elevation: its band lies distance x cos(elevation) from the rig's target
    toward its azimuth, long side across that line (computed from `Light::place` and `area_light`, not tried).
- The shadow of a part h px above a surface lands h / tan(38) = 1.28 h px away from the hero key (computed).
- The film's material balls (`Z:\ShowcaseV1\output\candidates\A03\r05\capture.py`, `native\settings.json`; in Blender
  units, ball radius 1.75): key 5.2 by 22 on an orbit of 30, a companion strip 1.7 by 19 that follows 19 degrees
  behind, a sky 36 by 24, a cool strip 3.5 by 21 on the left, a warm strip 4 by 19 on the right, a soft box 30 by 28
  behind, and a neutral grey added to the environment only.
- In progress on the Bugatti: WIP fits the lamps to a photo of the real car. It renders the casting under each lamp alone
  (`build_lamps`, WIP l.3100) and then sets each lamp's brightness (`CABIN`, l.1541). `DASH\renders\P4_light_fit2_test.png`
  shows the result beside the photo; its chat counts a match of .90 (`DASH\POSTS.md`, 2026-12-22 09:35), not checked here.
- Stale in `blender-hero-assets`: key power 2.6 (l.83; the code has 1.6), sunray roughness .22 (l.104; .17), 384 samples
  (l.138; the default is 256) and exposure 0 (l.139). The code and this page hold.

## 5. Grade and caps

- Plate: exposure -3 stops (RECIPE l.156), then in linear light times 8 and times .38 (l.169), knee .45, ceiling .70
  (l.176). Light over 1.6 at 0 stops turns into a streak, fully at 3.2, with knee .55, ceiling .75, scale .5 (l.172 to
  180). RGB is scaled by one factor, so the hue holds (`balance_plate`, l.2319).
- Knee: `out = knee + (cap - knee) * (1 - exp(-(y - knee) / (cap - knee)))` above the knee, `out = y` below it.
- Film: the -3 stop render as it is (`FILM\pipeline\production.md` l.21). The housing round the main dial has a median of
  .074 in al-0900 and .238 on the live Bugatti (measured).
- Static parts at or under .20 (`docs/DESIGN_BAR.md`, "Zero static burn-in rings"). Baked static highlights at most .35,
  each glint's own p95 at or under .20, on every light key and on every sprite (UPDATES l.121, l.159). Roll off from .12 to
  .15 with the body's p95 at .03 to .10 (l.160).
- Brighter terms, for a part that copies a named photo of real hardware or print, on any dash, once the board's R0 says yes
  (the shared rules, section 8; Lead · Design, 2026-12-22): metal has a base of at most .30, highlights reach at most .75
  through a knee, print stands at one constant level of at most .75, and Face light, pixel orbit and idle dim are on. An
  invented part keeps the caps.

What the exposure and the knee leave of a bright rim (measured). The rim is the lip where the housing meets the main dial, at
1440x560: the highest value within 2.5 px of the lip, medians over 10 degrees. "Times" is the brightest over the darkest, p95
is the lip's own, the body is the housing beside it, "over body" is the brightest over the body. The film is al-0900, reduced
first. Ours is `DASH\masters\hero_bugatti_plate_cockpit\beauty_0.png` to `_2.png`, the three keys at -3 stops before any grade
(plate round 21, written 2026-12-21 22:24 PST, SHA-256 86d26610, 16cdb722, 1ed4d5cf).

| Stops | Knee, ceiling | Film: times | p95 | body | over body | Ours: times | p95 | body | over body |
|---|---|---|---|---|---|---|---|---|---|
| -3 | none | 12.6 | .54 | .074 | 8.4 | 10.1, 16.9, 9.5 | .57, .68, .68 | .07 | 9.6, 11.9, 9.2 |
| -3 | .45, .75 | 11.5 | .52 | .074 | 7.6 | 8.7, 13.3, 8.2 | .53, .59, .59 | .07 | 8.3, 9.3, 8.0 |
| -3 | .12, .35 | 6.4 | .31 | .074 | 4.3 | 4.7, 6.9, 4.5 | .31, .32, .32 | .07 | 4.5, 4.8, 4.3 |
| -4 | .12, .35 | 9.9 | .23 | .037 | 6.6 | 7.5, 11.5, 7.1 | .23, .26, .26 | .036 | 7.1, 8.1, 6.9 |
| -4 | .10, .195 | 7.3 | .18 | .037 | 4.9 | 5.3, 7.8, 5.1 | .18, .18, .18 | .036 | 5.1, 5.5, 4.9 |
| -4.5 | .12, .35 | 11.3 | .18 | .026 | 7.5 | 8.6, 13.8, 8.3 | .18, .21, .21 | .025 | 8.3, 9.7, 8.0 |
| -4.75 | .12, .35 | 11.9 | .16 | .022 | 7.9 | 9.2, 14.7, 8.7 | .16, .19, .19 | .021 | 8.8, 10.3, 8.5 |
| our plate after its grade | l.2319 | | | | | 3.3, 4.8, 3.1 | .66, .69, .67 | .22 | 3.1, 3.3, 3.0 |

- The rows under -3 stops are finished 16-bit pictures made darker, not new renders. What clips at 1.0 at -3 stops would come
  out a little brighter in a real one.
- The last row is the same plate as committed in 2373af0c: the grade lifts the middle tones about 3 times under a ceiling of
  .70 to .75. The live Bugatti (`DASH\renders\code_v2.9c\02_mid_cruise.png`) keeps 2.8 times, p95 .64, body .24.
- Dark metal falls with the exposure too: at -4.5 stops the film's bridge arm goes from .027 to .010 and its black titanium
  from .008 to .003 (computed), close to the .002 that FG3 asks for.
- The 7 in step 1 and FG7 is a line of this page, not a ruling: over the 4.6 to 7 that passed on the body of T.50's bezel
  (v3.7, VERDICTS l.17), under the film's 12. The bezel that went back had 2.6 to 3.5, against about 12 on its board (l.16).

Dark metal keeps its values at -3 stops, only its glints are lowered (measured, no numerals in the regions):

| Region | As rendered: median, p95, p99 | Knee .12, ceiling .35 | Knee .10, ceiling .195 |
|---|---|---|---|
| al-0900, 1650,500,480,460 | .031, .165, .508 | .031, .161, .307 | .031, .147, .194 |
| 9492, 1500,700,1000,700 | .030, .143, .297 | .030, .141, .243 | .030, .134, .183 |

## 6. Stones

- Film ruby (SCENE l.956 to 1025): a sphere of radius 7.8 or 5.4 px pressed to .62 of its height, base [.42, .004, .022],
  roughness .03, IOR 1.76, coat 1 at 0, glow [1, .006, .005] at strength 3.2, no transmission.
- `mat::jewel` fixes roughness .02, subsurface .5 and a centre 2.2 times as bright as `glow` over about .55 of `radius`,
  and glows white unless `emit` is set (`tools/asset-forge/src/hero/bpy.rs`, `mat_jewel` and `glow_strength`).
- `beauty_N.png` keeps every emitter lit (the same file). So render the plate with its lamps dark, and take the light as the
  `emission.png` of a second scene (RECIPE l.1398, l.2551 to 2564).

## 7. Cameras of the stills

All are Blender units on a 36 mm gate. The plate itself is orthographic.

| Shot | Distance | Tilt | Azimuth | Lens, stop | Source |
|---|---|---|---|---|---|
| Orbit | focus 8.2 to 7.8 | 22 to 34 | -8.75 to +12.75 | 85 mm, f/4.5 | `FILM\pipeline\production.md` |
| Straight down | 31 | 0 | 0 | 85 mm, f/32 | SCENE l.1043 |
| Rubies | 8.2 | 22 | -10 | 85 mm, f/4.5 | `DASH\film\edit\macro_full.json` |
| Gears | 7.8 | 34 | 14 | 85 mm, f/4.5 | same |
| Engraving | 8.0 | 38 | -8 | 85 mm, f/4.5 | same |
| Exploded view | 70 to 56 | 58 to 50 | -34 to 34 | f/3.2 | `DASH\film\edit\macro_extra.json` |

From straight above, the 85 mm lens turns the mirror angle of a flat face by up to 12 degrees between the middle of the
picture and its side (atan(18 / 85), computed). In the orthographic plate it does not turn at all, unless `eye` is set
(section 4).

## 8. Sampling, time and memory

| Setting | Film (SCENE l.1026 to 1028, `production.md`) | asset-forge (`mod.rs`, `bpy.rs`) |
|---|---|---|
| Samples | up to 40, adaptive, threshold .04 | 256, fixed |
| Bounces, indirect clamp, caustics | 4, 10, off | 16, 20, on |
| Denoise, view | OptiX, Standard | OptiX, Standard |
| Time | 21.8 s a picture on average at 3840x2160 | 2880x1120 at 192 samples about 3.3 s (`D:\FH6\orchestrators\tools\BLENDER.md`, "Limits") |
| Memory | graphics memory never under 1,271 MiB free; the first run stopped when 29 MiB of system RAM were left | 3840x2160 glass at 128 samples peaks near 4 GB (the same section) |

Finishing: AgX (Medium High Contrast, at -3 stops) only on the material balls (`capture.py` l.40, see section 4). The six
finish stills had their light moved in 2D: carbon, aluminium and both titaniums in `FILM\materials\MATERIALS.md` (with a crop
of up to 1.124 times, l.25), rose gold in `FILM\finishes\production.md`, ceramic in `FILM\ceramic\production.md`. The gear train
shot is enlarged up to 1.31 times (`FILM\r05G\mechanism\production.md` l.13).

## 9. The light each finish needs (`FILM\materials\MATERIALS.md`, `surface.py` l.53; `FILM\r05G\optics\Ceramic.md`)

The number is the blur of the reflection in 3840x2160 pixels: a rougher finish spreads the light more.

| Finish | Blur | Light |
|---|---|---|
| Forged carbon | 5.4 | a raking light that reaches flakes of different directions one after the other |
| Natural aluminium | 10.5 | one broad strip that travels over the grain without a break |
| Black titanium | 3.8 | a narrow line on the edge; the body goes dark |
| Burnt titanium | 7.5 | a warm shoulder that gives way to a softer, cooler strip |
| White ceramic | none given | one lamp, seen twice: a wide soft patch in the base and sharp panes in the coat |

## 10. Measured tone (VR `probe --straight`)

| Image | Region | p5 | Median | p95 | Highest | Lit of covered |
|---|---|---|---|---|---|---|
| Film 9492 | whole, `0,0,3840,2160` | .000 | .022 | .215 | 1.0 | 80 % |
| Film 9492, hub, no numerals | 1500,700,1000,700 | .000 | .030 | .143 | 1.0 | 76 % |
| Film 9492, bridge arm | 1620,1330,130,118 | .0240 | .0274 | .0546 | .382 | 100 % |
| Film al-0900, movement | 1650,500,480,460 | .000 | .031 | .165 | 1.0 | 71 % |
| Film al-0900, housing | 2700,520,100,60 | .0508 | .0719 | .0798 | .886 | 100 % |
| Film, black titanium, housing (`PAIRS\cc15a\arch-r93\black_titanium\1194.png`) | 2700,520,100,60 | .0064 | .0081 | .0092 | .066 | 100 % |
| Film al-0900 | whole | | | | 1.0 | 82 % |
| Bugatti plate as committed at ec65a6fa | whole | | | | .723 | 80 % |
| T.50 plate master | whole | | | | 1.0 | 20 % |
| T.50 wing face | 500,520,340,10 | .0075 | .0080 | .0081 | .0085 | 99 % |
| T.50 pod ring | 926,480,34,120 | .0012 | .0075 | .0160 | .030 | 90 % |
| Koenigsegg frame master | whole | | | | 1.0 | 20 % |
| Koenigsegg frame, top face | 200,232,560,26 | .0284 | .0284 | .0287 | .0287 | 100 % |

The tool counts uncovered pixels in its percentiles, so percentiles of a whole plate with clear areas are left out. "Lit" is
luminance over .002. The lit share of a whole plate is no test: 71 % of T.50's covered area is dial face and screens, and 70 %
of the Koenigsegg sprite is its screen recess (measured). Probe one part at a time.

Also measured:

- How much one face changes, p95 over p5. The housing ring 216 to 221 px round the main dial, at 1440x560: .038 to .133 in
  al-0900 (3.5 times), .0052 to .0165 in black titanium (3.2), .031 to .130 on our ungraded master (4.3). The bridge arm in
  9492 has 2.3, the Koenigsegg frame's top face 1.0.
- Layers in al-0900: the inner bezel stands 8.6 px over the bridge and shades only its upper left arm, .026 beside the bezel
  and .042 about 10 px on (1.28 x 8.6 = 11). In 9492 the bridge is .030 beside the hand and .051 about 5 px away.
- The Koenigsegg frame, lit by the plain `Rig::hero`: its edge line has medians of .109 (top), .256 (left, the key's side),
  .076 (right) and .074 (bottom), with a streak of .54 on the left shoulder. About 70 % of its 24 px rounded shoulder is at or
  under .002.
- Our dark materials: T.50 `matte` [.002, .0021, .0024], roughness .6, IOR 1.15 (`t50_floodlit.rs` l.388 at c4d06ffa);
  Koenigsegg `polished` [.04, .041, .045], roughness .1 (`koenigsegg_gyro.rs` l.102 at 3657a49c).
- The film's aluminium plate and the dash's correlate .98 at 1440x560.
- A plate rendered at 2 times and reduced has 3 to 9 % more fine detail than one rendered at 1 time, by the filter used to
  measure it, and 7 to 17 % more on the housing. A8 asks for a master at 2 times or more (the shared rules, section 3).

## 11. Commands

```
VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
"$VR" probe <plate.png> --straight --region X,Y,W,H
"$VR" crop <plate.png> --straight --region X,Y,W,H --zoom 3 --out <file.png>
"$VR" sheet "<film.png>@X,Y,W,H" "<photo.png>@X,Y,W,H" "<ours.png>@X,Y,W,H" --labels "film|photo|ours" --straight --out <file.png>
"$VR" static 01_idle.png 02_mid_cruise.png 03_redline_strobe.png 04_drift_braking.png sequence --out <file.png>
```

Masters and runtime plates are straight alpha, so they need `--straight`; kit renders do not. It holds for the whole sheet.
On a 3840x2160 image without `--region` the tool reads only the cockpit envelope. `sequence` is the folder of frames that
`preview-export` writes; the shared rules (section 8) ask for 7 states or more, or live digits count as static.

The rim test of step 1 and FG7. INNER and OUTER are the radii on either side of the lip, ROWS is OUTER - INNER:

```
"$VR" unwrap <render.png> --straight --center CX,CY --radius INNER,OUTER --ppd 10 --out strip.png
for i in $(seq 0 35); do "$VR" probe strip.png --region $((i*100)),0,100,ROWS; done \
  | grep -o "p95 [0-9.]*" | sort -k2 -n | sed -n '1p;$p'
```

The strip has 36 pieces of 10 degrees; the angle scale stands under the rim's rows. The loop prints the lowest and the highest
p95, and their ratio is "times". It takes about 70 s, so run it in the background. By this test the film has 11.6 (al-0900
reduced to 1440x560, centre 720,243.4, radii 210.5 and 215.5), our ungraded `beauty_0.png` 9.3 and the same plate after its
grade 3.1 (same centre and radii), and the live Bugatti 2.6 (centre 1920,1759, radii 211 and 217, without `--straight`).

## 12. LIBRARY GAPS (for the owner of `tools/asset-forge/src/hero/`)

Closed on 2026-12-22: 1 (`img::cap_highlights`, `Ship::film`), 2 (`Scene::eye`), 3 (`across`), 4 and 5 (`hero/edge.rs`,
`geom::cast`, `hero/lettering.rs`), 6 (`Rig::film`), 8 (`Scene::shadow_pass`, `channel` with `img::split_groups`) and 12 (the
gate). The list stays for the reasons in it.

1. No knee on `main`. `img::cap_highlights(&mut im, knee, cap)` is in commit 2e3b1a14, among others on
   `claude/orch-hypercar-aefcbe`. It uses only `srgb_decode` and `srgb_encode`, both public on `main`, so it can be copied into
   a recipe. `balance_plate` is in RECIPE only.
2. Flat faces mirror one spot of the room. `Scene.eye` mends it (WIP, `eye_lean` in `hero/bpy.rs`); it comes with
   BugattiTourbillon's branch. See section 4.
3. `brushed`, `sunray` and `spun` stretch the highlight along the grooves; real grooves spread it across, so a turned ring
   shines in line with the lamp. `.set("across", true)` turns it: draft PR 189, off by default, because finished plates were
   lit for the old direction. The film's rings have the old direction too. On 2026-12-22 its side-by-side render was still
   to be done.
4. No sculpted body: `cast` (l.531), `round_over`, `inner_distance`, `tube_ring`, `x_frame`, `toothed_rim` and `Lettering`
   are in RECIPE only. `cast` picks one material per grid cell.
5. `Part::extrude` has one round bevel and one material: no chamfer, ledge or land with its own finish.
6. `Rig` has no preset for the bright surround and no call that scales distance and size together.
7. No heat tint on metal: `film_nm` is read by glass only. SCENE l.913 puts a thin film on metal.
8. No shadow-only pass for a moving part, and one `emission.png` for every lamp together. RECIPE renders three groups in one
   pass, as its red, green and blue (l.110, l.886).
9. The camera has a lens and a tilt, but no stop, focus distance, azimuth or shift. Only stills need them.
10. No round-corner shading, edge wear, dust or smudge layer.
11. Of the Cycles settings a recipe can only set `samples`.
12. asset-forge refuses only a blank or black plate (`plate_stats`). Flat faces, the lit share and plateaus are measured
    with VR.
13. The kit has no normal-map relight, so light moves only between the three baked keys (`docs/kit/README.md`).

## 13. Not confirmed

- The light script of the 1728 px balls in PAIRS. The carbon ball shows a window with a bar and hot spots that
  `capture.py` does not have.
- `skins3d_recipe.py`, which the film's fourth set of finishes used, was not found on the disks that were read.
- Why the bridge has saw teeth in 9492. The step of 1.0 px and the material picked per cell explain it, but no test
  was run.
- The order of the steps, the overhead strip and the exposures of section 5 as new renders: none was rendered.

## 14. Ideas used, in our own words (all MIT)

- [MengTo/Skills](https://github.com/MengTo/Skills): metal is a few bright shapes in a dark room.
- [EL4CTEO/blender-skills](https://github.com/EL4CTEO/blender-skills): fade a strip along the largest reflective part.
- [remi-kailli](https://github.com/remi-kailli/blender-procedural-animation-skill): contacts and reflections before texture.
