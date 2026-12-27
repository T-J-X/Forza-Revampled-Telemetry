# GtrNismoMfd: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| The seven changes to r6 | `penpot-uiux-design`, `automotive-hardware-parity`, `driver-glance-and-motion-audit` | Item 1 of [TASK.md](TASK.md), in `D:\FH6\dashes\gtr_nismo_mfd\boards\r6\src\gtr_board_r6.mjs`. One picture beside `ref_01`, `ref_03` and `ref_11` at one size; no new R0 |
| Parts | `film-grade-hardware`, `blender-hero-assets` | Every still part in one scene. `ref_01` is the bar for ring, hub and wall, `ref_02` for the close view |
| Textures | `comfyui-hero-textures` | One is owed: SDXL failed on the twill (seed 3302), so ask it for a grain, such as the red plate's or the dark dish's |
| Code | `rust-best-practices`, `instrument-motion` | Slot choices are parsed when the config changes; the 20 s histories are fixed ring buffers |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held limiter over 21 frames or more; the 6,000 and the 12,000 rpm car; every MFM page |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run with orch-retro |

## The car in numbers

Measured on `ref_01` on 2026-12-22 unless another photo is named. Px at a tach of 460, from the dial's centre; R is 230; angles clockwise from 12 o'clock; light is linear.

| Part | On the car |
|---|---|
| Scale | 0 at -134.2, 8,000 at +74.1 degrees; 13.02 degrees for 500 rpm; then 25 degrees of empty black to the LCD |
| Ticks | start at 0.885 R. 1,000s: 9 to 5 px wide, in to 0.74 R. 500s: 7 to 4.5 px, to 0.79 R. 250s: 1.7 px, to 0.80 R. The five from 7,000 are red |
| Toothed edge | floor at 169 px, 3 degrees wide; gap at 180 px; walls 2 degrees each; light 0.16 on the floor, 0.008 in the gap |
| Numerals | 27 px high at 0.64 R, all white, also 7 and 8; `RPMx1000` 11 px high at 0.50 R |
| Red plate (`ref_11`) | 0.47 to 0.72 R; #D43639 as photographed |
| Needle | tail 25, tip 195; 9.5 px wide at the tail, 8.5 at the pivot, 7 at 0.41 R, 4.5 at the tip; #FFD90E at the pivot, #FFAE09 at 0.23 R, #FE6926 at 0.68 R, #EC1119 at the tip |
| Hub | polished ring Ø 58, black groove, flat dark cap Ø 42 |
| Tach ring | lip 204 to 208, dark line, land 209 to 230 |
| LCD corner | top edge 26 px under the centre; arc of 74 px round the hub; outer circle 184; left edge from (0, 74) to (-74, 166); #012FCC. The car's speed figure is 35 px high |
| Lamp | three bars and a block, 31 x 36 px, centre 0.42 R at 60 degrees |
| Gear pod, of its radius | LCD to 0.545, black wall to 0.78, lip at 0.80, land to 1.0; figure 0.28 of the diameter; middle bar cut by two slanted joints; unlit A left and M right, each underlined |
| Small pods | 0.41 of the tach; needle pivot about 0.36 of the pod's radius right of its centre (by eye) |
| Boost dial (`ref_03`) | -1 at -121, -0.5 at -59, 0 at 0, 0.5 at +38, 1 at +79, 1.5 at +122 degrees; draw -120, -60, 0, 40, 80 and 120 (R0 of r6) |

## Blender plan

One `Scene` for every still part, at real depths, so that the rings light each other. 2x size, 128 samples, three light keys (l160, l135, l110), float EXR, one exposure for the set, then the knee. The recipe on the branch still renders part by part with its own script; use `Part::lathe` for rings, hubs and walls and `Part::mesh` for the plate, under four `Light::soft` at azimuth -90, 0, 90 and 180, elevation 30. No photo gives a height: ours go on the FG1 sheet.

**The teeth carry the scale.** The pockets stand under this car's ticks, so a plate with its edge baked in is wrong for every car but one. Render the plate without its edge. Draw edge, walls and lit floors live from the tick angles.

| Part, from the bottom up | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| LCD corner | blue LCD under flat glass | the plate's cut throws a soft shadow on it | faint cell grid; `lcd_backlight_mura` is a prebuild of SkylineR34Mfd | live, in the r6 draft | 288 stays 6 px clear |
| Black band, ticks | satin black; white wedges from the lip inward | live; a darker far side gives each wedge a body | none | live, in the r6 draft | the taper shows |
| NISMO red plate | red under white print; woven or plain is open | live edge; a soft sheen from the left | the owed ComfyUI grain | drawn, no plate yet | beside `ref_11`: width, red, dark disc |
| Carbon face (OSD option) | 2x2 twill, flat under lacquer | one tow direction lit, the other nearly black; one broad sheen from the key side, black at the rim | recipe-drawn, 512 px tile, tows 8 px | v3 BACK (sticks), v4 BACK (wicker, 2026-12-22); v7 in the recipe (`f3edf2c4`), not checked yet | on a 52 x 63 px patch p95/p5 about 9 and p75/p25 about 3.4, as `ref_01` |
| Centre dish | plain dark plate, matt | a slow fall of light from the key side | a fine matt grain | prototype | no pattern on the red face |
| Lamp windows | smoked lens, three bars and a block | live: dark, yellow, red | none | live, in the r6 draft | the gaps show |
| Hub | polished ring, black groove, flat dark cap | one thin highlight on the ring | none | prototype. A domed cap is the 2011 car's | lies under the needle |
| Needles | light pipe | glow, so one emission sprite serves every light key; live shadow on the face | none | drawn in one orange | yellow to red; the small two orange |
| Tach ring | turned satin alloy, one broad polished lip of about 5 px | on every key: land at least 0.15 all round, up to 0.75 through the knee in two places, lower left (225 to 250 degrees) and right (110 to 125); the lip is the brightest part (Lead · Design, R0 of r6). Asset check's list of 07:23 has the top at 0.012 to 0.014: quote the R0 in the row | fine turned grain, sd/mean about 0.06 | v3's PASS withdrawn 2026-12-22: near black all round | beside `ref_01` and `ref_11` |
| Gear pod | the same alloy; black wall; LCD at its foot; flat glass | no blue on the wall, no dome, no reflection | as the tach ring | ring as the tach ring; wall not started | the figure lies deeper than the ring |
| Fuel and heat pods | the same alloy, dark faces, needle over the hub | as the tach ring; the marks point at the hub | as the tach ring | prototype | one set with the tach |
| MFM trim | smooth dark chrome, two steps, about 21 px | bright land 0.75 at most | none: the brush lines were wrong | v3's PASS withdrawn 2026-12-22 | beside `ref_09`; the screen sits below it |

## Motion plan

Nothing is in code: every row is a proposal from `instrument-motion`, the design tokens, RESEARCH.md or the manual.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Tach needle | rpm with its rate | token `needle`, 0.070 s, damping 0.75, feed-forward; no lead for 0.15 s after a gear change; rests on the peak at the limiter; never past the data | one emission sprite over the hub, live shadow | proposal |
| Fuel and heat needles | fuel, tyre temperature | token `default`, 0.237 s, damping 0.9. The real fuel needle also stirs under braking and turning ([manual, page 2-7](https://www.manualsdir.com/manuals/192484/nissan-r35-d-2009-gt-r.html?page=84)); no amount is given, so leave it out | sprite | proposal |
| Gear figure | gear | new segments whole on the first frame, old ones dark on the same frame (RESEARCH.md section 7 has a 40 ms fade: two gears would show) | kit, `Seg7Digit::with_segments` | proposal |
| Speed, trip | speed, distance | hysteresis 0.6 on the speed | bitmap figures | proposal |
| Upshift lamp | raw rpm against the live shift point | full on its first frame; yellow from shift point minus 700 x (max rpm / 9,000); red and steady from the shift point | kit | proposal |
| Red teeth, pod ring | rpm over the shift point | full on the first frame, steady; the ring at 60% while `limiter_held` is on (R0 of r6) | kit, bloom | proposal |
| Limiter piece | `on_limiter` | 10 Hz, white-hot, 42 px at most with its glow; dark until then | kit | proposal |
| MFM arcs | boost, torque, G | smoothed over 0.10 s; the figure stays raw. Boost angle: 120 x v below 0, 80 x v above, v in kgf/cm²: -2 psi at -17, 5.6 at +31, 16 at +90 degrees. Figure and numerals in the player's unit, psi with mph | kit | proposal |
| MFM histories | G, pedals | one ring buffer over 20 s, newest at the right; it fills while another page shows | kit | proposal |
| Light on the rings | lateral G | `VirtualLight`, three keys cross-faded in linear light | sprites | to be rendered again |
| Start-up | ignition | no needle sweep until a video of the car shows one | none | open |

## Reuse

- `common::seg7` for the gear figure, `common::needle_dial` for the small pods, `common::VirtualLight`, `common::label` for the logo zone, `fh6_kit::Hysteresis`.
- `TickRing` (`crates/fh6-kit/src/shape.rs`) draws bars of one width: it cannot draw these wedges or pockets. Draw them as polygons from the tick angles.
- `porsche_analog/readout.rs` (held needle): the code, not the look.
- The float EXR path in this recipe: one exposure for all keys, then a soft shoulder with no pile. Other dashes can use it.
- `face_carbon` builds without the 3070 with `--only face_carbon`.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters gtr_nismo_mfd
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters gtr_nismo_mfd build --set gtr_nismo_mfd
cargo run --release -p preview-export -- --cluster GtrNismoMfd --out D:\FH6\dashes\gtr_nismo_mfd\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\GtrNismoMfd\held_sequence --frames 45-71
```

## Gaps

- No toothed edge or tapered tick that follows a car's scale, in the kit or the hero library; no bitmap LCD figures; no preset for a bright surround.
- No sharp close-up of the NISMO red tach is on file: `ref_11` is 585 px wide. The r6 generator names a 5,000 px cabin photo of 2014 (`n15`) that is not in the references folder yet.
