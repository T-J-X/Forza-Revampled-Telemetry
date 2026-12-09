# TwinDialCharm: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads `RESEARCH.md` in full once step 1 has written it.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `TwinDialCharm`, `twin_dial_charm` |
| Build # and catalog row | build #74, catalog row 74 |
| Category and shelf | Retro, shelf 9 of 9 (`catalog.rs`) |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md) |
| Target | `inspired`: keep the named parts of TJX's 2026-12-09 reference (two round dials for tach and speed, a centre page, side fuel and temperature arcs) and build them as one real period instrument, listing each departure with its reason |
| Views | cockpit and hood |
| Pattern-setter | no (the family's and the Retro category's lead is `PorscheAnalog`) |
| Status on `main`, 2026-12-09 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3B** by the phase 7 mapping of the Classic Analog family (root AGENTS.md: `PorscheAnalog`'s dial ticks and illuminated needle hub). The category orchestrator is orch-retro; its brief for this dash is `D:\FH6\orchestrators\orch-retro\briefs\TwinDialCharm.md`. Lead · Design designs the shared G-force charm; this dash designs how the charm hangs.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`PorscheAnalog` for physical gauges first) and the period references before Penpot, and run the reuse gate.
- DESIGN_BAR §3, the Retro rule: the dials are built as real hardware of their period through `docs/specs/optics.md`, Blender and ComfyUI, never flat UI; OSD keys in `config.extra` for the needle colour, and the backlight and dial face colour where the dash has them, starting from the period's real colours, listed in `spec.md`, `mod.rs` and `HANDOVER.md`; gear, speed and shift lamp readable in every choice.
- DESIGN_BAR §4: the shift lamp lights on the exact threshold frame; static print stays at or under 0.20 relative luminance.
- Rev limiter (the golden rule in the orch-retro brief): the dash's own period shift device, done better; never a generic pod row.
- Contrast at the 960×540 glance (orch-retro brief): static print at least 2.5:1, live readouts 4.5:1, the gear 7:1.
- Category line ("A render must show"): one named instrument or display technology of its era, drawn as that technology really looks; realistic old-school meters, never stylised UI.
- Telemetry honesty (AGENTS.md rule 1, CATALOG.md): the nav page draws only the car's own driven trail (world position); fuel and temperature drive their arcs only from fields checked against the real packet, or from a stated derivation.
- The charm: the shared pendant (OSD toggle, off by default) swings on a spring from lateral and longitudinal acceleration; it never covers the gear, the speed or the shift lamp, and it never flashes.

## TJX's words

Recorded in the orch-retro brief and `D:\FH6\orchestrators\LEAD-STATE.md` (2026-12-09, relayed by the desk):
- "i would like one of each of these but made much better - maybbe some retro dashes where you can add a charm that moves with the car gfroce", then "b" (add more dashes).
- "each dash can have a charm pendant in 3d or 2d if its fitting can be enabled via osd".

On the Retro category, recorded in CATALOG.md ("Retro wish"):
- 2026-11-28 10:53: "Yes these old school ones that look realistic is what I'm looking for", "Retro".
- 2026-11-28 10:55: "Yes and you can change for example needle color etc".
- 2026-12-01, on the merged `PorscheAnalog`, the Retro category's lead dash: "amater hour" (`D:\FH6\audit\2026-12-01\findings.md`; rework first).

On every dash, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

## What it must never look like

- TJX's reference as it is: a flat blue-cyan widget set (orch-retro brief). It is the layout to beat, not the look.
- `PorscheAnalog` as the 2026-12-01 audit found it: dials stacked like coasters, dark glossy plastic bezels with one thin highlight, flat grey faces with no print or crystal.
- Flat or stylised UI posing as retro (Retro rule).
- A map it cannot have: no street map, tiles or route; the nav page shows only the driven trail.
- A sibling: `HakosukaS20` (two large round dials in deep tubes on a bare black panel), `AmgMbuxClassic` (two tube dials) and `PorscheAnalog` (five-dial analogue cluster).
- A logo collage: the logo zone follows the driven car's logo or the custom name.
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The charm hangs where this dash's board says, on the shared charm code, and covers no live readout in any state.
- Retro OSD keys exist for at least the needle colour, named after the dash, each a believable object.
- Cockpit view inside the 1440×560 envelope and hood view inside the 1760×400 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | `RESEARCH.md` in this folder | none yet |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied when the row was added |
| Category brief | `D:\FH6\orchestrators\orch-retro\briefs\TwinDialCharm.md` | written by orch-retro, 2026-12-09 |
| TJX's reference | `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp` | on the FH6 drive |
| Reference photos | `D:\FH6\dashes\twin_dial_charm\references\` | none yet |
| Penpot page | `07 · TwinDialCharm` | none yet |
| Board exports | `D:\FH6\dashes\twin_dial_charm\boards\` | none yet |
| 4K masters | `D:\FH6\dashes\twin_dial_charm\masters\` (Google Drive is the fallback) | none yet |
| Runtime assets | `assets/clusters/twin_dial_charm/` | none yet |
| Recipe | [twin_dial_charm.rs](../../../../../tools/asset-forge/src/recipes/twin_dial_charm.rs) | empty body |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/TwinDialCharm_0{1..4}_*.png` and `TwinDialCharm_hood_0{1..4}_*.png` | 8 files, of the scaffold frame |
| Review renders | `mockups/TwinDialCharm/`, then `D:\FH6\dashes\twin_dial_charm\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |
