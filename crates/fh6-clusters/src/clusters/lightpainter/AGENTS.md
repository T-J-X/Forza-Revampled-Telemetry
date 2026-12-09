# Lightpainter: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `Lightpainter`, `lightpainter` |
| Build # and catalog row | build #54, catalog row 41 |
| Category and shelf | Apple Vision, shelf 6 of 8 (`catalog.rs`) |
| Family | ADAS & HUD, spec [adas-hud.md](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`: no real car. `RESEARCH.md` names the benchmark: "Moving lights at night on mountain road at Stelvio Pass", a 240 s exposure (EGU Photo Competition 2022) |
| Views | cockpit and hood: both must exist (cockpit anchor (1920, 1835), envelope 1440×560; hood anchor (1920, 1760), envelope 1760×400) |
| Pattern-setter | no (the family's is `TeslaAdas`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3D** (ADAS, HUD and AR). Root AGENTS.md gives 3D `TeslaAdas`, a frameless speedometer over a 3D perspective road; for this dash 3D brings the same camera discipline to a fixed high camera looking at the past path only. 3D owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and the Stelvio benchmark before Penpot, and run the reuse gate.
- DESIGN_BAR §4: the nine-pod shutter strip fills outside-in on the exact threshold frame; viewfinder corner marks and meter ticks stay at or under 0.20 relative luminance when static.
- DESIGN_BAR §5: both envelopes (560 cockpit, 400 hood), `1000+ HP`, square emblems (`AHP11`); memory stable across cockpit and hood switches (`DGM12`); goldens on lavapipe in WSL only.
- Family spec: a state machine, not scenery; one saturated hue for what is in the path, red only for imminent action. Honesty rule: anything remembered or predicted is drawn and labelled as such, never as map or sensor data.
- Category line ("A render must show"): content at two or more real depths that parallax proves, or graphics fixed to the world; spatial, not frosted.
- Category note: the light trail is a volume floating in space seen from a fixed camera; no glass panes. The glass rule binds only a glass part the board might add.
- Target rule (`concept`): the Stelvio photograph is the reference of the visual review.
- Maths row: tach as an exposure scale, stops = log₂(rpm ÷ rpm_shift); pinhole projection x_s = f X ÷ Z.
- Brief Risk line: the streak is rank 4, alpha ≤ 160, never emissive; only cursor, blades and gear glow; re-framing steps per speed band with a 300 ms ease; GPU under 0.06 ms.
- Pre-research corrections that win over the brief: the scale is stops in the exposure-compensation sense, not APEX EV; +3 stops is 8 × shift and unreachable, so ticks run from −3 to the limiter with an over-range mark beyond; the kit has no max blend mode; at full framing the axle split is only 2 to 4 px.
- Flash rule: the Fujifilm-style blinking highlight alert is out; only the shutter strip strobes.

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit).

On the Apple Vision category, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- 2026-11-28, on the `VisionSpatialGlass` Penpot boards: "This is on path to being insane holy! Love this how it's going".
- On a `VisionSpatialGlass` flat outline sheet: "This is ass".

On every dash, recorded in tjx-verdicts.md, [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28, on concept targets: "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A flat wireframe (tjx-verdicts: "This is ass"). The trail has true elevation and depth; a flat 2D line on black fails the category.
- Procedural-only (tjx-verdicts, "Early previews"): the brief says procedural only, but the cluster prompt asks for a bespoke ComfyUI and a bespoke Blender asset, visibly used (RESEARCH.md §8 proposes the dark-frame grain and the shutter blade sprite).
- A white blob where the streak crosses itself (brief Risk line).
- A blinking area: no Fujifilm-style highlight blink; the data-light installation's flicker is out (RESEARCH.md §9 item 8).
- What the audit found on the family pattern-setter `TeslaAdas`: a road of only black with white dashes and no depth cue, a shift row of grey pills with a gap that reads as a fault (`D:\FH6\audit\2026-12-01\findings.md`).
- A map, a road ahead or sensor data the game does not send (family honesty rule).
- A sibling: `ArNavWayfinder` (first-person road ahead from a road memory), `GeodesicWell` (lattice well), `VisionSpatialGlass` (glass panes, rev tunnel), `AmgMbuxTrackPace` (top-down driven-line map), `ApertureNine` (a nine-blade iris; here the blades are a straight strip of nine pods), `WindshieldHud` (map ribbon). Tell: a high orbit on the past only, width = speed, exposure = throttle (RESEARCH.md §5).
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: in a drift the streak splits into front- and rear-axle trails offset by L sin β (exaggerated ×6 and labelled, or near-field only, as the board picks) with a caution veil between them, and re-merges on the fast spring.
- At the shift rpm the meter cursor lands on 0 and the nine blades close inward in the shift colour; at the limiter only the shutter strip strobes while the over-range mark holds steady.
- The trail fades by distance driven, never by time, so idle is perfectly still.
- Unit tests assert, without a GPU: 875 rpm at −3 stops with shift 7,000; a point at twice the depth lands at half the distance; f = 1978.18 px (cockpit) and 2417.78 px (hood); L sin β at 2.7 m: 0.469, 0.923, 1.350, 1.909, 2.700 m at 10°, 20°, 30°, 45°, 90°; the brake core at +2.32 stops; the third-stop ticks of RESEARCH.md §4.
- Cockpit and hood views, each inside its envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied by the code re-cut |
| Sources list | Google Drive `lightpainter\references\SOURCES.md` | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | `D:\FH6\dashes\lightpainter\research\` | none yet (only copies of `README.md`, `RESEARCH.md`, `spec.md`) |
| Pre-build kit | none (PREBUILD.md: procedural only by its brief) | none |
| Penpot page | `07 · Lightpainter` | none yet |
| Board exports | `D:\FH6\dashes\lightpainter\boards\` | empty |
| 4K masters | `D:\FH6\dashes\lightpainter\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/lightpainter/` | does not exist yet |
| Recipe | [lightpainter.rs](../../../../../tools/asset-forge/src/recipes/lightpainter.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed`; must grow (position, throttle, brake, velocity, g_lat) |
| Goldens | `tests/golden/images/Lightpainter_0{1..4}_*.png` and `Lightpainter_hood_0{1..4}_*.png` | 8 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\lightpainter\renders\goldens-main\` | the scaffold goldens from `main` |
| Review renders | `mockups/Lightpainter/`, then `D:\FH6\dashes\lightpainter\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
