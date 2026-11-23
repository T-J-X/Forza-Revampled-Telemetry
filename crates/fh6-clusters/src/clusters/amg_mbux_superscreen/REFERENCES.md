# AMG Supersport: reference pass (2024–2026 MBUX AMG driver display)

Change of direction (2026-11-23, TJX via the conductor): the catalog concept ("superscreen" with diamonds, a glass gear bubble and a contrail map) was an invented design and "looks nothing like MBUX". TJX drives a 2026 Mercedes and uses the **AMG Supersport** display style daily, so this cluster is now the AMG Supersport driver display. No images are committed; sources are linked and described.

## Sources
- Official configurator image, 2025 Mercedes-AMG GT Coupé, AMG instrument display in Supersport (idle, Comfort, blue): <https://www.mbusa.com/content/dam/mb-nafta/us/myco/my25/amg-gt-class/amg-gt-2-dr/byo-options/2025-AMG-GT-COUPE-MP-127.jpg>
- Press photo, 2024 Mercedes-AMG C 63 S E PERFORMANCE, Supersport under revs (the rev light at the scale, BOOST gauge): <https://topauto.co.za/wp-content/uploads/2024/06/2024-Mercedes-AMG-C63-S-E-Performance-11.jpg>
- Press releases quoted by search results: Mercedes-AMG GLA 35 / CLA 35 Shooting Brake ("Supersport": a round rev counter with bars in perspective reaching back to an "artificial horizon"), AMG GT / GLE 63 S Coupé (Supersport carries a motorsport-style upshift prompt in manual mode, "Shiftlight"), E 53 (perspective bars left and right "create a spatial impression of depth").
  - <https://www.automotiveworld.com/news/compact-all-rounder-as-an-entry-to-the-mercedes-amg-world-the-new-mercedes-amg-gla-35-4matic-2/>
  - <https://mercedes-benz-media.co.uk/releases/1304>
  - <https://www.smailmercedesbenz.com/blog/the-new-mercedes-amg-gle-63-s-coupe/>
- Owner's manuals (AMG GLA/GLB, CLA, CLE): the Supersport centre shows speed, the selected gear with manual-shift options and engine speed; the centre content is swipeable and one option is the gear display; red segments flag engine speed too high or low for a paddle shift.
  - <https://www.mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20GLA%20and%20GLB%20Owners%20Manual.pdf>
- The other AMG styles seen in the same searches, for contrast: "Classic / Modern Classic" (two round dials), "Sport" (red concentric rev arcs round a central speed, e.g. the C 63 S E PERFORMANCE demo photo).

## What makes Supersport recognisable (current generation)
1. **The tunnel / artificial horizon.** A deep blue, glossy 3D scene: a lit floor and arched ceiling ribs receding to a vanishing point at the centre; the side walls curve up to the left and right edges. The whole display has depth, not flat panels. The colour follows the drive program (blue/teal in Comfort; warmer in the sport programs).
2. **A mirrored horizontal rev scale on the horizon.** One thin white line across the display at the horizon, with numerals mirrored outwards from the centre: `8 6 4 2 1 | 1 2 4 6 8` (× 1000/min), fine ticks, and the redline segment drawn in red at both outer ends; "x1000/min" in small type under the outer ends.
3. **The rev light.** The engine speed is a glowing orange-to-red light standing on the scale at the current rpm, on both sides, a fan of light streaks in perspective. At idle the two glows hug the centre panel; under revs they travel outwards towards the red ends.
4. **The centre panel.** A dark, rounded panel sitting on the horizon between the two rev glows; its content is swipeable (temperatures by default, or the gear display). A small label under it names the content.
5. **Speed on top.** Digital speed at the top centre in a light, wide sans, the unit tiny underneath; assistance icons to its left and right.
6. **Side arcs.** Thin vertical gauges along the curved tunnel walls at the far left and right: torque (lb ft or N·m) on the left, power (hp or kW) on the right, the maximum printed at the top and 0 at the bottom; on hybrids the right one is kW / boost.
7. **The bottom band.** The AMG wordmark at the bottom centre (here: the logo zone, never an AMG mark we draw), range and time at the left, POWER/CHARGE bars and the outside temperature at the right, the gear selector (R N D P) at the far right.
8. **Shiftlight.** In manual mode Supersport shows a motorsport-style upshift prompt; the scale's red segments light when the paddle shift would be refused (too high / too low).

## How this cluster maps it (telemetry honesty: only decoded fields)
| Supersport element | Here | Source signal |
|---|---|---|
| Tunnel + horizon | Blender-rendered glossy tunnel (ComfyUI floor material), floor light ribs scroll with speed | speed |
| Mirrored rev scale | idle → the car's limiter, numerals 1, 2, 4, 6, 8…, red from the shift rpm | rpm, idle, max, shift |
| Rev light | Blender light-wall sprite at the rpm on both sides, orange → red at the shift rpm; at the limiter the walls and the redline flash | rpm, shift |
| Centre panel | Blender glass panel showing the gear display (the manual's swipe option) | gear |
| Shiftlight | an upshift chevron over the panel from the shift rpm, steady; strobe only at the limiter | rpm, shift |
| Speed | top centre, unit below | speed |
| Side arcs | torque (derived: power ÷ engine speed) left, power right; scale tops auto-range to the session peak | power, rpm |
| Bottom band | boost bar left, THROTTLE / BRAKE bars right (the POWER/CHARGE pair's place), logo zone centre | boost, throttle, brake |
| Drive-program colour | the palette's primary tints the tunnel light | palette |

Dropped: the contrail trail map, the diamonds and the glass gear bubble (not part of Supersport). No navigation, no map.
