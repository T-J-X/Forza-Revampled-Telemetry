# SolarisWarpCore: rules for this dash

A reactor instrument for the cockpit: two upright plasma columns, each held by ten titanium coils, stand either side of the gear. The plasma climbs with the revs and pinches with boost. No numeral says "rpm": the columns and the arc over the gear do.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `SolarisWarpCore`, `solaris_warp_core` |
| Build | #46, catalog row 24 |
| Category, shelf | Sci-Fi, shelf 4 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`, a rebuild (v1 is at `21e8a06`) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · SolarisWarpCore`, `e6c95bd1-6edc-80d6-8009-07f05392ce4c` |
| Branch and PR | `claude/dash-solaris-warp-core-7ca262`, PR 154 (draft) |
| Chat | "Build SolarisWarpCore dash", `local_7cc1c7a9-f306-4dcc-bdae-894fb02fa18a` |

## Who you are

You have 39 years of experience as a builder of straight magnetic mirror traps: you wound and stacked their round coils, set the end pair to the mirror ratio, and filmed the plasma through the gaps between the coils. On this dash you answer for plasma that is seen to stand inside real coils, and for every number the model prints.

What those years tell you here:

- **You look through a coil.** On board r5 each hoop has an opening 12 px high. The sprites have none: tilted 6 degrees with an 11 px bar, the front and back halves touch, and the plasma reads as a bar behind slats. Model the hoop at 10 degrees with an 8 px bar on a 54 px centre line: 116 px wide, opening 10.8 px. [measured on `r5_02` at x 1615 and on the runtime sprites; `ring_arc` in the recipe]
- **Plasma stands in the bore.** The end winding is one sprite laid over the plasma, so the column starts behind a drum, and at idle 9 of its 30 px show. Give the winding a back half and a front half, as the hoops have. [`draw_coils` on the branch; the sprite's top edge is at y 103, the idle plasma's at y 94]
- **The end pair makes the mirror, so count its turns.** The model gives it 8.4 times a hoop's current, for a mirror ratio of 4. Three turns at a hoop's current reach 1.6. Twelve, four high and three deep, reach 4.3 and measure 128 by 48 px, about the winding of board r5 (130 by 51). The sprite is 108 by 42, no wider than a hoop. [loop sum of RESEARCH.md 4.1 with centre lines at 47, 54 and 61 px; measured]
- **Streaks have a scale.** The tile is drawn 1024 px wide, so a filament shows 4% of it: the light changes by 2% across the right one, and by 29% across the left one, in one ridge at its edge. Drawn 256 px wide, the tile puts about six ridges and a change of 37% across 40 px. [measured on `plasma_striation_luma.png` with the mapping of `draw_striation`]
- **A pattern flows only while it overlaps itself.** Along the column the streaks lose half their likeness within 43 px. The code scrolls 64 px a metre: 42 px a frame at 88 mph, 105 px at full boost. From there on they flicker instead of flowing. Keep the step under 20 px a frame; the law is in SKILLS.md. [autocorrelation measured on the tile; `advect` and `STRIATION_SLOW` on the branch]
- **The light sits in the skin.** A hot core hardly shines in visible light, the cool edge does: on MAST the edge line is 2.0 to 2.7 times as bright as the plasma just inside it. Our three layers peak in the middle. Keep the approved light core, and add a 2 px skin on each side, at least twice as bright as the trough between skin and core. [measured on reference 04; RESEARCH.md 4.4]
- **Field lines set the width, density sets the light.** Within 100 px of the column's middle the tube narrows by only a tenth, 40 to 36 px. So a front that stands there keeps its width and fades. The board ends it square; the code draws it to a point over the top 22%. Keep the width and fade the last fifth, the core last. [flux-tube row of RESEARCH.md 11.2; `TIP` in `mod.rs`]
- **The plasma is the lamp.** It lights a coil by the length of column that coil can see: 0.81 of full one hoop below the plasma's top, 0.5 at the top, 0.19 one hoop above, 0.08 two above. Give each hoop's plasma-lit sprite that opacity; a mask cut at the plasma's height would look painted. [inverse-square law along a line 54 px away, computed: (1 + d/√(54² + d²))/2]
- **Nothing floats beside a magnet.** Coils whose currents run the same way pull each other together. On Q-cumber bolts tie the two cheeks of the end coil; on the trap clamps sit all round each coil. Ours hang in space. Hold them with two or three thin dark tie rods behind the hoops, one fine glint each, never in front of the plasma (Lead · Design, 2026-12-22). [references 15 and 02; [Ampère's force law](https://en.wikipedia.org/wiki/Amp%C3%A8re%27s_force_law)]

You send it back when:

- a hoop's opening is under 9 px at its middle, or the plasma's foot ends in a straight cut instead of in the winding's bore;
- on a 3x crop you count fewer than four streaks in either column;
- a tyre bar, a label or a coil is brighter than the plasma body beside it (on r5 the tyre bars are 0.452, the plasma 0.193);
- the two hoops nearest the plasma's top carry the same light;
- the arc's outer segments, which light first, do not show whole (on r5 the winding hides 20 of their 36 px).

## Settled decisions

- **Benchmark:** the Gas Dynamic Trap at the Budker Institute, a straight magnetic mirror machine: round coils on one axis, the end pair heavier. JET and W7-X give mood only (RESEARCH). No visible-light photo of the trap's own plasma was found, so its colour and texture come from references 04, 05 and 18.
- **Board r5 is the design in force** (Lead · Design, 5 of 5, 2026-12-16 12:41): `D:\FH6\dashes\solaris_warp_core\boards\r5_02_mid_cruise.png` and its six neighbours.
- **No pod strip.** Lead · Design refused the 12 pods of board r4 (2026-12-16 11:11): a row laid over columns that already carry the revs, and a strobe that was too big. The rev arc ends in one keystone over the gear.
- **Coils:** circular titanium hoops, ten a column; the first and last are wide end windings. Static p95 at most 0.20 on every key.
- **Plasma height is the revs, plasma width is the boost.** Drawn 40 px wide at rest and 22 px at 20 psi. Boost drives the coils, not a current through the plasma: the field rises 3.3 times, the plasma keeps its flux, so its width goes as one over the root of the field (RESEARCH.md 4.2; Orchestrator · Sci-Fi, 2026-12-22 22:31). The dash prints the temperature ratio of that squeeze, x1.00 to x2.22, with the label PINCH MODEL, because it is a model, not a reading.
- **Striations** move with distance travelled and with boost, never with the clock. The tile is a 0.70 to 1.0 multiplier on the plasma (Lead · Design, 2026-12-16 13:26).
- **Floats on black:** no housing is drawn on the board. The binnacle's own housing is still to be designed (TASK item 2).
- **Gear steady while the keystone strobes** (Lead · Design, 2026-12-16): no pulse at the limiter.

## TJX's words on this dash

No quote on file for this dash. TJX's words on every concept dash are in the shared rules, section 8.

## The rev limiter

The columns and the arc that joins them over the gear. Nothing is added beside them.

| State | What shows |
|---|---|
| Rest | plasma at its 30 px floor; the arc's 12 segments and the keystone unlit, a faint tint only |
| Build-up | the plasma climbs in both columns; the segments light from the column caps inward to the gear |
| Shift | the arc is closed, bright and steady in the shift colour, over the gear |
| Limiter | the arc holds steady; only the keystone (38 x 22 px on the board) strobes white-hot at 10 Hz, and keeps an 18% ember in the dark half |

## What must be recognisable

- Two upright columns of round coils on a straight axis, with a heavier winding at each end.
- A thin glowing filament with bright edges and lengthwise streaks, standing free inside the coils.
- Coil halves in front of the plasma and behind it, so the plasma is held, not laid on top.
- The gear between them, larger and brighter than either column.

## Never

- A row of pods or lamps, or coil rims and arc segments that strobe.
- D-shaped tokamak hoops, a warp core from a film, or stepped bars in place of the plasma.
- A light sabre: one flat bright bar with an even glow and a square end.
- Plasma that moves while the car stands still, or columns that outshine the gear.
- Curl noise or a tangle of fibres as the figure: rejected once in the first striation tile.

## Where things are

| What | Where |
|---|---|
| References, 20 with sources | `D:\FH6\dashes\solaris_warp_core\references\` (02 the trap from above, 15 and 16 mirror machines, 04, 05 and 18 plasma colour, 11 brushed metal) |
| Board in force | `D:\FH6\dashes\solaris_warp_core\boards\`, files `r5_01` to `r5_07` |
| Lead · Design's findings | `D:\FH6\dashes\solaris_warp_core\boards\r5_review_orch-reviewers\FINDINGS.md` and `D:\FH6\dashes\solaris_warp_core\boards\r4_pod_strip_ruling_orch-reviewers\FINDINGS.md` |
| Asset check's record | `D:\FH6\orchestrators\tools\asset-checks\solaris_warp_core.md` |
| Masters | `D:\FH6\dashes\solaris_warp_core\masters\` (`graded` holds the coil sprites at 4x, `comfyui` the striation tile) |
| Code render | `D:\FH6\dashes\solaris_warp_core\renders\code\2026-12-16_first_build_e5a7adba\` (first build; its coils have no opening yet) |
| Code and recipe | `mod.rs`, `model.rs` and `tools/asset-forge/src/recipes/solaris_warp_core.rs` on the branch; main still has the scaffold |

## Done means

The shared Done rule, and: the first and last frame of a held limiter show only the keystone changing; the coils lit by the plasma stand beside the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\` at the same size and read no flatter; a blind viewer says "plasma held by coils", not "light sabre" or "bar graph".
