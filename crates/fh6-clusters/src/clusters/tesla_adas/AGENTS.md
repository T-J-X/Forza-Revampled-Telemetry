# TeslaAdas: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that works on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md), which hold the detail these four files point to.

## Catalog row

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this table, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `TeslaAdas` (`tesla_adas`), `ClusterTheme::TeslaAdas` |
| Build # / catalog row | 5 / 15 |
| Category and shelf | Sci-Fi, shelf 2 (`catalog.rs`) |
| Family | ADAS & HUD, spec [adas-hud.md](../../../../../docs/design/families/adas-hud.md), hero frames [heroes/adas-hud/](../../../../../docs/design/heroes/adas-hud/) |
| Target | `recreation`: it rebuilds the driver display of the Tesla Model S and Model X (2021 on) as closely as the sources allow; every departure is listed in `RESEARCH.md` |
| Views | cockpit and hood |
| Pattern-setter | yes (★), for the ADAS & HUD family and the road-scene dashes |
| Status on `main`, 2026-12-01 | ✅ done (rebuild PR #7 and telemetry rework PR #33, both merged 2026-11-28). A rework by the design sign-off board is planned; see [TASK.md](TASK.md) |

## Who leads

Design Council hat **3D** (ADAS, HUD and AR navigation). Root AGENTS.md, Agent 3D, still describes the older concept (a raised eye, lock boxes, blind-spot proximity arcs, a gear pill, a brand-tinted ego). The rebuild dropped those on research grounds (`RESEARCH.md` changes A, C, E, H; handover request 6 asks for that text to follow the rebuilt dash). The real display leads for a `recreation`.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens at 1:1 before Penpot or asset work.
- DESIGN_BAR §4: the shift pills switch on the threshold frame; the rpm and power figures hold at the limiter by hysteresis; the race lap timer falls back to the Track Mode label in free roam; static parts at or under 0.20 relative luminance (V11 lists hood labels and G-meter rings over the cap).
- DESIGN_BAR §5: parked and dimmed GPU cost at or under 0.5 ms; edge transitions (DGM14); goldens on lavapipe in WSL only.
- Family spec, ADAS & HUD: a state machine, not scenery; a grey world, one saturated hue for what is in the path, red only for imminent action. Honesty rule: traffic is a seeded ambient simulation and the road ahead is predicted; never presented as sensor data. "Is not" a lit navy road, a camera that hides the road, traffic larger than the ego.
- Target `recreation`: Tesla's three-part layout (card left, road scene centre, figure column right), the blue path band, the centre-zero power line and the R · N · D row stay recognisable. Departures are `RESEARCH.md` changes A to Q.
- Category Sci-Fi, "A render must show": a piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance. Category note: the real display and its conventions lead; the Sci-Fi category adds no film styling.
- Real geometry and maths: no row in that table. The scene's own maths is in `scene.rs`: curvature from lateral acceleration over speed squared with a 3 m/s floor; stop point d = v² / (2a) with a 2 m/s² floor, shown up to 80 m; lane lines 8 m on, 12 m off.
- Glass rule: not bound (no glass part; V19 NOT ASSESSED). A future glass part follows [docs/specs/optics.md](../../../../../docs/specs/optics.md).
- Psychedelic and Abstract colour law: not bound.
- Flash: only the shift strip strobes. Red stays reserved: tail lamps, the limiter end of the rev line, a tyre far past grip; the red share of lit pixels stays under 5 %.
- Brief's Risk line: the scene can outshout ranks 1 and 2; scene luminance capped except the ego and one in-path object; the speed must pass the blur gate over the ground; no fake distance on a synthetic lead car.

## TJX's words

On this dash:
- "make it japan inspired as we are in horizon 6" (TJX, 2026-11-28; `RESEARCH.md` change M and section "Japan-inspired", `HANDOVER.md` change M, and the transcript of a PC-side helper session of the rebuild thread).
- "Yeah that can be reweworked ASAP to be accurate" (TJS, 2026-11-28 10:52, `HANDOVER.md` "Rework on the full telemetry" and `RESEARCH.md` change Q).
- "never ever dont we always make in penpot first then code ?" (TJX, 2026-11-28, `CLUSTER_PROMPT.md`; the handover records the board came first for this dash, "TJX, 28 Nov 07:09: Penpot first, then code").

No TJX verdict on the look of this dash is recorded. The dash threads' own transcripts (cloud sessions) were not found among this PC's sessions on 2026-12-01.

On the family or category: the ADAS & HUD family and the Sci-Fi category have no verdict of their own in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md). The project-wide bar applies:
- "exactly we want 2027 future not anything less just modern in all fairness" (TJX, 2026-11-27, `tjx-verdicts.md`).
- "force it to use blender and comfyui, we want the best not subpar" (TJX, 2026-11-23, `tjx-verdicts.md`).
- "Seriously make sure all threads are correct alot of work looks like shit" (TJX, 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`).
- "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (TJX, 2026-12-01, the brief of the thread "Dash docs + FH6 drive").

## What it must never look like

- Closest rejected patterns (`tjx-verdicts.md`, "Rejected"): a part-for-part copy that still "looks nothing like" the real display; flat modern widgets below the "2027 future" bar; procedural-only parts.
- The family's "Is not": flat-shaded boxes for cars, a lit navy road surface, a chase camera that hides the road, traffic larger than the ego.
- The honesty rule broken: lock boxes, distances or blue and red highlights on simulated traffic.
- Its own review findings still open (handover "Pre-existing" and "Confirmed, not fixed"): the car outshines the speed at idle and the strip at redline; light escapes the envelope in redline and drift; the strobe can start dark and its off phase equals idle; hood R · N · D at 4.3:1; traffic sprites upscaled 1.4x at run time; `tunnel_lights.png` ships unused; the cold reviewer could not name Tesla in either run (V13).
- The audit of 2026-12-01: an untextured white box of an ego car with striped glass and toy-like traffic, nothing like the FSD view's shaded models; a black road with white dashes and no lane surface, horizon or depth cue; a grey pill row whose dark middle reads as a fault.
- Siblings it must not be mistaken for: `WindshieldHud`, `ArNavWayfinder`, `F35HelmetHmd` (same family), and `ChronoEventHorizon`, `SolarisWarpCore`, `NeuralCyberSynapse` in the Sci-Fi shelf.

## Done means

- The Done rule (CATALOG.md, "The auto-chain", "Words with one meaning"): on a fresh `origin/main`, this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. That already holds; a rework is done only when its own closing review and review panel are in `HANDOVER.md` and it is merged by AGENTS.md rule 16.
- This dash's own bar:
  - Signature moment: braking written on the road (slow-down dashes, the stop bar with 止まれ at the predicted stop point), the ego's brake bar lit, and the under-car glow as the shift light's second voice, steady at the shift point while only the 16 pills strobe.
  - Views: cockpit (1440 × 560 round (1920, 1835)) and hood (1760 × 400 round (1920, 1760)).
  - Values to assert in unit tests: the stop point v² / (2·max(a, 2)); curvature with the 3 m/s floor; lane paint 8 m on, 12 m off; the yaw cell from body slip; the parked hysteresis; the race gate that ignores `current_race_time` alone.
  - Recognisable parts: the three-part layout, the chase view of the ego with a blue path band the car's width, small grey traffic, the speed and R · N · D in the right column, the centre-zero power line at the bottom, Track Mode's G-meter in the left card.
- Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | Exists on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) (23 features, references R1 to R3, changes A to Q, the Japan section, gaps) | yes |
| Sources | the links inside `RESEARCH.md` (Tesla owner's manuals and blog, press, the FH6 Data Out page, NEXCO) | yes |
| Reference photos | `mockups/references/TeslaAdas/` (not tracked); Drive `tesla_adas\references\` unverified | not on D: |
| Penpot page | `07 · TeslaAdas`, page `b568ed3f-64cd-806f-8008-fd974581b17e` in file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`; eight board ids in `HANDOVER.md` | yes (the rework's states are not on it) |
| Masters | Drive `tesla_adas/` (`runtime_v4/`, `goldens_v4/`, `renders_v4/`, `boards/`), unverified on 2026-12-01; `D:\FH6\dashes\tesla_adas\masters\` holds the branch's runtime copies | D: yes |
| Runtime assets | [assets/clusters/tesla_adas/](../../../../../assets/clusters/tesla_adas/ASSETS.md): `ego.png`, `ego_brake.png`, `ego_glow.png`, `ego_parked.png`, three traffic atlases, `tunnel_lights.png`, the Noto Sans JP subset | yes |
| Ledger rows | the folder's `ASSETS.md` (with SHA-256s); `assets/ASSETS.md` section `tesla_adas` still lists the old build's files (asphalt, horizon haze, LED caps, pools) | yes, the shared ledger is stale |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md), row `TeslaAdas`, and the scenario "wet race on the kerb" | yes |
| Goldens | `tests/golden/images/TeslaAdas_*.png` and `TeslaAdas_hood_*.png` (8, made on the card) | yes |
| Handover shots | `docs/handover-shots/cluster-tesla_adas-*.png` (14 files, including the rework's telemetry crops) | yes |
| Renders | `mockups/TeslaAdas/` (gitignored); `D:\FH6\dashes\tesla_adas\renders\`; audit renders `D:\FH6\audit\2026-12-01\renders\TeslaAdas\` | yes |
| Board exports | `D:\FH6\dashes\tesla_adas\boards\` | empty |
| FH6 drive folder | `D:\FH6\dashes\tesla_adas\` with `research\`, `boards\`, `masters\`, `renders\`, `review\` | yes |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Sci-Fi follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
