# IsochromaticLoadPath: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `IsochromaticLoadPath`, `isochromatic_load_path` |
| Build # and catalog row | build #50, catalog row 46 |
| Category and shelf | Psychedelic, shelf 6 of 8 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car. The idea comes from the brief and the Psychedelic category, and `RESEARCH.md` names one real benchmark (a clear disc loaded across a diameter in a dark-field circular polariscope) |
| Views | cockpit only |
| Pattern-setter | no |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (the phase 7 mapping puts the Fluid / Generative family with sci-fi, retro, synthwave and abstract). Root AGENTS.md names 3C for `RetroCyber` and `SynthwaveOutrun` and gives it a VFD mandate; that VFD look does not apply here. For this dash 3C owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run the reuse gate.
- DESIGN_BAR §4: the 13-pill strip follows real shift-light logic (outside-in, on the exact threshold frame); no static ring or chassis rim over 0.20 relative luminance (`visual-review static`).
- DESIGN_BAR §5: verify every optical constant against primary sources (`DGM10`); pre-flight charts across 4-cyl, V8, V12 and EV before coding (`DGM15`); sibling check (`DGM11`); goldens on lavapipe in WSL only (`DGM13`).
- Family spec: live physics always under the readouts, still at idle, never crossing the gear glyph; near-white under 15% of lit pixels.
- Target rule (`concept`): name the benchmark in `RESEARCH.md` and use it as the reference of the visual review.
- Category line ("A render must show"): a figure that is the solution of a named equation, driven by telemetry and still at idle; colour only where the model produces it.
- Category note: the figure follows the row in "Real geometry and maths", which corrects the older brief where they differ.
- Maths row: stress-optic law over Flamant's line load. N = t(σ₁ − σ₂) ÷ f_σ; dark field I = I₀ sin²(πN); fringes are circles tangent at the load with σ₁ − σ₂ = 2P ÷ (πd); circular polarisers show no isoclinics.
- Colour law (CATALOG "Psychedelic and Abstract"): hue may vary only on the rank-4 figure and only for a model quantity (here fringe order); gear, speed, strip and tach stay on palette roles; red stays reserved. White-light Michel-Lévy colour needs the maths row to say so first (RESEARCH.md §9 item 3).
- Baked assets dress the surface and never draw the figure (colour-law rule 5).
- Brief Risk line: cap N at 8, antialias each fringe, fade fringes thinner than 3 px; spring and 2% deadband keep idle still; chassis in 1 px rims at ≤20% luminance, no fills.
- Pre-research corrections that win over the brief: load sums equal m·g only while no wheel lifts; the isoclinic sweep rotates both quarter-wave plates, not the analyser; slip steps are 0.8 / 1.0, not 0.08 / 0.18.

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit).

On its category and target, recorded in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md):
- 2026-11-28, on the Psychedelic and Abstract dashes: "the fluid ones i want real geomatry and maths going on"; they "will be insane", with "very complex geomatry on some".
- 2026-11-28, on concept targets: "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

On every dash, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- Procedural-only (tjx-verdicts, "Early previews": "straight factory"). The figure is procedural by design, so the bespoke ComfyUI and Blender assets must be visible surfaces, not garnish.
- A flat outline sheet (tjx-verdicts: "This is ass"). The 1 px chassis rims must read as clear polycarbonate catching the G-driven light, not as a wireframe.
- A screensaver, or a figure that moves at idle (family "Is not").
- A toy plan-view car (brief Risk line).
- The repeated concept skeleton the audit saw: a gear lens in the middle, speed as plain text on the right, beads above, a wordmark below, with large empty black areas (`D:\FH6\audit\2026-12-01\findings.md`, "Seen across the concept dashes").
- A sibling: `SuminagashiMarble` (ink rings round a drop centre), `DichroicLouvre` (colour with viewing angle on slats), `FaradayMandala` (a lattice of light cells), `CymaticResonanceField` (nodal lines). The tell is four pinch points on a car outline (RESEARCH.md §9 item 9).
- A grey background: rotating the analyser alone lifts the black field 3% (RESEARCH.md §4.3).
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: trail-braking grows the outside-front patch to about 6 loops while the inside rear shrinks to a dim knot; lateral G fades in leaning isoclinic rays through the quarter-wave-plate sweep with the background still `#000000`.
- Limiter: the wing fan freezes at its cap in a steady `shift` tint and only the 13 pills strobe. Gear change: the puck jumps at once and the fan collapses into the contact and re-forms at the new rpm on `snap`.
- Unit tests assert, without a GPU: 0.636620, 1.273240 and 1.909859 × P on circles of diameter 1, 1/2 and 1/3; N = 0.5 gives I = I₀; the four loads sum to m·g while no wheel lifts (RESEARCH.md §4.4 table); background exactly 0 for every ε.
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied by the code re-cut |
| Sources list | Google Drive `isochromatic_load_path\references\SOURCES.md` | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | `D:\FH6\dashes\isochromatic_load_path\research\` | none yet (only copies of `README.md`, `RESEARCH.md`, `spec.md`) |
| Penpot page | `07 · IsochromaticLoadPath` | none yet |
| Board exports | `D:\FH6\dashes\isochromatic_load_path\boards\` | empty |
| 4K masters | `D:\FH6\dashes\isochromatic_load_path\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/isochromatic_load_path/` | does not exist yet |
| Recipe | [isochromatic_load_path.rs](../../../../../tools/asset-forge/src/recipes/isochromatic_load_path.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/IsochromaticLoadPath_0{1..4}_*.png` | 4 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\isochromatic_load_path\renders\goldens-main\` | the same 4 scaffold goldens |
| Review renders | `mockups/IsochromaticLoadPath/`, then `D:\FH6\dashes\isochromatic_load_path\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
