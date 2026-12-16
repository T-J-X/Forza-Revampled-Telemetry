# MclarenSlimDisplay: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `MclarenSlimDisplay`, `mclaren_slim_display` (`ClusterTheme::MclarenSlimDisplay`, display name "McLaren Slim Display") |
| Build #, catalog row | 65, catalog row 70 |
| Category, shelf | Supercar, shelf 8 of 8 |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired`: keeps the named parts of the McLaren Folding Driver Display (720S; the in-game 2021 McLaren 765LT has it too, per McLaren's 765LT release) and lists every departure with its reason |
| Views | cockpit (Full Display Mode) + hood (Slim Display Mode) |
| Pattern-setter | no (the Modern Digital pattern-setter is `Gt7HoodPro`, also this dash's hood-view benchmark) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note, a pre-build kit is on `main` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3B** (the phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md) maps Modern Digital 2027 there). Root `AGENTS.md` Agent 3B owns `Gt7HoodPro`, the hood-view pattern-setter: a frameless swept tach and a compact gear and speed pod. This dash takes GT7's hood discipline for the slim strip and keeps a real physical display body for the cockpit slab.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens (`Gt7HoodPro` above all for the hood strip) and Drive `mclaren_slim_display\references\` before Penpot; `kit-and-prebuild-reuse-gate` over the pre-build surfaces.
- DESIGN_BAR §4: the strip's shift lights follow real hardware order (outside-in, only they strobe); the full display's fuel and lap blocks fall back cleanly in free roam (fuel hidden if it never changes, laps only when lap_number > 0); the housing edges stay at or below 0.20 relative luminance.
- DESIGN_BAR §5: envelope 1440×560 and 1760×400, 4-digit power on the right-hand readouts, square emblems in the logo zone, daylight hood contrast of the 86 px strip over a bright road (OOP), 3× macro of the hinge edge (AHP12), lavapipe goldens.
- Family spec `modern-digital.md`: GT7 discipline (gear the largest glyph, red only for limits), the scale mapped to the car's shift rpm, hood glyphs with black keylines and a dimming pad; "Is not" a SimHub template or glossy gradient slabs. The family is frameless, but the real display is a physical body, so this dash may keep a thin housing (brief).
- Target `inspired`: the parts kept are the two physical states, the fold as a rigid body, the welcome unfold, the strip order (gear, mode slot, revs, speed, shift lights) and the carbon-clad strip; each departure (rev bar instead of the round tach, mode slot, replaced gauges) is listed with its reason in RESEARCH.md §1b and the handover.
- Supercar category, "A render must show": a named car whose recognisable display parts are there; a production screen or dial, not a race logger.
- No row in "Real geometry and maths"; the fold is its own modelled figure (RESEARCH.md §4: trapezoid motor profile, perspective homography, Lambert shade).
- Pre-research corrections that win over the brief: the `default` spring settles in about 0.18 s and cannot carry a 600 ms fold, so the fold uses a timed motor profile; cos θ is only the far-eye limit, the true perspective fold keystones; the 765LT and Senna have the folding display; the real slim strip also shows a gearbox-mode slot and shift lights.
- The glass rule and the Psychedelic/Abstract colour law do not apply (the cover glass reflection is still computed, not painted).
- Brief's Risk line: the fold is a large moving object beside the road view and runs only on a view or setting change, never by itself while driving; the 86 px strip sits over a bright road with the scrim at 0%, so the gear tab and speed need a feathered dimming pad and must pass the blur gate; strip order, rev graphic and colours come from the frames.

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its category, Supercar: "some hypercars and supercars inspiration clusters" (2026-11-28, CATALOG.md, `T50Floodlit` brief). On the AMG named-car dashes of this category (CATALOG.md and [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), 2026-11-28): "multi versions of AMG MBUX i love this", "each version i want as close as possible"; on `AmgMbuxSuperscreen` board v4: "It's so close to perfect", "Just don't lose the clouds they look sick and will animate nice"; on the rejected boards: "It looks nothing like how it should", "still not 100% the same", "looks nothing like MBUX", "So many ideas you had when researching why am I doing this".

On its family, Modern Digital 2027 (tjx-verdicts.md, `Gt7HoodPro`, 2026-11-28): "i like what you made"; "nrautiful"; "amazing"; "this design is clean the two befores are so bad"; the old `Gt7HoodPro`: "shit".

On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every dash (tjx-verdicts.md): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- A display an owner would not recognise as the McLaren's ("looks nothing like MBUX" is the closest rejected pattern): the strip order, the fold and the carbon-clad strip come from the frames of McLaren's film, not from guesses.
- A part-for-part copy with dead slots: the gauges the game cannot feed (engine and outside temperature, warnings, trip range, gearbox mode) are replaced by telemetry-driven ideas (RESEARCH.md §5), never left empty or faked.
- A fold that runs by itself while driving, or a spring-driven fold that settles in 0.18 s instead of a motor move.
- A flat rectangle posing as the display body: the housing, glass face and hinge are rendered in Blender at the fold angles.
- The old `Gt7HoodPro` (swept cyan ribbons, glass gear pod), a SimHub template or glossy gradient slabs.
- Its siblings (RESEARCH.md §9 item 9): `RevueltoCorsa` (honeycomb and a Y strip), `LfaV10Nurburgring` (hubless ring, light-wedge needle), `ValkyrieLmp1` (wheel OLED), `PaganiHorologerie` (watch movement). This dash is the only Supercar dash whose display physically changes shape, with one long strip in the hood view.
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: the repeated skeleton, bare type on black, large empty black areas, formless grey unlit lamps.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- Signature moment "The fold" in `mockups/MclarenSlimDisplay/`: on the first `race_on` 0 → 1 after launch the slab unfolds (never on unpause); on a view change or the OSD setting `MclarenSlimDisplayMode` the slab tips about its edge as a rigid body (trapezoid profile, perspective homography, Lambert shade) while the strip face turns in; a view change mid-fold reverses from the current angle; gear and speed stay readable throughout. At the limiter only the shift cells strobe and the last tenth of the rev bar holds a steady `shift` colour.
- Gear change: the tab roll about a horizontal axis on the `fast` spring (RESEARCH.md §7), or the option the board picks.
- Both views: the full slab (900 × 330 starting size) in the cockpit, the slim strip (1500 × 86 starting size) in the hood, with proportions measured from the film where the blur gate allows.
- Unit tests assert, without a GPU: the trapezoid profile for Θ = 90° (θ(0.10) = 3.529°, θ(0.15) = 7.941°, θ(0.25) = 18.529°, θ(0.50) = 45.000°, θ(0.75) = 71.471°, θ(0.90) = 86.471°, θ(1) = 90°; symmetry θ(u) + θ(1 − u) = Θ; peak 176.5°/s at 600 ms); the projection table of RESEARCH.md §4 (forward top edge 277.7, 227.1, 165.0, 95.1, 20.6 px and widths 840.0 to 787.5 px; backward 295.1 to −27.5 px and 969.2 to 1,050.0 px); edge-on at 94.09° and 85.91°; Lambert n·l = 0.766 at rest, 0.643 at 90°.
- Recognisable parts: a floating display body in a thin satin-black housing with a glass face and hinge edge; a straight 12-cell shift strip; the gear (Saira Condensed 800, cap 200) with tabular speed beside it; a horizontal rev bar numbered from `EngineMaxRpm`; the slim strip with the gear in a raised centre tab, a mode slot, the rev bar, the speed and shift cells, clad in carbon; the McLaren factory palette from `car_brands.json` as default.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\mclaren_slim_display\references\` with `SOURCES.md`; McLaren's film and press pages in RESEARCH.md §2 | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved and no frame of the film was viewed |
| Penpot page | `07 · MclarenSlimDisplay` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Pre-build kit | `assets/clusters/mclaren_slim_display/prebuild/` (`manifest.json`, `README.md`, `sheet.png`) | on `main`; `antiglare_matte_grain` (seed 160001) and `alcantara_black` (seed 650002) are master-only |
| Masters | `D:\FH6\dashes\mclaren_slim_display\masters\` (Drive as fallback) | empty |
| Recipe | `tools/asset-forge/src/recipes/mclaren_slim_display.rs` | registered, empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows for the pre-build files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/MclarenSlimDisplay_*.png` | 8 scaffold goldens (4 cockpit, 4 hood) |
| Handover shots | `docs/handover-shots/cluster-mclaren_slim_display-*` | none |
| Renders | `mockups/MclarenSlimDisplay/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\mclaren_slim_display\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 8 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
