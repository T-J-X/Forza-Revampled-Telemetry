# HyperbolicTiles: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every value below, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `HyperbolicTiles`, `hyperbolic_tiles` |
| Build #, catalog row | 72, row 72 |
| Category, shelf | Abstract, shelf 8 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car; one benchmark object in `RESEARCH.md`. The pre-research named M. C. Escher's woodcut Circle Limit IV (1960), National Gallery of Art 1982.90.9, a {6,4} tiling; the NGA offers no image, so the review measures against Dunham's renditions |
| Views | cockpit only |
| Pattern-setter | no (the family's is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (abstract dashes fall under 3C in the phase 7 mapping). Root AGENTS.md's 3C mandate is written for `RetroCyber` and `SynthwaveOutrun` and does not bind this dash. The 3C director owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five shipped goldens, this dash's references and the reuse gate before drawing.
- DESIGN_BAR §4: only the ten lamps strobe; both rims hold a steady `shift` colour at the limiter; the two machined rims and the model labels are static parts at or under 0.20 relative luminance.
- DESIGN_BAR §5: AHP12 (3× macro of a rim), DGM10 (the tiling values against Dunham, Coxeter and the disc-model sources), DGM11 (one-gear EVs, rev extremes, siblings), DGM15 (pre-flight charts: edge counts per gear, WOLED shimmer at the rim, GPU budget), lavapipe goldens.
- Family spec: the figure sits under the readouts and is still at idle; near-white under 15% of lit pixels.
- Abstract "A render must show" (CATALOG Categories): one abstract figure that is an exact formula of what the car is doing, calm at steady input, alive when driven, clean on black; no texture draws it.
- Abstract colour law (CATALOG, "Psychedelic and Abstract"): any per-edge or per-tile hue stands for a model quantity (the edge's direction class) from a palette ramp, and must survive re-centring (RESEARCH.md §9 item 4); red stays reserved; the colour budget is measured outside the two discs' `Geom` zone; the etched grain is a labelled sparkle map, never the figure.
- Real geometry and maths row: regular tilings {p, q} in Poincaré's and Klein's discs; (p − 2)(q − 2) > 4; corners at tanh(R_h/2) with cosh R_h = cot(π/p) cot(π/q); translation z → (z + a)/(1 + āz), |a| = tanh(t/2); k = 2z/(1 + |z|²); the translation built from the present force each frame, eased to at most t = 1.8, after the re-centring symmetry. Tests: corner radius 0.300743 for {3,7} and {7,3}, 0.397975 for {4,5}, 0.605 for {12,3}; t = 1.2 gives 0.5370 and 0.8337; every Poincaré edge meets the rim at 90° or is a diameter; every Klein edge is straight; full coverage within 3.2 for every t up to 1.8; the edge counts per gear.
- Pre-research corrections (CATALOG brief; they win): up to 202 edges while the plane slides, not 182; add {9,3} 72, {10,3} 60, {11,3} 44; the ease is linear 1.2 t per g up to 1.2 g, then 1.44 + 0.36 tanh((g − 1.2)/0.3); at the 3.2 cut the 6 px rule never acts in Poincaré's disc, so a 6 px cut per gear is proposed (up to 605 edges).
- Brief's Risk line: no tile narrower than 6 px; both discs fade to black over hyperbolic distance 2.8 to 3.2; neither disc has a needle or a scale across its face, so two discs do not read as two dials; edges no brighter than 30% of the gear; about 0.25 ms.
- Flash and telemetry (CATALOG): only the lamps strobe, 10 Hz at 50% duty, 2 Hz breath in gentle mode; the tiling and slide come from verified fields (gear, acceleration, throttle, rpm).

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread exists).

On its category and family:
- 2026-11-28, CATALOG.md "How this catalog was made" (the Abstract category was added that day): TJX asked for "eight brand-new dashes on top of these", psychedelic and abstract, "fluid / animations", "apple vision style".
- 2026-11-28, CATALOG.md "Psychedelic and Abstract": "the fluid ones i want real geomatry and maths going on", the psychedelic and abstract ones "will be insane", and "very complex geomatry on some".
- 2026-11-28 08:13, CATALOG.md `KineticLiquidMetal` brief (the family's pattern-setter): its first board "looks not abstract enough it's boring".
- 2026-11-28, CATALOG.md "Target": "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

On every dash:
- 2026-11-27, CLUSTER_PROMPT.md step 5: "2027 future not anything less".
- 2026-11-23, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- Two dials: no needle, no scale across a disc face; the rev arc lives on the rims only (the brief's Risk).
- A flat outline sheet ("This is ass", tjx-verdicts, Rejected) or a "straight factory" line drawing: the rims are rendered machined rings and the disc faces carry the etched grain.
- Shimmer at the rim on the WRGB panel: thin edges taper and fade by on-screen length (RESEARCH.md §6).
- A tiling that slowly turns because frames stack their motion: the translation is rebuilt from the present force each frame.
- A copied Escher motif (angels, devils, fish): a motif would be texture drawing the figure (colour law rule 5).
- Its siblings (RESEARCH.md §9 item 8): `KaleidoscopeMirror` (a finite flat mirror group with copied chips), `HopfFibration` (linked circles in depth), `GoldenAngle` (points, no line), `FaradayMandala` (one reflective dish; the thumbnail risk is its hexagons, so keep edges thin and faces black). This is the only dash of two flat discs side by side whose cells change side count with the gear.
- The audit's findings across concept dashes (`D:\FH6\audit\2026-12-01\findings.md`): the repeated skeleton of a centre gear lens, plain speed text, a bead row and a wordmark; bare type on black; large empty black areas; grey unlit beads with no form. The audit has no section for this dash.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar, the slide: the felt force translates the plane under both discs by an exact Möbius isometry, so at 1 g the middle tile sits 0.537 of the way to the rim in Poincaré's disc and 0.834 in Klein's, tiles shrink into the leading rim and grow from the trailing one, nothing crosses the rim, and a steady force holds still; the gear chooses {gear + 2, q} and the old tiling gives way over 150 ms; at the limiter only the lamps strobe.
- Its unit tests assert (RESEARCH.md §4): the per-gear table (R_h, Poincaré and Klein corners, area, edge counts at rest and during the slide); the ease values 0.1489/0.2913 at 0.25 g to 0.7163/0.9468 at the limit; every Poincaré edge circle satisfies |c|² = 1 + r² or is a diameter; every Klein edge holds its hyperbolic midpoint; re-centring gives the same edge set as the true translation and a leftover offset no larger than R_h; stacked steps of 0.6 turn the plane 9.70° (the reason never to stack).
- Recognisable parts: two Ø400 discs at (±430, −20), Poincaré's left and Klein's right; the gear (Exo 2 800, cap 170) at (0, −70) between them; ten lamps on a straight line at y −296; tabular speed at (0, +110); mirrored 270° lit rim arcs, numerals on the left disc only; a model label under each disc.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md); copy in `D:\FH6\dashes\hyperbolic_tiles\research\` | written by pre-research, 2026-11-28 |
| Brief copy | [spec.md](spec.md) | the catalog wins where they differ |
| Sources | Drive `hyperbolic_tiles\references\` with `SOURCES.md` (link in RESEARCH.md §2) | Drive not mounted on 2026-12-01: contents unverified |
| Reference photos | 15 entries in RESEARCH.md §2 (Commons tilings with direct URLs; Dunham's renditions as page figures) | none saved locally |
| Penpot page | `07 · HyperbolicTiles` in the master file | not created |
| 4K masters | `D:\FH6\dashes\hyperbolic_tiles\masters\` (Google Drive as fallback); the pre-build masters are in Drive `hyperbolic_tiles/prebuild/` | dash masters: none |
| Runtime assets | [prebuild/manifest.json](../../../../../assets/clusters/hyperbolic_tiles/prebuild/manifest.json), `README.md`, `sheet.png`, `sprites/disc_rim_ring_400_0.png` to `_2.png` | pre-build kit only |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | six rows, the pre-build files |
| Recipe | [recipes/hyperbolic_tiles.rs](../../../../../tools/asset-forge/src/recipes/hyperbolic_tiles.rs) | empty stub |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | [HyperbolicTiles_01_idle.png](../../../../../tests/golden/images/HyperbolicTiles_01_idle.png) and `_02` to `_04` | four scaffold goldens |
| Renders | `mockups/HyperbolicTiles/` (gitignored); `docs/handover-shots/cluster-hyperbolic_tiles-*` | none; `D:\FH6\dashes\hyperbolic_tiles\renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\hyperbolic_tiles\boards\` | empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
