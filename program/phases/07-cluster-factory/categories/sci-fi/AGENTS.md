# Sci-Fi category: agents and rules

Written by `orch-sci-fi` on 2026-12-01 (TJX, Project manager chat: "Clusters need sub sections with there catagoreys ... install all agents.md needed , skills , mcps etc"). Read with the repo's `AGENTS.md` (18 global rules), `crates/fh6-clusters/src/clusters/AGENTS.md` (the rules every dash shares, 2026-12-21), `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md`, `CLUSTER_PROMPT.md` and `docs/DESIGN_BAR.md`. Where this file and those disagree, those win.

## The category rule
From `CATALOG.md`, "Categories": film props and real hardware that looks like the future: self-driving vision, a fighter helmet, bio-monitors, warp cores, plasma and high-voltage machines.

A render must show:
- a piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance;
- the machine's own physics doing the telling (lensing, plasma height, a nerve front, a charge ladder), driven by real telemetry, never decoration on a timer: idle is still;
- for a recreation (`TeslaAdas`, `F35HelmetHmd`), the real display's look and conventions, judged side by side with reference photos (memory note `recreation-must-match-reference`); the Sci-Fi category adds no film styling to a recreation.

Family languages: the FUI / film dialect of `docs/design/families/sci-fi.md` (hairlines, three-term neon, magenta for shift and limiter only) for the six concepts; `docs/design/families/adas-hud.md` for the two recreations.

## The dashes, in shelf order

Open a dashboard name for its task. Follow the [cloud workflow](../../../../orchestrators/README.md#cloud-dashboard-qualification) and check the current source before acting on older instructions. The state column records the December 1 handover.

| Dash | Build | Target | Family | Design Council lead | State (2026-12-01) |
|---|---|---|---|---|---|
| [ChronoEventHorizon](../../../../../crates/fh6-clusters/src/clusters/chrono_event_horizon/TASK.md) | #19 | concept | Sci-Fi | 3C | not started; the one dash prepared ahead (pace rule, Update 3): research done, Penpot board round 2 under review |
| [TeslaAdas](../../../../../crates/fh6-clusters/src/clusters/tesla_adas/TASK.md) | #5 | recreation | ADAS & HUD | 3D | merged; the design sign-off board re-reviews it (cars low in detail, black road, grey pods) |
| [F35HelmetHmd](../../../../../crates/fh6-clusters/src/clusters/f35_helmet_hmd/TASK.md) | #28 | recreation | ADAS & HUD | 3D | not started; research done, board round 2 drawn, review parked by the pace rule |
| [SolarisWarpCore](../../../../../crates/fh6-clusters/src/clusters/solaris_warp_core/TASK.md) | #46 | concept | Sci-Fi | 3C | not started; research done, board round 2 drawn, review parked |
| [NeuralCyberSynapse](../../../../../crates/fh6-clusters/src/clusters/neural_cyber_synapse/TASK.md) | #37 | concept | Sci-Fi | 3C | not started; research done, board round 2 drawn, review parked |
| [EvaBioSync](../../../../../crates/fh6-clusters/src/clusters/eva_bio_sync/TASK.md) | #64 | concept | Sci-Fi | 3C | not started; research partial, paused |
| [AeroPlasmaBlade](../../../../../crates/fh6-clusters/src/clusters/aero_plasma_blade/TASK.md) | #55 | concept | Sci-Fi | 3C | not started; hood only; research partial, paused |
| [ArcLadderCascade](../../../../../crates/fh6-clusters/src/clusters/arc_ladder_cascade/TASK.md) | #71 | concept | Sci-Fi | 3C | not started; research partial, paused |

Each dash's research is in its `RESEARCH.md` section 11. Its board ids are in its `README.md`, and the exports and photos are under `D:\FH6\dashes\<snake_name>\` (`docs/storage.md`).

## Keeping the eight apart (CATALOG.md, "Tell it apart from its siblings")
Each has its own skeleton. Keep them so at every board round:
- **ChronoEventHorizon:** a black hole centred under the gear, with an inclined accretion disk and a lensed arch; the strip curves along the arch.
- **F35HelmetHmd:** one-green stroke symbology with no scene: boxed speed and rpm, the gear in brackets top centre, and a ladder and flight-path marker below.
- **TeslaAdas:** a 3D road scene with cars in a grey world.
- **SolarisWarpCore:** two vertical plasma columns at ±305 ringed by coil hoops, with an arc bridge over the gear at shift.
- **NeuralCyberSynapse:** a symmetric dendrite tree rising from a soma; the strip is the tree's own 16 endpoints.
- **EvaBioSync:** honeycomb wings in a V from a hex capsule, lit from the tips inward.
- **ArcLadderCascade:** a 220° capacitor horseshoe round the gear.
- **AeroPlasmaBlade:** a delta-wing planform in the hood view.

The shared risk is "round gear low, structure rising to a straight crown strip" (NeuralCyberSynapse, EvaBioSync, ArcLadderCascade). Each board keeps its strip shape and dominant mass distinct, and the direction check's thumbnail sheet tests it.

## What each of the six leads owes a Sci-Fi dash
- **hmi-design-director (3C hat for the concepts, 3D for TeslaAdas and F35HelmetHmd):** one graphic language, with greeble rationed; magenta only on the strip and the limiter cue; the machine's physics visible at a glance; a recreation reads as its real display at thumbnail size.
- **hmi-ux-lead:** gear, speed and the shift lights read in under 150 ms. Large glowing masses (disk, plasma, tree) stay rank 3 and never out-shout the gear. Unlit lights carry form (a rim), not nothing.
- **research-scout-lead:** every number in the board's geometry traces to `RESEARCH.md`, labelled Cited, Computed or Our reading. A concept names its real benchmark (EHT M87*, the Gas Dynamic Trap, Park et al. 2025, the Marx generator, Werlé's water tunnel, the IntelliVue MX800). A recreation has its reference sheet.
- **tech-artist-lead:** hardware reads as material at 1:1 (titanium hoops, sphere electrode, ceramic insulators), never flat grey slabs: make it with `film-grade-hardware` and hold it to the stills in `D:\FH6\shared\references\film-bar_2026-12-21\`. A ComfyUI grain is vetted at 1:1 (ChronoEventHorizon's prebuilt accretion texture failed KPR8 and KPR9: lattice artefact). Prompts name raw materials only.
- **rust-systems-lead:** the physics tables are built at load or prebuilt and tested against the research's numbers (deflection table, mirror field, Rall widths, RC ladder), with no per-frame allocation. Motion is designed and built with `instrument-motion`. Reuse the kit (`Painter::glow`, `SegmentedBar`, springs, `Hysteresis`) and `common/` (`ShiftLights`, `HeroGear`). The dash's CPU share stays under 0.3 ms.
- **qa-release-lead:** goldens on lavapipe in WSL, byte-identical twice; `dash_gates`; the telemetry matrix row (yaw, pitch, roll and the velocity signs are unverified until a real-game capture, so every use of them has a fallback); the review panel section in `HANDOVER.md`.

## Who owns what
- **Coordinator** (`local_af54e728-ae15-415e-8ee2-55a235a1033d`): creates and resumes build threads, one per merge; post-merge chores; shared-code requests in `common/`.
- **Reworks of merged dashes** (`TeslaAdas`, on `claude/rework-*`): the dash's own chat, from the findings on issue #103 (`program/orchestrators/REWORK.md`). The design sign-off board closed on 2026-12-21.
- **orch-reviewers**: reviews on request through `D:\FH6\orchestrators\reviewers\requests\`. Every cloud-returned build or rework goes there first (TJX, 2026-12-01).
- **orch-sci-fi**: the state table (`D:\FH6\orchestrators\orch-sci-fi\STATUS.md`), research and boards ahead, and findings to building threads. It never edits a dash thread's branch and never starts or stops a thread.

## TJX's words about this category
- 2026-11-27, on the first Liquid Glass render: "2027 future, not anything less" (the bar for every dash).
- 2026-11-29, on a recreation (AmgOneF1): "nothing like the real life version": a recreation copies the real screen (applies to TeslaAdas and F35HelmetHmd).
- 2026-12-01, quality audit chat: "Seriously make sure all threads are correct alot of work looks like shit".
- 2026-12-01, parent chat: "i want Research done to cut down even more time and start using more penpot tabs open more, refine the design."

## Priority and rev limiter (2026-12-09)

- **Priority (TJX, 2026-12-09):** The first four categories, in order, are Motorsport, Hypercar, Apple Vision, Supercar; every other category follows in catalog order, on spare 3070 lane time. Sci-Fi is not one of the first four.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. For this category that means the limiter lives in the dash's own motif (its rings, arcs, glyphs or light); a row of dots or pods beside the motif fails the Done line. TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad."
- **Asset gate:** every 4K master passes Tools · Asset check (A1 to A12) before a dash uses it.
