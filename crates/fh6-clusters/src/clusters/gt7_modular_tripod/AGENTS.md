# Gt7ModularTripod: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `Gt7ModularTripod`, `gt7_modular_tripod` (`ClusterTheme::Gt7ModularTripod`) |
| Build #, catalog row | build #40, catalog row 14 |
| Category, shelf | Motorsport, shelf 7 (`catalog.rs`) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md) |
| Target | `recreation`: it rebuilds one real display, the Gran Turismo 7 in-car multi-function meter that GT7 draws in its Normal View (TJX's override of 2026-11-23 in the brief), as closely as the sources allow, with a feature inventory and every deliberate change listed. The GT7 online manual's pictures stand in for the local reference, which is not in git. |
| Views | cockpit and hood. Cockpit: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). Hood: anchor (1920, 1760), envelope 1760 × 400 from (1040, 1540). |
| Pattern-setter | no (the family's is `BoschDdu`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research, there is no `HANDOVER.md` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3B** (the phase 7 `AGENTS.md` gives classic analog, GT7 and motorsport to 3B). Root `AGENTS.md` names `Gt7HoodPro` and `BoschDdu` under 3B; this dash is the third GT7 meter and the Race Dash family's third member.

## Rules that bind it

- **TJX's override (brief, 2026-11-23):** build the real GT7 multi-function meter, not the capsule and prism concept; where the old sections of the brief conflict, the real GT7 meter wins. The brief's "Hood [4]: satellites move to ±700 px at 6° yaw" line belongs to the dropped concept and is not used.
- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens (`Gt7HoodPro` and `BoschDdu` first) and the Drive `gt7_modular_tripod\references\` folder, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §4, behavioural fidelity:** GT7's tick strip is dark all the way to the alert start, then lights red from the left while the tach fill turns `shift` on the same frame; it strobes at the shift point. Race panels (the LAP page) show only when lap number > 0 and fall back to the free-roam pages, never a `---` box. Static rings and numerals stay at or below 0.20 relative luminance.
- **DESIGN_BAR §5:** both envelopes (`AHP11`; at a uniform scale the meter fits the cockpit at 0.773 but the hood only at 0.552, so the hood needs its own layout); a 4-digit power value on the POWER page; a fuel semicircle hidden while fuel never changes (`OOP10`); gear 10 fits (`DGM14`); goldens on lavapipe in WSL (`DGM13`).
- **Race Dash "pure professional" rule** ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), Asset rules): black, high contrast, exact data, a strict grid and tabular figures; no ornamental glow or sci-fi effects; ComfyUI and Blender serve material realism only. The GT7 meter there: detached floating round gauges, a central speed and gear pod with a dense tick rev bar, a D-pad-paged centre panel, thin precise white lines and one accent colour.
- **Family spec:** every lamp has a threshold, a priority and a real telemetry source; no green for nominal; no lamp that can never light. Its "machined housing" does not apply: TJX's override says no backing panel (RESEARCH §9 item 6).
- **Category Motorsport, "A render must show":** exact data on a strict grid in tabular figures; shift lights that behave like real hardware; nothing decorative.
- **Real geometry and maths:** no row. The dial, alert and unit maths of RESEARCH §4 still get unit tests.
- **Flash and telemetry:** only the tick strip strobes (10 Hz at 50% duty; 2 Hz breath in gentle mode); the pod tint and telltales never flash. rpm, speed, gear, pedals, steer, boost and G are verified; fuel, distance, handbrake, tyre slip and temperature, puddle, rumble strip, the AI brake difference and the lap fields are decoded, not verified: confirm at check C or hide the part. FH6 sends no D-pad presses for paging (RESEARCH §9, Q2).
- **Brief's Risk line, as it still applies:** speed stays in the centre pod, within 420 px of the gear; page changes are events only and rate-limited.

## TJX's words

- **On this dash,** 2026-11-23: the brief records TJX's override in reported speech, not as a quote: build the real GT7 in-car multi-function meter, not the capsule and prism concept (CATALOG.md, the brief). No verbatim words of TJX on this dash are recorded.
- **On the GT7 meter (no date recorded):** "an insane example" ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), Race Dash asset rule).
- **On `Gt7HoodPro`, the GT7 sibling,** from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): on the rebuilt plate (2026-11-28), "i like what you made"; on the lit LED run, "nrautiful"; where lit LEDs meet unlit smoked lenses, "amazing"; on the before and after sheet, "this design is clean the two befores are so bad"; on the old gear pod, "shit".
- **On customising,** 2026-11-28 10:55: "you can change for example needle color etc." (recorded as TJS in [RESEARCH.md](RESEARCH.md) §9 item 9).
- **On every dash:** 2026-11-27, on the Liquid Glass pilot's direction: "exactly we want 2027 future not anything less just modern in all fairness"; 2026-11-23: "force it to use blender and comfyui, we want the best not subpar" (both tjx-verdicts.md); 2026-11-28: "never ever dont we always make in penpot first then code ?" (CLUSTER_PROMPT.md); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- The dropped capsule and prism concept (three anodised capsules, rotating prisms).
- The old `Gt7HoodPro`: cyan swept wing ribbons, a glass gear pod, diamond lights ("shit").
- The audit's findings on `Gt7HoodPro`: a rev bar dark at normal driving so the main instrument shows nothing (here the tach fill carries the revs all the time and only the strip waits for the alert); an icon that does not read at a glance; an arc with no scale; a bevel nothing else shares; icons too small; a wide empty gap and a floating wordmark. On `BoschDdu`: a flat gradient trapezoid and empty bars.
- The family's "Is not" list: a wireframe of outlined tiles, iOS-button pods, permanent decorative alarm lamps, five saturated hues at the limiter.
- A sibling: `Gt7HoodPro` (the compact Bonnet View band, straight 95-LED bar, no dials) and `Gt7CockpitPro` (the band round a tall arch, no round dials or paged MFD). The round dials and the paged MFD belong to this dash alone.
- A needle: GT7's dials fill their ring with a thick white band (RESEARCH §1 point 3).
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: a GT7 player recognises the Normal View meter: two detached round dials with no panel (speedometer left, tachometer right, 276° sweeps, a thick white fill band, a red band from the red zone), the inset fuel semicircle and odometer, the inset boost gauge on boosted cars, the trapezoid pod with its dense tick strip, squared speed and gear digits and the suggested-gear box, the D-pad-style MFD with page dots flanked by slim pedal bars, the circled telltale rows.
- Signature moments: GT7's dark-to-red strip (RESEARCH §7, limiter 1) with the tach fill turning `shift` on the same frame and the strip strobing at the shift point; on a gear change the slot hand-off (the red suggested box empties as the new gear lands, the strip drops dark).
- Both views exist; the hood uses a re-arranged layout (RESEARCH §9 Q3).
- Unit tests assert, without a GPU (RESEARCH §4): θ(v) = 222° + 276° × clamp(v ÷ v_end) (67 mph on 200 gives 92.5° past the start); numeral pitches 27.6°, 39.4°, 34.5°; the fill arc 1134 px; the speedo end (273.6 km/h top gives 320 km/h, 170.0 mph gives 180 mph); the alert progress for max 8,000 (shift 7,760, start 7,216.8: 7,000 → 0, 7,300 → 0.153, 7,500 → 0.521, 7,760 → 1); 14.7 psi = 1.014 × 100 kPa; torque 300 kW at 7,000 rpm = 409.3 N·m.
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; step 1 not done |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\gt7_modular_tripod\references\` with `SOURCES.md` (URLs only, the pictures are copyrighted and stay out of git); `mockups/references/gt7_multifunction_meter.webp` (local only, never committed); `D:\FH6\dashes\gt7_modular_tripod\research\` | Drive not mounted on 2026-12-01, so unverified; the D: folder holds copies of `RESEARCH.md`, `README.md` and `spec.md` |
| Sibling notes | [gt7_hood_pro/HANDOVER.md](../gt7_hood_pro/HANDOVER.md), [gt7_cockpit_pro/RESEARCH.md](../gt7_cockpit_pro/RESEARCH.md), [assets/clusters/gt7_hood_pro/ASSETS.md](../../../../../assets/clusters/gt7_hood_pro/ASSETS.md) | on `main` |
| Penpot page | `07 · Gt7ModularTripod` in the master file | not created; no IDs recorded |
| Pre-build kit | none (PREBUILD.md: "translucent panels, thin lines" with "no hardware") | none |
| Bespoke runtime assets and `ASSETS.md` | `assets/clusters/gt7_modular_tripod/` | folder does not exist |
| Recipe | [gt7_modular_tripod.rs](../../../../../tools/asset-forge/src/recipes/gt7_modular_tripod.rs) | registered, empty (11 lines) |
| Masters | `D:\FH6\dashes\gt7_modular_tripod\masters\` (Google Drive is the fallback) | empty |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's) |
| Goldens | `tests/golden/images/Gt7ModularTripod_0*.png` and `Gt7ModularTripod_hood_0*.png`; copies in `D:\FH6\dashes\gt7_modular_tripod\renders\goldens-main\` | 8 files (4 cockpit, 4 hood), drawing the scaffold |
| Renders, product page | `mockups/Gt7ModularTripod/` (not in git); `D:\FH6\dashes\gt7_modular_tripod\renders\` | no dash render yet |
| Boards | `D:\FH6\dashes\gt7_modular_tripod\boards\` | empty |
| Handover shots | `docs/handover-shots/cluster-gt7_modular_tripod-*.png` | none |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport is number 1 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** The rev limiter is built into this dash's own form (its dial, ribbon, road, frame or glass), never a separate row of dots or pods. The checkable yes/no lines come from `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md` (Lead · Design) and join the closing checklist when they land. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Done line:** the rev limiter reads as part of the dash's own form in every state; no separate row of dots or pods.
