# LorenzButterfly: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the integration, the bifurcations and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `LorenzButterfly`, `lorenz_butterfly` |
| Build #, catalog row | 33, row 60 |
| Category, shelf | Abstract, shelf 3 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car; one named benchmark, the featured Wikimedia Commons plot "Lorenz attractor yb.svg" (ρ = 28, σ = 10, β = 8/3), with Lorenz's Figure 2 of 1963 as the historical anchor (RESEARCH.md section 1) |
| Views | cockpit (anchor (1920, 1835), envelope 1440 × 560) and hood (anchor (1920, 1760), envelope 1760 × 400) |
| Pattern-setter | no (the family's is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` holds an older brief (no catch rule, no transient-chaos thresholds); the catalog brief and its maths row win.

## Who leads

Design Council **3C** leads (family Fluid / Generative, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`: sci-fi, retro, synthwave and abstract). Root AGENTS.md gives 3C a written mandate only for `RetroCyber` and `SynthwaveOutrun`, so this dash takes the family's rule (live physics the car drives, always under the readouts, still at idle) and the Abstract category's maths-first law. Root AGENTS.md's Agent 5 covers the family's assets ("Abstract fluid: liquid-metal and ferrofluid flipbooks"); here no baked asset draws the figure.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the ten lamps strobe (10 Hz, 50% duty); both eyes hold a steady `shift` colour on the limiter; the static parabola, its ticks and numerals stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: maths pre-flight charts in RESEARCH.md before coding (DGM15: per-car zoom across 4-cylinder, V8, V12 and EV, trail aliasing, GPU budget); extreme car specs (DGM11); constants from primary sources (DGM10); memory across cockpit and hood switches (DGM12); GPU parked too; goldens on lavapipe in WSL.
- The Abstract category line: a render must show "One abstract figure that is an exact formula of what the car is doing: calm at steady input, alive when driven, clean on black. No texture draws it."
- The colour law (CATALOG, "Psychedelic and Abstract"): hue may change only on the rank-4 figure and only for a physical quantity of the model (here the sense of rotation, the sign of x); gear, speed, lamps and the eyes as tach stay on palette roles; red stays reserved; baked assets never draw the figure.
- Its row in "Real geometry and maths": x′ = σ(y − x), y′ = x(ρ − z) − y, z′ = xy − βz by fourth-order Runge–Kutta, σ = 10, β = 8/3, ρ = 28 × rpm ÷ shift rpm clamped to [0, 28], the model's clock the distance driven; resting points C± = (±√(β(ρ − 1)), ±√(β(ρ − 1)), ρ − 1); ρ_H = 470 ÷ 19; the catch rule on a gear change or when ρ falls below 24 with a point more than 3 units out.
- The family spec: the figure stays under the readouts and comes to rest when the input stops; near-white under 15% of lit pixels.
- The brief's Risk line: no part of the figure brighter than 30% of the gear; the direction check looks at ρ = 10 and ρ = 20 first; the true-black gear and speed pads drawn over the trail; trails soft lines of at least 2 px, a trail with a clock, never a fresh curve each frame; about 0.2 ms.
- Pre-research corrections that win over the brief: the figure spans ±580 px at rest and up to ±734 px at 12° (outside the ±720 cockpit envelope); the hood at 40 px per unit reaches ±937 px (needs 35 to 36 px or a 7.5° turn limit); with the distance clock the butterfly never forms in a normal pull; `Signals` has one shift rpm, not one per gear.
- The asset rule (CLUSTER_PROMPT, "Asset rules"): one bespoke ComfyUI and one bespoke Blender asset, visibly used, though the brief says "Blender: none" (RESEARCH.md section 8 proposes both).

## TJX's words

TJX has given no verdict on this dash itself or on the Fluid / Generative family (`tjx-verdicts.md` names neither; no thread has run).

On the Abstract and Psychedelic categories:
- TJX, 2026-11-28 (CATALOG, "Categories"): Abstract was added as "eight brand-new dashes on top of these".
- TJX, 2026-11-28 (CATALOG, "Psychedelic and Abstract: pattern first, colour from the model"): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane"; textures made in ComfyUI, Blender and Penpot and "very complex geomatry on some".

On every dash:
- TJX, 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- TJX, 2026-11-23, on early procedural-only previews ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A screensaver: a figure that moves at idle or at a steady cruise, or a curve redrawn from scratch each frame (it shimmers in chaos).
- Two dots on a parabola with nothing between them in the middle of the range: the spirals round the eyes are the figure there.
- A figure that outshines the gear, or a trail that crosses the gear or speed pads.
- A butterfly drawn from a texture or a flipbook: no baked asset draws the figure.
- The family's "Is not": animation that moves at idle, fluid crossing the gear glyph.
- Its sibling `HarmonographDrive` (Psychedelic, a closed or slowly precessing Lissajous-like ink figure on a 640 × 80 table): this figure is open, three-dimensional, fills the envelope and is mostly still at cruise; the thumbnail test is two holes and two lights. `GoldenAngle` and `HopfFibration` are not curves in time.
- The concept skeleton the 2026-12-01 audit saw across concept dashes: a gear lens in the middle, plain-text speed at the side, a row of beads above, a wordmark below, large empty black, grey unlit beads.

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/LorenzButterfly/sequence/`: lift-off (two mirrored points spiral into their eyes below the shift window and come to rest at steady revs; past ρ = 24.74 they loop round both eyes and draw the butterfly; on an upshift each point is set 0.5 units from its eye and its trail fades over 300 ms); on the limiter only the lamps strobe and both eyes hold a steady `shift` colour.
- Both views exist and stay inside their envelopes after the scale fix (RESEARCH.md section 4.3).
- Its unit tests assert, without a GPU, the maths row and RESEARCH.md section 4: ρ_H = 24.7368 = 470 ÷ 19; at ρ = 28 the resting points at x = ±8.4853, z = 27; at ρ = 10 a point settles on (4.899, 4.899, 9); at ρ = 28 it never settles; the two mirrored points stay mirror images bit for bit; a point set 0.5 from its eye settles for ρ from 5 to 24 (60 of 60 at ρ = 5, 14, 20, 23 and 24); a point on the z axis at ρ > 1 is nudged off it; no square root of a negative below ρ = 1; the Lyapunov sum −13.66667 exactly and λ₁ within 0.02 of 0.906.
- Recognisable parts of the benchmark: two lobes round two empty eyes, one thin line, about 38 units wide and 46 tall with a waist near z 15 to 25, dense outer rings and sparse switching strands.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written (pre-research, 2026-11-28) |
| Sources | Drive [`lorenz_butterfly\references\`](https://drive.google.com/drive/folders/1Zlaim1FFMNR8x27A8unePgbKMQXrAe3J) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\lorenz_butterfly\` | no `references\` folder; RESEARCH.md section 2 lists 13 references, most "to confirm" |
| Penpot page | `07 · LorenzButterfly` in the master file | not created; no page or board ID recorded |
| Masters | `D:\FH6\dashes\lorenz_butterfly\masters\` | empty |
| Runtime assets | [`assets/clusters/lorenz_butterfly/prebuild/`](../../../../../assets/clusters/lorenz_butterfly/prebuild/manifest.json) | pre-build kit only: `README.md`, `manifest.json`, `sheet.png` (`pad_rim_powder_coat`) |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows, for the prebuild `README.md`, `manifest.json` and `sheet.png`; no folder `ASSETS.md` yet |
| Recipe | [`tools/asset-forge/src/recipes/lorenz_butterfly.rs`](../../../../../tools/asset-forge/src/recipes/lorenz_butterfly.rs) | registered, empty (11 lines) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/LorenzButterfly_01_idle.png` to `_04_drift_braking.png` and `LorenzButterfly_hood_01_idle.png` to `_04` | eight goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `mockups/LorenzButterfly/` (gitignored); `D:\FH6\dashes\lorenz_butterfly\renders\goldens-main\` | no dash render yet; the D: folder holds copies of the eight scaffold goldens |
| FH6 drive | `D:\FH6\dashes\lorenz_butterfly\` with `research\`, `boards\`, `masters\`, `renders\` | `research\` holds copies of `RESEARCH.md`, `README.md` and `spec.md`; `boards\` and `masters\` are empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
