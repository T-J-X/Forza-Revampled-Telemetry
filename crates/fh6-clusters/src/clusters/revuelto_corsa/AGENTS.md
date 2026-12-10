# RevueltoCorsa: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `RevueltoCorsa`, `revuelto_corsa` |
| Build # and catalog row | build #56, catalog row 67 |
| Category and shelf | Supercar, shelf 6 of 8 (`catalog.rs`) |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired`: keep named, recognisable parts of the Lamborghini Revuelto's 12.3-inch driver display (in the game as the 2024 Revuelto), measured from the real display, and list each departure with its reason |
| Views | cockpit only |
| Pattern-setter | no (the family's is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3B** by the phase 7 mapping of the Modern Digital family. Root AGENTS.md gives 3B `Gt7HoodPro`, the family's pattern-setter (a frameless swept tach and a central gear pod); for this dash 3B carries that discipline to the Revuelto's Corsa arc and owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and the Revuelto teaser screens before Penpot, and run the reuse gate.
- DESIGN_BAR §4: the Y shift cells fill outside-in on the exact threshold frame; the honeycomb ground, the arc track and the pod rim stay at or under 0.20 relative luminance when static.
- DESIGN_BAR §5: `1000+ HP` fits the power wing (the real car makes 1,015 CV), square emblems (`AHP11`); a 3× macro of the pod chamfers (`AHP12`); slanted cells at least 30 px wide; goldens on lavapipe in WSL only.
- Family spec: frameless; the scale belongs to the car (here ceil(max_rpm ÷ 1000), 10 for the V12); one contrast hue; red only for limits; no SimHub template; the "Apex lock" (fusion exactly at shift rpm) is what the Y ignition carries here.
- Target rule (`inspired`): keep the named parts (RESEARCH.md §1c: the honeycomb ground, the Corsa arc, the round Strada dial as the `RevueltoCorsaLook` variant, the outlined slanted gear, the gear ribbon, red only for the limit) and list each departure (the Y as a shift strip, the hexagon pod, the replacements for the e-power, mode and fluid readouts).
- Category line ("A render must show"): a named car whose recognisable display parts are there; a production screen or dial, not a race logger.
- Maths: no row in "Real geometry and maths"; RESEARCH.md §4 gives the scale end, the shift point, the torque fallback and the arc proportion as test values.
- Brief Risk line: number every rev division and keep a lit marker at the exact rpm; the Y and the hexagon each appear once at full size, never a logo collage; palette roles lead until Lamborghini's colours are confirmed.
- Pre-research corrections that win over the brief: all four real mode screens carry a honeycomb fill; Città, Strada and Sport show a round dial and Corsa a wide arc, so the note recommends the real Corsa arc in place of the hexagonal rev ring; the drive rotor is red, and no yellow Corsa was found.
- No car brand mark is drawn: the logo zone follows the driven car's logo or the custom name.

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit).

On the Modern Digital family, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- 2026-11-28, on the rebuilt `Gt7HoodPro` plate: "i like what you made"; on the lit LED run: "nrautiful"; where lit LEDs meet unlit lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- On the old `Gt7HoodPro` gear pod: "shit".

On Supercar recreations of a named car, recorded in tjx-verdicts.md:
- On the MBUX boards that copied or loosely cited the real car: "It looks nothing like how it should"; "looks nothing like MBUX"; on having to supply the ideas: "So many ideas you had when researching why am I doing this".

On every dash, recorded in tjx-verdicts.md and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A logo collage of Ys and hexagons (brief Risk line).
- A dash an owner would not recognise as the Revuelto (tjx-verdicts, the MBUX rejections), or one with Lamborghini's marks drawn in.
- A SimHub template: thin arc, rounded-square gear box, candy tyre pills (family "Is not").
- What the audit found on the merged Modern Digital dashes: `Gt7HoodPro`'s rev bar dark through normal driving and a heavy bevel on one part only; `AmgMbuxSuperscreen`'s flat grey road wedge and a gear far from the centre (`D:\FH6\audit\2026-12-01\findings.md`).
- The `ValkyrieLmp1` forged-carbon look: never reuse its `forged_carbon_marble`; the audit found that housing reads as "blurred grey camouflage", so the large-chip composite must show flakes and specular change between them.
- A sibling: `ValkyrieLmp1` (blue round counter on a carbon wheel face), `LfaV10Nurburgring` (a single titanium ring), `PaganiHorologerie` (watch machinery). Tell: the wide Corsa arc, the Y, one hexagon pod on a honeycomb ground, red-white-cyan roles (RESEARCH.md §9).
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: Y ignition. The two arms burn inward from their tips by `shift_fraction`, meet at the crown at the shift rpm, and the light drops down the stem into the hexagon pod, whose rim holds a steady `shift`; only the arms strobe on the limiter; on an upshift the stem empties, the arms fall back outward and the gear ribbon rolls one step.
- Recognisable parts: the honeycomb ground, the Corsa arc 0 to 10 with its red end and a lit marker, the outlined slanted gear with its neighbouring gears, the round Strada look as the OSD option `RevueltoCorsaLook`.
- Unit tests assert, without a GPU: scale end ceil(9,500 ÷ 1000) = 10; shift 0.97 × 9,500 = 9,215 rpm; torque(607,000 W, 9,250 rpm) = 626.6 N·m within 0.1; the arc's chord 0.73 and sagitta 0.091 of the chord (1,050 px chord in the 1440 envelope).
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied by the code re-cut |
| Sources list | Google Drive `revuelto_corsa\references\SOURCES.md` | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | `D:\FH6\dashes\revuelto_corsa\research\` | none yet (only copies of `README.md`, `RESEARCH.md`, `spec.md`) |
| Pre-build kit | `assets/clusters/revuelto_corsa/prebuild/` (`manifest.json`, `README.md`, `sheet.png`); `forged_composite_large_chips` is a 4096² master; the hexagon pod and hex-mesh grille were left to the thread | on `main` |
| Penpot page | `07 · RevueltoCorsa` | none yet |
| Board exports | `D:\FH6\dashes\revuelto_corsa\boards\` | empty |
| 4K masters | `D:\FH6\dashes\revuelto_corsa\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/revuelto_corsa/` | only `prebuild/` |
| Recipe | [revuelto_corsa.rs](../../../../../tools/asset-forge/src/recipes/revuelto_corsa.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows, all for `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/RevueltoCorsa_0{1..4}_*.png` | 4 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\revuelto_corsa\renders\goldens-main\` | the same 4 scaffold goldens |
| Review renders | `mockups/RevueltoCorsa/`, then `D:\FH6\dashes\revuelto_corsa\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
