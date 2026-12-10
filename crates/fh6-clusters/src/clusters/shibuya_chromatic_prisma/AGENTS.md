# ShibuyaChromaticPrisma: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the facts, the maths and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `ShibuyaChromaticPrisma`, `shibuya_chromatic_prisma` |
| Build #, catalog row | 26, row 26 |
| Category, shelf | Liquid Glass, shelf 3 (`catalog.rs`) |
| Family | Sci-Fi, spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car; the idea comes from the brief and the category, and `RESEARCH.md` names one real benchmark (a photograph of a flint prism dispersing a mercury lamp on black, section 1) |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560) |
| Pattern-setter | no |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` is a copy of the brief; where the two differ, the catalog wins.

## Who leads

Design Council **3C** leads (family Sci-Fi, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`). Root AGENTS.md gives 3C a mandate only for `RetroCyber` and `SynthwaveOutrun`, so this dash takes 3C's Sci-Fi discipline and the Liquid Glass category's optics. Root AGENTS.md's 3A section binds the glass here: clear optical glass through `fh6_kit::OpticalGlass`, "never a frosted or tinted panel, a painted rim, sheen or fresnel band, or a texture inside the glass".

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the 15-pod strip strobes (10 Hz, 50% duty); the fan at the ruler's end is steady; static parts stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet the `wet_asphalt_ripple` map at 1:1, prompt ComfyUI for raw material only, measure GPU in the parked state too, keep goldens on lavapipe in WSL.
- The glass rule (CATALOG, "Glass, and the two glass categories"): the prism is clear `OpticalGlass`; no frost, no flat tint, no painted rim, no fresnel band.
- The category note: the colour split is the prism deviation of [optics.md](../../../../../docs/specs/optics.md) section 10, body slip turns the prism, tint comes from absorption only, and the neon lives in the beam and the wet-road mirror, never as tubes on the glass.
- The Liquid Glass category line: a render must show "Clear glass that reads by how it bends and catches light. No frost, no flat tint, no painted rim."
- Its row in "Real geometry and maths": δ = θ₁ + θ₂ − A with Snell at both faces and an index per wavelength; the split is the deviation at the three channel wavelengths, never a pixel offset. Tests: A = 60°, n = 1.5 gives δ_min = 37.18°; N-BK7 gives 38.647° with an F to C spread of 0.709° (pre-research correction of the row's 0.708°).
- The family spec (Sci-Fi, FUI dialect): one graphic language, glitch and aberration only as events, the screen as a three-state machine.
- The brief's Risk line: splitting applies only to the fan and the tyre beams, never to digits; bands at 70% alpha; white at 15% of lit area or less; warning red never used; mirror off when dry; about 0.25 ms.
- The asset rule (CLUSTER_PROMPT, "Asset rules", Liquid Glass): ComfyUI and Blender add environment, caustic and normal maps only and never replace the optics; no texture inside the glass.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread has run).

On the Liquid Glass category, from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- On the `LiquidGlass` pilot direction (2026-11-27): "exactly we want 2027 future not anything less just modern in all fairness".
- On a murky single-slab Liquid Glass (date not given in the source): "liquid ass".
- On the first Liquid Glass render, flat-faced pills and a disc with thin rims (date not given in the source): "2027 future not anything less".

On every dash:
- TJX, 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- TJX, 2026-11-23, on early procedural-only previews (`tjx-verdicts.md`): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A murky single slab, frost or tint inside the glass ("liquid ass"), or flat-faced pills with thin rims ("2027 future not anything less").
- The brief's own glass words: "tint alpha 44", "1 px rim", "fresnel band" and "neon-tube edges" break the glass rule (RESEARCH.md section 9, item 1).
- A rainbow that splits at the exit face. The colours separate inside the glass (RESEARCH.md section 1, the flagged Commons render, reference 4).
- A pixel-offset split, an always-on aberration, or a split that touches the gear or speed digits.
- A continuous rainbow smear: the benchmark throws separate lines with black between them.
- Procedural-only work ("straight factory").
- The concept skeleton the 2026-12-01 audit saw across concept dashes: a gear lens in the middle, speed as plain text on the right, a row of beads above, a wordmark below, large empty black, grey unlit beads with no form. Its Liquid Glass siblings `LiquidGlass`, `VernierLoupe`, `SapphireMystery`, `DichroicLouvre`, `LumenEtch`, `ApertureNine` and `FibreOpticCorona` must not be mistaken for it at thumbnail size.

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/ShibuyaChromaticPrisma/sequence/`: with grip the fan reads as one near-white ray (bands about 1.7 and 3.4 px apart at a 400 px fan); as body slip grows the prism turns and the bands split by the deviation; at the shift rpm the fan reaches the ruler's end and takes the shift colour, steady, while only the strip strobes; with puddle flags set, the mirror fades in over 200 ms.
- Its unit tests assert, without a GPU, the maths row and RESEARCH.md section 4.6: δ_min 37.18° (n = 1.5); N-BK7 38.647° and 0.709°; deviations 38.565, 38.803, 39.291° at θ₁ = 49.401°; blue lost to total internal reflection past φ = 19.661° while red transmits to 20.283°; 5.1 px split at a 400 px fan at φ = 0; mirror strength 0, 0.25, 0.5, 0.75, 1 for 0 to 4 puddle flags; water Fresnel at 85° = 0.584.
- Recognisable parts of the benchmark: a clear triangular block read only by its edges and faces (dark-field), discrete bands, blue turned most and red least, a spread of degrees, not a 30° fan.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written (pre-research, 2026-11-28) |
| Sources | Drive [`shibuya_chromatic_prisma\references\`](https://drive.google.com/drive/folders/15PdjRJh_S_yZcEPAeHsAzQnvt-otvVoi) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\shibuya_chromatic_prisma\references\` | six images (`01_benchmark_hg_lamp_flint_prism_0125.jpg` to `06_recombination_of_spectrum_engraving.jpg`) |
| Penpot page | `07 · ShibuyaChromaticPrisma` in the master file | not created; no page or board ID recorded |
| Masters | `D:\FH6\dashes\shibuya_chromatic_prisma\masters\` | a `prebuild-worktree\computed\` folder holds `wet_asphalt_ripple` (colour, height, normal, rough), `rain_streaks` and `water_beads` masters; not on `main`, no bespoke masters yet |
| Runtime assets | [`assets/clusters/shibuya_chromatic_prisma/prebuild/`](../../../../../assets/clusters/shibuya_chromatic_prisma/prebuild/manifest.json) | pre-build kit only: `README.md`, `manifest.json`, `sheet.png` |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows, for the prebuild `README.md`, `manifest.json` and `sheet.png`; no folder `ASSETS.md` yet |
| Recipe | [`tools/asset-forge/src/recipes/shibuya_chromatic_prisma.rs`](../../../../../tools/asset-forge/src/recipes/shibuya_chromatic_prisma.rs) | registered, empty (11 lines) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/ShibuyaChromaticPrisma_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `mockups/ShibuyaChromaticPrisma/` (gitignored); `D:\FH6\dashes\shibuya_chromatic_prisma\renders\goldens-main\` | no dash render yet; the D: folder holds copies of the four scaffold goldens |
| FH6 drive | `D:\FH6\dashes\shibuya_chromatic_prisma\` with `research\`, `boards\`, `masters\`, `renders\`, `references\` | `research\` holds copies of `RESEARCH.md`, `README.md` and `spec.md`; `boards\` is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
