# EvaBioSync: rules for this dash

A patient monitor for the car. Two wings of honeycomb cells fill with the revs toward a hexagonal capsule that holds the gear, and a scope below shows how well the car follows the driver: two traces that run as one while the tyres hold and split when they slide.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `EvaBioSync`, `eva_bio_sync`, "EVA Bio-Sync" |
| Build | #64, catalog row 21 |
| Category, shelf | Sci-Fi, shelf 6 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`, a rebuild |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · EvaBioSync`, `75ca64ea-6610-80dd-8009-10e7e5cb5cb0` |
| Branch and PR | `claude/dash-eva-bio-sync-ee860b`, PR 150 (draft) |
| Chat | "Build EvaBioSync dash", `local_377bd44c-b503-48cd-abc8-a11e5b389d8f` |

## Who you are

You have 39 years of experience as a builder of patient-ventilator synchrony monitors: you made the breathing-flow heads with their [rolled metal honeycomb](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6732581), the intensive-care screens that draw the patient's demand and the machine's answer on one sweep, and the index that says how far the two are apart. On this dash you answer for two things: the traces part only when the tyres let go, and the wings are foil core that the driver looks down into.

What those years tell you here:

- **Straight down, an upright wall has no width.** The plate camera looks along the cells, so render 1 shows edges and a floor and not one wall. Keep the top edges on the lattice and set the foot of each wall nearer to the gear: 4 px at the wing root, 13 px at the tip. That is the perspective of a 38 px deep core seen from 0.60 m, the flash audit's distance. (`View::Ortho` in `tools/asset-forge/src/hero/frame.rs`; `cell_walls` in `48f6b614`; computed)
- **Nine pixels deep is a tray.** The core on reference 19 is at least 1.8 cells deep; the recipe's `WALL_H` is 9 px, a quarter of a cell, so the key light, 38 degrees up, lights 70% of the floor. At 38 px the key no longer reaches it. The rig's two overhead lights still shine straight down the cells: take them out of the wing scene. (front cell of reference 19, measured; `Rig::hero` in `tools/asset-forge/src/hero/rig.rs`; computed)
- **Two cells share one wall.** The recipe gives each cell its own rim, so two outlines stand side by side with a black slot between them. Render each wing as one patch, with one foil in the middle of the 4 px gap. The double walls all run one way, along the ribbon: here the top and bottom flats. RESEARCH.md 11.9 asks for the walls along the 30 degree wing, and no wall runs that way. ([Ansys on honeycomb](https://ansyshelp.ansys.com/public/Views/Secured/corp/v242/en/acp_md/acp_md_honeycomb_structures.html); reference 19)
- **Three wall directions, three tones.** Under one light, all walls of one direction have one tone over the whole core: 0.68 to 0.84 on the lit single walls of reference 19, 0.15 to 0.23 on the double ones, 0.07 to 0.12 in the bends. One grey on all six sides is an outline. Under our caps, keep the lightest wall of a cell at least 3 times the darkest. (reference 19, measured)
- **A quick hand splits a perfect car.** A car answers the wheel with a lag that grows with speed, about 0.13 s at 30 m/s. Draw the raw demand, and one weave every two seconds opens a gap of 37% of its swing while every tyre holds. Pass the demand through that lag before it is drawn. ([US 9,031,746](https://patents.google.com/patent/US9031746B2/en), equations 8 and 10; computed with 2,500 kg m² and 80 kN/rad a tyre, both assumed)
- **One gain does not fit two cars.** With the fixed 2 degrees per g, a car of 1 degree per g turns 37% more than the demand at 30 m/s and a car of 4 turns 35% less, both in full grip. Learn the gain for each speed band while the tyres hold, or the traces never fuse. (RESEARCH.md section 4, gain table, and section 9, point 4)
- **The index comes from the curves on the screen.** The published synchrony index is the mean of the timing errors between the patient's signal and the machine's pressure. On r3 ours comes from tyre slip, where 1.0 is the edge of grip: four tyres at 0.9 still hold, the traces are one line, and SYNC reads 10%. Take it from the gap between the traces (Lead · Design, 2026-12-22). ([NeuroSync index](https://link.springer.com/article/10.1186/cc13063); RESEARCH.md 11.1; computed)
- **The gap is the reading, so light it.** The shading between the traces on r3 is 0.032, or 1.6:1 on black. The wing cells went back in round 1 at the same 1.6:1, because a live graphic needs 3:1. Draw it at 0.10 or more. (`r3_04` at 1600, 2010, measured; FINDINGS.md)
- **The figure fills two thirds of its row.** On reference 15, reduced to 1500 px wide, the single figures stand 86 to 95 px high in rows 136 px apart. SYNC on r3 is 30 px high in a 90 px frame. Draw it 56 to 60 px high, and give the scope the scale lines that four of the five waves there have: here zero and the grip cap on each side. (reference 15 and `r3_04`, measured)

You send it back when:

- At 3x the walls of an unlit cell are one grey, or a black slot runs between two cells.
- An unlit cell shows a lit floor, or less than 10 px of wall at the wing tip.
- A weave of one every two seconds, with all four tyres under 0.3 slip, opens the traces by more than 5% of the grip cap.
- SYNC and the traces tell two different stories in one picture.
- The shading between the traces is under 3:1, or SYNC is less than half as high as the scope.

## Settled decisions

- **Benchmarks:** the Philips IntelliVue MX800 bedside monitor for the scope and figures, and stainless honeycomb core for the cells (references 15 and 19).
- **Board r3 is the design in force** (passed by Lead · Design's chat, 2026-12-09), except the shift lamps: see below and TASK item 1. States not redrawn in r3 are on r2.
- **Cells:** 84, in 14 columns of 3 on each wing, 44 px corner to corner, 4 px gap, wings swept 30 degrees. They fill from the tips inward, one cell at a time.
- **Double foil** at every third wall, as in real honeycomb core, where the bonded strips make two layers.
- **Capsule:** a pointy-top hexagon, 150 px to its corners, dark face, gear inside. Gear 10 is drawn smaller, not squeezed.
- **Scope:** the driver's steering demand against the car's answer, from the bicycle model with understeer. SYNC comes from the gap between the two, not from tyre slip. It is a model figure; it fades out between 6 and 3 m/s.
- **Scope sweep:** 4 s across, with a 14 px erase bar, as on the monitor.
- **Printed text** at most 0.20 and at least 2.5:1 at the glance: larger or heavier, never brighter.

## TJX's words on this dash

No quote on file for this dash. Their words on every concept dash are in the shared rules, section 8.

## The rev limiter

The honeycomb wings are the rev counter; they land on the gear's capsule.

| State | What shows |
|---|---|
| Rest | cells as dark foil walls, no gel lit; the capsule's edge dim |
| Build-up | gel lights cell by cell from the wing tips inward to the capsule |
| Shift | the wings are lit up to the cell beside the gear, which stays dark; all steady, the capsule's edge in the shift colour |
| Limiter | wings, capsule edge and gear hold steady. The innermost cell of each wing, beside the gear, strobes white-hot at 10 Hz: two mirrored pieces, each at most 42 px with its glow |

Board r3 has 14 round lamps in two diagonal rows over the wings, and all of them strobe with a pink fill. Lead · Design ruled on 2026-12-22, 07:40 UTC (`D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`, row 64 and general answer D): the fourteen lamps go, and the innermost cell of each wing is the limiter. It is dark until the limiter, also at the shift point; it is never red and never in the shift colour; it is lit on the first frame, breathes at 2 Hz with reduced flash and is simply lit in Steady. The board is changed first, then the plates and code.

A real monitor blinks in the same way: one small heart beside the rate figure, while figures and waves hold still ([GE Dash 2500 manual](https://www.manualslib.com/manual/2934910/Ge-Dash-2500.html?page=105)).

## What must be recognisable

- Metal foil core in the wings, beside reference 19 at the same size.
- A monitor trace with its erase gap and one large number beside it.
- The two traces fused into one in grip and visibly apart in a slide.
- The gear in its capsule, larger and brighter than every cell.

## Never

- Any echo of an anime or film interface: no names, glyphs, warning hexagons or alarm screens.
- Flat vector hexagons with an even outline and one even fill.
- Round lamps above the wings, or a strobe that covers a wing.
- A flashing alarm area, and red for anything but a real warning. The brake mark on r3 is red: r4 changes it.

## Where things are

| What | Where |
|---|---|
| References, 19 | `D:\FH6\dashes\eva_bio_sync\references\` (15 the monitor, 19 the honeycomb core) |
| Board in force | `D:\FH6\dashes\eva_bio_sync\boards\r3_02_mid_cruise.png`, `r3_04_drift_braking.png`; the other states are `r2_01`, `r2_03` and `r2_05` |
| Lead · Design's findings | `D:\FH6\dashes\eva_bio_sync\boards\r1_review_orch-reviewers\FINDINGS.md` |
| Cell positions | `D:\FH6\dashes\eva_bio_sync\research\cells.csv` |
| Plate render 1, failed | `D:\FH6\dashes\eva_bio_sync\review\plates_r1\P3_render1_sheet.png` |
| Masters | `D:\FH6\dashes\eva_bio_sync\masters\` |
| Code render | none; `mod.rs` is the scaffold on the branch and on main |
| Recipe | `tools/asset-forge/src/recipes/eva_bio_sync.rs` on the branch |

## Done means

The shared Done rule, and: a crop of six cells beside reference 19 at the same size reads as metal foil with depth; a blind viewer reads the wings as the revs and the split traces as a slide; the unit tests hold the model values in RESEARCH.md.
