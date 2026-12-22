# AmgOneF1: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), the last entries of [HISTORY.md](HISTORY.md), then [RESEARCH.md](RESEARCH.md) from "v8 (2026-12-21): the revs light the room".

## The dash

| Field | Value |
|---|---|
| Name | `AmgOneF1` (display name "AMG ONE F1"), `amg_one_f1` |
| Catalog | row 52, build #16, Hypercar, shelf 2; the table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source |
| Family | Race Dash ([spec](../../../../../docs/design/families/race-dash.md)), Design Council hat 3B; the pattern-setter is `BoschDdu` |
| Target | `recreation` of the Mercedes-AMG ONE's driver display |
| View | cockpit, and the compact box for the binnacle |
| Design | **v8, "the revs light the room"**. v1 to v7 are history; `mod.rs` still draws v7, which TJX rejected |

## Settled decisions

1. **The room.** The real screen draws a room in one-point perspective. v8 builds that room as a ray-traced hall behind black glass: a ceiling of light channels between machined fins, a dotted floor lit navy from below, red anodised blades along both walls, a solid chiselled gear numeral in the middle.
2. **The ceiling is the tachometer.** Channels light from left to right with the revs, on the real screen's own opening scale. The head of the light throws a beam through thin haze onto the numeral.
3. **Colours.** Ice-white channels, a navy floor, amber for the head, boost and power, red for the zone, the blades and the brake. All from palette roles.
4. **What stands where.** Boost and its peak on the left, G in a ring of nine glass blocks on the right, the gears before and after in two glass crescents, brake and power in the ledge's channel, the speed under it, the driven car's logo or the driver's name in the plinth.
5. **The housing** is the real one: a slim dark polished edge round black glass (its light peaks at places and fades along the edge, never an even line), a lip of twill carbon under it, an arched plinth of brushed dark titanium with a black glass pocket for the brand. It is this dash's optional housing (`housing::shown`).
6. **Nothing the game does not send.** No battery, ERS, drive program, aero, DRS or charge value. The gear is shown once, large.
7. **Every number scales to the driven car**: numerals, the zone and the channels follow `limiter_rpm` and `shift_rpm`.

## The rev limiter

| State | Picture |
|---|---|
| Rest | the room is almost dark; one short amber head at the left |
| Build-up | the lit part of the ceiling grows; at or under 0.20 in cruise; the head, the beam and the new channels turn red at stage 3 |
| Shift | the whole ceiling lights in the shift colour on the crossing frame, steady, the brightest picture of the dash; the next gear lights in its crescent and stays lit |
| Limiter | the ceiling drops by 7%, so the shift stays the brightest; the channels in both blades burn red up to the gear; only the tips of the two blades strobe, white-hot, 10 Hz, each inside 42 px with its glow, dark until the limiter; no digit flashes |

The room itself never flashes. `on_limiter` drops out when the revs bounce 1% under the limiter, so only the tips read it. The red blades and the dimmed ceiling read `limiter_held`, which the kit holds for 0.5 s after the last limiter frame and ends on an upshift (RL13, Lead · Design's note of 2026-12-22); this dash writes no timer of its own. In top gear (`no_shift_cue`) nothing builds up and no crescent lights; on the limiter the tips strobe there too. In a run up the gears the head may stand out from the lit channels by less than 0.10 of luminance, and the light in the haze stays under 0.10: more than that is a second flash per gear (measured, RESEARCH.md "Flash in quick upshifts").

## TJX's words

On this dash:
- 2026-11-29, on the first build: "okay this looks nothing like the real life version". On board v3: "Yes, recode it".
- 2026-12-01, on v3.1: "do research so it looks like the most moder version,Navy screen glow,Smooth thick red edges". On v4: "Yes, finish it".
- 2026-12-08, on the hardware: "New hardware images we want best of the best".
- 2026-12-09, on v6's row of lights: "do you see the issue. the rev limiter looks so out of place. it should be built into the aesthetic instead of just dots."
- 2026-12-09, on v7: "wtf is this", "give up on this for now move onto next".
- 2026-12-10, on v7: "I mean, it kind of looks ridiculous and nothing like any of the other dashes. It almost looks a little bit retro, but isn't. It's lacking a lot of depth and textures that the others have, but also creativity. It's rather basic and kind of not really what we want going on."

On the AMG dashes: "multi versions of AMG MBUX i love this", "each version i want as close as possible" (2026-11-28); on `AmgMbuxSuperscreen` board v4: "It's so close to perfect". On hardware for every dash, 2026-12-21, of the Blender film's renders: "insane realistic compared to what you did".

## Never

- **v6 or v7 again**: a row of lights apart from the design, a wheel bar, a flat screen with drawn lines, a road that stands in for a tach.
- **Flat**: a surface with no material, an even grey line for a frame, drawn shading in place of light.
- **Faux-retro**: dot rails, slanted outline boxes, a vector tunnel.
- **Placeholder hardware**: untextured wings, carbon that reads as sticks or tiles, studs.
- **Glow outside the glass**, or decoration that outshines data.
- **A red block that is lit at low revs**: it reads as the limiter.
- **The limiter as a flashing room.** Large areas are steady; only the two blade tips strobe.
- **A mark of AMG, Mercedes or ONE.** The logo zone shows the driven car's brand or the driver's name.
- **A sibling's picture**: the wide glass band and dusk sky of `AmgMbuxSuperscreen`, the round counter between wings of `AmgMbuxSupersport`, the two tubes of `AmgMbuxClassic`, the G-meter and timing column of `AmgMbuxTrackPace`, the hooded body and LED columns of `BoschDdu`.

## An owner must recognise

The free-standing tablet with its bright thin edge; the rev line across the top with rays that run to one vanishing point and numerals that open toward the redline; the solid gear between two glass crescents; the dotted floor with its glow under the gear; the red lines that sweep up on both sides; the raised ledge with its two end words; the ring of nine blocks on the right and the figure, unit, figure stack on the left; the arch in the bottom bezel. Measured in RESEARCH.md, "The real screen, measured".

## Done means

The Done rule of CATALOG.md, plus for this dash:
- the four rev pictures above are four different still pictures at 960 x 540, in colour and in grey;
- the flash audit says yes on a held limiter and on a run of quick upshifts;
- the shift-light audit's cars (4,500 to above 20,000 rpm) keep a readable scale;
- the hall, the gears and the frame passed Tools · Asset check and Lead · Design at 1:1;
- GPU p99 under 0.5 ms with every plate loaded, parked and dimmed too.

## Where things are

| What | Where |
|---|---|
| Concept, measurements, departures, motion, cost, reuse gate | [RESEARCH.md](RESEARCH.md), "v8" |
| The dash's folder on the FH6 drive | `D:\FH6\dashes\amg_one_f1\`: `boards\v8\`, `renders\`, `masters\`, `research\references\` (photos of the real screen), `POSTS.md` |
| Film bar | `D:\FH6\shared\references\film-bar_2026-12-21\` |
| Penpot | page `07 · AmgOneF1` (`05a6efaa-c835-805e-8009-04e1aeb21e67`); v8 stands in the row at y 9200 |
| Runtime assets | `assets/clusters/amg_one_f1/`: v6's wheel-bar plates (they go with the v8 code) and `prebuild/` |
| Recipe | [amg_one_f1.rs](../../../../../tools/asset-forge/src/recipes/amg_one_f1.rs), still v6's wheel bar |
| Matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md), row 190 |
| Goldens | `tests/golden/images/AmgOneF1_*.png`, still v6; written again on lavapipe with the v8 code |
| Older boards, reviews, panels | `HANDOVER.md`, `HISTORY.md`, `D:\FH6\dashes\amg_one_f1\review\` |
