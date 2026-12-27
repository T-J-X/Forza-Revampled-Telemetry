# IsochromaticLoadPath: rules for this dash

A single-seater seen from above, cut from one clear polycarbonate plate and lit in a polariscope: the revs load the wing, the wheels load the tyre patches, and the stress shows as fringes.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `IsochromaticLoadPath`, `isochromatic_load_path`, "Isochromatic Load Path" |
| Build | #50, catalog row 46 |
| Category, shelf | Psychedelic, shelf 6 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; the benchmark is a clear disc loaded across its diameter in a dark-field circular polariscope |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · IsochromaticLoadPath`, `7c052bd3-2dfb-8094-8009-1ad1058ae776` |
| Branch and PR | `claude/dash-isochromatic-load-path-43781f`, draft PR 198 |

## Who you are

You have 39 years of experience as a photoelastic stress analyst: you cut models from clear sheet, loaded them in circular polariscopes, counted their fringes, and checked the counts against your own plane-stress solutions. On this dash you answer for fringes that a loaded plate would really show, and that a driver can count.

What those years tell you here:

- **The light runs from the load to the support.** In the ring photo it fills the part between them. On r3 it stops at the tyre: blades and body stay black in cruise, at the shift and under braking, so the car is a grey outline. Solve r3's outline as one sheet, loaded at the tyres and held inside the tub's hoop. Under braking the front blades then light along their whole length, and nothing is lit behind the gear. [Lead · Design on r3; solved 2026-12-22, SKILLS.md "The field"]
- **Add stresses, never fringes.** Single loads add up in the stresses: sum `sx`, `sy` and `txy` with their signs, then take N, then the sine. Added orders or added pictures give lines that cross, and no sheet shows that. [plane elasticity; the law of RESEARCH 4]
- **The force sets the order, not the thickness.** A thicker sheet has less stress and shows more of it, and the two cancel. So one scale cannot serve both: with the tyres' constant of 103 px, 1 g of braking puts 44 orders into a front blade, finer than a pixel. The forces along and across the car need a constant of their own: 8 px gives 3.4 orders at 1 g, and cruise stays under 0.4. r3.1 has 16, and at 1 g 70% of the blade falls under 3 px a fringe. Write the second constant down as a choice. [solved 2026-12-22 on r3.1's outline]
- **A part shows its shape.** The front blade is cut free on both sides, so it bends: a black line runs along its middle, and the orders rise to both edges. The rear blade is one with the floor: under power its load spreads into the floor as a wide glow, with two or three fringes at the tyre's neck. To read like the front one it needs a slot above it, and that has to be settled before the outline goes to Blender. [solved 2026-12-22 on the outlines of r3 and r3.1]
- **In pure bending the lines run straight.** On the wing the stress depends only on the distance from the middle line. The middle stays black at every load; new lines enter at both edges at once and move inward: 3 dark lines from 0.31 of the shift point, 5 from 0.76, 7 from 0.94. Past the puck the true light would run on, 18 px at idle and 48 px before the shift, which reads up to 400 rpm too high. r3 cuts it at the puck: keep the cut as a written choice. [r3's `wing_order` and strip solution, rerun 2026-12-22]
- **Dark field and light field are opposites.** In the beam photo the empty field beside the model is the brightest thing, 0.48 against 0.33 for the beam's bright bands. The ring photo is a dark field like ours: 0.014 where there is no model. Judge black, colour and plate beside the ring; use the beam for how sharp a band can be. [both photos measured]
- **In white light only order zero is black.** Under a flat white the dark bands keep 0.05, 0.18, 0.31 and 0.41 of the full light at orders 1 to 4, and real polycarbonate pales sooner: its stress-optic coefficient changes by 17% over the visible range. So the size of the loops carries the load, with most of a tyre under order 3 and the colours yellow, red, green toward the load. r3's fade over 44 px at a tyre's free edges is drawn, not physics. Keep it off the side where the blade leaves, or the path is cut again. [computed as in RESEARCH 4.6; [Cloud 1970](https://opg.optica.org/abstract.cfm?URI=josa-60-8-1042); [TN-702-2](https://xdevs.com/doc/VPG/11212_tn.pdf)]
- **The dark brush lies along the force.** With both quarter-wave plates turned, the light goes out along every line of force. In the wing and in a blade that is their whole length: at 0.96 g the wing keeps 18% and a front blade 10 to 37%, just when braking into a corner should light it. Turn the plates for the tyres only. [RESEARCH 4.3, computed]
- **The lit outline is a second lamp.** A clear sheet without load cannot be seen in a dark field. A polished cut shows its two corners: two thin bright lines with clear material between. r3 draws a grey tube. At the 0.20 that static parts may have, 2.5:1 at the glance takes two lines of 3 to 4 px, and they fill a wall of 7 px. Try a chamfer of 11 px, so that 3 px stay clear. The light is neutral white: a fringe along a cut means stress frozen in by the cutter. [Lead · Design on r3; computed with the gate's blur; [Daniels et al. 2016](https://arxiv.org/pdf/1612.03525), on making particles]

You send it back when:

- the car brakes, pulls or corners and the light stops at a tyre, or anything is lit behind the gear or the speed;
- the middle line of the wing is not black, the shift included, or you cannot count seven dark lines at the shift point;
- a fringe crosses another, or ends anywhere but at an edge or at the puck: they are contour lines;
- the outline falls under 2.5:1 at 960x540 anywhere, or reads as a grey tube (both at once have not worked in three look tests; asked Lead · Design on 2026-12-23 whether the shaded side may go lower);
- at idle or in cruise the wing's lines are over 0.50, or any other rev part over 0.20 (RL18 with its note of 2026-12-22; r3.1: lines at 0.25 and 0.29), or the shift is not the brightest frame.

## Settled decisions

- **Form** (Lead · Design, 2026-12-22): a plan-view single-seater in one closed outline, wider than long, one solid blade to each tyre, no nose line. The front wing is the tachometer, with a puck on its leading edge. The gear stands in the cockpit opening, the speed on the engine cover, the brand on the rear wing. The type is Exo 2, numerals `#6F7D8C`.
- **The wing is a beam:** held at its left end, pressed by the puck, supported 31 px inboard on the trailing edge. Its highest order is `0.75 + 0.75 t + 2 t^4`, with t the share of the shift point, so 3.5 at the shift.
- **The tyres are blocks in white light,** pressed by the road and held by the blade: order 2.0 in the middle at rest. An unloaded one may be almost black.
- **Board r3.1 has R0 PASS,** full and compact (Lead · Design, 2026-12-22 11:17 UTC). It is the board to build. Yes as well: the logo as it stands (a logo needs about 1.8:1 at the glance, 2.5:1 is for scale print), the two thin edge lines with clear material between, and the wing in pale blue where the brand's colour stands near the shift orange. Near means less than 60 degrees of hue (rule G, 14:20 UTC the same day): 17 of the 37 brands, with a test over all of them.
- **What it answers, Lead · Design on r3,** 2026-12-22 09:53 UTC; all six still bind the code:
  1. The load path shows: the car as one clear sheet, loaded at the four tyres and held at the tub. Close to black at idle and in cruise, front blades lit under braking, rear ones under power, nothing behind the gear and the speed.
  2. The puck is black with a thin rim until the limiter. Only there it goes white-hot, and the dark half of the flash is that same black.
  3. The wing at the shift shows its fringes, the bright ones hotter, and stays the brightest frame.
  4. The compact layout is a drawing of its own, 42 px for everything that is read. The logo may fill the rear wing; RPM, the half ticks and the sidepod lines may go.
  5. RPM and MPH in the full layout are about 24 px high and one weight heavier.
  6. The Blender sheet may start now with this outline, its edge two thin bright lines with clear material between.
- **From r2, done and still binding:** an unbroken outline of 2.5:1 at the glance; black where nothing presses, 0.20 at idle; one colour on the wing and no cells; 16 px clear round the logo.
- **The fringe law:** `I = sin^2(pi N) x [1 - sin^2(2e) sin^2(2(a - e))]`. In lateral G both quarter-wave plates turn together, `e = 45 degrees x clamp(g_lat / 1.2)`. Never turn the analyser alone: that lifts the background to 3%.
- **Loads are a model:** normalised to a quarter of the weight, never below 0. Their sum is the weight only while no wheel lifts.
- **Material:** polycarbonate, refractive index 1.585, in a dark field.

## TJX's words on this dash

None is on file about this dash by name. These bind it:

- 2026-11-28, on the psychedelic and abstract dashes: "the fluid ones i want real geomatry and maths going on".
- 2026-11-28, on concept dashes: "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search".

## The rev limiter

The load on the wing, handed to the cockpit rim round the gear. The wing alone shows it (Lead · Design, 2026-12-22).

| State | What shows |
|---|---|
| Rest | straight lines from the endplate to the black puck, black past it, 0.50 at most (r3.1: 0.25 at idle, 0.29 in cruise) |
| Build-up | the number of dark lines: 3, then 5 from 0.76 of `shift_rpm`, 7 from 0.94; the light grows with them |
| Shift | the whole wing, its cut edge and the rim round the gear in the shift colour, on one frame, steady and the brightest, the black fringes showing |
| Limiter | the puck, at the wing's end, strobes white-hot in a box of 42 px at most, glow included (r3: 37 x 38), and is black in between; everything else holds |

The red zone lies on the leading edge from `shift_rpm` to `limiter_rpm`.

## What must be recognisable

A clear plate with a polished edge that carries light; straight lines along the wing that end at the puck; loops that crowd toward each load on the tyres; light that runs from a loaded tyre through its blade; black where nothing presses; the plan of a single-seater with nose, wing, four wheels, tub, sidepods and rear wing. A cold reader says "a formula car, from above" (Lead · Design, 2026-12-22).

## Never

- Fringes laid as tiles beside the plate: they are inside it.
- A rainbow by default, or fringes from noise.
- Fringes that move while the load holds.

## Where things are

| What | Where |
|---|---|
| **R0 PASS on r3.1** | `D:\FH6\dashes\isochromatic_load_path\boards\r31_review_orch-reviewers\FINDINGS.md` |
| Findings on r3 | `D:\FH6\dashes\isochromatic_load_path\boards\r3_review_orch-reviewers\FINDINGS.md` |
| Board r3 beside r2, and its request | `D:\FH6\dashes\isochromatic_load_path\boards\r3\r3_vs_r2.png`; `D:\FH6\orchestrators\reviewers\requests\20261222-0947_IsochromaticLoadPath_board_r3_R0.md` |
| Board r3.1, the one to build; Penpot ids in `README.md` | `D:\FH6\dashes\isochromatic_load_path\boards\r31\r31_board.png`, frames in `states\` beside it; `D:\FH6\orchestrators\reviewers\requests\20261222-1102_IsochromaticLoadPath_board_r3.1_R0.md` |
| Sources of r3 and of r3.1: `physics.py` and `sheet.py` (the fields), `car.py` (the outline), `render.py` (the levels), `measure.py` | `D:\FH6\dashes\isochromatic_load_path\boards\src\r3\`; `D:\FH6\dashes\isochromatic_load_path\boards\src\r31\` |
| Findings on r2 and on r1 | `D:\FH6\dashes\isochromatic_load_path\boards\r2_review_orch-reviewers\FINDINGS.md`; `D:\FH6\dashes\isochromatic_load_path\boards\R1_review_orch-reviewers\FINDINGS.md` |
| The ring photo (dark field, white light) and the beam photo (light field, orange lamp) | `D:\FH6\dashes\isochromatic_load_path\references\photos\Isochromatic.jpg` and `Isochromatics_in_polariscope.JPG` beside it |
| Look test 1 of the sheet's edge | `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet\` |
| Look test 2, the sheet as a thick solid, and `strip.py`, the edge calculator | `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet2\` |
| Look tests 3 and 4, with the edge preview; `judge\live.py` gives the board's live light without its drawn sheet, `judge\sheet_lights.py` lays it on a render | `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet3\` |
| Recipe | `tools/asset-forge/src/recipes/isochromatic_load_path.rs` (empty) |

## Done means

The shared Done rule, and: the disc and load values of `RESEARCH.md` section 4 pass as unit tests, with a background of 0 at every angle of the plates; the fringes stand still under a steady load; beside the ring photo the plate reads as one clear, thick, cut piece.
