# GeodesicWell: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `GeodesicWell` (`geodesic_well`), `ClusterTheme::GeodesicWell` |
| Build # and catalog row | build #45, catalog row 40 |
| Category and shelf | Apple Vision, shelf 7 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | ADAS & HUD, spec [adas-hud.md](../../../../../docs/design/families/adas-hud.md); pattern-setter `TeslaAdas` |
| Target | `concept`: no real car. [RESEARCH.md](RESEARCH.md) §1 names the benchmark: NASA's artist's concept of Gravity Probe B circling the Earth (Commons `GPB_circling_earth.jpg`), whose grid Commons itself flags as Gaussian |
| Views | cockpit and hood (cockpit anchor (1920, 1835), envelope 1440 × 560; hood anchor (1920, 1760), envelope 1760 × 400) |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

## Who leads

Design Council hat **3D**, the ADAS, HUD and AR director ([phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's 3D mandate is written for `TeslaAdas` (a perspective road with guarded low-speed curvature, the ego car, traffic); this dash takes the same perspective discipline and low-speed guards for a lattice floor with no road and no traffic.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): the five goldens at 1:1, the Drive `geodesic_well\references\` folder and the reuse gate before Penpot.
- **DESIGN_BAR §4**: the twelve pods fill outside-in and are the only part that strobes; the closed ring holds steady; the lattice is live data, and every static part stays at or under 0.20 luminance.
- **DESIGN_BAR §5**: AHP11 envelopes in both views; OOP9 parked GPU cost; DGM10 the curvature and Clairaut sources; DGM11 the well across rev ranges and an EV, and the sibling check; DGM12 memory across cockpit and hood switches; DGM14 gear 10 at (0, −160); DGM15 pre-flight charts (lattice aliasing by speed, the CPU budget of about 512 polyline chunks); DGM13 lavapipe goldens.
- **Family spec**: a state machine, not scenery; one saturated hue for what is in the path; red only for imminent action; the honesty rule (the packet carries no traffic, map or route, so nothing invented is drawn as sensor data, and anything predicted is labelled as predicted); hood variants keep the scene and drop the band.
- **Apple Vision category, "A render must show"**: "Content at two or more real depths, which parallax proves, or graphics fixed to the world. Spatial, not frosted." Category note: the lattice floor and the well are geometry placed in the world under the car; no glass panes. The glass rule binds any glass part of an Apple Vision dash; this dash has none and stays a stroke display.
- **Maths row** (CATALOG, "Real geometry and maths"): z(ρ) = −D e^(−ρ² ÷ (2s²)); the path solves the geodesic equation of that height field in 64 RK4 steps; Clairaut's ρ² dφ/ds is constant on a surface of revolution; a Gaussian well is not Flamm's paraboloid, so the dash does not call it spacetime. Tests assert the centre curvature 7.1111e−6 = (D ÷ s²)² for D = 60, s = 150, and Clairaut's constant along the path.
- **Pre-research corrections** (the brief's "Checked by pre-research" line, which wins): K(0) is per px², and K = 0 at ρ = s, minimum −8.8493e−7 at ρ = 214.42; "ω/v → geodesic curvature" contradicts itself, so the path is a curve with κ_g = ω/v, and Clairaut holds only when driving straight; the category note's "not verified" is out of date (tyre slip and suspension are decoded, offset confirmed at check C); a well sliding toward the felt force bends the path outward (1.56°, 16 px at 1 g); 1 m cells alias at speed, so the cell grows with speed.
- **Comfort and moiré rules** (RESEARCH.md §6, N1 to N6 and M1 to M4): the lattice flows only as the true ground does; no added oscillation; no jitter; lines never under 1 px, faded below a 6 px pitch; neutral hairline ink; a comfort switch that freezes the flow.
- **Flash and telemetry** (CATALOG): only the pod strip strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode.
- **Risk line** (brief): grid at hairline alpha 46 or less, well depth capped at 60 px on screen, lattice faded beyond 1.5 s of travel, the floor never written to bloom; the ring's fill by angle on the ground ellipse, tapering from 6 px near to 3 px far; analytic anti-aliasing and the 24 px minimum pitch; GPU under 0.07 ms.

## TJX's words

TJX has given no verdict on this dash itself. On its category and target:
- 2026-11-28, on the `VisionSpatialGlass` boards, the Apple Vision category's lead dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "This is on path to being insane holy! Love this how it's going".
- On a `VisionSpatialGlass` flat outline sheet (same page): "This is ass".
- 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

On the ADAS & HUD family, tjx-verdicts records no verdict.

## What it must never look like

- **"This is ass"**: a flat outline sheet. The lattice must read as a floor in depth, crowding on the dip's far wall and spreading on the near wall (RESEARCH.md §1, B4).
- **The audit's finding on the family pattern-setter `TeslaAdas`** (2026-12-01): "The road is black with white dashes: no lane surface, no horizon, no depth cue beyond the lines." The well's shape and the lattice crowding are this dash's depth cues and must be visible at a glance.
- **Spacetime or gravity on screen**: the well is a picture of the felt force, unlabelled (RESEARCH.md §5 item 2).
- **Invented objects**: no traffic dents, no route; the family's honesty rule.
- **A busy or nauseating floor**: constant warping or flow that pulls the eye from ranks 1 and 2 (brief's risk); moiré on the WOLED panel.
- **A sibling**: `ArNavWayfinder` (a first-person road with gates and rails), `VisionSpatialGlass` (glass panes), `ChronoEventHorizon` (a small Flamm funnel G meter under an accretion disk); `Gt3RsApogee`'s brief leaves the gravity-well lattice to this dash. The tell: a square lattice floor dented under a light puck.
- **The concept-dash skeleton** of the 2026-12-01 audit (gear lens centre, plain-text speed, beads above, wordmark below, bare type on black).
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment, the grip horizon, works from telemetry: the well's depth tracks |G| and its centre slides toward the felt force by half a σ per g; when any tyre's combined slip exceeds 1.0 the rim tears on the sliding side for as long as the slide lasts and heals on the fast spring; at the shift rpm the ring (drawn at ρ = s, the parabolic line) closes at its near point in the shift colour; at the limiter only the pods strobe while the closed ring holds steady.
- The unit tests assert, without a GPU, the values of RESEARCH.md §4: K(0) = 7.111111e−6; K(s) = 0; the minimum at ρ = 214.418; the total curvature inside ρ < s, 0.177134, and over the plane, near 0; the slope 0.242612 at ρ = s; the b = 90 flyby end point and heading; Clairaut drift; a meridian start keeps x = 0; κ_g = 1/300 on a flat floor matches the circle.
- Both views render, with the hood envelope's flatter camera. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 |
| Brief copy | [spec.md](spec.md) | copy of the catalog brief; the catalog wins |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\geodesic_well\references\` with `SOURCES.md` | 13 references listed in RESEARCH.md §2; no image bytes saved; Drive not mounted on 2026-12-01, contents unverified |
| Penpot page | `07 · GeodesicWell` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; IDs not recorded |
| 4K masters | `D:\FH6\dashes\geodesic_well\masters\` (Drive fallback) | empty |
| Pre-build kit | none: [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md) lists the dash as procedural only by its brief | `assets/clusters/geodesic_well/` does not exist |
| Recipe | [geodesic_well.rs](../../../../../tools/asset-forge/src/recipes/geodesic_well.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/GeodesicWell_01_idle.png` to `_04_drift_braking.png` and `GeodesicWell_hood_01_idle.png` to `_04_drift_braking.png` | eight goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-geodesic_well-*` | none |
| Renders | `mockups/GeodesicWell/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\geodesic_well\` with `research\`, `boards\`, `masters\`, `renders\` | `renders\goldens-main\` holds the eight scaffold goldens; the rest is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
