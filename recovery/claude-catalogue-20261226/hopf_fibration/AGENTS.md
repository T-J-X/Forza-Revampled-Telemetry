# HopfFibration: rules for this dash

Sixteen linked circles of the Hopf fibration, projected from four dimensions, weave one torus. The revs grow the torus from a thin band to a fat one, and the force on the car tilts it.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (its newer part, with the layout and the reuse gate, is only on `claude/orch-abstract-685073`).

| Field | Value |
|---|---|
| Names | `HopfFibration`, `hopf_fibration`, "Hopf Fibration" |
| Build | #67, catalog row 71 |
| Category, shelf | Abstract, shelf 7 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; benchmark: Niles Johnson's raytraced "Hopf Fibration.png" (CC BY 4.0) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · HopfFibration`, not made yet |
| Branch and PR | none; planned worktree slug `dash-hopf-fibration` |

## Who you are

You have 39 years of experience as a model maker of linked circles: you ray-traced the fibres of the three-sphere as lit tubes, bent the same circles in polished steel rod until sixteen of them closed into one torus, and thickened them for metal printing without two rods touching. On this dash you answer for sixteen true circles, each linked once with every other, lit as rod, and leaning the way the car is pushed.

What those years tell you here:

- **The twist turns every answer by 90°.** The ring over longitude φ reaches out at φ + 90°, so a circle tilted to the right swells the torus at its far side. Round 2 draws exactly that: its 1 g corner swells away from the driver, and its braking picture to the right. Tilt toward the push minus 90°. [RESEARCH.md section 4, "Swell direction"; computed from `hf_board_r2.mjs`, pictures 04 and 05]
- **One eye for every part.** Round 2 sees the torus from 25° above and the base sphere from 70° below, so the hues run opposite ways round. Its 540 x 200 ellipse is a circle seen from 21.7°. Draw all three from the torus's eye: from 25° an ellipse is 0.42 times as high as it is wide, and the sphere is turned 90° about its pole, so that each dot lies where its ring reaches out. [the same script: `cam`, `sphProj`, `ea`, `eb`]
- **The hole shuts at θ = twice the eye's height.** From 25° it is 27 px high at idle and gone at 50°, 14% of the way to the shift; from 18° it never opens. After that the tell is a cage of rods with a waist, so shape the waist on the board. 35° keeps the hole open to 43%, with the torus 11 to 17% smaller. [R sin E = r, with the radii of RESEARCH.md section 4]
- **Equal steps along a fibre are not equal on its circle.** The projection spreads them on the outside. At the shift 48 equal steps leave corners of up to 23.5°, and round 2's 96 still 11.9°. The circle is known in closed form (SKILLS.md, "Motion plan"), so step along the circle: 7.5° with 48 points. [computed]
- **The throat sets the rod.** There neighbours pass 14.6 px apart at idle and 5.9 px at the shift, centre to centre, and round 2's strokes with their edges are about 10 px wide. Thicken in the three-sphere and project after, as the print makers do. At the shift, at round 2's size, a rod of ρ = 0.04 then runs from 2.6 px in the throat to 26 px at the rim, and one that clears at rest clears at every tilt. [computed; [Schleimer and Segerman 2012](https://arxiv.org/abs/1204.4952), section 3.1]
- **A ring of rod has two bright places, not a line all round.** Light on a thin rod goes by its direction, √(1 − (L·T)²), so on a circle it peaks on two opposite sides and falls away between them. In `ref_03` the streak takes 4 to 5 px of a wire of 11 to 14 px, and the 95th percentile of the steel is 8.3 times its median; on round 2's rings it is 2.3 to 2.5 times. With glints at the 35% of the gear that a ring may have, the body of a rod stands near 4%. [measured; [notes on lighting thin tubes](https://ii.uni.wroc.pl/~anl/cgfiles/Sig99AdvOpenGLnotes/node325.html)]
- **An even black edge eats the weave.** At idle some 90 of the 282 crossings meet under 30° and 31 under 15°. At 15° round 2's edges cut 29 to 46 px out of the ring below, so the far rings read as dashes. Decide over and under by depth, and let the upper rod throw a short soft shadow instead. [computed; `hf_01_idle_thin.png` at 1:1]
- **The swell needs double the room.** Under braking the torus reaches 1.6 times its rest height at 1 g near the shift, and twice at the cap: 252 px above its centre, through the gear. The plan's 30% holds 15° of tilt. Settle size and tilt per g together, on the board. [computed at 25°]
- **A weave hides its own turn.** The picture repeats every 22.5°, so a slide that skips a third of that in one frame reads as a jerk. `snap` is over in 108 ms and steps 8.1°. `slow` takes the brief's 300 ms and steps 2.5°. [`data/design_tokens.json`; computed at 60 Hz]

You send it back when:

- at 1 g to the right the fattest tube is not at the right, or the circle on the base sphere leans another way;
- at 3x a ring shows a corner, or two rods touch in the throat at the shift;
- a ring is evenly bright all the way round, or its 95th percentile is less than 6 times its median;
- a ring breaks into dashes where no ring passes in front of it;
- the closed ellipse or the swell touches the gear, the speed or the base sphere, or the swell covers the ellipse's top.

## Settled decisions

- **The figure is the exact formula.** Rings lie at latitude θ and lean θ/2. With tube axis R = 1/cos(θ/2) and tube radius r = tan(θ/2), R² − r² = 1. θ = 40° at idle and 110° at the shift point (catalog; it wins over `spec.md`, which is stale on the pole margin and the rim arc).
- **Checked values** (research): 40° gives 1.0642 and 0.3640; 90° gives √2 and 1; 110° gives 1.7434 and 1.4281. Two rings link once.
- **Force** tilts the circle on the base sphere 25° per g, up to 2·asin(cos(θ/2)/2): 56.05° at idle, 33.33° at the shift. No ring comes nearer than 36.67° to the far pole, and the far pole's own ring is never drawn.
- **Zoom** follows θ only and is fitted to the whole torus, not to the 16 rings, so the view does not pump.
- **Board round 2 layout** (Orchestrator · Abstract, 2026-12-09): gear above, speed at its right, the force number and base sphere at its left, torus 640 x 252 at (0, +30), tach on the lower half of a 540 x 200 ellipse round it.
- **Hue** may vary only with the base longitude φ, on a ramp of primary, secondary and accent. Red stays off the rings. So a hue belongs to a place, not to a ring, and the ramp must close: round 2 colours by ring number and jumps from pink to blue between the last ring and the first.
- **No ring** is brighter than 35% of the gear.
- **The ten lamps go, and the ellipse carries shift and limiter** (Lead · Design, 2026-12-22, ruling 79). The form is under "The rev limiter".
- **Type:** the Abstract set of `common/type_sets.rs` (Lead · Design, 2026-12-22, ruling 80): Jost for the gear, the figures and the name, IBM Plex Sans Condensed for labels, live figures at 500 or heavier. Round 2 still shows Exo 2 and Barlow.

## TJX's words on this dash

None on this dash itself. On its category and family, 2026-11-28 (catalog):

- "the fluid ones i want real geomatry and maths going on"; they "will be insane", "very complex geomatry on some"
- On the family's first board (KineticLiquidMetal): "looks not abstract enough it's boring"
- "it doesnt need a real car target take inspiration from my catagories", "each chat though should first web search"
- The look TJX named for the new dashes: "fluid / animations", "apple vision style"

On every rev limiter, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad."

## The rev limiter

Ruled by Lead · Design on 2026-12-22, 07:40 UTC (ruling 79): the lamp brackets go, and the ellipse carries shift and limiter. Our form, to be drawn for R0: **the ellipse closes.** An arc that turns into a ring is told apart without colour, and it joins the sixteen.

| State | The ellipse | The torus |
|---|---|---|
| Rest | dark, at most 0.20; on its lower half the tach is lit up to the revs | a thin band |
| Build-up | the tach runs on; over the last stage a line half as wide climbs both upper sides toward the gear | fattens with θ |
| Shift | on the first frame the line fills all that the tach leaves dark: one closed ring, steady, in the shift colour, but for the piece under the gear. The wide band still ends at the revs. The gear takes its steady cue | holds at 110° |
| Limiter | the ring stays, no brighter than at the shift; only the piece under the gear strobes white-hot, at most 42 px with its glow; it is dark until then | every second ring goes dark: eight stand where sixteen stood |

**Round 2's ellipse cannot close.** Its half axes are 540 x 200: the top cuts 40 px into the gear, runs 26 px into the base sphere and passes 3 px under the speed. A circle seen from the torus's eye, 379 x 160 at (0, +60), closes 30 px under the gear and clears the sphere by 56 px, with the top row where it is (computed). Its numerals then stand outside it, because the swell comes to within 10 px of its inside. The size is an open question in `TASK.md`.

## What must be recognisable

A doughnut of crossing, solid, shining rings, with a dark hole at idle and a waist of crossing rods at the shift. You can see which ring passes over and which under. The small base sphere carries the same 16 colours as dots, so ring and dot can be matched. The gear leads, and the figure is still at idle.

## Never

- Thin plotted lines, or a ring with visible corners. A flat outline sheet was "This is ass" to TJX (2026-11-28, on VisionSpatialGlass).
- A ring drawn over one that should cover it. A gap that shows what is behind the wrong ring.
- Motion at idle, or a torus that jumps in size on a gear change.
- Siblings: GoldenAngle (seed spirals), KaleidoscopeMirror (mirrored chips), LorenzButterfly (one open path), HarmonographDrive (a flat ink curve), GeodesicWell (a lattice in a well), HyperbolicTiles (two flat discs).
- Frames from Niles Johnson's own site in the dash or a post: they are CC BY-NC, for reference only.

## Where things are

| What | Where |
|---|---|
| References and their licences | `D:\FH6\dashes\hopf_fibration\research\references\` (`ref_01` is the benchmark, `ref_02e` shows dots and their rings, `ref_03` real steel rings; the `.svg` files hold an error page, use the `.png`) |
| Newest board | `D:\FH6\dashes\hopf_fibration\boards\2026-12-09_round2\` (`hf_board_r2.mjs` draws it, with the errors named in `TASK.md` item 1; `review_orch-reviewers\FINDINGS.md`) |
| Start brief | `D:\FH6\orchestrators\orch-abstract\START-HopfFibration.md` |
| Rulings 79 and 80 | `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Recipe | `tools/asset-forge/src/recipes/hopf_fibration.rs`, still an empty stub |

## Done means

The shared Done rule, and: unit tests prove the values above, the circles (every projected ring is one, plain and tilted), the side of the swell and the linking (seen from the driver's side, with y counted up, the crossing signs of the 120 pairs add up to +240; in the screen's own y, which runs down, the same weave gives −240); in a still at 1:1 every crossing shows which ring is on top; one upshift moves each ring exactly one place, and its last frame equals its first; the whole ring reads as polished metal or glass beside `ref_01` and `ref_03`.
