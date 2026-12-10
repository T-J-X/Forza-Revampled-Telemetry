# HarmonographDrive: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `HarmonographDrive`, `harmonograph_drive` (`ClusterTheme::HarmonographDrive`) |
| Build #, catalog row | build #41, catalog row 48 |
| Category, shelf | Psychedelic, shelf 5 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car. `RESEARCH.md` names one benchmark, the twin elliptic harmonograph figure RS.11169 in the Royal Society archive (about 1901), with the Newton & Co. harmonograph of 1909 (Science Museum 1909-192) as the machine reference. |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). No hood variant. |
| Pattern-setter | no (the family's is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research, there is no `HANDOVER.md` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3C** (the phase 7 `AGENTS.md` gives sci-fi, retro, synthwave and abstract to 3C; Fluid / Generative maps there). Root `AGENTS.md` writes 3C's mandate for the VFD dashes; for this dash the family spec and the Psychedelic rules below carry the design.

## Rules that bind it

- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens and the Drive `harmonograph_drive\references\` folder, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §4:** the 15 pendulum bobs fill on per-gear thresholds and are the only strobe; the figure is still at idle and while the tyres grip. The steel arcs and the card are static parts: `visual-review static` must keep them at or below 0.20 relative luminance.
- **DESIGN_BAR §5:** maths pre-flight charts across 4-cylinder, V8, V12 and EV cars before code (`DGM15`); extreme car specs (`DGM11`: limiter bounce of about 50 rpm a frame is 0.71% at 7,000 rpm and 1.11% at 4,500, inside the 1.5% deadband); primary-source constants (`DGM10`); goldens on lavapipe in WSL (`DGM13`).
- **Psychedelic and Abstract rules** ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md)): the figure is the solution of a named equation, driven by telemetry and still at idle; pattern, never constant motion; the colour law (hue across the rank-4 figure only for a quantity of the model, from a ramp of the palette's primary, secondary and accent; gear, speed, shift lights and tach on their roles; red reserved); the colour budget measured outside the figure; baked assets dress the surface and never draw the figure.
- **Category Psychedelic, "A render must show":** a figure that is the solution of a named equation, driven by telemetry and still at idle; symmetry, interference or morphing; colour only where the model produces it.
- **Family spec:** live physics under the readouts, at rest when the input stops; nothing crosses the gear glyph; near-white at most 15% of lit pixels; numerals in Exo 2.
- **Real geometry and maths row:** the lateral harmonograph, two damped pendulums, x = A_x sin(ω_x t + p_x) e^(−d_x t) and y likewise; the figure closes only if ω_x ÷ ω_y = p ÷ q; detuned by δ it walks at f_beat = q · f_x · |δ|. Tests assert x = sin t, y = cos 2t lies on y = 1 − 2x²; x = cos t, y = cos 3t lies on y = 4x³ − 3x; a 3:2 figure detuned by 1% repeats every 50 x-periods. The pre-research adds: the mirror image comes back at 25 x-periods, closure holds only undamped, and the rotary form is the one that gives the rosette, the ellipse and the lobe rotation the brief describes (the lead reports it).
- **Flash and telemetry:** only the bob strip strobes (10 Hz at 50% duty; 2 Hz breath in gentle mode); the figure tints steady `shift` at the limiter. rpm, speed, gear and throttle are verified; wheel speeds, drivetrain, clutch, torque and suspension travel are decoded, not verified: confirm at check C or use the fallbacks of RESEARCH §5.
- **Brief's Risk line, as corrected:** until a gear's ratio is learned the figure shows no precession, so it can never fake slip; precession stays subtle at cruise with the deadband and the `fast` spring; the figure is rank 4 and never blooms. Cost about 0.03 ms (one 4k-vertex line and two arcs). The pre-research corrects the slip source: ω_engine ÷ ω_wheel stays at the gear ratio in wheelspin, so precession comes from tyre slip.

## TJX's words

- **On this dash:** none recorded. TJX's verdicts page does not name it, and it has had no thread.
- **On the Psychedelic and Abstract dashes,** 2026-11-28: "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane", with "very complex geomatry on some" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Psychedelic and Abstract" and "Real geometry and maths").
- **On concept dashes,** 2026-11-28: "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search" (CATALOG.md, "Target").
- **On every dash:** 2026-11-27, on the Liquid Glass pilot's direction: "exactly we want 2027 future not anything less just modern in all fairness"; 2026-11-23: "force it to use blender and comfyui, we want the best not subpar" (both [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)); 2026-11-28: "never ever dont we always make in penpot first then code ?" (CLUSTER_PROMPT.md); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- A screensaver: a figure that moves at idle or jitters on bumps; noise that only looks like physics; the family's "Is not" list (a satin aluminium pipe, animation at idle, fluid crossing the gear).
- A procedural-only "straight factory" dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)); the brief's "procedural only" line clashes with the asset rule (RESEARCH §8).
- A figure squeezed into the brief's 640 × 80 table, where 24 turns merge into a smudge (RESEARCH §4.6: the card needs about 165 px of height).
- The audit's findings on the family and its concept siblings: `KineticLiquidMetal`'s grey rev arc whose fill end is hard to see and its bare-text readouts and empty brake outline; `FaradayMandala`'s bright disc that carries no reading; across the concept dashes, one skeleton (a gear lens, plain speed text, beads, a wordmark) and bare type on black.
- `LorenzButterfly`, the other curve dash: this one is a damped, symmetric, single-stroke rosette on a small card, never two lobes in free space; among the Psychedelic dashes it is the only one made of a single line.
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: a harmonograph card the benchmark's archivist would recognise: one continuous thin line, never lifted, spiralling in toward the centre as the swing dies, a white-to-primary line on smoked glass, with the gear between two mirrored G-lit steel arcs and brass pendulum bobs as the shift strip.
- Signature moments: grip is stillness (the rosette frozen while the tyres grip, turning forward one lobe a second at 10% wheelspin, back under lock-up, smeared by clutch slip); on a shift a new card (the old figure fades in 80 ms, the new gear's figure draws outside-in over 200 ms, the glyph swaps on frame 1); at the limiter the arcs are full, the figure tints steady `shift`, only the bobs strobe.
- Unit tests assert, without a GPU: the maths row (the two identities to within 1e-14, 50 x-periods for a 1% detune of 3:2) and the pre-research's additions (mirror at 25 x-periods; rotary z = e^(it) + a e^(−ikt) has symmetry order 1 + k; k = 1 gives an ellipse with semi-axes A₁ + A₂ and |A₁ − A₂|; a phase shift Δ on (1, −4) is a rigid turn by Δ ÷ 5); k = clamp(r_gear ÷ 3.0, 0.75, 6.0) on the GR86 ratios (first 4.956, sixth 1.048); one lobe a second at 10% slip.
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; step 1 not done |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\harmonograph_drive\references\` with `SOURCES.md` (URLs and licences, no image bytes); `D:\FH6\dashes\harmonograph_drive\research\` | Drive not mounted on 2026-12-01, so unverified; the D: folder holds copies of `RESEARCH.md`, `README.md` and `spec.md` |
| Penpot page | `07 · HarmonographDrive` in the master file | not created; no IDs recorded |
| Pre-build kit | none ("procedural only by their briefs", PREBUILD.md) | none |
| Bespoke runtime assets and `ASSETS.md` | `assets/clusters/harmonograph_drive/` | folder does not exist |
| Recipe | [harmonograph_drive.rs](../../../../../tools/asset-forge/src/recipes/harmonograph_drive.rs) | registered, empty (11 lines) |
| Masters | `D:\FH6\dashes\harmonograph_drive\masters\` (Google Drive is the fallback) | empty |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's) |
| Goldens | `tests/golden/images/HarmonographDrive_01_idle.png` to `_04_drift_braking.png`; copies in `D:\FH6\dashes\harmonograph_drive\renders\goldens-main\` | 4 files, drawing the scaffold |
| Renders, product page | `mockups/HarmonographDrive/` (not in git); `D:\FH6\dashes\harmonograph_drive\renders\` | no dash render yet |
| Boards | `D:\FH6\dashes\harmonograph_drive\boards\` | empty |
| Handover shots | `docs/handover-shots/cluster-harmonograph_drive-*.png` | none |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
