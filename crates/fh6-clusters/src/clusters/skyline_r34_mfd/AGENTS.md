# SkylineR34Mfd: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). The dash's real work is on the branch `claude/project-thread-tenxez` (draft PR #22): read `RESEARCH.md`, `README.md` (the board plan and Penpot IDs) and `spec.md` (the OSD keys) there; they are not on `main` yet, and there is no `HANDOVER.md` yet.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `SkylineR34Mfd`, `skyline_r34_mfd` |
| Build # and catalog row | build #12, catalog row 50 |
| Category and shelf | Retro, shelf 2 of 8 (`catalog.rs`) |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md) |
| Target | `inspired`: keep the named, recognisable parts of the R34 Skyline GT-R's stock meters and its Multi Function Display (the game car is the 2000 Nissan Skyline GT-R V-Spec II), measured from the real hardware, and list every departure with its reason |
| Views | cockpit only |
| Pattern-setter | no (the family's is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ◐ in progress: `mod.rs` on `main` is still the shared scaffold; the first module is on the branch |

## Who leads

Design Council hat **3B** by the phase 7 mapping for its family (classic analog and horology). Root AGENTS.md names `PorscheAnalog` under 3B with "crisp 992 GT3 Weissach dial ticks, an illuminated needle hub and a sequential shift ring"; that mandate names the Porsche's own parts, and this dash takes its parts from the R34's meters and MFD instead. Its category, Retro, also carries the Retro wish and DESIGN_BAR §3, which 3B applies here. 3B owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five goldens and the reference photos before any board change, and run the reuse gate.
- DESIGN_BAR §3, the Retro rule: realistic period hardware (dial faces, printed scales, needles with hubs and shadows, the acrylic in front, the LCD as it really lit), never stylised modern UI; OSD keys for needle colour, backlight/display colour and dial face colour, starting from the real car's colours; every key listed in `spec.md`, `mod.rs` and `HANDOVER.md`; gear, speed and shift lights readable in every choice.
- DESIGN_BAR §4: the lamp row stays dark until its threshold and fills outside-in; red zones switch on the threshold frame, steady; readouts held by `Hysteresis`; printed ink and other static parts at or under 0.20 relative luminance.
- DESIGN_BAR §5: primary sources for every constant; extreme car specs for the scale (`EngineMaxRpm` from low-rev to EV); `bezel::over_clear` for translucent parts over clear pixels; goldens on lavapipe in WSL only.
- Family spec: one moving light, depth from stacked layers, true-black faces; no digits under a needle path; no ghost 8s on analog faces; limiter: only the strip strobes, the face takes no flashing wash.
- Target rule (`inspired`): the parts kept, measured from the real display, and the departures with reasons (`RESEARCH.md` §6 lists them).
- Category line ("A render must show"): one named instrument or display technology of its era, drawn as that technology really looks; realistic old-school meters faithful to the real period hardware, never stylised UI.
- Retro wish (CATALOG): the R34's stock night meters and its MFD dials are the category's own example; the board is checked against the real meters' photos.
- Maths row: none; this dash draws no fluid, field, wave, lens or generative figure. The modelled ATTESA front-torque dial is a labelled `MODEL` (CATALOG "Flash and telemetry": models are labelled), driven by fields the 97% rule has not cleared (tyre slip), so it says so in the handover.
- Brief Risk line: no tile designed before its real page is in `RESEARCH.md`; the low-resolution period screen keeps its pixel grid as a visible, deliberate texture with crisp numbers above it; the gear window is this dash's addition, at cap 150 or more, and must win the glance; the 12-lamp row replaces the single red shift LED and is listed; red zones use `warning`; perf estimate 0.25 ms.

## TJX's words

On this dash, recorded in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) and in the branch's `RESEARCH.md` §17:
- 2026-11-28, the brief's origin: "for retro i want some nice twists on some nismo / skyline variants some retro and some modern".
- 2026-11-28 10:53, on this dash's research (the night meters and the real MFD dials): "Yes these old school ones that look realistic is what I'm looking for", "Retro". This became the Retro wish for the whole category.
- 2026-11-28 10:55: "Yes and you can change for example needle color etc".

On its family and category, recorded in `D:\FH6\audit\2026-12-01\findings.md`: 2026-12-01, on the merged `PorscheAnalog` (the Classic Analog pattern-setter and Retro shelf 1): "amater hour".

On every dash, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) and CLUSTER_PROMPT.md:
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- `PorscheAnalog` as the audit found it: dials like stacked coasters, dark plastic bezels with one thin highlight, flat grey faces with no printed-ink look, a gear lens covering the scale. orch-retro found the same "plastic boxes on black" risk on this board (finding 2: the real binnacle has a silver brushed surround).
- A flat or stylised modern UI posing as retro (Retro wish): orch-retro finding 1, the analogue 0–180 km/h speedometer replaced by a flat digital box with white sans digits.
- Procedural-only "straight factory" (tjx-verdicts "Rejected").
- Dim numerals: the stock faces print white (day) or cool-white (night) numerals; the board's mid grey reads dim (orch-retro finding 3).
- Unlit lamps as generic grey buttons (orch-retro finding 5, as the audit found on `BoschDdu`).
- Dead MFD tiles: tiles that show only a brand wordmark in a running state, or a brand printed three times (orch-retro finding 6); fake data for readouts the game does not send (injector duty, temperatures, oil pressure, front-axle torque).
- A sibling: `PorscheAnalog` (German white-on-black, dauphine needle, five dials), `HakosukaS20` (mechanical tubes and drums), `GtrNismoMfd` (the R35's screen, six slots), `ZNismoSport` (12.3-inch screen and three pods) (RESEARCH.md §18). Only this dash has the R34 night face with the oil-pressure-slot window, the navy MFD tiles with green bars and the cut-away PEAK quadrant dial.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment (brief and board): the driver's red zones, set in the OSD; past its mark a bar's end turns `warning`, a ▲ appears by its number and the caption inverts, all steady; dropping back leaves a peak tick and the white peak-hold needle; the 30 s history graph shades the crossing. Limiter: only the lamp row strobes (the board: its centre lamps). Gear change: the LCD digits switch with a brief LCD-style fade under 80 ms.
- Recognisable parts: the stock night tachometer (black face, cool-white italic numerals, crimson needle, black hub cap, 270° sweep), the MFD tiles in the real page style (bar page and history page with the F-TORQUE dial), the gear window in the oil-pressure slot, the GT-R start-up screen.
- Unit tests (the branch's `tests.rs`) assert the zone table, the scale maths (scale end and red start from `EngineMaxRpm`, e.g. 8,700 rpm gives end 10 and red from 8,000), the ATTESA model, the 600-sample history, the options and the static-cap colours.
- The Retro OSD keys work: `SkylineR34MfdPreset`, `SkylineR34MfdNeedle`, `SkylineR34MfdBacklight`, `SkylineR34MfdFace`, `SkylineR34MfdRedBoost`, `SkylineR34MfdRedTorque`, `SkylineR34MfdGraph`.
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | `RESEARCH.md` on branch `claude/project-thread-tenxez` | written 2026-11-28, §18–19 added 2026-11-29; not on `main` |
| Board plan and Penpot IDs | `README.md` on the branch | written 2026-11-28 and 2026-11-29; its "Status: scaffold" line is stale |
| OSD keys | `spec.md` on the branch ("As built: OSD options") | 7 keys |
| Code | `mod.rs`, `model.rs`, `hardware.rs`, `mfd.rs`, `tests.rs` on the branch | first module, e5f462b9 |
| Handover | `HANDOVER.md` in this folder | none yet |
| Reference photos | Google Drive `skyline_r34_mfd\` with `VISUAL_NOTES.md` (RESEARCH.md §8, §16); `D:\FH6\dashes\skyline_r34_mfd\research\` | Drive not mounted on 2026-12-01; D: holds only copies of the module docs, no photos |
| Penpot page | `07 · SkylineR34Mfd`, IDs in [SKILLS.md](SKILLS.md) | 4 state boards and a motion, signature and presets board; redrawn as v3 on 2026-11-29 |
| Board exports | `D:\FH6\dashes\skyline_r34_mfd\boards\scratch-slot-5-r34\board\` and `renders\slot-5-r34\SkylineR34Mfd\board\` | copied 2026-12-01 |
| 4K masters | `D:\FH6\dashes\skyline_r34_mfd\masters\` (Google Drive is the fallback) | asset-forge outputs and runtime sprites copied 2026-12-01 |
| Runtime assets | [assets/clusters/skyline_r34_mfd/](../../../../../assets/clusters/skyline_r34_mfd/) | `prebuild/` on `main`; the Blender sprites and `ASSETS.md` on the branch only |
| Prebuild kit | [prebuild/manifest.json](../../../../../assets/clusters/skyline_r34_mfd/prebuild/manifest.json) | 3 items |
| Recipe | [skyline_r34_mfd.rs](../../../../../tools/asset-forge/src/recipes/skyline_r34_mfd.rs) | empty body on `main`; ComfyUI print and plastic, Blender hardware on the branch |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | 6 prebuild rows |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/SkylineR34Mfd_0{1..4}_*.png` | 4 files of the scaffold frame; they will fail once the module lands |
| Golden copies | `D:\FH6\dashes\skyline_r34_mfd\renders\goldens-main\` | the 4 scaffold goldens |
| Review renders | `E:\fh6-scratch\slot-5-r34\mockups\SkylineR34Mfd\` (first render, 2026-11-29); `D:\FH6\dashes\skyline_r34_mfd\renders\scratch-slot-5-r34\` | no render of e5f462b9 exists (orch-retro) |
| Texture vetting crops | `E:\fh6-scratch\slot-5-r34\vet\`; `D:\FH6\dashes\skyline_r34_mfd\renders\scratch-slot-5-r34\vet\` | v1 to v3 textures and sprites |
| Orchestrator findings | `D:\FH6\dashes\skyline_r34_mfd\FINDINGS_orch-retro_2026-12-01.md` | 8 findings, 2026-12-01 |
