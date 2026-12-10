# SimPitWall: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `SimPitWall` (`sim_pit_wall`), `ClusterTheme::SimPitWall` |
| Build # and catalog row | build #49, catalog row 65 |
| Category and shelf | Motorsport, shelf 4 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md); pattern-setter `BoschDdu` |
| Target | `concept`: no real car. [RESEARCH.md](RESEARCH.md) §1 names the benchmark: MoTeC i2 Pro in its dark colour scheme, with McLaren ATLAS as the cross-check for display anatomy |
| Views | cockpit only |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

## Who leads

Design Council hat **3B** (GT7 and motorsport; [phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's 3B mandate for the family's `BoschDdu` asks for a sharper CARTEK-style LED strobe and deeper carbon specular bevels; this dash keeps that hardware discipline for its LED carrier and frame edges, and the pit-wall analysis grammar for its data.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): the five goldens at 1:1 (`BoschDdu` and `Gt7HoodPro` are this category's), the references and the reuse gate before Penpot.
- **DESIGN_BAR §4**: the 14 LEDs fill in their stated order and are the only part that strobes; the free-roam fallback is clean (the seventh row is Δ BEST in a race and BOOST in free roam, never dead `---` boxes once data exists, RESEARCH.md §5); the diagram's rings, grid and axes and the table labels at or under 0.20 luminance.
- **DESIGN_BAR §5**: KPR8 and KPR9 on the anti-glare and carbon textures; AHP11 envelope and a 1000+ HP figure in the PEAK POWER row; AHP12 macro crops of an LED cap and a frame edge; OOP9 parked GPU cost; DGM10 g_n, the horsepower constant and the g-g conventions from their sources; DGM11 band widths for 4,500 to 12,000+ rpm engines and EVs; DGM14 gear 10 and no shift-light replay after an OSD close; DGM13 lavapipe goldens.
- **Family spec**: an honest race display; every lamp has a threshold, a priority and a real telemetry source; nominal is neutral and colour appears by exception; align data instead of boxing it; `race` (Saira Condensed) for every value, labels `text` 700 caps; no lamp that can never light.
- **The "pure professional" asset rule** (CATALOG, "Glass, and the two glass categories") binds the Race Dash family: rendered machined hardware, no ornament.
- **Motorsport category, "A render must show"**: "Exact data on a strict grid in tabular figures. Shift lights that behave like real hardware. Nothing decorative."
- **Flash and telemetry** (CATALOG): only the LED row strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; derived values (torque = power × 60 ÷ (2π × rpm), per-gear speed ÷ rpm in a fixed `[f32; 10]`) are exact; tyre, suspension, torque and lap fields are decoded, offset confirmed at check C; anything modelled says `MODEL`.
- **No maths row**; the tests assert the values of RESEARCH.md §4 (sector index, envelope, band width, torque and horsepower, optimal upshift, LED pitch, lap delta).
- **Risk line** (brief): gear, speed and the LED row are the only things at full light; the diagram and the table stay under 35% luminance and the zen tier hides the table; the plain rev bar shows until three bands hold data, and never a curve from another car; held maxima are small, dim and marked `MAX`; perf about 0.2 ms.
- **Pre-research corrections** (the brief's "Checked by pre-research" line, which wins): 48 bands of 250 rpm stop at 12,000 rpm, so the band width is max(250, max_rpm ÷ 48); the Telemetry line is out of date (tyre, suspension, torque and lap fields decoded, check C); benchmark MoTeC i2 Pro in its dark scheme, colours and fonts unconfirmed until step 1 views screenshots.

## TJX's words

TJX has given no verdict on this dash itself. On its category and target:
- 2026-11-28 (the brief in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md)): "some more sim like".
- 2026-11-28, on the rebuilt `Gt7HoodPro`, the Motorsport category's lead dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "i like what you made"; on the lit LED run: "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- On the old `Gt7HoodPro` (same page, "Rejected"): "shit" (pinned on the old gear pod).
- 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

On the Race Dash family, tjx-verdicts records no verdict.

## What it must never look like

- **The audit's findings on `BoschDdu`, the family pattern-setter** (2026-12-01): a housing that is a thin grey outline around black with no carbon, bevel or depth; LEDs as flat grey lozenges; flat gradients and empty bars under labels; the driver name and logo crowded on one edge.
- **The audit's finding on `Gt7HoodPro`** (2026-12-01): a rev bar dark in normal driving, so the main instrument shows nothing; a G arc with no scale that reads as an empty bracket.
- **Unlit LEDs as grey beads with no form** (audit, concept dashes); the lit run against unlit lenses is the moment TJX praised.
- **Family "Is not"**: a wireframe of outlined tiles, iOS-button pods, permanent decorative alarm lamps, five saturated hues at the limiter.
- **A drowned rank order**: an analysis screen is dense by nature (brief's risk); held maxima read as live values; a rainbow trail.
- **A sibling**: `SimInputTrace` (a wide strip of scrolling input lines), `BoschDdu` (carbon housing, pods over a giant gear, long-G bar), `RackFocus` (focus pulls), `Gt7ModularTripod` (power on a prism face). The tell: a square g-g plot, a MIN/MAX table and a learned power curve under the rev bar.
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moments work from telemetry: when the live dot passes the stored envelope in any of 24 sectors, that edge moves out and holds, highlighted 1.5 s in a steady `accent` with a gain tag such as `+0.04 g`; the power curve under the rev bar is learned per 250 rpm band (or the wider band of the correction) and cleared on a car change; on an upshift a marker drops on the rev bar from the rpm before to the rpm after, over the curve; on the limiter only the LED row strobes.
- The unit tests assert, without a GPU, the values of RESEARCH.md §4: the seven sector cases (including 14.9993° in sector 0 and 15.0049° in sector 1); band width 260.42 at 12,500 rpm and band 40 for 15,000 rpm at width 375; torque 477.465 N·m for 300 kW at 6,000 rpm; 745.69987 W per hp; test curve A's peak 314.159 kW at 6,000 rpm and its upshifts at r 0.70, 0.78, 0.85; curve B shifts at the limiter; LED pitch 56.0 px; lap delta `+0.42`; a single 6 g frame changes nothing.
- Cockpit view only. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 |
| Brief copy | [spec.md](spec.md) | copy of the catalog brief; the catalog wins |
| Sources and reference photos | `D:\FH6\dashes\sim_pit_wall\references\` (`SOURCES.md`, `FETCHED.md`, `ref_01` to `ref_06`); Drive `FH6 WheelDash v2 - 4K Masters\sim_pit_wall\references\` | six i2 screenshots fetched on 2026-11-28 (rows 1 to 6 of `SOURCES.md`; rows 7 to 13 are pages, videos or PDFs); the Drive copy was not mounted on 2026-12-01, contents unverified |
| Penpot page | `07 · SimPitWall` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; IDs not recorded |
| 4K masters | `D:\FH6\dashes\sim_pit_wall\masters\` (Drive fallback) | empty |
| Pre-build kit | [manifest.json](../../../../../assets/clusters/sim_pit_wall/prebuild/manifest.json) | `carbon_twill_carrier`, `shift_led_32_off`, `shift_led_32_on`, `antiglare_matte_grain` |
| Recipe | [sim_pit_wall.rs](../../../../../tools/asset-forge/src/recipes/sim_pit_wall.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | rows for the prebuild folder (README, manifest, sheet, LED sprites); no per-dash `ASSETS.md` yet |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/SimPitWall_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-sim_pit_wall-*` | none |
| Renders | `mockups/SimPitWall/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\sim_pit_wall\` with `research\`, `boards\`, `masters\`, `renders\`, `references\` | `references\` as above; `renders\goldens-main\` holds the four scaffold goldens; `research\`, `boards\` and `masters\` are empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport is number 1 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
