# Gt7CockpitPro: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full, and the finished sibling's [RESEARCH.md](../gt7_hood_pro/RESEARCH.md) and [HANDOVER.md](../gt7_hood_pro/HANDOVER.md), before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `Gt7CockpitPro` (`gt7_cockpit_pro`), display name "GT7 Cockpit Pro" |
| Build # and catalog row | build #22, catalog row 55 (new) |
| Category and shelf | Motorsport, shelf 3 |
| Family | Modern Digital 2027 ([modern-digital.md](../../../../../docs/design/families/modern-digital.md)) |
| Target | `inspired`: keep the named parts of Gran Turismo 7's race-screen meter (Polyphony Digital) as GT7 draws it in the Cockpit View, measured from the GT7 manual's pictures, and list every departure with its reason |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560); the hood view stays `Gt7HoodPro` |
| Pattern-setter | no (the family's is `Gt7HoodPro`, its hood sibling) |
| Status | built on its branch (2026-12-09); `main` has the scaffold until it merges |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat 3B (Overhead AR Road-Map and GT7 Telemetry Director). Root AGENTS.md gives 3B `Gt7HoodPro`: a frameless swept tach, a central gear and speed pod, four-corner tyre slip and a G meter. This dash is the same clean instrument for the cockpit view, so the language follows the finished hood dash.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`Gt7HoodPro` above all) and the references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: the shift strip follows GT7's state logic as the hood dash does (the whole lit run takes `shift` from the warning stage at 93% of the shift point, holds steady at the shift point and strobes only on the limiter, each on its exact threshold frame: `REV-LIMITER-SPEC.md` of 2026-12-09, which replaced "strobe from the shift point"); the lap line falls back to acceleration timers in free roam with no `---` boxes; static carriers and labels stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet the shared hood assets at 1:1; check the envelope, 4-digit power and a square emblem; goldens on lavapipe in WSL only.
- Family spec (Modern Digital 2027): frameless, the gear the largest glyph, red only for limits, every scale mapped to the car's shift rpm, black keylines on glyphs; never a SimHub template.
- Motorsport trait (CATALOG "Glass, and the two glass categories"): a Motorsport dash from another family takes exact data, a strict grid and shift lights that behave like real hardware, and keeps its own family's materials.
- Target `inspired`: keep speed, divider and gear on the centre line (K1), sizes that hold across views (K2), the suggested-gear tile (K3), the shallow arched rev strip (K4), the trapezoid pod (K5), the steering dot (K6), the brake bar (K7), monochrome with red for alerts (K9); departures D1 to D6 (RESEARCH.md §1.3).
- Category Motorsport, "A render must show": "Exact data on a strict grid in tabular figures. Shift lights that behave like real hardware. Nothing decorative."
- Real geometry and maths: no row. The arch values of RESEARCH.md §4 are still asserted.
- Brief's Risk line: a second dash in the same language can be a copy; the arch, the cockpit proportions and the handover between views are its reasons to exist, and the closing review compares the two side by side; keep 60 px of true black between the ribbon and the gear; the right limb at 70% intensity so the limbs do not read as two tachs; no dimming pad in the cockpit; est. 0.12 ms.
- Pre-research correction: the brief is out of date. Ribbons, diamonds, the squircle and Saira Condensed came from the old hood design, which `Gt7HoodPro` replaced with a 95-LED tick bar, Michroma and Orbitron. GT7's own cockpit meter is the same low band as the bonnet view; build the arch from GT7's real rev strip (a shallow arc, radius about 3675 px; the first pass wrote 3711, an arithmetic slip) with the hood dash's type. Round dials and the D-pad paged panel belong to `Gt7ModularTripod`.

## TJX's words

On this dash: "we already have Gt7HoodPro nearly finished id like some other variants of this as its just clean" (TJX, 2026-11-28, recorded in the dash's brief in CATALOG.md). The category note under `Gt7HoodPro`'s brief records "its just clean" (2026-11-28).

On its sibling and family pattern-setter `Gt7HoodPro` (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- The rebuilt "Bonnet Line" plate, 2026-11-28: "i like what you made"; on the lit LED run: "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- The old `Gt7HoodPro` (cyan swept wing ribbons, a glass gear pod, diamond lights): "shit" (pinned on the old gear pod); "the two befores are so bad".

On every dash: "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27).

## What it must never look like

- The old `Gt7HoodPro` that TJX called "shit": cyan swept wing ribbons, a glass gear pod, diamond lights. The brief's ribbons, diamonds and squircle come from that design.
- A copy of `Gt7HoodPro` scaled into the cockpit: the silhouette (the arch), the proportions and the view handover set it apart.
- `Gt7ModularTripod`: no round dials, no D-pad paged panel.
- A backing slab of plain or murky glass. The pod is the one exception, on TJX's word (2026-12-09: "I think frosted forged carbon would look insane for the plate with mph", "Yes we're also making this Liquid Glass frosted"): frosted Liquid Glass over forged carbon whose flakes read through, never a flat grey or tinted panel.
- The audit's findings on the shared `Gt7HoodPro` parts (D:\FH6\audit\2026-12-01\findings.md): a rev bar fully dark in normal driving, a car and tyre icon that reads as a dark mottled shape, a BOOST arc with no scale, an odometer pill with a bevel nothing else shares, icons too small to read, a wide empty gap and a floating wordmark. The audit has no section for this dash.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- Signature moments: the limiter (by `REV-LIMITER-SPEC.md`: the whole lit arch takes `shift` at the warning stage, holds steady at the shift point with the tile up, and strobes only on the limiter; the same part as the hood dash) and the gear change (the tile hand-off: the suggestion tile showing gear + 1 slides into the gear and folds away within 6 frames). On a change of view the gear, the speed and the strip hold their size and order.
- Unit tests, without a GPU: GT7's arc R = 3674.7 px for chord 803 and sagitta 22 (3711 in the first pass was an arithmetic slip); the brief's circle through (±690, +170) and (0, −270) has R 761.0 px and arc length 1728 px (or the board's arch, with its own values); n = round(N × rpm ÷ max_rpm); the hood dash's lit counts (10, 57, 95, 78) if N = 95; torque fallback 409.3 N·m at 300 kW and 7,000 rpm; β = 8.53° for v_x 3, v_z 20 m/s.
- Recognisable parts: speed, divider and gear on the centre line, the suggested-gear tile, the arched tick strip, the steering dot, the brake and throttle bars.
- Cockpit view only. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; the catalog brief wins, and the pre-research line corrects it |
| Sources | Drive `gt7_cockpit_pro\references\SOURCES.md`; a copy at `D:\FH6\dashes\gt7_cockpit_pro\research\references\SOURCES.md` | the D: copy exists |
| Reference photos | `D:\FH6\dashes\gt7_cockpit_pro\research\references\` | nine GT7 manual pictures (`ref_01` to `ref_09`) with `FETCHED.md` (fetched 2026-11-28, with SHA-256); copyrighted, never in git |
| Penpot page | `07 · Gt7CockpitPro` `89e7ff4a-05a5-8099-8009-07fe88071c93` | boards to round 13; exports in `D:\FH6\dashes\gt7_cockpit_pro\boards\` (README) |
| Shared assets | `assets/clusters/gt7_hood_pro/` (plate, suggest tile, ASSETS.md) and the recipe `tools/asset-forge/src/recipes/gt7_hood_pro.rs` | on `main`; the plate is layout-dependent |
| Masters | `D:\FH6\dashes\gt7_cockpit_pro\masters\` | the plate's Blender masters (`hero_gt7_cockpit_pro_plate\`), the scrim carbon v3b copies (`forged_carbon_scrim_v3b\`) and the rejected tries |
| Runtime assets | `assets/clusters/gt7_cockpit_pro/` | `plate_0..2.png` (1440 x 560) and the ledger `ASSETS.md` |
| Recipe | [gt7_cockpit_pro.rs](../../../../../tools/asset-forge/src/recipes/gt7_cockpit_pro.rs) | the plate, its forged carbon and the ledger rows |
| Ledger rows | `assets/clusters/gt7_cockpit_pro/ASSETS.md` | the plate and the carbon (the shared `assets/ASSETS.md` is the coordinator's) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | the dash's row |
| Goldens | `tests/golden/images/Gt7CockpitPro_0[1-4]_*.png` | the dash's four goldens (lavapipe in WSL) |
| Renders | `mockups/Gt7CockpitPro/` (local); `D:\FH6\dashes\gt7_cockpit_pro\renders\` | `renders\goldens-main\` holds the scaffold goldens; `renders\first_build_42d2cfbc\` the first build |
| Boards | `D:\FH6\dashes\gt7_cockpit_pro\boards\` | rounds 1 to 13 and their reviews |
| Research copies | `D:\FH6\dashes\gt7_cockpit_pro\research\` | README.md, RESEARCH.md, spec.md |
| Handover | `HANDOVER.md` in this folder | the closing review and the six-lead panel |
