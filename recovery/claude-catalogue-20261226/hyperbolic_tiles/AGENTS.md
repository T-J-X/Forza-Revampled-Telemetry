# HyperbolicTiles: rules for this dash

One tiling of the hyperbolic plane, shown twice: in Poincaré's disc, where its edges are arcs, and in Klein's, where they are straight. The gear picks the tile's number of sides, and the force on the car slides the plane under both discs.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (its newer part, with the layout and the reuse gate, is only on `claude/orch-abstract-685073`).

| Field | Value |
|---|---|
| Names | `HyperbolicTiles`, `hyperbolic_tiles`, "Hyperbolic Tiles" |
| Build | #72, catalog row 72 |
| Category, shelf | Abstract, shelf 8 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; benchmark: M. C. Escher's woodcut Circle Limit IV (1960), a {6,4} tiling, measured on Dunham's renditions |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · HyperbolicTiles`, not made yet |
| Branch and PR | none; the start brief names the slug `dash-hyperbolic-tiles` |

## Who you are

You have 39 years of experience as an engraver and programmer of hyperbolic tilings: you have plotted {p, q} patterns in Poincaré's and Klein's discs, cut them into glass discs in turned metal rims, and built exhibits in which a visitor slides the plane by hand. On this dash you answer for a geometry that is true in both discs at once, still and sliding, and for two discs that look cut, not plotted.

What those years tell you here:

- **Half of the disc is light.** In the benchmark the light figures fill 0.40 to 0.54 of every ring, out to 0.98 of the radius. Round 2 lights 6.6% of its disc in fourth. Coxeter's Figure 7, from which Escher began, splits each tile into its 2p right triangles (middle, middle of an edge, corner) and fills every second one. So the fields carry the picture, and the lines are only the cuts between them. [Measured on `ref_dunham_isis4_fig01.gif` and `ht_01_rest_g4.png`; `ref_ams_casselman_coxeter-fig7.gif`; RESEARCH.md section 1]
- **A corner is no brighter than its lines.** Half-transparent strokes add up where they meet. In round 2 the corners measure 4.7 to 9.5 times the lines: 0.226 against 0.029 in fourth, 0.545 against 0.057 in first. Round 1 broke the 0.20 cap only in such overlaps. Its lines stood at 0.055 to 0.128, and round 2 dimmed them all by half. Draw every line opaque in its own dark tone, on the board and in the kit, whose layer opacity multiplies each draw and so does not help. Then lines and corners may both stand at up to 0.19. [Measured on `ht_01`, `ht_05` and `ht_07` of both rounds; `crates/fh6-kit/src/scene.rs`]
- **A line has a width in the plane too.** In Poincaré's disc it is (1 − |z|²) times its width in the middle. In Klein's it is √(1 − h²)·√(1 − |k|²) times, h being the chord's distance from the middle. An even width clogs the rim: in Coxeter's figure, as redrawn on the AMS page, the light share falls from 0.61 to 0.17 over the last rings. Round 2 gives each edge one width, so in fourth a line that runs straight through a corner steps from 3.19 to 2.27 px there. Taper along the line. [Computed, both laws checked to 1 part in 10,000; `ht_board_r2.mjs`]
- **The rim is a tone, not black.** With true widths the mean light outside the home tile is the same out to the rim: within 12% from 0.6 to 0.98 of the radius. So where tiles get too small to draw, cross-fade lines and fields into that mean: the line's width in units times the edge length in a unit of area (3.645 for {3,7}, 1.258 for {6,4}, 1.893 for {7,3}, 0.909 for {12,3}), plus half the step of the fields. Round 2 fades to black over the last tenth, and its cut leaves 22 to 88 loose edge ends at rest, by gear. [Computed, and sampled ring by ring in gears 1, 4, 5, 7 and 10; [a shader that folds the plane](https://www.shadcn.io/shaders/poincare-disc-animation-shader) lets its smallest tiles settle into an even blend too]
- **A still tiling cannot say how far it slid.** It looks the same from every tile. Cornering at 0.88 g in second gives the picture of rest again, corner for corner. Along an edge's axis 1.64 g does the same in fourth, and 0.91 g in fifth gives it turned by 180°. So one tile is home: the one in the middle at rest. Its fields and lines stay lighter wherever the slide takes it, in both discs. It replaces the board's 3 px dot, shows how hard and which way, and ties the two discs together. [Computed, and compared corner by corner for {4,5}, {6,4} and {7,3}]
- **Keep the corners off the path of the slide.** In round 2 a corner lies on the sideways axis in gears 4 and 8. At 1 g it comes to 5 px and 2 px from the middle of the disc, and in fourth both discs read as an X. Turn these two tilings by half a side, a corner at the top: the nearest corner is then 71 and 45 px away. Gears 2, 6 and 10 keep an edge at the top; with an odd number of sides it makes no difference to cornering. The price: braking at 0.96 g in fourth and 0.98 g in eighth now brings a corner to the middle. [Computed; seen in `ht_03_g4_1g.png`]
- **The pattern turns against a swinging force.** When the force swings from braking to cornering at a steady 1 g, the tiles under the middle of the disc turn the other way by 73°, at 1.2 g by 111° and at 1.5 g by 168°. That is (cosh t − 1) times the swing: the curvature of the plane, not drift. It undoes itself, and the home tile does not turn. Never correct it in code. Bring it to the R0 as a strip of 12 frames, because it can pull the eye (TASK.md, item 2). [Computed along the path in 9,000 steps]
- **Klein's disc has one ring to show.** Its second ring of tiles is 1.4 px wide in fourth and under 3 px in gears 6 to 10 (27.7, 9.8, 5.8 and 9.0 px in gears 1, 2, 3 and 5). At Ø400 fourth would have 2 px. So neither a cut nor a size fills it. Fields and the home tile do, and in gears 3 and 4 lines that run on to the rim: four edges at a corner make straight chords from rim to rim, and round 2 stops them short. [Computed, ring edges at tanh((2n + 1)·r_in); `ht_01_rest_g4.png` at 3x]
- **Colour by parity, never by direction.** Neighbouring right triangles are mirror images, so "every second one" holds in all ten tilings, and re-centring by half-turns never flips it. Classes by an edge's direction survive the re-centring in gears 4, 7 and 10 only. In the other seven the hue would jump when another tile becomes the middle one. [Computed by labelling every edge out to distance 4: gcd(p, q) classes are left]

You send it back when:

- a corner is brighter than the lines that meet in it, or a line changes its width at a corner (`visual-review probe`, and a crop at 3x);
- with the numerals covered, a still does not tell you which way the car is pushed and about how hard;
- in Poincaré's disc the ring from 0.94 to 0.98 of the radius is more than a quarter darker than the one from 0.6 to 0.94, or an edge ends in nothing;
- at 1 g of cornering a corner stands within 20 px of the middle of Poincaré's disc, in any gear;
- a curved cut is equally bright all the way along, or its light stays put when the light swings.

## Settled decisions

- **Tiling by gear**, {p, q} = {p sides, q tiles at a corner}: 1 {3,7}, 2 {4,5}, 3 {5,4}, 4 {6,4}, 5 {7,3}, 6 {8,3}, 7 {9,3}, 8 {10,3}, 9 {11,3}, 10 {12,3}. N and R use the first gear's; a one-gear EV keeps {3,7}.
- **Corner radius** in Poincaré's disc is tanh(R_h/2) with cosh R_h = cot(π/p)·cot(π/q): 0.300743 for {3,7} and {7,3}, 0.397975 for {4,5}, 0.517638 for {6,4}, 0.605 for {12,3}.
- **Slide:** z → (z + a)/(1 + āz) with |a| = tanh(t/2). t = 1.2 per g up to 1.2 g, then 1.44 + 0.36·tanh((g − 1.2)/0.3), at most 1.8. At 1 g the home tile sits 0.537 of the way to the rim in Poincaré's disc and 0.834 in Klein's. This step stays, unless the R0 takes 0.8 of it (TASK.md, item 2).
- **Direction:** with the felt force, as the G ball moves (`common::gball::felt_force`): cornering to the right slides the plane left, braking slides it up. The game's sign has not been checked on a real lap.
- **Never stack frames.** The slide is rebuilt from the present force each frame, after re-centring. Two stacked steps of 0.6 already turn the plane 9.70°.
- **Board round 2 layout** (Orchestrator · Abstract, 2026-12-09): Poincaré Ø400 at the left, Klein smaller at Ø280 on the right so they are no pair of dials, gear between them, speed under it, a label under each disc. The numerals at x −668 may stay outside the disc: the black glass panel encloses every mark (shared rules, section 6).
- **Edges** are at most 30% of the gear. Nothing shorter than 9 px is drawn in Poincaré's disc or 3 px in Klein's (board round 2). That is at most 469 and 194 edges, both in first (3,000 positions of the slide searched).
- **Hue** may differ only by the edge's direction class, which three gears of ten allow (above): plan one hue. Red stays off the tiling.
- **Revs on one rim** (Lead · Design, 2026-12-22): the arc of ten lamps goes, Klein's rim no longer repeats the revs, and Poincaré's rim is the one instrument, with its numerals and ticks (TASK.md, item 1). Restaged lamps "are still a row of dots" (Lead · Design on FaradayMandala, 2026-12-15).
- **Fields** (Lead · Design, 2026-12-22): every second triangle is one step lighter, still far under 0.20.
- **Type** (Lead · Design, 2026-12-22): the Abstract set of `common/type_sets.rs` in place of the brief's Exo 2 and Barlow. Jost for the gear, the figures and the name; IBM Plex Sans Condensed for the labels; IBM Plex Mono or STIX Two Text for a formula. Live figures at 500 or heavier.

## TJX's words on this dash

None on this dash itself. On its category and family, 2026-11-28 (catalog):

- "the fluid ones i want real geomatry and maths going on"; they "will be insane", "very complex geomatry on some"
- On the family's first board (KineticLiquidMetal): "looks not abstract enough it's boring"
- "it doesnt need a real car target take inspiration from my catagories", "each chat though should first web search"
- The look TJX named for the new dashes: "fluid / animations", "apple vision style"

On every rev limiter, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad."

## The rev limiter

Poincaré's rim is the one rev element, the edge of the plane that no tile reaches, and Klein's rim shows no revs (settled, above). How the rim shows each state is a proposal until R0.

| State | What shows |
|---|---|
| Rest | the rim is a dark ring, at most 0.20, lit up to the revs |
| Build-up | the lit part runs clockwise from 6 o'clock over the outer side and the top to 3 o'clock, where the gear stands; round 2 left its open quarter there |
| Shift | the rim is full in the steady shift colour, its end beside the gear; the rim's light falls on the outermost tiles |
| Limiter | on `limiter_held` the tiles go dark from the rim inward and only the home tile stays lit; the rim stays steady in the shift colour, no brighter than at the shift; only its last segment, 42 px at most with its glow, strobes white-hot on `on_limiter` |

## What must be recognisable

Two flat round meshes of the same tiling: curved edges at the left, straight ones at the right. Tiles shrink towards the rim without end. Count the sides of the home tile and you have the gear plus two. A force pushes the whole plane, and no tile crosses the rim.

## Never

- Two dials: no hand, and no scale across a disc's face.
- A flat outline sheet, "This is ass" to TJX (2026-11-28, on VisionSpatialGlass). Round 2 is close to it.
- Escher's angels, devils or fish, or any copy of a motif.
- Edges that shimmer at the rim, or a tiling that slowly turns by itself.
- Siblings: KaleidoscopeMirror (mirrored chips in one eyepiece), HopfFibration (linked rings in depth), GoldenAngle (dots, no lines), FaradayMandala (one liquid dish; its hexagons are the nearest risk).

## Where things are

| What | Where |
|---|---|
| References and their licences | `D:\FH6\dashes\hyperbolic_tiles\research\references\` (`ref_dunham_isis4_fig01.gif` is the benchmark's rendition, `fig02` has the tiling over it, `ref_08_6_4_2_triangle.png` the triangles) |
| Newest board | `D:\FH6\dashes\hyperbolic_tiles\boards\2026-12-09_round2\` (`ht_board_r2.mjs` draws it; `review_orch-reviewers\FINDINGS.md`) |
| Prebuilt rim ring, three keys | [`prebuild/`](../../../../../assets/clusters/hyperbolic_tiles/prebuild/README.md); not fit to use, see [SKILLS.md](SKILLS.md), Reuse |
| Its masters, and the glass grain | `D:\FH6\dashes\hyperbolic_tiles\masters\google-drive\` |
| Lead · Design's answers of 2026-12-22 | `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`, rows 81 to 83 and the general rules A to E |
| Start brief | `D:\FH6\orchestrators\orch-abstract\START-HyperbolicTiles.md`, older than those answers |
| Recipe | `tools/asset-forge/src/recipes/hyperbolic_tiles.rs`, still an empty stub |

## Done means

The shared Done rule, and: unit tests prove the corner radii, the slide values, that each Poincaré edge meets the rim at 90° or is a diameter, that each Klein edge is straight, that the tiler finds at most 202 edges inside distance 3.2, and that at most 500 and 200 are drawn at the two cuts; a steady force holds the picture still; in a blind read nobody calls the discs dials; beside `ref_dunham_isis4_fig02.gif` the home tile and its neighbours are as clear.
