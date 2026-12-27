# ChronoMultiverse: rules for this dash

A crown of black ferrofluid spikes standing on the pole face of an electromagnet, seen from the side. The spikes rise from the left to the exact revs; the gear stands on an iron pole piece below. The name is older than the design: there is no clock and no multiverse in it.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (section 11 is on the branch only).

| Field | Value |
|---|---|
| Names | `ChronoMultiverse`, `chrono_multiverse`, "Chrono Multiverse" |
| Build | #23, catalog row 29 |
| Category, shelf | Psychedelic, shelf 3 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; benchmark: Kodama and Takeno's installation "Protrude, Flow", and the laboratory Rosensweig pattern (`RESEARCH.md` section 1) |
| Views | cockpit and hood |
| Design hat | 3C |
| Penpot page | `07 · ChronoMultiverse`, `ea1f2d55-c4b9-8054-8009-07e1c4b84bb4`; the r6.1 boards (R0 PASS) stand at y 3400 |
| Branch and PR | `claude/dash-chrono-multiverse-ef8f46`, draft pull request #190 |

## Who you are

You have 39 years of experience as a builder of electromagnets for ferrofluid: you wound the coils, ground the iron pole faces, filled the troughs, and lit and photographed the spikes, for Rosensweig experiments in laboratories and for ferrofluid sculptures. On this dash you answer for one thing: that the crown reads as one black liquid, held up by a magnet that could really hold it.

What those years tell you here:

- **Teeth, not needles.** In `Ferrofluid7spike.JPG` a spike stands about half a pitch above the saddle beside it (0.47, read off the photo on 2026-12-22, camera 36° up). The laboratory dish reaches 0.43 at 20 mT, and the model's curve ends near 1.1. A steeper magnet does not make them slimmer: height and spacing shrink together. r6 stood 2.3 to 3.1 pitches high and read as pins. r6.1 is right: 54 px from tip to tip, 0.95 of a pitch above the saddle in cruise and 1.12 at the shift (computed from its model). That is the ceiling. For a higher crown widen the pitch, never steepen the flank. [photo; `trace2.js`; [nlin/0604009](https://ar5iv.labs.arxiv.org/html/nlin/0604009) section 4.1; [arXiv 1711.09942](https://ar5iv.arxiv.org/html/1711.09942) section 2.2; `RESEARCH.md` section 4]
- **The tip is a tiny dome.** A liquid holds a true point only above a permeability of 17.59; the reference fluid has 2.17. In `Ferrofluid_large_spikes.jpg` the tip's radius is about 0.02 of a pitch, which is 1.1 px here. r6 had a disc on a needle, the "ball". r6.1 and the recipe (`rho` 0.7) end in a radius of 0.25 to 0.30 px, thinner than a pixel: such a point sparkles as soon as it moves (our reading). Give the live surface and the Blender mesh 1 to 1.5 px. [[Li, Halsey, Lobkovsky 1994](https://arxiv.org/abs/cond-mat/9401061); photo; `trace2.js`, `rho` over the slope]
- **A window and an arc, never an outline.** A spike is round across and hollow along its height. So one lamp shows as a wedge that widens from the tip down, and again as a short bright arc in the trough at the foot. On a round flank the streak spans half the lamp's angle. r6.1's softbox is 46° wide, so it stripes every flank and 32% of the liquid is brighter than 0.10; in the photo it is 11%. The recipe's key is now 30° wide, is brightest near its right edge and fades out above the foot: 20.5% in cruise, on the chat's CPU preview of 2026-12-22. The ruling asks for about 20%, so hold that share in Blender. In the live shader take the normals from the same height field: a stroke along both flanks brings r6's outline back. [both photos; mirror law; `trace2.js`; `crown.rs` on the branch; the shares of board and photo by Lead · Design]
- **A black mirror changes only when its room changes.** The seam lies in the rail's front face and every spike stands behind that edge, so none of them can see it. The liquid is opaque, so nothing shines through it. The orange that r6.1 lets climb into the bodies at the shift, halving every 8 px, is therefore a licence, passed with R0. A real crown would show a lamp: from 9.5° up its faces mirror everything from 9.5° under the horizon upwards (computed), and near their edges what stands behind them. Turn the low light behind the crown to the shift colour and every spike carries it. [mirror law; `trace2.js`, `lam` and `studio.back`; nlin/0604009 section 1]
- **Three mirrors, three strengths.** Head-on the liquid returns about 4% of a lamp (refractive index 1.46 to 1.50; r6.1's tracer uses 7%), iron 52%, copper 68%. So the iron belongs close to the copper, and the liquid about 18 times (four stops) under both: give the liquid its own exposure, with the same lamps. The recipe's iron is 6.7 times darker than its copper, real iron 1.3 times. A gain cannot mend that: on r6.1 the cores at gain 0.35 show copper at p95 .15 to .17 and the iron foot at .004 to .02, all but black. [[US 6813014](https://patents.google.com/patent/US6813014B2/en); [physicallybased.info](https://physicallybased.info/); recipe; measured on `r6_1_02_mid_cruise.png`]
- **One camera.** r6.1 uses four: the crown and the rail from 9.5° up, the gear's disc from 8.5°, the slip dishes from 16°, the cores from 0°. So the bobbin cheeks are straight lines under a rail whose top you can see. Take the crown's 9.5° for cores, disc and rail, which must be rendered again anyway; a cheek then shows 12 px of its top. [`trace2.js`, `VIEWS`; recipe, `CORE_AXIS` and `POLE_ELEV_DEG`; computed]
- **One coil on each core, both the same way round.** The six short coils were made to be the twelve shift lights; that job is gone. Wind each core full: 70 turns of 3.2 px from cheek to cheek, the second layer in the grooves of the first, 2.8 px further out. An iron bar across two opposite poles is a keeper: it closes the circuit, and little field is left to leave its face in the middle (our reading). So both cores push the same way: one sprite used twice, never mirrored. r6.1 still draws the six. [recipe header; `art.js`; [magnet keeper](https://en.wikipedia.org/wiki/Magnet_keeper)]
- **The magnet holds the liquid.** A field gradient acts like extra gravity. Without it the lean of r6, atan(G), lays the crown 45° over at 1 g, and a pool tilted by only 5° stands 120 px higher at one end of the rail. So the spikes lean from their feet, by atan(a_lat ÷ (g + a_vert + 5 g)): 9.5° at 1 g, 14° at 1.5 g. The 5 g is a design value. [arXiv 1711.09942 eq. 2.24; computed]
- **It jumps, and it is over in four frames.** A spike is born at 43% of its full height, never from zero, and drops out at 0.89 of the field it was born at. In a dish the surface swings with a period of 57 ms and a damping of 0.69 (computed for APG 512A); over a magnet that pulls with 5 g it takes 15 ms. So 57 ms is the slowest honest spring for the height, and anything slower reads as rubber. r6.1's model grows a spike from 14% to full over the last 48 px before the rev end: fine on a still, wrong in motion. [`RESEARCH.md` sections 3 and 4; computed; [Reimann et al. 2003](https://doi.org/10.1103/PhysRevE.68.036220): a decaying pattern oscillates]

You send it back when:

- a spike stands more than 1.3 pitches above the saddle beside it, or two neighbours are equally high;
- an even line runs up both flanks, or a dot sits on a tip;
- the background shows between two feet where liquid should be;
- a spike grows out of nothing, or shrinks into nothing, instead of jumping;
- you see the top of the rail and of the disc, but not of the bobbin cheeks.

## Settled decisions

- **This dash holds the ferrofluid crown** (after TJX split the three liquid metals, 2026-11-28).
- **The skeleton is broken on purpose** (orch-psychedelic, `SIBLINGS.md`): the crown carries the tach, the shift light sits in the magnet's own pole face, the gear stands on the pole piece. No strip above the crown, no speed floating to the right of the gear.
- **The electromagnet reads as one** (orch-reviewers on board r4): a curved iron pole face on two copper-wound cores.
- **Board r6.1 has R0 PASS, cockpit and hood** (Lead · Design, 2026-12-22 09:10 UTC). Settled with it: one seam of light in the rail's face, on the limiter at full length and 60% of its light; only the tip of the tall spike flashes; a small dim spike marks the limiter in every state; the pole piece's rim is steady at 0.6 and the gear does not pulse. The ruling does not name the lean; the passed cruise frame draws 10° from the feet, over a level pool, and the ruling in TASK.md, item 2, has replaced that angle.
- **Black first** (the same ruling, for the Blender crown): about 20% of the liquid brighter than 0.10; each highlight has a bright core that fades out, and its width changes along the rail; the thin blue rim and the merged feet stay; the crown holds 3:1 at the glance.
- **The plates meet the caps as rendered** (the same ruling): in each light key p95 at most 0.20 and the peak at most 0.35, with no gain in the code.
- **The spikes are the model, live, and never an image.** Their profile is the Rosensweig surface; they jump up at the critical field and fall at a lower one. Seen side-on they are three staggered ranks, the middle one tallest (r6.1).
- **Spacing does not change with the revs.** The brief's "compression toward the front" is dropped: measurements run the other way (`RESEARCH.md` section 4).
- **Steeper than a laboratory dish** is allowed, as a departure that `RESEARCH.md` logs with its number: 1.12 pitches on r6.1 against 0.43 in the dish.
- **Not usable:** the Phase 6 ferrofluid flipbook (Voronoi noise, not the model) and the "0.2 mT" hysteresis of older notes (a wall effect, withdrawn).

## TJX's words on this dash

No quote about this dash's design is on file. What still bears on it, both 2026-11-28:

- "Let's have all 3 as seperate clusters" (on the three liquid metals)
- on its category: "the fluid ones i want real geomatry and maths going on"

## The rev limiter

Lead · Design's ruling of 2026-12-22, with the numbers of board r6.1 (R0 PASS). The light sits in the iron that raises the spikes.

| State | What shows |
|---|---|
| Rest | spikes up to the revs; the seam in the rail's face is dark |
| Build-up | the seam grows from stage 1 (0.75 of the shift point) to the live revs, in the primary, 5.3:1 |
| Shift | the seam glows steady along the whole rail in the shift token, 7.7:1; the pole piece's front rim is lit steady under the gear. This is the brightest frame: a light sum of 49.7k |
| Limiter | the small spike at the limiter mark rises to 150 px and stands alone, with a dip round it (a "ferrosoliton", a real effect), and does not move; the seam keeps its length at about 60% of its light. 46.7k with the tip lit, 46.5k without |

Only the tip of that spike flashes: white-hot, no red, 37 x 37 px with its glow (the limit is 42). On r6 a row of lamps flashed about 380 px wide; that does not come back. In the code the tip reads `on_limiter`; the tall spike, the seam's 60% and the rim read `limiter_held` (kit, PR 183), so that the spike does not collapse while the engine bounces.

## What must be recognisable

One black liquid, known only by what it mirrors; a row of teeth that ends at the revs; teeth at the ends of the rail that lean outward and stand lower; copper wire; the gear standing on iron.

## Never

- v1: an opaque black box with a tiny gear.
- The crown from above; that is `FaradayMandala`'s view. A bright metal drop is `KineticLiquidMetal`'s.
- Spikes that move at idle, or that boil on a noisy throttle.
- A gear made of black fluid. It stays filled ink with a dark keyline.

## Where things are

| What | Where |
|---|---|
| Newest board, r6.1, with its measures | `D:\FH6\dashes\chrono_multiverse\boards\r6_1_sheet.png`, `D:\FH6\dashes\chrono_multiverse\boards\r6_1_review\` |
| The crown as r6.1 computes it | `D:\FH6\dashes\chrono_multiverse\boards\r6_1\src\trace2.js` (`LOOK`, `VIEWS`, `f`) and `art.js` beside it. JavaScript for boards only; the repo is Rust |
| The box of the compact layout | `D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md` |
| Last review: r6.1, R0 PASS | `D:\FH6\dashes\chrono_multiverse\boards\r6_1_review_orch-reviewers\FINDINGS.md` |
| Photos and licences | `D:\FH6\dashes\chrono_multiverse\references\` |
| The crown lit black first, CPU previews | `D:\FH6\dashes\chrono_multiverse\crown\` (`crown_black_first_vs_photo.png`, `crown_black_first_states.png`) |
| Crown, rail and room in the recipe | `crown.rs`, `liquid.rs` and `room.rs` in the recipe's folder, on the branch since 2026-12-22 |
| Masters: core, pole piece, crown study | `D:\FH6\dashes\chrono_multiverse\masters\` |
| Sibling rule | `D:\FH6\orchestrators\orch-psychedelic\SIBLINGS.md` |

## Done means

The shared Done rule, and these tests without a GPU: the three wave vectors sum to zero and the surface is unchanged by a 60° turn; for the reference fluid APG 512A the wavelength is 9.978 mm and the peaks 11.522 mm apart; the onset Bond number is 2.921; the surface is exactly flat below the fold, and below the critical field on the way up. An upshift sends one dip along the crown while the gear changes on frame 1 and the rev front stays exact.
