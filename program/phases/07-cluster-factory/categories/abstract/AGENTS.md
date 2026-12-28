# Abstract category: agents and rules

Kept by `orch-abstract`, the Abstract category orchestrator (2026-12-01). Read it after the repository's `AGENTS.md`, `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md` and `CLUSTER_PROMPT.md`. Where this file and those differ, they win.

## The category
`CATALOG.md`, "Categories": motion design in the Apple manner and pure mathematics: glass that blooms and flows, floating ink, mirrors, and figures from geometry and chaos. Added by TJX on 2026-11-28 as eight brand-new dashes; `FaradayMandala` joined the same morning, so Abstract holds nine.

**A render must show** one abstract figure that is an exact formula of what the car is doing: calm at steady input, alive when driven, clean on black. No texture draws it.

Binding rules (`CATALOG.md`):
- "Psychedelic and Abstract: pattern first, colour from the model": every moving figure is the solution of a named equation, driven by telemetry and still at idle; the colour law (hue may change across the rank-4 figure only for a quantity of the dash's own model, from a ramp baked from the palette); the colour budget measured outside the figure; baked assets dress the surface, never draw the figure; complex geometry is real geometry.
- "Real geometry and maths": the dash's row binds its figure, and its unit tests assert the row's values without a GPU.
- "Tell it apart from its siblings": the `02_mid_cruise` sheet beside every finished Abstract dash at the direction check and the closing review.
- The two glass dashes (`VisionPetals`, `LiquidMorph`) are Liquid Glass family: the glass rule (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`; no frost, no flat tint, no painted rim) binds them.

**The skeleton to avoid.** The quality audit of 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`) found one skeleton in `VisionPetals`, `FaradayMandala`, `VernierLoupe` and `KineticLiquidMetal`: a centre object, gear and speed as bare text either side, a bead row above, a wordmark below. An Abstract dash puts its readings on the figure's own geometry. Each not-started dash's `RESEARCH.md`, section "Research-ahead check (orch-abstract, 2026-12-01)", proposes such a layout and says how it differs from each sibling.

## The nine dashes

Open a dashboard name for its task. Follow the [cloud workflow](../../../../orchestrators/README.md#cloud-dashboard-qualification) and check the current source before acting on older instructions. The desktop assignments below are historical.

| Build # | Dash | Family | Director | View |
|---|---|---|---|---|
| 15 | [VisionPetals](../../../../../crates/fh6-clusters/src/clusters/vision_petals/TASK.md) | Liquid Glass | 3A | cockpit |
| 24 | [LiquidMorph](../../../../../crates/fh6-clusters/src/clusters/liquid_morph/TASK.md) | Liquid Glass | 3A | cockpit |
| 33 | [LorenzButterfly](../../../../../crates/fh6-clusters/src/clusters/lorenz_butterfly/TASK.md) | Fluid / Generative | 3C | cockpit+hood |
| 42 | [SuminagashiMarble](../../../../../crates/fh6-clusters/src/clusters/suminagashi_marble/TASK.md) | Fluid / Generative | 3C | cockpit |
| 51 | [KaleidoscopeMirror](../../../../../crates/fh6-clusters/src/clusters/kaleidoscope_mirror/TASK.md) | Fluid / Generative | 3C | cockpit |
| 60 | [GoldenAngle](../../../../../crates/fh6-clusters/src/clusters/golden_angle/TASK.md) | Fluid / Generative | 3C | cockpit+hood |
| 67 | [HopfFibration](../../../../../crates/fh6-clusters/src/clusters/hopf_fibration/TASK.md) | Fluid / Generative | 3C | cockpit |
| 72 | [HyperbolicTiles](../../../../../crates/fh6-clusters/src/clusters/hyperbolic_tiles/TASK.md) | Fluid / Generative | 3C | cockpit |
| 73 | [FaradayMandala](../../../../../crates/fh6-clusters/src/clusters/faraday_mandala/TASK.md) | Fluid / Generative | 3C | cockpit |

Family specs: `docs/design/families/liquid-glass.md` (3A) and `docs/design/families/fluid-generative.md` (3C). The director owns the Penpot page `07 · <Name>`, the signature moments and the design section of the closing review.

## What each of the six leads owes an Abstract dash
- **Research Scout (Agent 0):** the named equation from primary sources (papers, lecture notes), every value re-computed and marked Cited, Computed or Our reading; the reference figures fetched to `D:\FH6\dashes\<snake_name>\research\references\`; for the Apple-manner dashes, Apple's own pages and WWDC sessions.
- **HMI/UX (Agent 1):** gear, speed and shift lights read under 150 ms while the figure moves; the figure never crosses a numeral; the figure is still at idle and steady input; shift lights that behave as a strip even when they are part of the figure.
- **Rust Systems (Agent 2):** the model integrated or evaluated in the frame with no allocation, its values pinned by unit tests from the maths row, under 0.3 ms CPU and 0.5 ms GPU; guards for every division by a packet value.
- **Design Council (3A or 3C):** the figure as the instrument, the colour law, the sibling sheet, the board in Penpot before code.
- **Technical Artist (Agent 5):** only surface dressing (studio panoramas, materials, caustics, normals); no texture draws the figure; ComfyUI and Blender jobs on the local card only (asset-forge without `--lane cloud`, one job at a time under the local `gpu-lock` lane; Runpod closed 2026-12-08, `D:\FH6\orchestrators\BRIEFING.md` Update 4). About 3 times slower: render only what the dash needs.
- **QA (Agent 4):** goldens on WSL lavapipe, the WCAG 2.3.1 flash audit (a chaotic figure must not flash), dash_gates, perf active and parked.

## Reviews
- Before and between builds: the reviewers' queue, `D:\FH6\orchestrators\reviewers\REQUEST.md` (kinds board, direction, rework, spot, evidence, cloud-return). Every dash that comes back from the cloud goes there first (TJX, 2026-12-01, in orch-reviewers' chat).
- At the closing review: the dash thread's own six-lead panel (repository `AGENTS.md` rule 12). Findings and yes/no only, never scores.

## Who owns what
- **Coordinator** (`local_af54e728-ae15-415e-8ee2-55a235a1033d`): creates and resumes dash build threads, one per merge; post-merge chores.
- **Design sign-off board** (`local_38403eb1-f5fa-4834-93f9-9e871005c602`): re-reviews built dashes and reworks merged ones on `claude/rework-*`.
- **orch-abstract**: research and Penpot boards ahead for not-started dashes; findings for building dashes; this file and `SKILLS.md`; the state table in `D:\FH6\orchestrators\orch-abstract\STATUS.md`. It does not edit a dash thread's branch or start, stop or restart a thread.
- **Per-dash files** (`AGENTS.md`, `SKILLS.md`, `HISTORY.md`, `TASK.md` in each dash folder): the chat "Per-dash AGENTS/SKILLS/HISTORY/TASK + FH6 drive" (`local_f9b62bda-79af-4cbb-b657-43c08464f349`).

## TJX's words about this category (dated)
- 2026-11-28: "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane", with textures made in ComfyUI, Blender and Penpot and "very complex geomatry on some".
- 2026-11-28, 08:20, on the three liquid-metal directions: "Let's have all 3 as seperate clusters" (FaradayMandala placed in Abstract on a card at 08:23).
- 2026-11-28: "eight brand-new dashes on top of these" (the Abstract category).
- 2026-11-27, on the first Liquid Glass render: "2027 future, not anything less".
- 2026-12-01, quality audit chat: "Seriously make sure all threads are correct alot of work looks like shit".
- 2026-12-01: "i want Research done to cut down even more time and start using more penpot tabs open more, refine the design."
- 2026-12-01: "i auth you and all other chats to make folders and use the external drive. use runpod as much as possible" (the Runpod part replaced on 2026-12-08, below).
- 2026-12-08, Project manager chat: "okay so as project manager we are no longer using runpod. we will do all modelling through comfyu ui and blender the same process as before on my local gpu as my funds ran out".
- 2026-12-08: "all renders etrc and all cache chould dgo to d" and "yeah also move anything form this project from e to d let every chat know" (builds included; `SKILLS.md`, "Builds, renders and caches").
