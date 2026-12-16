# ArNavWayfinder: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `ArNavWayfinder`, `ar_nav_wayfinder` (`ClusterTheme::ArNavWayfinder`) |
| Build #, catalog row | build #36, catalog row 17 |
| Category, shelf | Apple Vision, shelf 5 (`catalog.rs`) |
| Family | ADAS & HUD, spec [adas-hud.md](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`: no real car. The idea comes from the brief and the category; `RESEARCH.md` names one real benchmark, Mercedes-Benz MBUX Augmented Reality navigation (first in the 2018 A-Class). |
| Views | cockpit and hood. Cockpit: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). Hood: anchor (1920, 1760), envelope 1760 × 400 from (1040, 1540). |
| Pattern-setter | no (the family's is `TeslaAdas`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research, there is no `HANDOVER.md` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3D** (the phase 7 `AGENTS.md` gives ADAS, HUD and AR navigation to 3D). Root `AGENTS.md` writes 3D's mandate for `TeslaAdas`: a frameless speed, a gear pill, a sequential rev bar, and a 3D homogeneous perspective road with low-speed singularity guards. This dash keeps the perspective road and its guards and drops the ego car and traffic.

## Rules that bind it

- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens and the Drive `ar_nav_wayfinder\references\` folder, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §4:** the rails fill toward the gear and step to the shift look on the exact shift_rpm frame (board R3, 2026-12-15: the chevron strip is gone, REV-LIMITER-SPEC section 7); race panels (lap delta, gate distance) fall back cleanly in free roam: on uncharted road only the κ arc and `UNCHARTED`, never a dead `---` box or an invented gate. The rails' unlit track and any static label stay at or below 0.20 relative luminance.
- **DESIGN_BAR §5:** envelope fit in both views (`AHP11`; the hood is 1760 × 400); view-switch memory stability, and the 65,536-sample road memory never reallocated (`DGM12`); gear 10 fits and shift lights stay dark over a new gear (`DGM14`); goldens on lavapipe in WSL (`DGM13`).
- **Family spec:** a grey world, one saturated hue for what is in the path, red only for imminent action; the honesty rule: the packet carries no map or route, so the road ahead is predicted or remembered from the car's own motion and drawn and labelled as such, never as sensor data.
- **Category Apple Vision, "A render must show":** content at two or more real depths, which parallax proves, or graphics fixed to the world. The category note: gates and the road edges are placed in the world (the chevrons were removed in board R3); no glass panes. The glass rule binds any glass part an Apple Vision dash draws; this dash draws none.
- **Real geometry and maths:** no row. Its camera, memory and gate rule (RESEARCH §4) still get unit tests.
- **Flash and telemetry:** the rails are the one rev device (board R3.1): blue build-up fill, a steady violet shift look at shift_rpm with a steady violet sill under the gear, and on the limiter only the two 40 px beads at the rails' gear ends strobe (10 Hz, lit on the first frame; 2 Hz breath at 40% depth with reduced_flash) while the rails stay steady. Lap number, lap times, distance, orientation, yaw rate and the driving-line bytes are decoded, not verified: confirm at check C or fall back, and say which in the handover. `Signals` carries no orientation, race fields or driving line; read them from `FrameInput.telemetry`.
- **Brief's Risk line:** the risk is memory and localisation, not pixels. Preallocate the ring and the spatial hash at start, bound the nearest-sample search, require a heading match so a crossing road is never taken for the one ahead, and draw a gate dashed after one pass and solid only when a second pass agrees within 4 m. GPU under 0.08 ms. The pre-research corrects the rest of that line: the lap fields are decoded since `60c99c9`, and the memory is 1.25 to 1.5 MiB with timestamps.

## TJX's words

- **On this dash:** none recorded. TJX's verdicts page does not name it, and it has had no thread.
- **On the Apple Vision category,** from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): on the `VisionSpatialGlass` boards (2026-11-28), "This is on path to being insane holy! Love this how it's going"; on that dash's flat outline sheet, "This is ass".
- **On concept dashes,** 2026-11-28: "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Target").
- **On every dash:** 2026-11-27, on the Liquid Glass pilot's direction: "exactly we want 2027 future not anything less just modern in all fairness"; 2026-11-23: "force it to use blender and comfyui, we want the best not subpar" (both tjx-verdicts.md); 2026-11-28: "never ever dont we always make in penpot first then code ?" (CLUSTER_PROMPT.md); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- A flat outline sheet ("This is ass") or a procedural-only "straight factory" look ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).
- The family's "Is not" list: flat-shaded boxes, a lit navy road surface, a chase camera that hides the road.
- The audit's findings on `TeslaAdas`, the family's pattern-setter: a road that is black with white dashes and no depth cue beyond the lines, a shift row of grey pills with a dark gap that reads as a fault. Across the concept dashes: the same skeleton (a gear lens, plain speed text, a row of beads, a wordmark) and large empty areas of black.
- A sibling (RESEARCH §5): `WindshieldHud` (raised windscreen position, crown staves, stop bar), `TeslaAdas` (ego car, chase camera, FSD chevrons in the path), `AmgMbuxTrackPace` (a top-down driven-line map, a "BRAKE 80 m" text countdown), `F35HelmetHmd` (pitch ladder, flight-path marker). No invented traffic: it would read as sensor data.
- A ghost gear in `inkGhost` (1.10:1 on black, unreadable) or stacked above the gear (RESEARCH §4, corrections 3 and 4).
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: a first-person road to a vanishing point pinned on the gear, with guidance in perspective that shrinks with distance and bends with the remembered road, and labels pinned to places in the world, as MBUX AR navigation reads; drawn only once the car is localised in its own memory (Apple's "localise, then draw").
- Signature moments: the target-gear ghost (in `inkMuted`, beside the gear on the horizon) stepping toward the hero with one tick per downshift still needed and merging when they match; a passed gate's arch laid flat on the ribbon while the next rises from the vanishing point over 200 ms; at the limiter only the chevron strip strobes.
- Both views exist: cockpit, and hood with the vanishing point near y −100, rails to the 1760 px corners (RESEARCH §9, item 7).
- Unit tests assert, without a GPU (RESEARCH §4): f = 1978.18 px for 1440 px at 40°, a 16.11° vertical field, z_near 5.726 m with rail corners at ±2.084 m, ribbon widths 316.5, 63.3 and 12.7 px at 10, 50 and 250 m, rail screen length 814.1 px, hood f = 2417.78 px, 65,536 samples at 2 m covering 131.1 km, a crossing road at 90° never matching (cos 30° = 0.8660), stop distances at 1 g of 45.9, 127.5 and 249.8 m, and no allocation after start.
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; step 1 not done |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\ar_nav_wayfinder\references\` with `SOURCES.md` (URLs only); `D:\FH6\dashes\ar_nav_wayfinder\research\` | Drive not mounted on 2026-12-01, so unverified; the D: folder holds copies of `RESEARCH.md`, `README.md` and `spec.md` |
| Penpot page | `07 · ArNavWayfinder` in the master file | not created; no IDs recorded |
| Pre-build kit | none ("procedural only by their briefs", PREBUILD.md) | none |
| Bespoke runtime assets and `ASSETS.md` | `assets/clusters/ar_nav_wayfinder/` | folder does not exist |
| Recipe | [ar_nav_wayfinder.rs](../../../../../tools/asset-forge/src/recipes/ar_nav_wayfinder.rs) | registered, empty (11 lines) |
| Masters | `D:\FH6\dashes\ar_nav_wayfinder\masters\` (Google Drive is the fallback) | empty |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's) |
| Goldens | `tests/golden/images/ArNavWayfinder_0*.png` and `ArNavWayfinder_hood_0*.png`; copies in `D:\FH6\dashes\ar_nav_wayfinder\renders\goldens-main\` | 8 files (4 cockpit, 4 hood), drawing the scaffold |
| Renders, product page | `mockups/ArNavWayfinder/` (not in git); `D:\FH6\dashes\ar_nav_wayfinder\renders\` | no dash render yet |
| Boards | `D:\FH6\dashes\ar_nav_wayfinder\boards\` | empty |
| Handover shots | `docs/handover-shots/cluster-ar_nav_wayfinder-*.png` | none |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
