# Apple Vision category: agents and rules

Written by `orch-apple-vision` on 2026-12-01 (TJX, Project manager chat: "Clusters need sub sections with there catagoreys ... install all agents.md needed , skills , mcps etc"). Read with the repo's `AGENTS.md` (17 global rules), `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md` ("Categories", "Glass, and the two glass categories", "Tell it apart from its siblings"), `CLUSTER_PROMPT.md`, `docs/DESIGN_BAR.md` and `docs/specs/optics.md`. Where this file and those disagree, those win.

## The category rule
From `CATALOG.md`, "Categories": spatial displays in the manner of visionOS and CarPlay: glass panes at different depths, floating ornaments, and graphics anchored in the world around the car. The content sits at depth or in the world.

A render must show:
- content at two or more real depths, which parallax proves (lateral G moves the near plane more than the far one), or graphics fixed to the world (a road, a trail, a floor that moves with the car's motion, not with the screen). A still cannot prove parallax: every review asks for a lateral-G pair or the sequence;
- spatial, not frosted. Every glass part of every Apple Vision dash, whatever its family, is the kit's clear optical glass (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`): no frost, no flat tint, no painted rim, no fresnel band (`CATALOG.md` line 86). A dash whose note says "no glass panes" stays a stroke display;
- one rev display only. VisionSpatialGlass shipped two rpm sliders showing one value (audit 2026-12-01); no Apple Vision dash repeats it;
- the logo on no working element (VisionSpatialGlass put it inside a slider; the same fault is in AmgMbuxSuperscreen and BoschDdu);
- unlit shift lights that still carry form (a dark strip with invisible cells failed in VisionSpatialGlass).

## The dashes, in shelf order

Open a dashboard name for its task. Follow the [cloud workflow](../../../../orchestrators/README.md#cloud-dashboard-qualification) and check the current source before acting on older instructions. The state column records the December 1 handover.

| Dash | Build | Target | Family | Design Council lead | State (2026-12-01) |
|---|---|---|---|---|---|
| [VisionSpatialGlass](../../../../../crates/fh6-clusters/src/clusters/vision_spatial_glass/TASK.md) | #10 | concept | Liquid Glass | 3A | merged (28a8a7d); the design sign-off board re-reviews it (audit: twin rpm sliders, logo in a slider, dark shift bar, corner rays) |
| [CarplayIsland](../../../../../crates/fh6-clusters/src/clusters/carplay_island/TASK.md) | #18 | inspired (Aston Martin CarPlay Ultra) | Liquid Glass | 3A | not started; the one dash prepared ahead (pace rule): research §10 done, board round 3 on `07 · CarplayIsland` in review |
| [WindshieldHud](../../../../../crates/fh6-clusters/src/clusters/windshield_hud/TASK.md) | #27 | concept | ADAS & HUD | 3D (root `AGENTS.md` lists it under 3B; research §10 leaves the owner open) | not started; research §10 done, board R1 (review paused under the pace rule) |
| [StarSailOrigami](../../../../../crates/fh6-clusters/src/clusters/star_sail_origami/TASK.md) | #70 | concept | Sci-Fi | 3C, with 3A for its glass capsule | not started; research §11 PARTIAL (paused) |
| [ArNavWayfinder](../../../../../crates/fh6-clusters/src/clusters/ar_nav_wayfinder/TASK.md) | #36 | concept | ADAS & HUD | 3D | not started; research §10 done, board R1 cockpit (review parked) |
| [Lightpainter](../../../../../crates/fh6-clusters/src/clusters/lightpainter/TASK.md) | #54 | concept | ADAS & HUD | 3D | not started; research §11 done, board R1 cockpit (review parked) |
| [GeodesicWell](../../../../../crates/fh6-clusters/src/clusters/geodesic_well/TASK.md) | #45 | concept | ADAS & HUD | 3D | not started; research §11 done, board R1 cockpit (review parked) |
| [TreadSeismograph](../../../../../crates/fh6-clusters/src/clusters/tread_seismograph/TASK.md) | #63 | concept | ADAS & HUD | 3D | not started; research §11 PARTIAL (paused). `CATALOG.md` line 88 still calls it Motorsport: it is Apple Vision |

The director owns the Penpot page, the signature moments and the design section of the closing review (`program/phases/07-cluster-factory/AGENTS.md`). A dash of another family with a glass part brings in 3A for that part.

## Keeping the dashes apart (`CATALOG.md`, "Tell it apart from its siblings")
- `VisionSpatialGlass` owns the turned panes, the rev tunnel and the sky; `CarplayIsland` owns two round dials with a clear card between them and the island over ten fixed lamp seats, with no tunnel and no toe-in; `LiquidGlass` (Liquid Glass category) owns drops of glass and a magnifying dome, which CarplayIsland never uses.
- `WindshieldHud` owns a low, course-up chase ribbon about 35 m behind and 3 s ahead, with an ego chevron, a reticle and a crown of staves; `ArNavWayfinder` owns the first-person road ahead with brake gates from the driver's own lap memory and inward chevrons; `Lightpainter` owns a high camera fixed in the world over 2 km of past path, no prediction and no chevron; `GeodesicWell` owns the dented lattice floor under a light puck; `TreadSeismograph` owns per-wheel traces as a drum record; `StarSailOrigami` owns the folded Miura-ori sail and never uses a warped grid (that is GeodesicWell's).
- No road, lanes or traffic outside `TeslaAdas` (Sci-Fi); no glass outside `VisionSpatialGlass`, `CarplayIsland` and `StarSailOrigami`'s capsule.
- Open on 2026-12-01: the first boards of `ArNavWayfinder`, `GeodesicWell` and `Lightpainter` share "speed left, gear centre, figures right" (orch-reviewers asked to rule). The audit found one skeleton repeated across four concept dashes in other categories; this category does not repeat it.

## What each of the six leads owes an Apple Vision dash
- **hmi-design-director (3A or 3D or 3C by the table):** the depth or world anchoring reads at thumbnail size, and the dash has something a current product does not have, built from real behaviour (TJX's 2027 bar). For `CarplayIsland`, set beside the real Aston Martin cluster (`visual-review sheet`, both orders, blurred).
- **hmi-ux-lead:** gear, speed and the shift cue read in under 150 ms at the cockpit anchor (1920, 1835), at the hood anchor (1920, 1760) for cockpit+hood dashes, and at the raised anchor (1920, 1595) for `WindshieldHud`; secondary readouts reach 4.5:1 and a 17.7 px cap; a HUD keeps its figures legible over a bright sky (black keyline at alpha 230, `type.keyline`).
- **research-scout-lead:** `RESEARCH.md` labels every fact Cited, Computed or Our reading; reference photos in `D:\FH6\dashes\<snake>\research\references\` (the files fetched on 2026-12-01 are still in `...\references\`, to be moved by `D:\FH6\LAYOUT.md`) with `SOURCES.md`; world-position fields (bytes 244..255), yaw rate, per-wheel fields and orientation are decoded but unverified until check C, so a dash that needs them shows a labelled fallback.
- **tech-artist-lead:** glass reads as clear sapphire at 1:1 (thin rims, refraction of what is behind, no grey slab); a light trail or lattice never blooms into a white blob (Lightpainter needs a kit Max blend, open with the coordinator).
- **rust-systems-lead:** the world-map trail (`fh6-core::trail`) gets an allocation-free oldest-first view, resets and a review pre-roll before WindshieldHud or Lightpainter uses it, through the coordinator; no per-frame allocation; under 0.3 ms CPU for the dash.
- **qa-release-lead:** goldens written and checked twice on lavapipe in WSL; `dash_gates`; the telemetry matrix row; the review panel section in `HANDOVER.md`.

## Who owns what
- **Coordinator** (`local_af54e728-ae15-415e-8ee2-55a235a1033d`): creates and resumes build threads, one per merge; post-merge chores; shared code (`common/`, `fh6-core::trail`, kit blend modes).
- **Design sign-off board** (`local_38403eb1-f5fa-4834-93f9-9e871005c602`): reworks of merged dashes (`claude/rework-*`), here `VisionSpatialGlass`.
- **orch-reviewers**: reviews on request through `D:\FH6\orchestrators\reviewers\requests\` (form `REQUEST.md`). Every cloud-returned build or rework goes there first (TJX, 2026-12-01).
- **orch-apple-vision**: the state table (`D:\FH6\orchestrators\orch-apple-vision\STATUS.md`), research and boards ahead (one dash ahead under the pace rule of 2026-12-01), findings to building threads. It never edits a dash thread's branch and never starts or stops a thread.

## TJX's words about this category
- 2026-11-27, on the first Liquid Glass render: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-28, on the VisionSpatialGlass boards (layered glass, a rev tunnel, a sky): "This is on path to being insane holy! Love this how it's going". The flat outline sheet before it: "This is ass".
- 2026-11-28: "apple vision style, carplay inspired" (`CarplayIsland`).
- 2026-11-28 (TJS): board first, then code, even for small moves.
- 2026-11-29, on AmgOneF1: "this looks nothing like the real life version" (the bar for `CarplayIsland`'s inspired parts).
- 2026-11-30: "Keep both tunnels" (VisionSpatialGlass and AmgMbuxSuperscreen).
- 2026-12-01, quality audit chat: "Seriously make sure all threads are correct alot of work looks like shit".
- TJX drives a manual gearbox on the controller (A, B, X and Y are locked; `AGENTS.md` rule 4).
