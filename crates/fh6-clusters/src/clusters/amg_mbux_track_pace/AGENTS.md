# AmgMbuxTrackPace: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md) and the "Shared AMG MBUX notes" in [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md), which hold the facts and the shared palette, type and motion rules behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `AmgMbuxTrackPace` (lap timer), `amg_mbux_track_pace` |
| Build #, catalog row | 29, row 57 |
| Category, shelf | Supercar, shelf 7 (`catalog.rs`) |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation`: it rebuilds the TRACK PACE menu of the second-generation MBUX driver display (AMG GT C192, SL R232, C 43 and C 63 W206, CLE 53) as closely as the sources allow; step 1 produces the feature inventory (RESEARCH.md 1.1 to 1.12) from frame grabs F1 to F11 |
| Views | cockpit (anchor (1920, 1835), envelope 1440 × 560) and hood (anchor (1920, 1760), envelope 1760 × 400) |
| Pattern-setter | no (the family's is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` is a copy of the brief; where the two differ, the catalog wins.

## Who leads

Design Council **3B** leads (family Modern Digital 2027, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`: classic analog and horology, plus GT7 and motorsport). Root AGENTS.md's 3B section is the "Overhead AR Road-Map & GT7 Telemetry Director"; its written mandates cover `WindshieldHud`, `Gt7HoodPro`, `BoschDdu` and `PorscheAnalog`, so this dash takes the GT7 discipline of its family and the AMG rules of the catalog.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §2, the AMG MBUX rule: no housing slab by default (`housing::default_for` off; the slab is an OSD toggle only); **red is this dash's default accent**; palette roles stay swappable with no literal colour in `draw()`; red stays a steady ramp and only the shift strip strobes; "MBUX but better": slots Forza does not send are dropped and replaced with original telemetry-driven ideas, never dead spacers or fake numbers.
- DESIGN_BAR §4: only the 12-cell upshift bar strobes; race and lap panels fall back cleanly in free roam (no `---` boxes, no stale zeroed timers, no fake numbers); static rings at or under 0.20 relative luminance.
- DESIGN_BAR §5: measure GPU in both views and parked; keep goldens on lavapipe in WSL; check 4-digit power and the logo zone for a square emblem.
- CATALOG, "The five AMG dashes": this dash recreates "The AMG TRACK PACE menu: G-meter, centre content, telemetry", told apart by "a G-meter, a large gear and a timing column", and only it has "lap and sector timing with a delta, and the driven-line map". It opens its `RESEARCH.md` with the deliberate changes (it does). No AMG or Mercedes mark is drawn.
- The Supercar category line: a render must show "A named car whose recognisable display parts are there. A production screen or dial, not a race logger."
- The target rule: a `recreation` rebuilds its real display; the order of authority puts the real display first.
- No row in "Real geometry and maths"; its timing and geometry tests are in RESEARCH.md section 4.
- The family spec: red for structure is allowed in the AMG MBUX dashes only (modern-digital.md, Do / Don't).
- The brief's Risk line: label the line `TRAIL` and the timer `LAP` only after a closed lap; sign and arrow carry the delta for colour-blind drivers; side parts at rank 4 luminance with no bloom; the map at most 240 points in chunks of 8, about 0.2 ms.
- The 97% rule: world position and the lap fields are decoded but not covered by the golden packets; verify them in the real game (check C) before the map and the lap timer ship, and say so in the handover.
- The asset rule (CLUSTER_PROMPT, "Asset rules"): one bespoke ComfyUI and one bespoke Blender asset, visibly used (the brief names the G-meter ring and lens, and the dark panel material).

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread has run). The catalog brief records the request it was made from: TJX, 2026-11-28, each AMG MBUX version "as close as possible".

On the AMG MBUX dashes:
- TJX, 2026-11-28 (CATALOG, "The five AMG dashes"): "multi versions of AMG MBUX i love this", "each version i want as close as possible".
- On `AmgMbuxSuperscreen` board v4 (2026-11-28, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "It's so close to perfect"; "Just don't lose the clouds they look sick and will animate nice".
- On `AmgMbuxSuperscreen` boards v2 and v3 and the 2026-11-23 MBUX cluster (tjx-verdicts.md): "It looks nothing like how it should"; "still not 100% the same"; "looks nothing like MBUX"; and on having to supply the ideas: "So many ideas you had when researching why am I doing this".
- TJX, 2026-11-28, on an MBUX dash (CLUSTER_PROMPT, "The bar"): "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter".

On every dash:
- TJX, 2026-11-23, on early procedural-only previews (tjx-verdicts.md): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A loose citation of MBUX, or a part-for-part trace that still misses the real screen ("looks nothing like MBUX"; "still not 100% the same"). Build from frame grabs, not memory.
- A wait for TJX to supply the ideas ("So many ideas you had when researching why am I doing this"): bring at least one replacement per dropped part (RESEARCH.md section 5) onto the board.
- A lap timer that claims more than it knows: no `LAP` before a closed lap, no dashes left in free roam, no stored circuits or sector times it cannot have.
- A delta told by colour alone, or a delta tint that flashes.
- A grey housing slab by default, or any AMG or Mercedes mark.
- Its AMG siblings: `AmgMbuxSupersport`'s G-force page also has a G target on the left and data on the right; this dash is told apart by the timing column and a map with real presence at rank 4. It never takes `AmgMbuxSuperscreen`'s wide glass band or dusk sky, `AmgMbuxClassic`'s two tube dials, or `AmgOneF1`'s wheel-rim shift lights.
- Procedural-only work ("straight factory").

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/AmgMbuxTrackPace/sequence/`: the delta swing (time frozen for 2 s at a crossing, the delta in with its sign and an arrow, ahead `go` and behind `warning`, the finished lap becoming the reference line with a ghost dot), the binnacle wash leaning steadily with the delta under 20% and switchable off, and only the upshift bar strobing on the limiter.
- Both views exist: the hood spreads the three parts across 1760 × 400 and drops the map to a delta bar.
- Its unit tests assert, without a GPU, RESEARCH.md section 4: quarter mile 402.336 m; 100 km/h = 27.778 m/s; the interpolated crossing at 0.012963 s; braking from 100 km/h at 0.8, 1.2 and 1.6 g in 3.54, 2.36, 1.77 s and 49.2, 32.8, 24.6 m; the projection delta of +0.05 s; G-meter rings at r 37.5, 75 and 112.5 px on a 300 px meter; timestamp differences with `wrapping_sub`.
- Recognisable parts of the real menu: three parts (G-meter left with its maxima in red, centre content with the gear and the yellow `M`, telemetry right with the track and the times), green and red against the reference lap.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written (pre-research, 2026-11-28) |
| Shared AMG notes | [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md), "Shared AMG MBUX notes"; the Supersport note `amg_mbux_supersport/RESEARCH.md` is on branch `claude/project-thread-yw1el9`, not on `main` | on `main` since `AmgMbuxSuperscreen` merged |
| Sources | Drive [`amg_mbux_track_pace\references\`](https://drive.google.com/drive/folders/1KI9uhfS3Um2DMvHYS2sIybgKC48OnXWx) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\amg_mbux_track_pace\` | no `references\` folder; no gen-2 TRACK PACE cluster photo has been found; frames F1 to F11 are to grab (RESEARCH.md section 2.1) |
| Penpot page | `07 · AmgMbuxTrackPace` in the master file | not created; no page or board ID recorded |
| Masters | `D:\FH6\dashes\amg_mbux_track_pace\masters\` | empty |
| Runtime assets | `assets/clusters/amg_mbux_track_pace/` | does not exist; no pre-build kit (it waits for its frame grabs) |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [`tools/asset-forge/src/recipes/amg_mbux_track_pace.rs`](../../../../../tools/asset-forge/src/recipes/amg_mbux_track_pace.rs) | registered, empty (11 lines) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/AmgMbuxTrackPace_01_idle.png` to `_04_drift_braking.png` and `AmgMbuxTrackPace_hood_01_idle.png` to `_04` | eight goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `mockups/AmgMbuxTrackPace/` (gitignored); `D:\FH6\dashes\amg_mbux_track_pace\renders\goldens-main\` | no dash render yet; the D: folder holds copies of the eight scaffold goldens |
| FH6 drive | `D:\FH6\dashes\amg_mbux_track_pace\` with `research\`, `boards\`, `masters\`, `renders\` | `research\` holds copies of `RESEARCH.md`, `README.md` and `spec.md`; `boards\` and `masters\` are empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
