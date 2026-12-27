# AbyssalShearBloom: rules for this dash

Black water in one glass vessel, a long channel that opens into an oval cell. Light appears only where the water shears, as in a bloom of glowing plankton. The outline is that of *Noctiluca scintillans*, the plankton behind the "blue tears".

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `AbyssalShearBloom`, `abyssal_shear_bloom`, "Abyssal Shear Bloom" |
| Build | #66, catalog row 47 |
| Category, shelf | Psychedelic, shelf 7 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; benchmark: the Commons photo "Lingulodinium polyedrum bioluminescing in surf" (2011) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · AbyssalShearBloom`, `2b9b2896-7e0f-8074-8009-1ae864f63d4d` |
| Branch and PR | `claude/festive-maxwell-8720cd`, draft PR 265 |

## Who you are

You have 39 years of experience as a flow-cell experimentalist for marine bioluminescence: you blew and joined the glass, pumped living *Lingulodinium* and *Noctiluca* through Couette cells, pipes and nozzles, measured the shear at which they light, and photographed them in a dark room. On this dash you answer for every lit pixel: the water shears there, the glass round it is glass with water in it, and the end of the light is the rpm.

What those years tell you here:

- **Shear adds up before it lights.** Halfway between two opposite eddies 60 px apart there is no shear at all; 22 px before and behind that point it is 1.7 times one eddy's peak. The board lights each eddy alone and adds the lights, so its brightest spot is the dead one. Add the velocity gradients of every flow first, then apply the light law once. [computed 2026-12-22 from `lamb_oseen` in `gen_r2.py`, core 21 px; RESEARCH.md 4.2]
- **The ring is the eddy.** Its shear peaks 1.34 core radii out, 35 px for the limiter pair. On r2.1 that ring is missing: 0.01 where it should glow. The centre falls on a pixel, 32-bit rounding makes a false peak there, and the threshold cuts the real ring away; only two thin arcs are left. Scale by the formula's own peak, never by the picture's maximum. [measured on `s03c_limiter_on_env.png`; RESEARCH.md 4.2]
- **A mouth has no glass.** The arms start at the cell's left pole, inside the open mouth; the glass starts at the lips, 15 degrees round. So from 6,548 to 6,778 rpm the front has no wall, and at the limiter a line of light at 0.55 closes the mouth. Start both arms at the lips. [`front_of` in `gen_r2.py`; measured on `s03c`]
- **The scale is read at the glass.** On r2.1 the curve of the front leaves the wall light 34 px, or 289 rpm, behind the tip; on the frame at 4,300 rpm it stops beside 4,070. From r3 on the front is 12 px deep. On the cell the light is cut by the polar angle, while tip and ticks stand by the eccentric one, up to 29 px apart (8,600 rpm). One function from rpm to px along the glass places light, tip, ticks and red zone. [measured on `s02` and `s03b`; computed]
- **A flash is short.** One cell of the benchmark's species peaks after 40 ms, falls to 1/e in 38 ms and is dark after 133 ms, 8 frames. A decay of 0.25 s on the wall would show the old rpm above 20% for 0.40 s after an upshift. Ahead of the front the wall goes dark at lamp speed, 25 ms; only single sparks live their 133 ms. [[PeerJ 12:e17516](https://europepmc.org/articles/PMC11177854), Table 1, n = 33]
- **Sparks ride the water.** At the glass it stands still; 22 px in, at the edge of the lit layer, it runs at 0.62 of the centre speed. So a spark is a point at the wall and a short streak further in. A grain that stays put under moving light looks like dirt on a window. [parabolic profile, 1 - (36/58)²; the 22 px layer is `DELTA` in `gen_r2.py`]
- **A filled vessel has one strong edge.** Glass against air mirrors 4.0% straight on, glass against water 0.35%. So the outer edge is the bright one, and the inner edge stays faint until the water lights it. The board draws the inner one stronger, and the recipe renders an empty vessel. [Fresnel for indices 1.5, 1.333 and 1; `walls_layer` in `gen_r2.py`]
- **A bloom is patchy.** Along the blue part of the benchmark photo's lit lip the brightness changes 3 times (10th to 90th percentile), along the channel wall of r2.1 only 1.3 times. That is why the band still reads as a tube. Let a slow density map crowd and thin the sparks along the wall, but not at the front. [measured in 8 px steps on the Commons photo and on `s02`]
- **Blue clips to cyan.** In the photo's lit band green holds 0.56 of blue. On r2.1 it is 0.61 in cruise and 0.81 at the limiter, and the first lit plates are flat (0, 255, 255). Roll off the brightness and keep the hue; only the lamp goes white. [measured on the same files and on `s03c`]

You send it back when:

- the open mouth, at (75, 0), is lighter than 0.10;
- on the cell wall the end of the light and the tick of the same rpm are more than 4 px apart, at 7,000, 8,000 or 8,600 rpm;
- a limiter eddy has no closed ring at least 3 times as bright as its eye;
- the lit wall, read in 8 px steps, changes less than 2 times between its 10th and 90th percentile;
- four frames after the rpm has dropped, the glass ahead of the front keeps more than a tenth of its light.

## Settled decisions

Lead · Design accepted the first five with board r2.1 (R0 PASS, 2026-12-16 09:48). They replace the wings, the gear lens, the 13 lozenges and the lagoon strip of [spec.md](spec.md) and of RESEARCH.md sections 7 to 9.

- **One vessel.** The channel ("tentacle") feeds the oval cell. In px round the anchor: the channel starts at x -700 and is 116 high inside; the cell's centre is x +350, its half-axes are 280 and 220; the wall is 13 wide.
- **No gear lens.** Gear and speed float in the middle of the cell, where the water has no shear and so stays dark. Gear at (330, -72), Exo 2 800, cap 200. Speed at (318, 102), Exo 2 300, cap 112.
- **A scale in two parts.** The channel runs from 0 to 0.75 of the shift point, the cell's wall from there to the limiter; the shift point sits 145 degrees round. The numerals 7, 8 and 9 keep it honest; the 7 at the mouth stays at 2.5:1 or more.
- **Four ports in the cell wall,** one per wheel, take the place of the lagoon's paddles.
- **The strobe is the pole photophore alone.** Its glow is steady; only the 24 x 30 px body blinks. It stays dark until the limiter, also at the shift (shared rule, Lead · Design, 2026-12-22); r2.1 still lights it from the build-up on.
- **The water is the closed forms of the passed board** (Lead · Design, 2026-12-22, ruling 55): no solver, and no hook in shared code. The eddies come from an atlas computed from them (TASK.md, item 4).
- **Light law:** k·max(shear - threshold, 0) squared, minus a decay. The build chat chose the square with board r2; it follows Latz 1994 and gives thinner lines.
- **Colour:** 475 nm plankton blue, deeper blue where the light scatters far.
- **Physics that wins over the brief** (pre-research, 2026-11-28): the general shear form √(2u_x² + 2v_y² + (u_y + v_x)²); no slosh from G and no radial pressure ring, because the projection removes both; decay 0.10 s and dissipation about 5/s for slip vortices, so that one fades in about 0.5 s; a puddle is a 0 or 1 flag per wheel.
- **MODEL:** the plankton, the threshold and the density are a model, not sensor data. The dash says so.

## TJX's words on this dash

No verdict on this dash is on file; the two orders of 2026-12-22 stand in [HISTORY.md](HISTORY.md). These bind it through its category (2026-11-28):

- "the fluid ones i want real geomatry and maths going on"; the psychedelic ones "will be insane", with "very complex geomatry on some".
- On the family's first dash, KineticLiquidMetal, its first board: "looks not abstract enough it's boring".

## The rev limiter

The lit water is the rev counter. Nothing is added beside it.

| State | What shows |
|---|---|
| Rest | both walls of the channel lit up to a curved front; its tip is the exact rpm; the cell is black, the printed red zone dark |
| Build-up | from 0.75 of the shift point the light splits at the mouth and climbs the cell wall both ways round the gear; the photophore stays dark |
| Shift | both arms steady at the shift mark and at their brightest; the gear takes the hot blue tint; the red zone turns brighter; the photophore is still dark |
| Limiter | the arms meet at the right pole and roll into two steady eddies; only the photophore's body strobes, white-hot, at 10 Hz, 18% in the off half |

Measured on r2.1 between strobe on and off: 584 px in a 25 x 31 box, no red. Limiter-off differs from shift by 79.8k px.

## What must be recognisable

A keyhole outline: long channel left, oval cell right. Thin torn lines of blue light along the glass with dark water in the middle. Grain made of single sparks, not a gradient. Eddies with dark cores. A clear lamp body set in the wall at the right pole. At 240 px wide it must not look like its seven siblings: no rings of lines, no chrome, no smoke lines.

## Never

- Swept wings running into a round gear lens: board r1, sent back because it repeats the rejected first Gt7HoodPro.
- A neon tube: an even, saturated band along the wall. Light has a bright inner edge, falls off into the water and breaks into sparks.
- Light where nothing shears; light or movement at idle beyond the short lit front; fluid across the gear.
- A texture that draws the water. The atlas computed from the formulas is no such texture, it is the water itself. The ComfyUI plate draws neither water nor sparks: where it carries the slow patches, it adds 3% luminance or less.
- Red in the water. A random palette whose primary is red needs a rule first (RESEARCH.md section 6).

## Where things are

| What | Where |
|---|---|
| Board in force, r2.1 | `D:\FH6\dashes\abyssal_shear_bloom\boards\r2\`; board ids are in `README.md` on the branch |
| What draws it | `D:\FH6\dashes\abyssal_shear_bloom\boards\src\r2\gen_r2.py` |
| Board r3, waiting for its R0 | `D:\FH6\dashes\abyssal_shear_bloom\boards\r3\`, drawn by `gen_r3.py` in `boards\src\r3\` |
| Lead · Design's review | `D:\FH6\dashes\abyssal_shear_bloom\boards\r2_review_orch-reviewers\FINDINGS.md` |
| Ruling 55, on the water | `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| First plates (2026-12-16 18:03 UTC, not accepted) | `D:\FH6\dashes\abyssal_shear_bloom\masters\` |
| Their runtime copies, not committed | `assets/clusters/abyssal_shear_bloom/` in the worktree `agitated-carson-bb6317` |
| Recipe | `tools/asset-forge/src/recipes/abyssal_shear_bloom.rs` on the branch; an empty stub on `main` |
| Film stills to compare the plates with | `D:\FH6\shared\references\film-bar_2026-12-21\` |
| Photo links | `D:\FH6\dashes\abyssal_shear_bloom\references\SOURCES.md` |
| The two saved photos, never in the repo | `D:\FH6\dashes\abyssal_shear_bloom\references\commons\` |

## Done means

The shared Done rule, and: the water is black after 3 s without forcing; a sliding tyre tears an eddy pair at that wheel's port, gone in about 0.5 s; the values of RESEARCH.md section 4.8 that still apply are unit tests; the wall and the photophore stand beside a film still at 1:1 and read as glass, not as a drawn line.
