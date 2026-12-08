# CymaticResonanceField: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md). Where they and this file differ, they win. A thread on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). The work lives on the branch `claude/dash-cymatic_resonance_field` (draft PR #57); `main` holds the scaffold and the pre-research ([RESEARCH.md](RESEARCH.md) sections 1 to 10). The branch's `RESEARCH.md` adds sections 11 to 18, which win where they differ.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `CymaticResonanceField` (`cymatic_resonance_field`) |
| Build # · catalog row | 14 · 28 |
| Category · shelf | Psychedelic · 1, the category's lead dash (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Fluid / Generative ([family spec](../../../../../docs/design/families/fluid-generative.md)) |
| Target | `concept`: no real car; one named real benchmark. Here: the modern lecture-hall round Chladni plate (University of Toronto's 70 cm black aluminium plate, centre-held and bowed), with Chladni's 1787 figures as the historical catalogue (`RESEARCH.md` §1). |
| Views | cockpit and hood |
| Pattern-setter | no (the family's is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ◐ in progress (scaffold `mod.rs`, pre-research `RESEARCH.md`, no `HANDOVER.md` on `main`) |

## Who leads

Design Council hat **3C** (the phase 7 mapping: sci-fi, retro, synthwave and abstract, with the Fluid / Generative family). Root `AGENTS.md` names 3C the retro-futurist VFD and cyberpunk art director (`RetroCyber`, `SynthwaveOutrun`). For this dash the director owns the plate's look, the sand figure and the two signature moments, under the Psychedelic rules below.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and the Drive `cymatic_resonance_field\references\` before Penpot and assets (done on the branch, `RESEARCH.md` §15).
- DESIGN_BAR §4: the 15 tines fill outside-in with 0 ms attack and only they strobe at the limiter (10 Hz); the plate holds the highest mode and the grains warm steadily; static parts at or under 0.20 relative luminance.
- DESIGN_BAR §5: `DGM11` (extreme car specs and sibling uniqueness) and `DGM15` (maths pre-flight charts before code; done in `RESEARCH.md` §14); `OOP9` parked GPU cost; `AHP11` envelope (560 cockpit, 400 hood) and square emblems; goldens on WSL lavapipe only.
- Family ([fluid-generative.md](../../../../../docs/design/families/fluid-generative.md)): live physics under the readouts, still at idle, dark material, lit area kept low; never a screensaver, never motion at idle, never across the gear glyph.
- Target `concept`: one named benchmark; every departure listed in the handover.
- Psychedelic category, "A render must show": "A figure that is the solution of a named equation, driven by telemetry and still at idle. Symmetry, interference or morphing; colour only where the model produces it."
- Psychedelic and Abstract rules (CATALOG): the figure solves a named equation; pattern, never constant motion; colour law: hue on the rank-4 figure only for a model quantity (here the mode number, optional), from a ramp baked from the palette; gear, speed, tines and tach stay on their roles; baked assets dress the surface and never draw the figure.
- "Real geometry and maths" row: modes of a thin free plate (Kirchhoff–Love), W(r, θ) = [J_m(λr ÷ a) + C·I_m(λr ÷ a)] · cos m(θ − θ₀), λ and C from the free-edge conditions, solved at load. Tests assert λ² = 5.3583 for (2,0), 9.0031 for (0,1), 12.4390 for (3,0) at ν = 0.30; mode (m, n) has m nodal diameters and n nodal circles. J_m alone is a drumhead, not a plate.
- Pre-research correction in the brief: the 62° tilt gives 1100×516, not 1100×300. The thread decided 72° cockpit and 78° hood (`RESEARCH.md` §11 and §18); its board post of 2026-11-29 says the boards use 76° and 80°. The board and the zone table must agree before code is final.
- Telemetry honesty: hops come only from long-verified `acceleration_y` and the gear change; surface rumble, rumble flags and suspension travel are decoded but not confirmed (the 97% rule), so they are not read (`RESEARCH.md` §11).
- Brief's Risk line: the v1 build was a white full-canvas wash with a square pattern and no gear; 20k grains could read as noise behind the readouts. Keep the plate in Z4, grains at alpha ≤ 0.5 and ≤ 20% luminance when settled, no bloom, dimming pads under gear and speed; the grains are never read as the tach.

## TJX's words

On this dash: no verdict on its design yet. In its thread TJX answered "Yes, continue" (2026-11-29, the dash thread) when asked whether to carry on after a pause.

On its category (Psychedelic and Abstract), from CATALOG.md, "Psychedelic and Abstract: pattern first, colour from the model" (2026-11-28): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane"; "very complex geomatry on some".

On its target: "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search" (2026-11-28, CATALOG.md).

From [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), the bar every dash is held to: early procedural-only previews looked "straight factory"; "force it to use blender and comfyui, we want the best not subpar" (2026-11-23); "2027 future not anything less" (2026-11-27).

## What it must never look like

- The v1 build: a white full-canvas wash with a square pattern and no gear (brief's Risk).
- A screensaver, or sand that moves at idle (family "Is not").
- Grains that read as noise behind the readouts, or that compete with the tach ribbon.
- Procedural-only, "straight factory" (tjx-verdicts "Rejected"); the plate must read as a rendered machined object, not a vector ellipse (`RESEARCH.md` §15).
- Siblings (`RESEARCH.md` §16): `FaradayMandala` (bright slope highlights on liquid metal; an idle Bessel mandala), `KineticLiquidMetal` (chrome blob, thin-film colour), `ChronoMultiverse` (ferrofluid spikes), `SuminagashiMarble`, `GoldenAngle`. This dash draws the zero set in dry dots on a matte plate; no inverse powder layer at the antinodes.
- Board review on 2026-11-29: spokes that read too crisp and line-like (the photos show loose dotted lines); unlit forks barely visible. The thread polished both on the board the same day.
- Audit 2026-12-01: no render found in its worktree or on `E:\fh6-scratch`.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment: an upshift changes the glyph in frame 1, throws the grains once (about 120 ms airborne) and they land on the new, lower mode, the figure re-forming in about 300 ms (a design time, about 10× faster than real sand: a listed departure). The limiter holds (6,0) with the grains warming steadily; only the tines strobe.
- Nine discrete modes across the car's range, (6,0) at `shift_rpm`, 120 rpm hysteresis; the per-car charts of `RESEARCH.md` §14 hold.
- The maths row's λ² values, the free-edge residuals, the nodal radii and the resting fractions asserted in unit tests without a GPU (`plate.rs` on the branch has `leissa_lambda_squared_and_nodal_circles` and `every_mode_meets_the_free_edge_conditions`).
- Cockpit and hood views, each inside its envelope, gear and speed passing the blur gate in both.
- The OSD carousel shows the dash, the logo zone (upright, left of the gear) follows the car's brand, and the custom name shows (TJX, 2026-11-29: "Constantly update the OSD when you add a new dash, dont forget also car brands do have to change when you change car or the user can add there name in the OSD").
- The rest is CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) on `main` (sections 1 to 10); sections 11 to 18 on the branch only; copies in `D:\FH6\dashes\cymatic_resonance_field\research\` and `research\branch-cymatic_resonance_field\` | written |
| Sources | `RESEARCH.md` §10 and §11; Drive [`cymatic_resonance_field\references\`](https://drive.google.com/drive/folders/1ME-yh7PTN2vhE5R4Hnf6RaG57sQy_OIS) with `SOURCES.md` and `FETCHED.md` | Drive not mounted on 2026-12-01, so unverified here |
| Penpot | page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`), 8 state boards (cockpit and hood × 01 to 04) | board IDs not recorded |
| Board exports | `D:\FH6\dashes\cymatic_resonance_field\boards\` | empty |
| Masters | `D:\FH6\dashes\cymatic_resonance_field\masters\` | only a `prebuild-worktree\` folder (prebuild sheet, sand-grain computed maps, an anodised chassis swatch); no Blender render of this dash has run |
| Runtime assets | `assets/clusters/cymatic_resonance_field/` | none, on `main` or the branch |
| Recipe | [`tools/asset-forge/src/recipes/cymatic_resonance_field.rs`](../../../../../tools/asset-forge/src/recipes/cymatic_resonance_field.rs) | empty on `main`; 400 lines on the branch (plate, centre nut, tine sprite; no ComfyUI texture), not rendered |
| Ledger rows | none in `assets/ASSETS.md`; no per-dash `ASSETS.md` yet | none |
| Telemetry matrix | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) row `CymaticResonanceField` | `rpm`, `max_rpm`, `gear`, `speed` (scaffold); the thread expects `g_lat` and `shift_rpm` to be added |
| Goldens | `tests/golden/images/CymaticResonanceField_0{1..4}_*.png` and `_hood_0{1..4}_*.png` | the scaffold's eight; copies in `D:\FH6\dashes\cymatic_resonance_field\renders\goldens-main\` |
| Renders | `mockups/CymaticResonanceField/` | none |
| Module (branch) | `mod.rs`, `plate.rs`, `sand.rs`, `HANDOVER.md` | first build compiles; 7 of 8 unit tests passed, the eighth corrected and not re-run |
| FH6 drive | `D:\FH6\dashes\cymatic_resonance_field\` with `research\`, `boards\`, `masters\`, `renders\` | filled 2026-12-01 (see HISTORY.md) |
