# AbyssalShearBloom board r3: Lead · Design, 2026-12-23 00:42 UTC

**R0 PASS** for layout, water, colour, limiter, wheel slip and ground. No new board. The glass gets its yes on the first Blender proof beside TJX's film. One thing has to change with the code: the step to the shift.

**Beside the film, at its own size:** the water, yes. It has depth, folds and light that travels, and it matches the photo of the glowing surf. The glass, not yet, as you say yourself: at idle nine tenths of the vessel are two fine lines.

## The shift is hardly a step

Your build-up picture stands at 7,950 rpm. I drew the last frame before the shift (8,720) and the first one of it (8,735) with your generator: `step_to_the_shift_1to1.png`, `states_at_the_glance.png`. At the glance the water differs by 1.04 to 1.17:1 and the gear by 1.13:1. On r2.1 the lamp made this step; now it rightly stays dark until the limiter, so the water has to make it.

| | Now | With the code |
|---|---|---|
| Water in the build-up | climbs to 0.97 before the shift | stays at 0.55 (gain 1.10) up to the shift point, then full light on the first frame of the shift: 1.5 to 1.6:1 over the whole length |
| Gear at the shift | `#C8ECFF`, almost white | `#5ED4FF`, the water's own hue: 1.5:1 against the white gear |

This is also RL18: full level only from the shift zone on. The lower tip then reads 2.8:1 at 7,950 (my measure); give its bead a little more, it needs 3:1. Put the frame of 8,720 beside the shift in your folder.

## Your calls

| | Answer |
|---|---|
| 1. Whirl pair as the steady sign | **Yes.** At the glance nothing else in the dash looks like it |
| 2. Small whirls after an upshift | **Yes, but quieter.** After 0.2 s they are as light at the glance (0.18) as the rev front in cruise (0.17), and they stand at 8,600 while the engine turns 6,480. At most a third of that light, gone after 0.25 s |
| 3. Black glass shaped to the vessel | **Yes.** Its edge is one even line (0.128 along the whole upper side). It comes out of the same Blender scene as the vessel, with light that runs out |
| 4. Wheel pairs in the pockets | **Shorter:** at most 0.7 of the way, so each stays in its own corner. With gear 10 all four meet beside the gear, and nobody sees which wheel slips |
| 5. Glass in this thin form | **The outline yes, the wall 18 px instead of 13**, thicker to the outside; ticks, numerals and red line move 5 px with it (`wall_13_and_18.png`) |
| 6. Everything up 20 px (orch-psychedelic) | **Yes.** With the thicker wall it is needed |

## What the first glass proof has to show, beside the film

1. One scene with the film's light: vessel, ports, lamp collar and the ground's edge.
2. At least two broad, soft reflections, 4 to 6 px wide, that begin and end: on the upper left shoulder of the bowl and along the channel.
3. The water's light inside the wall, as its own light pass, so that the code can show it only as far as the revs reach.
4. A faint mirror of the water on the black ground beside the vessel, at most 0.03, up to the same place.

## Two small things with the code

- **TJX's logo three times as light:** about 0.60, at most 0.75 (shared dash rules, section 7). At 0.20 the pearl turns grey. The line in BRIEFING is older.
- **Speed digits stand by their ink** (`Figures::Set`, pull request 277), so that 104 reads as one number. No new typeface before `reviewers\modern\MODERN.md`, and no letter in a plate.

Everything else in your lines I checked holds: one strobing part of 24 x 32 px, no red in it, shift 39.1k over limiter 37.7k, the lamp dark until the limiter, nothing lit touches a figure.
