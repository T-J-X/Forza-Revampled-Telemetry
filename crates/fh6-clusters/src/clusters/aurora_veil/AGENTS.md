# AuroraVeil: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the physics, the colours and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `AuroraVeil`, `aurora_veil` |
| Build #, catalog row | 32, row 45 |
| Category, shelf | Psychedelic, shelf 4 (`catalog.rs`) |
| Family | Sci-Fi (FUI dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car; one named benchmark, a rayed auroral curtain seen from the ground in the auroral zone, as in the US Air Force photograph "Aurora borealis over Eielson Air Force Base, Alaska" (RESEARCH.md section 1) |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560) |
| Pattern-setter | no (the family's is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` is a copy of the brief; where the two differ, the catalog wins.

## Who leads

Design Council **3C** leads (family Sci-Fi, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`: sci-fi, retro, synthwave and abstract). Root AGENTS.md gives 3C a written mandate only for `RetroCyber` and `SynthwaveOutrun`, so this dash takes the family's FUI discipline (hairline structure, rationed ornament, the screen as a three-state machine) and the Psychedelic category's physics-first law.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the bead over the gear strobes (10 Hz, lit on its first frame, on the limiter only) and it is dark before that; the violet border at the shift point is steady; arc, print, logo and the resting land stay at or under 0.20 relative luminance. There is no shift strip: the curtain is the rev cue.
- DESIGN_BAR §5: maths pre-flight charts in RESEARCH.md before coding (DGM15), extreme car specs (DGM11), constants from primary sources (DGM10), GPU parked too, goldens on lavapipe in WSL.
- The Psychedelic category line: a render must show "A figure that is the solution of a named equation, driven by telemetry and still at idle. Symmetry, interference or morphing; colour only where the model produces it."
- The category note: a living curtain computed from the physics of an aurora; its rays may take the colours of the real emission lines; the heading tape needs yaw, which is not verified, so until check C confirms it the tape is left out.
- The colour law (CATALOG, "Psychedelic and Abstract"): hue may change only on the rank-4 figure and only for a physical quantity of the model; emission colours are allowed where the maths row says so; gear, speed, shift lights and tach stay on palette roles; red stays reserved; the colour budget is measured outside the rank-4 figure; baked assets dress the surface and never draw the figure.
- Its row in "Real geometry and maths": q(y) = q_max · exp(1 − y − e^(−y)); tan I = 2 tan(latitude); colour from the 557.7, 630.0 and 427.8 nm lines. Tests: the profile peaks at 1 for y = 0 and integrates to e; the dip is 76.88° at 65°. Pre-research correction: `spectrum_to_linear_srgb` returns black for narrow lines, so the colour comes from `cie_xyz(λ)` mapped into sRGB at constant OKLab hue.
- The family spec: glitch and aberration only as events; no glow on ranks 4 and 5; everything outside the figure off.
- The brief's Risk line: rays are gradients that fade to 0, only the lower 30% of each ray is emissive, the curtain capped at 1300 × 160, sway only from G through the spring, fold drift only from distance; about 0.12 ms.
- The asset rule (CLUSTER_PROMPT, "Asset rules"): one bespoke ComfyUI and one bespoke Blender asset, visibly used, and never drawing the figure.

## TJX's words

TJX has given no verdict on this dash itself, on the Sci-Fi family or on the Psychedelic category's built dashes (`tjx-verdicts.md` names none of them; no thread has run).

On the Psychedelic and Abstract categories:
- TJX, 2026-11-28 (CATALOG, "Psychedelic and Abstract: pattern first, colour from the model"): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane"; textures made in ComfyUI, Blender and Penpot and "very complex geomatry on some".

On every dash:
- TJX, 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- TJX, 2026-11-28, on an MBUX dash (CLUSTER_PROMPT, "The bar"), the source of the "subtle horizon" idea RESEARCH.md section 5.1 borrows: "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter".
- TJX, 2026-11-23, on early procedural-only previews ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A screensaver: motion at idle, pulsating or flickering area, drift that does not come from G or distance.
- Noise that only looks like an aurora: the ray profile is the Chapman form (sharp lower border, soft top), never flipped, never a texture.
- A lit sky: the benchmark is mostly black; only the comb, its lower border, its fade and a fold are lit.
- A red crown on by default: 630.0 nm sits 1.4° of hue from `warning`, and the violet line 4.4° from the default `shift` (RESEARCH.md section 4.3).
- Ornamental glow, or a curtain that outshines the gear.
- Procedural-only work ("straight factory").
- A dash that only works in the default palette: the game colours it by the car's brand (RESEARCH.md section 9.4 has the rule and the pictures).
- Its Psychedelic siblings `CymaticResonanceField`, `KineticLiquidMetal`, `ChronoMultiverse`, `HarmonographDrive`, `IsochromaticLoadPath`, `AbyssalShearBloom` and `AeroSmokeTunnel`: the category sheet at the direction check proves it cannot be mistaken for one of them at thumbnail size.

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/AuroraVeil/sequence/`: lateral G shears the curtain (rays lean up to 12°) and longitudinal G compresses or lifts it on the fluidSlosh spring (T 0.62 s, ζ 0.35), settling still at constant input; at the shift rpm the curtain closes at the centre and its lower border turns violet, thick and steady; on the limiter only the bead over the gear strobes and the rest holds at 60%; on an upshift the two beads jump back with the rpm on the same frame, the old light fades with the green line's 0.74 s, and one fold travels along the base from the centre outward.
- Its unit tests assert, without a GPU, the maths row and RESEARCH.md section 4.2: q(0) = 1 and ∫q dy = e; q(−1) = 0.4876, q(1) = 0.6922, q(2) = 0.3213; half maximum at y = −0.9852 and +1.4612; dip 76.876° at 65° and lean 11.983° at 67°; arc radius 2162.5 px for a 1300 px span and 100 px sagitta.
- Recognisable parts of the benchmark: a picket-fence comb of near-vertical rays, a sharp lower border, a long fade upward, a fold, and nothing else lit.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-22 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | checked and extended: decisions 9.1, reuse gate 9.2, pre-flight charts and motion study 9.3, brand colours 9.4 |
| Sources | Drive [`aurora_veil\references\`](https://drive.google.com/drive/folders/16YxqscXV85I3EK_4TQLsj_0w-jdhLsNZ) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\aurora_veil\research\references\` | reference 2 is the named photo for the mountains (its crop at 2250, 3960 to 3470, 4300), reference 1 for the curtain's green |
| Penpot page | `07 · AuroraVeil` in the master file; IDs in [README.md](README.md) | board r2.1 passed R0, full and compact |
| Masters | `D:\FH6\dashes\aurora_veil\masters\` | none yet; both plates wait in the local GPU line |
| Runtime assets | `assets/clusters/aurora_veil/` | not made yet; the recipe below writes them |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [`tools/asset-forge/src/recipes/aurora_veil.rs`](../../../../../tools/asset-forge/src/recipes/aurora_veil.rs) | written: the night sky (SDXL) and the snow massif (land grown in Rust, lit in Blender); not rendered yet |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/AuroraVeil_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `D:\FH6\dashes\aurora_veil\boards\preflight\`, `plates\massif\progress\` | board tests, motion study, land previews; `mockups/AuroraVeil/` is empty until the first build |
| FH6 drive | `D:\FH6\dashes\aurora_veil\` with `research\`, `boards\`, `plates\`, `masters\`, `renders\` | every post is a row in `POSTS.md` |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
