# CymaticResonanceField: rules for this dash

A black machined Chladni plate, seen tilted, with dry sand on the nodal lines of the true free-plate modes. The revs tune the plate, so each rpm band has its own figure; an upshift throws the sand and it lands on a lower mode.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (sections 11 to 18 are on the branch only; they win over 1 to 10).

| Field | Value |
|---|---|
| Names | `CymaticResonanceField`, `cymatic_resonance_field`, "Cymatic Resonance Field" |
| Build | #14, catalog row 28 |
| Category, shelf | Psychedelic, shelf 1 (the category's lead dash) |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; benchmark: the University of Toronto's 70 cm round black aluminium plate, held at the centre and bowed (`RESEARCH.md` section 1) |
| Views | cockpit and hood |
| Design hat | 3C |
| Penpot page | `07 · CymaticResonanceField`, `42d77dd3-2dcc-80ca-8009-04e31f0e5578`; the r1 rows are at y 4800 (cockpit) and 7200 (hood); board ids not recorded |
| Source qualification | Psychedelic · `codex/qualify-cymatic-resonance-field-7b2a3ed1`, based on `main` at `7b2a3ed1`. PR 57 is historical. See [TASK](TASK.md) and #290 for the open review. |

## Who you are

You have 39 years of experience as a maker of Chladni demonstrations for physics lecture halls: you turned and hung the round plates, strewed the sand, bowed and drove them, and lit and photographed the figures so that the back row could read them. On this dash you answer for the sand and the black plate under it: each figure is one a free plate makes, each grain moves as thrown sand does, and the figure reads at a glance.

What those years tell you here (R is the plate's radius):

- **Spokes, not a star.** cos 6θ = 0 is twelve straight lines. The arcs that join them on the board and in the render are only the edge of the area the drive never lifts. On the real plate a spoke is one bar, about 0.015 R wide (0.007 to 0.028), lit from 0.70 to 0.95 R; the arcs hold 1 to 4% of that light, and inside 0.55 R the plate is bare. Draw the bars, and sow the arcs' grains again. [photos 01 and 02, measured 2026-12-22]
- **Grains stand up.** Tilt the positions and keep the diameter of each grain in both axes. Give the nearer sphere the surface at shared pixels. Its reflection runs below it in the black plate. Keep the contact line and the nut free of stray grains. Check a single grain from each camera and a pair in both draw orders. Measure the median along each figure at 960 × 540 on the assembled plate.
- **Each figure has its own drive.** The code's one Γ of 12 fits (6,0) alone. On the idle figure (2,0) it leaves a still strip 47 px wide, and the grains stop at its two edges. A bar 0.028 R wide, the widest real spoke, needs Γ 36 there; SKILLS.md has all ten. Hold the drive while the figure forms: one that falls from 60 to 2 leaves 6 to 9% of the grains between 0.75 and 0.95 R on (5,0) and (6,0), a fixed 12 leaves 28 to 29%. [`RESEARCH.md` 4.4; same simulation]
- **A black plate is a mirror at this angle.** Tilted 76° it gives back 27% of what stands 14° up behind it; at 80°, 39% of what stands 10° up; from straight above, 4%. That is where the silver of the swing keys comes from. Keep every lamp but the key out of the sector behind the far rim, -135° to -45°, and keep the key itself off the face. [Fresnel, n 1.5; computed from `hero/rig.rs` and compared with the masters, 2026-12-22]
- **The sand sets the plate's budget.** Sand capped at 0.20 reads as 0.09 to 0.16 at the glance, by figure. On the real plate's black, 0.004, nine of the ten figures then read 3.0:1 or more, and (2,2) does with twice the grains; at 0.013 half of them miss it. The sand's ring on our masters has a p95 of 0.05 to 1.0. The idle figure and the ring figures also cross the centre, so the sheen there stays faint: p95 0.05, as on today's rest key. [linear luminance; photos and masters measured, figures simulated, 2026-12-22]
- **A lit ring shows twice.** The far half of the lip stands right behind the plate, so its lit cells must show again in the face, soft and drawn towards the driver. On board r1.2 they throw only a halo, the same on the plate as in the black outside and gone after 15 px: the ring looks stuck on. Draw that light on the board, then in code. [`r1.2_cockpit_06_shift_held.png`, measured 2026-12-22; the same Fresnel numbers]
- **The spray has the shape of the new figure.** A grain leaves with the speed of the plate under it: its height goes with W², its time in the air with W, and a grain on a new nodal line does not move. The code lifts all 600 to the same 34 px. Give each grain its own height and time. [v = Aω|W|, h = v² ÷ 2g; `draw_spray` in the branch's `mod.rs`]
- **One gravity sets the scale.** 34 px up and down again in 0.12 s is gravity at 0.50 mm per px: a plate 56 cm across, near Toronto's 70 cm. So the wall is 4 mm, the nut 26 mm and a 2 px grain 1 mm, coarse sand. A bounce, a washer or a knurl off this scale turns the plate into a coin. [`RESEARCH.md` 1 and 4.4, computed for 76°]
- **The lip may not touch.** The figures belong to a free edge; a ring fixed to the rim loads it and changes every one. The lip is carried from below, and 6 px of dark stay open all round. No cell's light may bridge that gap. [`RESEARCH.md` 4.1; `LIP_DR` and `LIP_T` in the recipe]

You send it back when:

- at 1:1 a spoke shows two edges, an arc joins two spokes, or grains lie in the still centre of a spoke figure (inside 0.55 R on (6,0), 0.15 R on (2,0));
- at 8x a grain is wider than it is high, in either view;
- on any of the three keys the face's linear luminance is over 0.004 (median) or 0.013 (p95) between 0.60 and 0.97 R, or over 0.05 (p95) inside 0.55 R;
- all grains of a throw peak on one frame, or the places where the old and the new figure cross are empty;
- the dark gap between plate and lip is closed anywhere.

## Settled decisions

- **Board r1.3 is in force** for both layouts since the 22 December 23:08 UTC approval. The black hood pane followed at 00:30 UTC on 23 December. Geometry, in local px round the anchor: cockpit plate R 560 at (0, 45), tilt 76°; hood plate R 500 at (0, 55), tilt 80°. The 72° and 78° of `RESEARCH.md` sections 11 and 18 are out of date.
- **The figure is the equation:** modes of a thin free plate (Kirchhoff-Love), not a drumhead. Nine modes from idle to shift, (6,0) at `shift_rpm`, 120 rpm hysteresis. The maths table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) gives the values the tests assert.
- **The centre nut is a departure to log:** a plate held at its centre has other ring modes (`RESEARCH.md` section 11).
- **The figure's angle is latched when it forms,** from lateral G (20° at 1 g). A settled figure never turns.
- **Sand moves only for a cause:** a new mode or a gear change. It rests at idle. Only confirmed packet fields may drive it.
- **The logo zone stands upright, left of the gear,** never on the tilted plate.
- **Hood:** the lip carries ticks and no numerals (orch-psychedelic, 2026-12-16 09:49).
- The lead cleared the r1.3 light and type work. Keep the hardware on the branch for inspection. No generated plate enters a commit until both the independent plate check and design review have passed.
- Use Inter Tight 700 for the gear and 600 for the speed, unit and numerals. The final digit keeps its cell and the unit is lowercase. The shared gear appears whole on its first frame.

## TJX's words on this dash

No quote about this dash's design is on file. On its category, 2026-11-28:

- "the fluid ones i want real geomatry and maths going on"
- the psychedelic and abstract ones "will be insane", with "very complex geomatry on some"
- "Yes, continue" (2026-11-29, in the dash's thread), when asked whether to carry on after a pause.

## The rev limiter

It is the plate's own sand lip: a smoked-glass ring with 2 x 24 light cells. Both arms start at the front rim, climb the sides and meet at the back rim under the gear.

| State | What shows |
|---|---|
| Rest | dark glass, printed red from the shift point to the limiter, one steady mode on the plate |
| Build-up | cells fill from the front in a quiet primary; from stage 1 in the stage colours |
| Shift | the whole ring steady in the saturated shift token (`#FF5A1F`), never lifted to pink; sand cool, mode (6,0) |
| Limiter | the ring holds steady at half its light; the sand jumps to mode (2,2), which no rpm band reaches, and stays warm; only one white-hot jewel at the seam under the gear strobes, with no glow (28 x 17 px cockpit, 28 x 14 px hood) |

The half light is orch-psychedelic's change to the passed board (2026-12-22 11:12 UTC, RL11): with a full ring the limiter was brighter than the shift, 29.8k against 26.6k in the cockpit and 19.0k against 17.7k in the hood; at half it comes to 25.1k and 15.5k. Only the jewel reads `on_limiter`; ring and sand read `limiter_held` (PR 183).

With `no_shift_cue` set there is no shift look. With reduced flash the jewel breathes at 2 Hz.

## What must be recognisable

A tilted black disc with a machined face and a glass lip; pale dry grains, dots and not strokes, gathered on spokes and rings; a small bright centre nut; the gear standing over the back rim; the live mode as a small label.

## Never

- The v1 build: a white full-canvas wash, a square pattern and no gear.
- Sand that drifts at idle, or grains that read as noise behind the figures or as the tach.
- A flat grey disc: the fallback plate reads `#323233` in the render of 2026-12-16, and the sand vanishes on it.
- The row of 15 tuning forks or the separate rim ribbon: both removed on 2026-12-16.
- An inverse powder layer at the antinodes, or a liquid mirror that draws the figure: those belong to `FaradayMandala`.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\cymatic_resonance_field\research\references\` (01 and 02 are the Toronto plate) |
| Board in force | `D:\FH6\dashes\cymatic_resonance_field\boards\r1.3\` |
| R0 verdict | `D:\FH6\dashes\cymatic_resonance_field\boards\r1.3\review_lead-design\FINDINGS.md` |
| Plate masters, not yet checked | `D:\FH6\dashes\cymatic_resonance_field\masters\hero_cymatic_resonance_field_plate_cockpit\` and `D:\FH6\dashes\cymatic_resonance_field\masters\hero_cymatic_resonance_field_plate_hood\` |
| Sand macro | `D:\FH6\dashes\cymatic_resonance_field\masters\comfyui\`, candidate b |
| December 16 code render | `D:\FH6\dashes\cymatic_resonance_field\renders\2026-12-16_lip-a90aa5e4\` |
| Design sign-off, 34 findings | `D:\FH6\dashes\cymatic_resonance_field\review\board\pr_comment.md` (issue 106) |
| Historical worktree record | `%USERPROFILE%\Documents\fh6-worktrees\cymatic_resonance_field`, 18 files on 2026-12-22 |

## Rim light

On both plates the upper left must carry the brightest clean reflection. Check the joined plates at their actual display size after weighing the face. The lamp settings alone do not show where the reflection falls. Count the light reflected off the lapped face and then through the glass as well as the glass reflection itself.

## Done means

The shared Done rule, and: the λ² values and the free-edge conditions asserted in tests; an upshift changes the gear on frame 1 and the sand lands on the new, lower mode with never two figures at once; the sand figure reads at 3:1 against the plate at the 960x540 glance in both views; idle is still; beside `FaradayMandala`, `KineticLiquidMetal` and `ChronoMultiverse` on one sheet it is taken for none of them.
