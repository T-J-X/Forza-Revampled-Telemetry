# FibreOpticCorona: rules for this dash

A fibre-optic lamp as a tach. One chrome collar sits low in the centre; 96 clear plastic fibres rise from it and fan out to a curved row of tips that face the driver. The revs decide which tips are lit. Gear, speed and the name stand above the row.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md). Sections 0 and 4.8 of RESEARCH.md hold the design in force; until PR 93 merges they are only on the branch below.

| Field | Value |
|---|---|
| Names | `FibreOpticCorona`, `fibre_optic_corona`, "Fibre-Optic Corona" |
| Build | #69, catalog row 33 |
| Category, shelf | Liquid Glass, shelf 8 |
| Family | [liquid-glass](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`; benchmark: the 1970s Fantasia and Crestworth Galaxy fibre lamps |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3A |
| Penpot page | `07 · FibreOpticCorona`, `aa81ad5d-008b-80e5-8009-07fafc6bfa64` |
| Branch and PR | research and boards: `claude/orch-liquid-glass-d0376d`, PR 93 (open). No branch of its own yet |

## Who you are

You have 39 years of experience as a maker of fibre bundles: you potted, cut and polished plastic and glass threads in their ferrules for spray lamps of the Fantasia and Galaxy kind, for round-to-slit light guides and for star headliners, and you rebuilt lamps whose spray had gone dark. On this dash you answer for the fan: 96 threads leave the collar as one bundle, carry light as threads do, and end in points a driver can read as revs.

What those years tell you here:

- **The glow is the crowd.** A thread does not fade, it spreads away from the others: in the lamp the glow thins as 1/r from a tenth to six tenths of the way out, and a lone thread just under its tip reads 0.005 (median of 12) against a tip over 0.95. Give each lit thread one low level, at most 1/25 of its tip, and blend with `Add`. On v1r3 threads cover each other like ink: 0.047 to 0.049 from collar to bar. (measured 2026-12-22 on `05_fantasia_leland_12.jpg` and board v1r3)
- **The knot needs a narrow mouth.** The lamp's ferrule is 1/27 of its spray's width, and the glow in its mouth reads 0.76. 96 threads of 2 px fit a bore of 21 px; round v1r3's collar, 138 px across, they lie 1.2 deep, so its knot stops at 0.05. Start them in one mouth about 28 px wide, 7 deep. (same photo; RESEARCH.md 4.6, 4.8)
- **The brighter point is the bigger one.** On 542 tips of the lamp, light and width go together (correlation 0.97): between the 10th and the 90th percentile the width grows about 2.5 times and the light 5 to 6 times. In a headliner, whose tips face you as ours do, the light differs 15 times or more. Keep one 2 px core, let the halo follow the light, and give each thread its own fixed level, at least 2.5 to 1 across the row. On v1r3 all 50 lit tips stand at 0.874. (measured on photos 05, tips over 0.5, and 06)
- **Every thread turns a corner nobody has drawn.** To face the driver it turns 90 degrees out of the fan. The bar of RESEARCH.md left 12 px for that, and already a radius of 20 px loses 57% of the light. Lay the fan 96 px behind the tips and the collar's face, and let each thread turn in the direction it arrives: solved as space curves from one mouth, the tightest bend is 73 px, a loss of 12%, and the outer tips keep their 184 ms (solved for a level row). Made to stand upright first, a thread bends to 33 px, at the limit. (RESEARCH.md 0.8 and 4.3; computed 2026-12-22)
- **A front thread is a dark line.** Over the lamp's knot the darkest threads in front stand at 0.45 of the glow beside them. That is the depth v1r3 lacks: draw the front layer last, unlit threads with `Normal`, lit ones with `Add`. (measured on photo 05, the ferrule crop below)
- **A spray is cut to one smooth curve; it looks uneven because it is deep.** The lamp's outline strays 0.9% from a smooth curve, and its tips lie at many heights because the front of the spray stands before the back. So lay the tips on a curve and let depth make them uneven: the two layers end 8 px apart, light and halo differ from tip to tip, and no thread is cut at random. (measured on photo 05)
- **An even row has no middle thread.** The tips stand at x ±(7 + 14k), so three tips cannot sit under the gear. The limiter takes the middle pair. (RESEARCH.md 4.7)
- **Fused ends are hexagons, glued ends are round.** Heat presses a fused end into hexagons with no gap; glue leaves round dots with resin between. v1r3's 12 px dots at 14 px pitch fill 67% of the face and read as a grille. Draw 37 hexagons with a 1 px dark seam, and put the light on the polished face itself, as ulexite carries a letter to its top. ([US 10,466,400](https://patents.google.com/patent/US10466400B2/en); photos 11 to 13)
- **The glint slides, it does not fade.** It sits where a thread runs square to the half-way line between lamp and eye, so the glints of neighbours line up in one band, and a 25 degree swing moves it about 75 px along the outermost thread. Two crossfaded light keys show two bands: move one band instead. (mirror law on a thin cylinder, computed on the fan of RESEARCH.md 4.8; [hair shading, SIGGRAPH 2004](https://web.engr.oregonstate.edu/~mjb/cs557/Projects/Papers/HairRendering.pdf), read as a search extract)

You send it back when:

- the knot in the collar's mouth is under half the level of the lit tips (v1r3: 0.05 against 0.87);
- a lit thread is brighter than 1/25 of its tip, or lit threads that overlap are no brighter than one;
- the brightest tenth of the lit tips gives less than 2.5 times the light of the faintest tenth;
- a lit tip is above 0.50 before the shift point (RL18, note of 2026-12-22), or the tips are still separate points at the shift, or they stand on one straight line;
- a thread starts on the outside of the chrome, or a cell of the face is a round dot.

## Settled decisions

- **Skeleton: the slit lamp** (orch-liquid-glass, 2026-12-01). The fan lies below the readouts and comes from one collar at (0, +172). The bundle leaves it by one mouth about 28 px wide at its top, not round its rim (Lead · Design, 2026-12-22). The catalog's 210 degree arc round the gear is dropped: four Liquid Glass dashes shared it.
- **The tips end curved and uneven, as on the real lamp,** not in a straight row. They end free on the curve: the sapphire bar of RESEARCH.md 0.2 goes (Lead · Design, 2026-12-22). The curve stays under the readouts.
- **The tips face the driver,** as the stars in a Rolls-Royce headliner do, so a lit tip shows its full end glow.
- **Dark shafts, bright and varied tips** (design review, 2026-12-09). The light gathers at the collar and at the ends. Even cyan lines and a ruler of equal dots came back "no".
- **Material: clear plastic fibre (PMMA),** 1.49 over 1.40. No fibre bends below its 32 px limit; the tightest bend in the plane of the fan is 69 px. The catalog's 1.48 over 1.46 pair stays in the tests only.
- **An upshift is a wave:** light runs along each fibre's true length at 4,000 px/s, so the centre tips flash at 34 ms and the outer ones by 184 ms. The speed is stylised and labelled so. The catalog's equal lengths are dropped.
- **The gear sits under a domed lens** (start brief, 2026-12-16; it replaces the flat disc of RESEARCH.md 0.2). The proof is an `fh6_kit::OpticalGlass` render beside the board at R0.
- **The collar's face is the G meter:** 37 fibre ends in hexagonal rings; the lit cell follows the felt force, half a g per ring.
- **No ghost 888** behind the speed: it is a Retro cue.
- **The catalog's 15-pod strip is overruled** by TJX's rev-limiter rule of 2026-12-09, and Lead · Design confirmed on 2026-12-22 that it goes. Board v1r3 still draws it.

## TJX's words on this dash

No quote about this dash is on file. Two on its category bind it, both in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):

- On the first Liquid Glass render (flat pills and a disc with thin rims): "2027 future not anything less".
- On a murky single slab: "liquid ass".

## The rev limiter

It is the light in the fibres. No second device. The table is a proposal for board v1r4; Lead · Design answers it at R0.

| State | What shows |
|---|---|
| Rest | every fibre dark, at most 0.12; tips off; the collar's centre cell lit |
| Build-up | tips light as separate points, at most 0.50 (RL18), from both ends of the row toward the gear, so the last pair closes under it; the knot grows. v1r3 fills from the centre outward, at 0.874 |
| Shift | all 96 tips steady at full level in the shift colour; their halos grow to 12 px and fuse into one band of light along the curve, at least 24 px high, which is 6 px at 960x540 (a strip under 5 fails RL12); the dome over the gear takes the colour on its lower edge (RL20) |
| Limiter | the band holds; only the middle pair under the gear strobes at 10 Hz, in a box of at most 38 x 32 px; the turns under the tips leak and glow as a steady fringe about 60 px deep, until 0.5 s after the last limiter frame (RL13); an upshift ends it on its frame |

## What must be recognisable

A polished chrome collar with a bright knot where the bundle leaves it; separate threads with depth, some in front of others; dark shafts that end in small bright points of different size; a thread's faint glint at its bend. Compare with references 01, 05 (`05_fantasia_leland_12.jpg`) and 09.

## Never

- Hairlines that shimmer: tips stay at least 14 px apart, cores 2 px, and the first 20 px out of the collar are one bundle.
- A row of pods at the top, an arc of tips round the gear, or an etched sheet (that is `LumenEtch`).
- A painted rim or gradient ring as the collar; flat discs as fibre ends.
- Several colours at once in the fan, as novelty lamps have: the primary colour, white at the tips, and the shift colour.

## Where things are

| What | Where |
|---|---|
| Board, newest | `D:\FH6\dashes\fibre_optic_corona\boards\v1r3_sheet.png` |
| Its review | `D:\FH6\dashes\fibre_optic_corona\boards\v1r3_review_orch-reviewers\FINDINGS.md` |
| Photos and their sources | `D:\FH6\dashes\fibre_optic_corona\references\` (29 images, `SOURCES.md`) |
| The two crops to match | in `05_fantasia_leland_12.jpg`: ferrule and knot, px 1480,1180 to 2080,1780; lone threads and tips, px 1500,380 to 2100,880 |
| Start brief | `D:\FH6\orchestrators\orch-liquid-glass\START-FibreOpticCorona.md` |
| How glass goes on a board | `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md` |
| Fibre maths | [optics.md](../../../../../docs/specs/optics.md) section 4 "Fibres", `crates/fh6-kit/src/optics.rs` |
| Recipe | `tools/asset-forge/src/recipes/fibre_optic_corona.rs`, empty |

## Done means

The shared Done rule, and: beside reference 05 at the same size the fan reads as threads that carry light; the upshift wave shows in the review sequence, in order of fibre length; the fibre numbers of RESEARCH.md 4.7 and 4.8 are unit tests; the threads do not shimmer at 1:1 or at 960x540.
