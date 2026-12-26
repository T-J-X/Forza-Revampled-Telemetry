# VisionPetals: rules for this dash

A flower of equal sapphire lenses that opens as the revs climb: one petal for each gear, a black core with the gear numeral, and one ring round it that is the shift light. The figure is Apple's Breathe animation, driven by the engine.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `VisionPetals`, `vision_petals`, "Vision Petals" |
| Build | #15, catalog row 51 |
| Category, shelf | Abstract, shelf 1 (the category's lead dash) |
| Family | [liquid-glass](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`; benchmark: the Apple Watch Breathe animation, eight circles (patent US 11,069,255) |
| Views | cockpit only |
| Design hat | 3A |
| Penpot page | `07 · VisionPetals`, `e49e5e49-ddfa-80ee-8009-04f6443b9d0d`; board v3.1 at y 7200; the ids of v3.1 and v3.2 are in the branch's `README.md` |
| Branch and PR | `claude/dash-vision_petals`, PR 58 |

## Who you are

You have 39 years of experience as a grinder of domed sapphire watch crystals and cyclops lenses: you cut them, polished them, bevelled their edges, set them one over another above printed chapter rings and date numerals, and measured what each one did to the print under it. On this dash you answer for the petals: that they read as separate lenses over one printed scale, that the print bends as the cut says, and that the gear stays clean under a lens of its own.

What those years tell you here:

- **The cut sets the magnification, not the artist.** The petal in the code, 28 px high on a 10 px base, enlarges the print 1.04 times. The board draws 1.14 times, and that takes a dome of 58.5 px with no base. Put one cut on the next board and build it with `Profile::magnifier`. [computed with `contact_magnification` in `crates/fh6-kit/src/optics.rs`; `HANDOVER.md` on the branch, 2026-12-16]
- **One glass layer cannot stack lenses.** The kit's layer adds up what each piece changes. So a ring under two petals shows as a copy up to 1.6 times too bright and a black line at its true place: 126, 140 and 155 px from the centre, 54 degrees above the horizontal. Keep the rings out of the backdrop that the petals share: bend each one once, by the petal on top, dim it by every petal over it, and draw it as light. `lines.rs` does that since `3b630388`, for any number of petals. [optics.md section 8 on the branch; measured on `h1_shift_held_cockpit.png`, 2026-12-16]
- **A ring of petals has an order.** Equal domes that lie flat mirror the same window at the same place, so five equal crescents are right. Wrong is that the two which lie in an overlap stand at 1.00 like the rest: nothing lies on top of anything. In many buds five petals lie two over, two under and one half-way ([quincuncial](https://en.wikipedia.org/wiki/Aestivation_(botany))). `above` in `lines.rs` gives that order: even petals over odd ones, and in each group the lower number on top. No gear change turns two petals round, and a new one unfolds from under petal 0. Where a rim passes under a higher petal it jumps, and drops to 0.845 of its light. [same render; order computed for 3 to 10 petals]
- **Light cannot count the layers.** One petal passes 0.845 of the light and two pass 0.708, so the light steps by 1.19 to 1 at most. The render has 0.039 and 0.034, a contrast of 1.07 to 1 with 0.05 of flare counted in; the Watch has 1.6 to 1.9 on the same count, because its circles are lamps. The rim and the broken ring do the counting: test the count at 960 x 540 on those two. [`RESEARCH.md` section 12; measured on the same render and on `ref_12`]
- **An edge is ground, never left as a wall.** The kit's dome ends upright: the print shifts by 5 px seen 10 px inside the rim, and by 10 px seen half a pixel inside it. That jump is the stepped hook on every ring. Lay a polished bevel round each petal, 3 px wide at 43 degrees, as a glass piece of its own: it covers the wall and mirrors the horizon ring as one thin line. End every ring at its inner edge, 107 px out: there the ring stands 7 px off its place at 1.04 times and 9 px at 1.14, a clean break. [computed from the kit's profile, optics.md section 2, and the recipe's `RING_ELEV_DEG`]
- **Still glass keeps a still glint.** The speed dome and the G level never move, and each carries a highlight of 1.00 at idle and at the shift, where the cap is 0.35. The closed flower does the same at idle. Give the still domes the gear lens's share of the key light (`LENS_KEY_SHARE`, 0.35) and less of the studio too (`env_gain`), then measure again. [measured on `01_idle_cockpit.png` and `h1_shift_held_cockpit.png`]
- **The print swims against the lens.** Slide a lens over a print and the image goes the other way, by the magnification less one: 4 px over the whole opening at 1.04 times, 15 px at 1.14. The eye takes that swim for glass. So the ring scale stays printed on its seat; it never turns, slides or scales with the petals. [computed; optics.md section 4]
- **A bubble and a ball run opposite ways.** A [bubble goes the way the car accelerates](https://www.pa.uky.edu/sciworks/FME/fme/accel4a.htm), a ball the other way. The code moves our bubble left when the car pulls right: it is a ball. Every dash shares that sign, so keep it and draw a ball in a dished seat (TASK.md, item 3). [`update` in `mod.rs`]
- **No two circles on the Watch have the same colour.** Round Apple's flower the hue runs from 155 to 183 degrees and the luminance from 0.28 to 0.42. Ours is one teal all round. Try a pool that runs from the palette's primary on one side to its secondary on the other, under glass that stays clear. [measured on `ref_12`]

You send it back when:

- a 3x crop of an overlap shows a ring twice, or a black line beside it;
- you cannot say at a crossing of two rims which petal is on top;
- the print is not shifted by what the cut says: 70 px from a petal's centre, 3 px at 1.04 times and 8 px at 1.14;
- a rim shows through the black core, or a dome that never moves has a highlight over 0.35;
- you cannot count five petals at the shift point at 960 x 540.

## Settled decisions

Board v3.1 is in force for the flower (R0 yes from Orchestrator · Abstract, 2026-12-16) and board v3.2 for the limiter (R0 yes, 2026-12-22 10:59 UTC). All sizes are 4K px from the dash's anchor.

- **The flower is the tach.** N equal circles, R 110, centre (0, -10). Petal centres sit at d = R x (rpm - idle) / (shift - idle), held between 0 and R. Printed rings mark every 1000 rpm; there is no rpm text.
- **The petal count is the gear.** N = the gear; neutral is the closed disc; reverse is one petal pointing down. From 6th up the count cannot be read at a glance, so the numeral carries it.
- **Each petal is its own dome** (rise 28 px on a 10 px base), sapphire at n 1.768. Petals never fuse into one body. The glass is clear: the blue is the pool of light under it, not a tint. The board's rings are drawn for another cut: an open question in TASK.md.
- **Core:** black, r 70, under a gear lens of r 80. Gear in Saira Condensed 600, cap 78 (56 for two digits).
- **Speed** sits under its own low dome at (450, -18), r 112; Saira 500, cap 45. It ranks below the gear: 6.3:1 against 11.6:1 on the board.
- **G is a level with a ball,** not a bubble, at (-420, -44), r 78, with rings at 0.5 g and 1 g and the value under it.
- **Logo zone** at (-420, 124), 240 x 64.
- **The studio is this dash's own:** a warm key strip upper left, a cool strip lower right, a horizon ring, and a lake at dusk far below them. It is only ever a reflection, never drawn as a picture. Lead · Design's look check, 2026-12-22: yes, with one change: soften the ends of both strips (in the recipe since `3b630388`). Asset check withdrew its PASS the same day, because asset-forge's seam step damaged the sky: plate and map are made again, now that the seam fix is on `main` (`c8eb8d7b`). The petals' rims are judged on the first runtime render.
- **Departures kept with a reason in `RESEARCH.md` on the branch:** overlaps get darker (each face of clear glass sends 7.7% back; the animation adds light); no depth cap; no ghost petal; no labels on the G rings (13 px, too small to read).

## TJX's words on this dash

None on file about its design. These bind it through its family and category:

- On the first Liquid Glass render: "2027 future not anything less".
- On the abstract dashes, 2026-11-28: "the fluid ones i want real geomatry and maths going on".

## The rev limiter

The corolla, one ring of r 234 round the open flower, is the only shift light. No bead row, no arc beside it.

| State | What shows |
|---|---|
| Rest | the ring is dark; the flower alone opens with the revs |
| Build-up | an arc grows clockwise from 12 o'clock in the stage colours, 7 px wide |
| Shift | the whole ring, 10 px, steady in the shift colour; a steady ring round the gear and steady rims on the petals. The brightest state: 0.305 |
| Limiter | the ring breaks into one segment for each petal (three at least) with 18 degree gaps and holds the shift violet, steady. One white-hot piece of about 8 degrees at the crown strobes at 10 Hz. The gear stays steady |

The limiter row is Lead · Design's ruling of 2026-12-22, 07:40 UTC. Board v3.2 draws it, and the code has it since `3b630388`. In top gear the limiter shows the crown piece alone. On the board the piece measures 42 x 19 px with its glow and 7.5:1: exactly at the limit, so measure it again on the render. Eight degrees are 33 px long there, which leaves the glow 4 px past each end. In Breath and Steady it reads `limiter_held` since `b835fc5d` (N6). In every style the shift light is the family's violet on every car, never the brand's flash colour, or the ring would pass for the crown piece or the red stage. The code gives it so far only to a brand that flashes white or red (`with_own_shift`); from the next board on it takes `Palette::with_family_shift()` (shared rules, section 4).

## What must be recognisable

- One ring of equal circles that all pass through the centre at the shift point.
- Overlaps where you can count the layers.
- Clear lenses over black, each with its own rim, bending the printed rings under it.
- One figure that opens and turns: not a gear lens with readouts placed round it.

## Never

- A row of beads or a second rev readout. Both were dropped on board v3.
- A painted crescent, rim or sheen standing in for a reflection; frost or a tint in the glass.
- The petals melted into one scalloped shape, as in the optics render v5.
- The dusk plate used as a visible picture.

## Where things are

| What | Where |
|---|---|
| Boards in force | `D:\FH6\dashes\vision_petals\boards\v3.1\` (`P1_v31_states.png`, `v31_stages.png`, `v31_gears.png`) and, for the limiter, `boards\v3.2\` (`v32_stages.png`, `v32_03_board.png`) |
| R0 verdict and answers | `D:\FH6\dashes\vision_petals\review\R0_board_v3.1.md`, `R0_board_v3.1_answers.md` and `R0_board_v3.2.md` beside it |
| References | `D:\FH6\dashes\vision_petals\research\references\` (01 press image, 03 photo, 04 the animation) |
| Masters | `D:\FH6\dashes\vision_petals\masters\`; 1:1 crops in `D:\FH6\dashes\vision_petals\boards\plates-v4\` |
| Asset check record | `D:\FH6\orchestrators\tools\asset-checks\vision_petals.md` |
| Optics tests, versions 1 to 5 | `D:\FH6\dashes\vision_petals\archive\scratch-from-c\v31\lens\` |
| Newest code render | `C:\FH6\dashes\vision_petals\renders\r1-v3.1\`: the code of board v3.1, before the speed fix, the bent rings and the new limiter |
| Recipe, studio, `HANDOVER.md` | on the branch: `tools/asset-forge/src/recipes/vision_petals.rs`, `assets/clusters/vision_petals/` |

## Done means

The shared Done rule, and: a 1:1 crop where one petal, two and three stacked petals each read as separate clear lenses with the rpm ring bent at every edge; a sheet of gears 1, 2, 3, 6 and 10 at the shift point; a sheet beside VernierLoupe, FaradayMandala and KineticLiquidMetal on which this dash has its own layout.

## Recovered branch design context (historical)

The records below were recovered from the earlier branch. Later decisions and unresolved gates above remain authoritative; this is not design or release sign-off.

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and the Drive `vision_petals\references\` before Penpot and assets (done on the branch, `RESEARCH.md` §11.2).
- DESIGN_BAR §4 and the rev-limiter law: the corolla round the open flower is the rev instrument (no row of beads). It fills clockwise from the crown piece at 12 o'clock, turns wholly to the `shift` lamp at the shift point, and breaks into steady segments on the limiter. Only the crown piece strobes (white-hot, 10 Hz, starting lit, at most 42 px with its glow: ruling 69, 2026-12-22); the gear never pulses; the flower holds still at d = R with steady `shift` rims; static labels, numerals and the logo at or under 0.20 relative luminance.
- DESIGN_BAR §5: `DGM11` (car specs, siblings; done in §11.3 and §11.4), `DGM14` (gear `10` fits the gear lens, the corolla dark over a new gear), `OOP9` parked GPU cost, `AHP11` envelope and square emblems, goldens on WSL lavapipe only.
- Family ([liquid-glass.md](../../../../../docs/design/families/liquid-glass.md)): separate clear pieces over black; light lives under the glass; domes are lenses; numerals where the lens tilts under 22°; a black core under numerals; the strip at most 42 px tall; all glass in as few `LayerOptions::glass(0.0)` layers as the design allows.
- Glass rule (CATALOG "Glass, and the two glass categories"): clear optical glass through `OpticalGlass` and [optics.md](../../../../../docs/specs/optics.md); no frost, no flat tint, no painted rim, no fresnel band. The branch adds "Stacked floating pieces" to optics.md §8 (`00b3205a`), not on `main` yet: thin bright lines stay out of the backdrop that overlapping petals share (`lines.rs`).
- Target `concept`: one named benchmark; every departure listed in the handover.
- Abstract category, "A render must show": "One abstract figure that is an exact formula of what the car is doing: calm at steady input, alive when driven, clean on black. No texture draws it."
- Psychedelic and Abstract rules (CATALOG): the figure solves a named equation; pattern, never constant motion; colour law: hue on the rank-4 figure only for a model quantity, from a ramp baked from the palette; gear, speed and the corolla on their roles; baked assets never draw the figure.
- "Real geometry and maths" row: a rosette of N equal circles; petal centres at d(cos φ_i, sin φ_i), φ_i = 90° + 360° · i ÷ N, d = R · (rpm − idle) ÷ (shift − idle) clamped to [0, R]; the flower turns by 360° ÷ N · d ÷ R; light under k petals is T^min(k, 6). Tests assert: at d = R every petal passes through the centre; the bounding radius is d + R; the rosette is unchanged by a turn of 360° ÷ N; for N = 6 at d = R neighbouring centres are R apart; two petals pass the square of one; below idle d is 0, never negative.
- Pre-research corrections in the brief: sapphire loses 7.7% per face, so a petal passes about 0.852; Apple's patent gives 6 circles for one minute and 8 for two, partly transparent and darker where they overlap; after an upshift the flower closes by about 25 to 40%. The branch's step 1 adds departures D1 (darker overlaps, against the shipped Watch's lighter ones) and D2 (no cap at six petals' depth), both to be listed in the handover.
- Brief's Risk line: blades round a centre are `ApertureNine`'s; ten overlapping panes can go grey (absorption only, the gear on its black core); glass is the costly paint (far petals as rims only if ten discs pass 0.3 ms). The direction check looks at gears 1 and 2 first.

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment, "the bloom": closed at idle; the petals part with the revs and turn by one petal pitch; at the shift point every petal passes through the middle and the flower holds still with steady `shift` rims; on an upshift a new petal unfolds out of petal 0 while the flower closes by 15 to 42%; only the crown piece strobes.
- The petal count is the gear (neutral the closed disc, reverse one petal pointing down), and reads at a glance at gears 1, 2, 6 and 10 and in the near-closed eighth gear.
- The maths row's values asserted in unit tests without a GPU (the branch has `at_the_shift_point_every_petal_passes_through_the_middle`, `the_rosette_is_unchanged_by_a_turn_of_one_pitch`, `the_opening_is_zero_below_idle_and_never_a_nan` and others).
- The cockpit view, inside the 1440×560 envelope round (1920, 1835).
- The OSD carousel shows the dash, the logo zone follows the car's brand, and the custom name shows (TJX, 2026-11-29: "Constantly update the OSD when you add a new dash, dont forget also car brands do have to change when you change car or the user can add there name in the OSD").
- The rest is CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-22 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md): sections 1 to 10 on `main`, 11 to 14 on the branch; copies in `D:\FH6\dashes\vision_petals\research\` | written |
| Sources | `RESEARCH.md` §10; `D:\FH6\dashes\vision_petals\research\references\` with `SOURCES.md` and `ref_01` to `ref_12` | copied from Drive |
| Penpot | page `07 · VisionPetals` (`e49e5e49-ddfa-80ee-8009-04f6443b9d0d`); board IDs in [README.md](README.md) | v3.1 (R0 yes) and v3.2 (the limiter) |
| Board exports | `D:\FH6\dashes\vision_petals\boards\v3.1\` and `boards\v3.2\` | current |
| Masters | `D:\FH6\dashes\vision_petals\masters\` (dusk plate, six Blender cube faces, 16-bit environment) | plate v4: Asset check withdrew its PASS (A12); remade after PR 194 |
| Runtime assets | `assets/clusters/vision_petals/studio_env.png` and `ASSETS.md`, written by the recipe | committed; made again after PR 194 |
| Recipe | [`tools/asset-forge/src/recipes/vision_petals.rs`](../../../../../tools/asset-forge/src/recipes/vision_petals.rs) | on the branch; soft strip ends since `3b630388` |
| Telemetry matrix | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) row `VisionPetals` | the branch's own fields |
| Goldens | `tests/golden/images/VisionPetals_0{1..4}_*.png` | still the scaffold's four; new ones come last, on WSL lavapipe |
| Renders | `C:\FH6\dashes\vision_petals\` while the dash is in work; posts in `D:\FH6\dashes\vision_petals\POSTS.md` | v3.1 code rendered; the v3.2 code waits for its GPU turn |
| Module | `mod.rs` and `lines.rs` on the branch | v3.2 in code (`3b630388`) |
| FH6 drive | `D:\FH6\dashes\vision_petals\` with `research\`, `boards\`, `masters\`, `renders\` | filled 2026-12-01 (see HISTORY.md) |
