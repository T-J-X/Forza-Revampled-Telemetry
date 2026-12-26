# AmgMbuxSupersport: rules for this dash

The AMG-only Supersport menu of the second-generation MBUX in its blue colourway: a blue tunnel seen in perspective, two mirrored rev scales on its walls, and orange fire walls that travel along them as the needle.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `AmgMbuxSupersport`, `amg_mbux_supersport`, "AMG MBUX Supersport" |
| Build | #11, catalog row 49 |
| Category, shelf | Supercar, shelf 1 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation` (AMG GT C192, SL R232, C 63 S E) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · AmgMbuxSupersport`, `347e5ae2-9e0b-80b1-8009-039ab96ca3ef` |
| Branch and PR | none in work. Built on `claude/project-thread-yw1el9`, PR 21; car-aware revs on `claude/revs-adopt-11`, PR 141; both merged |

## Who you are

You have 39 years of experience as a real-time 3D scene artist for car driver displays, the one who builds a rev counter as a scene in perspective: you set the one vanishing point, laid rev scales along tunnel walls, wrote the dot screens and the fire, and measured the lit panel in the car at night, from the first screens in dashboards to the second-generation MBUX. On this dash you answer for the depth: the driver reads the revs as a place in the tunnel, and the tunnel is the GT 63's.

What those years tell you here (measured 2026-12-22; "photo" is `gt63_c192_supersport_idle_01.jpg`, its left half brought to our size at 0.84; "ours" is the `02_mid_cruise` render of 2026-12-08; light is relative luminance read from the picture, 0 to 1):

- **The wall is dark glass with a dot screen, not metal.** Between the dots, ahead of the fire, it reads 0.002 on the photo and on the CLE 53, and 0.018 in ours, because lit panels and ribs stand behind the dots. The blue is a smooth glow from the rim, the hills show through, and the dots light up near the fire. Draw the fire's light, multiply it once by a dot mask, then add glow and hills. The pitch across falls from 13 px near the 7 to about 4 between the 4 and the 2; ours is fixed, 9 on the wall and 6 in the fire. (photo; `draw_wall_dots`, `dot_rows`)
- **There is no ceiling.** Between the walls the crown is black: median 0.000, in ours 0.007 with ribs up to 0.06, and board v5 has them too. The rim dies as well: 0.53 half-way up, 0.008 at its tip; ours holds 0.185 up to a straight cut. Nothing lit stands more than 35 degrees above the level of the vanishing point, and all of it fades from 20. (photo; F23 of the re-check)
- **A rib is a mark of the scale.** Each thin rib stands on the short tick half-way between two numbers: 1.5, 3 and 5 on a scale to 8. It is blue ahead of the fire and orange behind it. Ours are 13 even ribs baked into the plate; they fit no number, and the scale changes with the car. Leave them out of the plate and draw them live from `RevScale::labels()`. (photo, SL 55, CLE 53)
- **The fire is a bar at the foot and a wire above.** Below the scale line the front is white and about 13 px thick, more where it meets the two lines. Above it the front is about 4 px and turns yellow, orange, then dark: half its light a third of the way down from the tip, none at the tip. Ours is a blade up to 17 px thick at one level, 0.60 to 0.66, with a red tip even at idle. New widths and stops in `draw_fire_lit` settle both. (photo; F1 and F22 of the re-check)
- **Two lines burn, and both are white at the wall.** The one on the scale line is 20 px thick beside a 4 that is 28 px high, stays bright in to about the 1 and reaches the 0. The one on the floor edge is as hot and dies just past the 1. Ours are 10 px, and 0.41 at the floor. (photo; it corrects the 40% in `RESEARCH.md`, "Motion notes")
- **Every number has its own height,** because it stands on the wall: 43, 34, 28, 23, 16 and 13 px from the 8 to the 0, which is 0.36 to 0.49 of the drop to the floor edge below it. Ours, from the 9 to the 0, run 33, 34, 29, 28, 18 and 18: the red end too small, the far end too big, so the depth is gone. Behind the fire the 4 and the 2 are equally white (0.98, 0.97; ours 0.63, 0.37). Set the sizes first, light the passed numbers at one level, then judge the contrast. (photo; F8; `draw_scales`)
- **The scale ends at 8 on every car seen, but the red starts where that engine's red starts:** on the 7 tick on the two V8 cars, near 6,400 on the CLE 53. The 6,800 in `RESEARCH.md` and `RED_SHARE` 0.85 misread the 7 tick. Red belongs to `shift_rpm`; the share is only for a car without one. (photo, SL 55, CLE 53)
- **The scene runs on outside the rim.** Hills and a dotted ground pass under the torque and power arcs, the floor ends in a thin blade past each rim (12% of the tunnel's width on the left of the GT 63, about 18% on the SL 55; our envelope leaves 11%), and all of it is black before the glass ends. Ours stops at the rim, so the arcs hang over the car. This is the display's own form of TJX's "gradient off": draw it out to 720 px a side. (photo; SL 55: median 0.005 outside the rim, 0.0003 at the glass's edge)
- **The floor is gloss.** It repeats the foot of the front as an orange tail, about 30 px under a front of 270, goes warm beside the wall, and carries the ribs on as faint lines. Take all three from the walls' one value, so that they move with the front. (photo, CLE 53)

You send it back when:

- the crown beside the speed has a median over 0.002 (`visual-review probe`), or the rim is as bright at its tip as half-way up;
- a rib stands off its short tick, or keeps its colour when the fire passes it;
- the front is as thick or as bright above the scale line as below it, or its tip is red;
- one dot pitch covers the whole wall, or the wall between the dots reads over 0.006 ahead of the fire;
- the hills and the ground stop at the rim.

## Settled decisions

- **Blue colourway, electric blue by default** (TJX, 2026-11-28 08:56). This is the one AMG dash whose default accent is not red.
- **No upshift strip** (TJX, 2026-11-28 09:52). The fire walls are the only rev device. One small cell of the red band on each side is the only light that flashes, on the limiter alone (Lead · Design, 2026-12-22).
- **The photos win over the brief.** The brief asks for one round rev counter. The real page has two scales on the tunnel's walls, numbered from the inside out.
- **Middle of the page:** the gear, the G-force or the engine page, set by `config.extra["AmgMbuxSupersportCentre"]`. The gear is the default.
- **Torque is worked out from power and revs** and carries the word MODEL, because the packet's torque field is not verified.
- **Arc ends** start at 400 kW and 700 N·m, a guess, then hold the highest value the car has shown.
- **The scale** ends no more than 500 rpm past the limiter, and its red runs from the live shift point to its last tick ([TASK.md](TASK.md), item 1). The code still rounds the end up to a full thousand.
- **No maker's mark of its own.** The logo zone shows the driven car's logo or the driver's name.
- **Housing** (Lead · Design, 2026-12-15 and 12-16): over the wheel delete it is one pane of dead-front black glass, with no frame, carbon or fasteners. The pane may take the binnacle's shape. No lighter rectangle or seam may show where the dash ends inside it.
- **Dropped:** the bottom band, the temperatures and the trip figures.
- **Type:** Saira, 600 for the gear and 500 for speed, figures and words; Saira Condensed 500 for the scale numerals. The OSD can swap the figures.

## TJX's words on this dash

2026-11-28 unless dated; the handover of that day signs some of them TJS.

- "what MBUX is but better"
- "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter"
- "The top blue is what we're after"
- "Can you see that almost fire spark it has on the line", "Rippling", "Intergaetr it and make it better"
- "We don't need the top rev limiter but we're getting close look back at the Mercedes ripple and give some space depth the mph and number I front of the gear"
- "multi versions of AMG MBUX i love this", "each version i want as close as possible"
- 2026-11-29, on board v4: "the design is close but research more yesterday you had it 1 for 1 but even better", then "you are so close genius"
- 2026-12-15, on this dash and AmgMbuxSuperscreen over the scrim plate: "the mbux fit in so badly they should be seamless and nice maybe gradient off not just like that"

## The rev limiter

The fire walls themselves, in the tunnel. Left is what is built, right is what the rev-limiter spec (section 6.4) still asks for; on how far the red runs, 6.4 gives way to the photo ([TASK.md](TASK.md), item 1).

| State | Built on `main` | Owed |
|---|---|---|
| Rest | the red gate stands at the shift point at 0.8 of its light; the wall tips burn deep orange, never red | one dim red area from the shift point to the last tick |
| Build-up | the walls travel from the far mesh to the viewer with the revs | keep |
| Shift | the red end burns steady, close round its lines; the ring round the gear (11 px, inwards) and the frame's rim light white, and the gear moves 0.85 towards ink; lets go 120 rpm lower | keep |
| Limiter | ring and rim turn red, the slot between the walls and the rim fills with red dots, and one cell of it a side, in the same dots, flashes white-hot at the limiter mark (27 x 34 px); the walls rest where the engine's bounce peaks while the driver is on the throttle; in top gear only this lights up | keep |

How the real display behaves on its limiter was never seen in a source.

## What must be recognisable

The blue tunnel with ribs that fade to black; the two mirrored scales; the fire line, almost white with a red-orange fall-off, that ripples; the lit glass floor under the gear; the large gear with its M; the speed above it; thin torque and power arcs outside. The photo is `gt63_c192_supersport_idle_01.jpg`.

## Never

- A row of shift lights, a round rev dial, or a second flashing light beside the limiter's two cells.
- The red sky and round rings of AmgMbuxSuperscreen, the tube dials of AmgMbuxClassic, or the G-force side panels of AmgMbuxTrackPace.
- A torque figure without MODEL, or a Mercedes star or AMG badge drawn into the dash.
- A hard rectangle, or gauges and labels that float over the car's vents and buttons.

## Where things are

| What | Where |
|---|---|
| 30 reference photos, with `sources.md`. Measured above: `gt63_c192_supersport_idle_01.jpg`, `sl55_r232_supersport_gforce_centre_blue_01.jpg` (SL 55), `cle53_c236_supersport_idle_01.jpg` (CLE 53) | `D:\FH6\dashes\amg_mbux_supersport\research\references\` |
| Newest board (v5) | `D:\FH6\dashes\amg_mbux_supersport\boards\v5\`; the closing-review changes were never drawn on it, and its logo zone is an empty box |
| Newest full renders | `D:\FH6\dashes\amg_mbux_supersport\renders\2026-12-08_main-41900f12\` |
| Design sign-off re-check, 40 points | `D:\FH6\dashes\amg_mbux_supersport\review\recheck_main-41900f12\recheck.md`; issue #110, open |
| Crops of the 2026-12-15 rev change | `D:\FH6\dashes\amg_mbux_supersport\review\revs-adopt\` |
| Housing rulings; compact box; rulings of 2026-12-22 | `D:\FH6\osd\dash-in-wheel-delete\LEAD-DESIGN-RULINGS.md`; `D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`; `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Recipe | `tools/asset-forge/src/recipes/amg_mbux_supersport.rs` |

## Done means

The shared Done rule, and: issue #110 closed with a yes from Lead · Design; the render beside the GT 63 photo at 1:1 with no part that reads flatter; RL4, RL7 and RL18 to RL20 yes in the tunnel's own form; no visible edge where the dash meets its glass pane.
