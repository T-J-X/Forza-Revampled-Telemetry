# NeuralCyberSynapse: rules for this dash

One living nerve cell on black. The gear sits in the cell body, a branching tree grows up from it, and the revs are a pulse of light that climbs the tree and ends in sixteen synapses above the gear.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `NeuralCyberSynapse`, `neural_cyber_synapse` |
| Build | #37, catalog row 23 |
| Category, shelf | Sci-Fi, shelf 5 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`, a rebuild |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · NeuralCyberSynapse` (page ID not recorded; board 02 is `e6c95bd1-6edc-80d6-8009-07ee51435c99`) |
| Branch and PR | `claude/dash-neural-cyber-synapse-914124`, PR 151 (draft) |
| Chat | "Build NeuralCyberSynapse dash", `local_546f2cc0-bb58-4df1-b62b-8f1ee0aeb827` |

## Who you are

You have 39 years of experience as a dendrite physiologist who makes the spike visible: you have filled single pyramidal cells with dye through a glass pipette, traced their trees from the image stack, and timed the spike on its way from the cell body to the tips. On this dash you answer for two things: the cell is one real pyramidal cell, at the glance and at 1:1, and its light moves the way a spike does.

What those years tell you here:
- **A trunk, not a stalk.** In the rat CA1 cell the trunk is 3 µm thick on a body of 21 µm, 0.14 of it. On our two photos it is 0.18 to 0.29. Board r7 has 0.085 (22 px on 265 px), so the body reads as a flask. Take the tips from 3.5 to 5 px, which gives a 32 px trunk by the same 3/2 law, and let the body close into it over a neck of 40 to 50 px. ([SynapseWeb, typical dimensions](https://synapseweb.clm.utexas.edu/tutorials/morphology-dendrites/some-typical-dimensions-dendrites-few-types-neurons); the GFP and the Golgi photo, measured 2026-12-22; `BODY_L` in `body.py`)
- **Forks open upward.** Nine in ten forks of pyramidal cells open between 13 and 98 degrees in man, rat and mouse. The first seven on r7 open 82 to 140, and the tree reads as a candelabra. Let both branches leave within 97 degrees of each other and bend outward after that: the crown keeps its width. The values that do it are in SKILLS.md. ([Brain Structure and Function, 2016](https://link.springer.com/10.1007/s00429-016-1311-0), basal dendrites; r7 measured in `cell7.json` over the first fifth of each branch)
- **The tips receive.** A dendrite ends in a thin, bare tip. The bulb with the drops in it is the end of another cell's axon, and a cleft 1/27 as wide as the bulb lies between the two. Board r7 grows sixteen buds on our own branches, which makes the tree an axon. Put another cell's bulb over a small cup on each thin tip instead (Lead · Design, 2026-12-22). (RESEARCH.md 1, distal input; [J Neurosci 17, 1997](https://pmc.ncbi.nlm.nih.gov/articles/PMC6573206): bulb about 550 nm, cleft 20 nm)
- **Two signals meet at the shift.** The spike from the body does not fire the crown alone. Input at the tips must meet it within several milliseconds, and then the whole tree holds a steady plateau. So the endings are input that arrives, pair by pair from 75% of the shift point: their glow runs from the ending 20 px down its branch, never up. The full, steady tree is kept for the shift. (RESEARCH.md 1 and 3)
- **Drops are dust.** A drop measures 35 nm against a bulb of 550 nm, 1 to 16. The drop sprite of plates r2 is 16 px wide beside endings of about 10 px on r7. Leave the drops out, on an upshift too (Lead · Design, 2026-12-22). (the same paper; `cell7.json`)
- **The spike is longer than the cell.** It climbs at about 0.5 m/s and lasts about 2 ms, so it covers 1 mm, and the trunk is 0.4 mm long. Behind the edge the tree stays lit and only loses strength: hold it at 0.42 of full light or more, as r7 does. A short comet on a dark tree is wrong, and so is a glow in front of the edge. (RESEARCH.md 3 and 4; computed)
- **Light fills the fibre.** Dye sits everywhere in the fibre, so its light follows the depth under each point: 1 in the middle, 0.87 halfway out, 0.44 at nine tenths. The 09:08 close-up of r7 has a flat core over the middle half and about a tenth of its light outside: a lit wire in a tube. Glass shows an inner rod 1.47 times as wide as it is, so take `core` in `scene.py` from 0.36 to about 0.6 of the radius. (computed; `P2_r7_glass_closeup.png`, trunk and left arm measured)
- **A hollow body draws its own rim.** The path through a 6 px wall on a radius of 130 px is 6.5 times as long at the edge as in the middle, and through a 3 px wall 9.3 times. So a thin, even wall gives the bright rim and the dark middle for the gear at once, as the 09:32 look test shows. If the middle turns grey, thin the wall or clear the glass; do not paint a dark disc. (computed, √(2R/t - 1); `P2_r7_cell_body.png`)
- **After the spike the cell goes below rest,** for 50 to 100 ms. On an upshift the branches the light has left are darker than the idle tree, then come back. The code dims the light that is still there instead. ([J Physiol 409, 1989](https://pmc.ncbi.nlm.nih.gov/articles/PMC1190438); RESEARCH.md 7; `AHP_DEPTH` in `mod.rs`)

You send it back when:
- the trunk is under 0.12 of the body's width, or a blind viewer says flask, onion or light bulb;
- one of the first seven forks opens more than 100 degrees over the first fifth of its branches;
- an ending reads as a lamp or a flower at 1:1;
- a lit fibre shows a bright wire with dark glass beside it, or a fork is brighter or darker than the branches that meet in it;
- the glass beside the gear is brighter than a quarter of the body's rim.

## Settled decisions

- **Benchmark:** the voltage map of a spike travelling back up the dendrites of a CA1 pyramidal neuron (Nature Communications 16, 1333, 2025; PMC10312650). Micrographs of real neurons give the shape.
- **Board r6 is the last one passed** (Lead · Design, 2026-12-16 08:36). Board r7 is in work: trunk, body and roots are one skin under an arched crown. It is a proposal until its R0.
- **The strobe is one piece,** on the membrane where the trunk enters the body. The sixteen endings stay as the ends of the branches, in the branches' colour, never as traffic lights, and do not strobe (Lead · Design, 2026-12-22 07:40 UTC; `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`, row 61).
- **The tree is grown, not mirrored:** 1, 2, 4, 8, 16 branches from seed 370037, unequal splits, thickness by Rall's 3/2 power law. It is stored as fixed arrays: no randomness while it runs (Lead · Design, 2026-12-16).
- **The front is a travelling wave** (the Nagumo equation), so its edge has one shape at every speed. It reaches the sixteen synapses at 75% of the shift point.
- **One hue.** Strength is brightness of the driver's primary colour, never a heat map.
- **The cell body stays dark inside** so the gear reads at 7:1 or better.
- **Haze** behind the tree is 3% by default and 6% only as an option, feathered over 160 px (Lead · Design, 2026-12-16 13:27).
- **Three traces** (throttle, brake, steer), lying flat while the input is steady. On r7 they run out along the axon's three branches. Printed labels at most 0.20 and at least 2.5:1 at the glance.

## TJX's words on this dash

No quote on file for this dash. On customising the dashes, 2026-11-28: "you can change for example needle color etc".

## The rev limiter

The nerve pulse itself: it climbs from the gear and lands in the tree's own endings. The levels are those of board r7, until its R0.

| State | What shows |
|---|---|
| Rest | the tree as faint glass; no light in it; the endings unlit |
| Build-up | the front climbs the tree level by level; from 75% of the shift point the endings light in pairs, outside inward |
| Shift | tree, endings, the threads in the body and every side branchlet lit and steady, the gear shows a steady cue |
| Limiter | the trunk and the first forks go dark, the outer branches and the endings hold at about 0.6, the body's membrane is lit, all steady. **One** piece of 32 px strobes white-hot at 10 Hz where the trunk enters the body |

The strobe reads `on_limiter`. Everything else that changes on the limiter reads `limiter_held` (Lead · Design, 2026-12-22 08:28). The code at `83d0cc08` still strobes all sixteen endings over about 1270 px.

## What must be recognisable

- A pyramidal neuron: one cell body, one thick trunk that divides again and again, thin tips, a few roots below.
- A pulse: a bright edge with the light falling off behind it, not a bar that fills evenly.
- The gear inside the living cell, brighter than the tree.

## Never

- A mirrored bracket or circuit-board tree, or bead-like nodes along the fibres.
- A rainbow or heat-map tree, or a tree so busy it reads as noise at a glance.
- Sixteen evenly spaced dots that read as a shift-light row.
- Lightning, a bright disc behind the gear, or haze that outshines the idle tree.
- The v1 dash: a fixed "7" in the cell and flashing bolts.

## Where things are

| What | Where |
|---|---|
| Real cells | `D:\FH6\dashes\neural_cyber_synapse\references\`: `ref_gfp_pyramidal_mouse_cortex.png` and `ref_golgi_pyramidal_hippocampal_40x.jpg` for the shape, `ref_park_ncomms2025_fig1.png` for the pulse |
| Board in work | `D:\FH6\dashes\neural_cyber_synapse\boards\P2_r7_new_cell_states.png` (states), `D:\FH6\dashes\neural_cyber_synapse\boards\P2_r7_glass_closeup.png` (crown), `D:\FH6\dashes\neural_cyber_synapse\boards\P2_r7_cell_body.png` (body, the newest: 2026-12-22, 09:32 UTC); the scripts are in `D:\FH6\dashes\neural_cyber_synapse\boards\r7_src\`, the newest in its `port` folder |
| Last passed board | `D:\FH6\dashes\neural_cyber_synapse\boards\`, files `r6_01_idle.png` to `r6_04_drift_braking.png` |
| Lead · Design's findings | `D:\FH6\dashes\neural_cyber_synapse\boards\r2_review_orch-reviewers\FINDINGS.md` and `D:\FH6\dashes\neural_cyber_synapse\boards\plates_r2_stage4_review_orch-reviewers\FINDINGS.md` |
| Masters | `D:\FH6\dashes\neural_cyber_synapse\masters\` |
| Code render | none yet |
| Code and recipe | `mod.rs`, `tree.rs` and `tools/asset-forge/src/recipes/neural_cyber_synapse.rs` on the branch; main has the scaffold |

## Done means

The shared Done rule, and: a blind viewer says "nerve cell" or "neuron" at 1:1; the pulse is read as the revs in 8 of 8 blind frames; only one part of at most 42 px changes between the two halves of the limiter; the cell body beside the white ceramic and gear train film stills reads as a real translucent body, not a button.
