# GeodesicWell board R2.6 (2026-12-22)

**R0 PASS from Lead · Design, 2026-12-22 23:32 UTC** (`review_lead-design\FINDINGS.md`): steel wires, the lean as drawn, black ground. The three changes it asked for are drawn and measured here (23:50 UTC): the hood over a light bonnet (point 15), the logo (13), and on the limiter only the lamp flashes (16).

Views: cockpit (1440 x 560), hood (1760 x 400), compact (1200 x 540). 47 frames at 1:1 in `frames\`. The ring, the lens and the ball are traced as objects; everything the kit draws live is vector.

## What changed since R2.2 (passed 2026-12-22 07:48)

1. **The ring is an object.** A turned dark steel hoop with a glass tube in its groove. The lit part of the tube is the rev reading; it grows from the near point to the far point on both sides, as before. Steel clips over the tube are the scale: one every 1000 rpm, every 500 in a car that ends under 6000, every 2000 above 12,000. The last stretch before the limiter is red glass. The limiter's lamp is a glass dome in a steel seat at the far point. A soft fill light reaches the hoop alone, so its unlit half reads as steel and not as a black wire.
2. **The floor is thin steel wires** instead of flat lines. Each wire mirrors the lamps, so a soft gleam lies over the floor and swings with lateral G, by the same 25 degrees as the light on the ball. The wires run out softly at all four edges. The flat lines are drawn beside them (`P2_R26_floor.png`): you choose.
3. **The ball is polished steel.** It mirrors the lamps, the sheet and the lit ring, each where the sums put it.
4. **Ruling 144:** the ball lies at the lowest point of the dent and goes with it. Gear and speed stand still.
5. **Ruling 145:** the hood's eye is at 296 units. The ring keeps at least 12 px to gear and speed in every load up to 3 g (table below).
6. **Ruling 146:** the arms close at most 60 px to the side: 45 px at 1 g, 59 px at 3 g, in all three views. More G shows in the ring's lean.
7. **The lean (your open question):** 6 degrees per g at first, easing toward 12: 4.7 degrees at 1 g, 6.7 at 1.65 g. A choice to be read at a glance, not a copy of a car: the figures I found for real cars are lower, about 2 to 5 degrees per g, and none of them is a printed source.
8. No road ahead and no trail (your ruling of 07:40). The lit bowl is steady. The grey floor gives way where the bowl is lit. The tear is single cut threads with frayed ends.
9. In cruise the lit glass gives at most 0.50 of the screen's light; it rises to full light at the shift.
10. The hood's boost and lap stand 40 px further in.
11. **Rule F:** the shift is a white rim over the dash's own blue, never the car's brand colour.
12. An idle picture for each view: the ring unlit but for a spark at the near point, no boost, no lap.
13. TJX's pearl logo stands in the brand zone, 46 px high (hood 42, compact 62), from `shared\logos\tjx\tjx_dial.png`. Only its light is lowered: its middle at 0.57, its brightest point at 0.75 at most (Lead · Design, 23:32 UTC).
14. No new font, and no letter in a plate.
15. **The hood over a light bonnet** (scrim off): dark only where it helps. A soft pool under the ring alone (0.93 out to 1.2 ring radii, gone at 2.3), and behind each figure its own outline as a soft shade (grown 16 px, labels 28 px, blur 14, 0.97). No hard outline and no grey cloud. BOOST PSI, LAP and MPH stand at 0.30 light in the hood view only. The wires come in as light threads.
16. On the limiter only the lamp flashes, at most 31 x 15 px. The three small glints on the seat hold still.

## What it stands on

- **Over a dimmed car display** (TJX, 21:50 UTC): OLED black over the car's whole display, 1400 x 568 px round the dash, with an end that fades out over 95 px. No frame. `P2_R26_dimmed.png` has it over the Alpine and the Subaru.
- **On the scrim** the cover is the same black: "BlackOled" in `SCRIM_FIT.md`, "glass that floats". On the carbon finish it is the black glass pane of 2c. The floor fades out before either ends.
- **In the hood view** the scrim is off. Over a bright bonnet the dash brings its own soft dark, only where it helps (point 15), and wires that only add light, so they never turn into a black net (`P2_R26_hood_light_bonnet.png`: before and now). Measured there: gear 14.5:1, speed 8.2, boost 6.3, lap 5.5, labels 2.6 to 5.0, the lit ring 3.1.

## Measured

| | Cockpit | Hood | Compact |
|---|---|---|---|
| Smallest gap ring to gear, up to 3 g | 15.6 px | 13.3 px | 14.5 px |
| Smallest gap ring to speed | 13.5 px | 12.5 px | 15.9 px |
| Ring at rest | 399 x 163 px | 359 x 86 px | 399 x 163 px |
| Limiter lamp, lit to dark | 27 x 13 px | 24 x 10 px | 31 x 15 px |

All other printed output: `selfcheck\checks.txt`.

## Files

`P2_R26_cockpit.png`, `_hood`, `_compact`: ten states each at 1:1. `_film_bar_cruise`, `_film_bar_shift`: beside TJX's film render at its own size. `_evidence`: each part at 1:1 and 4 times, beside a detail of the film. `_tilt`: the lean. `_cars`: a slow and a fast engine, top gear, the hood over a light bonnet. `_compact_on_cars`: over a GT-R and a Subaru. `_floor`: flat lines beside steel wires. `_dimmed`: over a dimmed display. `sources\`: the program that draws it all.

## For the plates

The Blender recipe has the ball and the lens; the hoop, its glass tube and its clips are one lit scene with them, rendered from the dash's own eye point at a few leans, with these sizes (units of the board's floor, k = tube radius / 7.4): lip flat at 8.6k over the ring's plane from 8.8k to 11.2k, satin flank falling 33 degrees outward to 26.5 (cockpit, compact) or 24.5 (hood) and inward to 21.5 or 20; groove half width 8.8k; tube radius 7.4, 8.8 and 9.0. Real metal values with the exposure lowered, as in the film.
