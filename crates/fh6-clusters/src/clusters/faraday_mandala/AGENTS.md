# FaradayMandala: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread working on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md).

## Catalog row

| Field | Value |
|---|---|
| Dash and snake name | `FaradayMandala` (display name "Faraday Mandala"), `faraday_mandala` |
| Build # and catalog row | build #73, catalog row 73 (the last row, added on 2026-11-28 as the liquid-metal dash) |
| Category and shelf | Abstract, shelf 9 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Fluid / Generative ([family spec](../../../../../docs/design/families/fluid-generative.md)) |
| Target | `concept`: no real car. Step 1 names one benchmark object; here it is the laboratory Faraday-wave photograph (the branch's `RESEARCH.md` §1) |
| Views | cockpit only |
| Pattern-setter | no (the family's pattern-setter is `KineticLiquidMetal`) |
| Status on main, 2026-12-01 | ◐ in progress: `mod.rs` on `main` is still the scaffold and `main` has no `RESEARCH.md` for this dash; the work is on the branch `claude/project-thread-hqrmcu` (draft PR #25) |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits that table. CATALOG.md's "Start first" line put this dash before every other startable dash (TJX, 2026-11-28 08:20).

## Who leads

Design Council hat **3C** (the phase 7 mapping puts sci-fi, retro, synthwave and abstract under 3C). Root AGENTS.md's 3C section is written for `RetroCyber` and `SynthwaveOutrun` (a chamfered VFD bezel, a chevron rev arc, ghost `888` digits); none of that hardware applies here. What 3C owns for this dash: the Penpot page, the signature moment and the design section of the closing review.

## Rules that bind it

- **Five-golden inspection and reuse gate** ([DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1): before any Penpot change or asset job.
- **Behavioural fidelity** (DESIGN_BAR §4): lamps dark until their stage; the limiter cue on the threshold frame; readouts held by hysteresis; static parts at or under 0.20 luminance in `visual-review static`.
- **Failure-mode gates** (DESIGN_BAR §5): 1:1 vetting of the ComfyUI opal frost and raw-material prompts (`KPR8`, `KPR9`); the 1440×560 cockpit envelope and a square emblem in the logo zone (`AHP11`); a 3× macro of the chrome lip, the diffuser and the lamp caps (`AHP12`); parked and dimmed GPU cost (`OOP9`); constants from primary sources (`DGM10`); the maths across 4-cylinder, V8, V12, EV and rotary cars and a sibling check (`DGM11`); pre-flight charts in `RESEARCH.md` and progress posts every 20 to 30 minutes (`DGM15`); goldens on lavapipe in WSL only (`DGM13`).
- **Colour law** (CATALOG.md, "Psychedelic and Abstract: pattern first, colour from the model"): the figure is the solution of a named equation, driven by telemetry and still at idle; hue may change across the rank-4 figure only where it stands for a quantity of the model, from a ramp baked from the palette; gear, speed, lamps and ring stay on their palette roles; baked assets dress the surface and never draw the figure.
- **Family** ([fluid-generative.md](../../../../../docs/design/families/fluid-generative.md)): live physics under the readouts, dark material, idle is still; fluid never crosses the gear glyph; near-white at most 15% of lit pixels; only the lamps strobe at the limiter.
- **Category line** (Abstract, CATALOG.md "Categories"): a render must show "One abstract figure that is an exact formula of what the car is doing: calm at steady input, alive when driven, clean on black. No texture draws it."
- **Maths row** (CATALOG.md, "Real geometry and maths"): the response is at f ÷ 2 with f = rpm ÷ 60 × cylinders ÷ 2; ω² = (g k + σ k³ ÷ ρ) tanh(k h) with ρ = 6,440 kg/m³, σ = 0.534 N/m, h = 5 mm; ζ = A √ε · Σ cos(k e_i · x + φ_i) with 2, 3 or 6 directions 90°, 120° or 30° apart. Four cylinders: λ = 17.91 mm at 800 rpm, 6.14 mm at 3,000 and 2.87 mm at 9,000; the capillary-gravity crossover is at 18.27 mm; ζ is unchanged by a 90° turn for squares, 60° for hexagons and 30° for the twelve-fold pattern. The branch's research corrects the 800 rpm wavelength to 17.44 mm (`RESEARCH.md` §6, departure 1).
- **Flash and telemetry** (CATALOG.md): only the band's limiter end strobes (10 Hz, 50% duty; a 2 Hz breath or a steady light in the driver's limiter style), on `Signals::on_limiter`; everything else that changes on the limiter keys on `Signals::limiter_held`, so a bounce moves only the strobe; the metal never flashes, and lies flat on the limiter. `NumCylinders` is decoded since `main` `60c99c9`, but the real-game check must still confirm the offset and what EVs and rotaries send; the OSD setting `FaradayMandalaCylinders` is the fallback.
- **Brief's Risk line** ([spec.md](spec.md)): at most 21 cells across at 4K (36 px per wavelength at 9,000 rpm for four cylinders, capped for more cylinders), analytic normals, no texture; a still zone round the gear (the board later moved the gear beside the dish instead); chaos must not flash; next to `CymaticResonanceField` it must not read as a plate figure (liquid metal, reflective, no sand, no nodal lines drawn); perf estimate 0.1 ms.

## TJX's words

On this dash: no verdict on its look is recorded. The branch's `HANDOVER.md` quotes none, and the parts of the dash thread read on 2026-12-01 hold none. Its origin, 2026-11-28 08:20, on the three liquid-metal directions the `KineticLiquidMetal` thread proposed: "Let's have all 3 as seperate clusters" (CATALOG.md, "Categories" and the brief).

On the family and category:
- 2026-11-28, on the Psychedelic and Abstract dashes (CATALOG.md, "Psychedelic and Abstract"): "the fluid ones i want real geomatry and maths going on", they "will be insane", and "very complex geomatry on some".
- 2026-11-28, adding the Abstract category (CATALOG.md, "Categories"): "eight brand-new dashes on top of these".
- 2026-11-28 08:13, on the first `KineticLiquidMetal` board (CATALOG.md, the `KineticLiquidMetal` brief): "looks not abstract enough it's boring".
- On `concept` dashes, 2026-11-28 (CATALOG.md, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- On the bar for every dash, 2026-11-27 ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "exactly we want 2027 future not anything less just modern in all fairness".
- On early procedural-only previews, 2026-11-23 (tjx-verdicts.md, "Rejected"): "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, on all threads (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- **A clipped white disc.** The audit (crop of 2026-11-29) found the centre disc a clipped white cell pattern with jagged dark shapes in each cell, the brightest thing on the dash and carrying no reading; a full-white disc that size trips the OLED's brightness limiter and glares in a dark cabin. Build v6 clipped again (p95 1.0); v7 brought the dish to p95 0.57 at cruise.
- **Tiled wallpaper of hooks** that pulls the eye before the gear (cold reviewer at the direction check).
- **Unstyled text either side of the dish** (audit: gear and speed are unstyled text).
- **The shared skeleton** the audit saw across the concept dashes: a centre object, the speed as plain text, a row of small beads, a wordmark; `VernierLoupe`, `VisionPetals`, `FaradayMandala` and `KineticLiquidMetal` differ in one centre object only.
- **A sibling's figure:** not a Chladni plate with sand or nodal lines (`CymaticResonanceField`, which owns plate modes; the branch's research ruled out an idle Bessel mandala for that reason), not the oil-slick blob (`KineticLiquidMetal`), not the ferrofluid crown, which is never shown from above (`ChronoMultiverse`).
- **A screensaver or a satin pipe** (family "Is not"); animation at idle; fluid crossing the gear.
- **Noise that only looks like physics** (colour law rule 1), and a texture that draws the figure (rule 5).

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main`, this folder holds both `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- This dash's own bar:
  - Signature moment: the pattern climbs with the revs. Squares in the lowest third, hexagons in the middle, the twelve-fold quasi-pattern up to the shift rpm, crossfading over 300 rpm; the rim ring takes the steady `shift` colour at the shift rpm; on the limiter the phases drift into smooth chaos while only the lamp row strobes; with the throttle shut the metal is a flat mirror.
  - Maths to assert in tests (no GPU, `physics.rs` and `tests.rs` on the branch): the wavelengths of the maths row (with the branch's correction at 800 rpm), the symmetry turns of 90°, 60° and 30°, A ∝ √ε with ε = throttle − 0.05, the cell cap, and the cylinder fallback.
  - Recognisable parts: a dish of black liquid metal lit only by thin contours from its ring of lamps, as in a Faraday-wave photograph; the chrome lip, the lamp band and the 11 lamps as rendered hardware.
  - Cockpit view only.
- **Ruling A (Lead · Design, 2026-12-15; board r11, v22):** the 11 shift lamps and their crown are gone (rev-limiter law: no row of dots beside the design). The band round the dish carries the rpm, the steady shift colour and the white-hot limiter, and only its last 9° at the limiter end strobes. Where this file names the lamp row, the lamps or the lamp caps, read that band and its end segment. TJX may overrule the ruling; his words in the dash thread so far: "Isn't the Rev counter the animation ?"
- Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | `RESEARCH.md` on the branch `claude/project-thread-hqrmcu` only | not on `main` |
| Sources | `RESEARCH.md` §1, §2 and §13 (branch); no Drive pre-research folder (the dash is not in CATALOG.md's "Pre-research" table) | branch only |
| Reference photos | `D:\FH6\dashes\faraday_mandala\research\references\`; the dash worktree's `mockups/references/` | exist |
| Penpot page | `07 · FaradayMandala`, board IDs in the branch's `README.md`; the page ID is not recorded | exists |
| Masters | Drive `FH6 WheelDash v2 - 4K Masters\faraday_mandala\` (`comfyui/`, `hardware/`, `prebuild/`); `D:\FH6\dashes\faraday_mandala\masters\` (26 files copied) | D: copy exists; Drive unverified |
| Runtime assets | `assets/clusters/faraday_mandala/prebuild/` on `main` (computed studio env, env band, mercury and chrome matcaps, mercury Fresnel); `hardware_0.png`, `hardware_1.png`, `hardware_2.png` and `ASSETS.md` on the branch | branch-only files not on `main` |
| Ledger rows | `assets/ASSETS.md` (8 prebuild rows on `main`); the per-folder `ASSETS.md` on the branch | the coordinator regenerates the shared ledger after a merge |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `main` has the scaffold row; the branch's row is updated |
| Goldens | `tests/golden/images/FaradayMandala_*.png` | `main`: the scaffold's 4; none written for the built dash yet |
| Renders | the dash worktree's `mockups/FaradayMandala/` (v6 and v7 under `review/`); `D:\FH6\dashes\faraday_mandala\renders\` (235 files, with `goldens-main\`) | exist |
| Review images | `D:\FH6\dashes\faraday_mandala\review\` | exist |
| Boards | `D:\FH6\dashes\faraday_mandala\boards\` | empty: no board export copied yet |
| Research copy | `D:\FH6\dashes\faraday_mandala\research\` | exists |
| Kit work done for this dash | the standing-wave metal surface (`main` `266f471`, PR #26), `RingLight` (`main` `295eb41`, PR #39), `num_cylinders` decoded (`main` `60c99c9`) | on `main` |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
