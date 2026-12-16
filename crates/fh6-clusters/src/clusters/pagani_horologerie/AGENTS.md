# PaganiHorologerie: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `PaganiHorologerie`, `pagani_horologerie` (`ClusterTheme::PaganiHorologerie`) |
| Build #, catalog row | build #34, catalog row 8 |
| Category, shelf | Hypercar, shelf 3 (`catalog.rs`) |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation`: the dash rebuilds one named real display as closely as the sources allow; step 1 gives a feature inventory of it and lists every deliberate change. The real display is the Pagani Utopia cluster ([RESEARCH.md](RESEARCH.md), "Which Pagani"). |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). No hood variant. |
| Pattern-setter | no (the family's is `PorscheAnalog`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research, there is no `HANDOVER.md` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3B** (the phase 7 `AGENTS.md` maps Classic Analog to 3B). Root `AGENTS.md` gives 3B the analog and motorsport dashes; for its Classic Analog pattern-setter it asks for crisp dial ticks, an illuminated needle hub and a sequential shift ring. The 3B director owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** before any Penpot shape, inspect the five shipped goldens, the Drive `pagani_horologerie\references\` folder and run `kit-and-prebuild-reuse-gate`.
- **DESIGN_BAR §4, behavioural fidelity:** the Utopia has no shift lights ([RESEARCH.md](RESEARCH.md) §3), so no shift lights are added (TJX's golden rule, 2026-12-09): the tach's own chapter ring carries the build-up, the shift and the limiter, and the gear drum's lip echoes the shift and the limiter (board v3, R0 PASS 2026-12-15). Each stage lands on its threshold frame and is dark below it. The crescent (satin in the build; [RESEARCH.md](RESEARCH.md), "Board v3 and v3.1 and the build's departures") and the bezels are static parts: `visual-review static` must keep them at or below 0.20 relative luminance.
- **DESIGN_BAR §5:** vet the four pre-built swatches and sprites at 1:1 (`KPR8`); raw-material SDXL prompts only (`KPR9`); envelope 1440 × 560, a 4-digit power figure if one is shown, square emblems in the logo zone (`AHP11`); 3× macro crops of the hubs and portholes (`AHP12`); parked and dimmed GPU cost (`OOP9`); a fuel readout hides at `fuel >= 0.995` (`OOP10`); goldens on lavapipe in WSL only (`DGM13`).
- **Family spec:** every static surface at or below 20% luminance and one moving light; `needle` spring T 0.07, ζ 0.75 with feed-forward; first-race-start sweep 350 ms up, 300 ms down; no digits under a needle path and no ghost 8s on analog faces. Where the family spec says the limiter face takes a steady red wash, the catalog flash rule still holds: only the limiter tip strobes (RL13 option (c), below).
- **Target `recreation`:** the real display leads ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Order of authority for the look"). Every Utopia feature R1 to R17 in [RESEARCH.md](RESEARCH.md) §1.1 is matched or listed as a departure in the handover.
- **Category Hypercar, "A render must show":** a mechanism, movement or structure seen working; every part looks machined, jewelled or raced. Here that is the porthole movement turning with its needle and the machined crescent. Category note: step 1 names the Pagani; the pre-research names the Utopia (the Huayra and Zonda in the game share its two-dial grammar).
- **Real geometry and maths:** this dash has no row. The scale, date-disc and torque values in [RESEARCH.md](RESEARCH.md) §4 still get unit tests.
- **Glass:** not a glass-category dash, but any crystal, sapphire or reflective effect uses [optics.md](../../../../../docs/specs/optics.md) (CLUSTER_PROMPT, "Read first").
- **Flash and telemetry:** only the limiter strobes, and only as an 11° white-hot tip at the red sector's limiter end, behind a black seam (10 Hz at 50% duty, lit on its first frame; 2 Hz breath in gentle mode); the ring sector and the drum lip hold steady red (RL13 option (c), Lead · Design 2026-12-15 16:23, board v3.2); the shift is steady, and the hub lamp (Lead · Design R0) warms at the shift and never strobes. The shift point is `Signals.shift_rpm`; `car_profiles.json` holds no shift rpm. `fuel` and `tyre_temp` are decoded, not verified: confirm at check C or derive, and say which in the handover.
- **Brief's Risk line:** v1 drew an opaque navy capsule with gold outlines, a tiny gear and fake sub-dials and read as a flat sticker. The case is never a plate. Keep the gear window at least 220 px wide with the gear cap at least 150, the dial contrast below the gear's, and guilloché at or below 14 alpha with a mip bias against WRGB moiré. Estimated cost 0.2 ms.

## TJX's words

- **On this dash:** none recorded. TJX's verdicts page does not name it, and it has had no thread.
- **On its family (Classic Analog), its pattern-setter `PorscheAnalog`,** 2026-12-01: "amater hour" (`D:\FH6\audit\2026-12-01\findings.md`).
- **On customising period hardware,** 2026-11-28 10:55: "you can change for example needle color etc" (recorded as TJS in [RESEARCH.md](RESEARCH.md) §9).
- **On every dash:** 2026-11-27, on the Liquid Glass pilot's direction: "exactly we want 2027 future not anything less just modern in all fairness"; 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar" (both in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)); 2026-11-28: "never ever dont we always make in penpot first then code ?" ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- The v1 sticker: an opaque navy capsule, gold outlines, a tiny gear, fake sub-dials (brief, Risk).
- The family's "Is not" list: navy or grey dial faces, knurled grey rings, a flat red blade on a red pivot dot, Forza's stock gauge scaled up.
- The audit's findings on `PorscheAnalog`, the same family: dials stacked like coasters, dark glossy plastic bezels with one thin highlight, flat dark grey faces with no printed-ink look, a gear lens covering the scale, the speed shown twice.
- The rejected "straight factory" procedural-only look ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).
- A sibling: `BugattiTourbillon` (three dials, skeleton bridges, jewels, concentric hands; guilloché is its finish), `KoenigseggGyro` (a rotating ring), `RattrapanteSector` (a split-hand fan), `AmgMbuxClassic` (two tube dials on a screen; its brief names this dash as the twin-dial clash). This dash is two bright-metal dials in a crescent with a central screen holding the gear drum, and portholes.
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: the Utopia reads at a glance: a crescent of fluted bright aluminium, rev counter left and speedometer right (once step 1 confirms them on the coupe), dark chapter rings over recessed silver centres with polished domed hubs, slim silver-white needles, a porthole near 6 o'clock in each dial, cool white backlight with a lavender cast. The reference stays the goal, but the build currently has a satin crescent, clous-de-Paris chapter faces and dark turned cones: logged departures under Lead · Design's ruling of 2026-12-16 ([RESEARCH.md](RESEARCH.md), "Board v3 and v3.1 and the build's departures").
- Signature moments (board v3): the gear drum rolling one place like a date disc at midnight, framed as the Utopia's screen capsule; the chapter ring filling from 0.85 × the live shift rpm, warm and steady at the shift, steady red on the limiter with only an 11° white-hot tip at the limiter end strobing (RL13 option (c), board v3.2). The porthole wheel moves only when its needle moves, so idle is still.
- Unit tests assert, without a GPU (board v3, 2026-12-15; this replaces the pre-research angles): the 270° rev scale from −135° with its end one step above the live limiter (6,700 rpm gives 0 to 7, 38.6° per 1,000; RL15 and RL16 at the spec's limiters), torque = P × 60 ÷ (2π n) (635 kW at 6,000 rpm gives 1,010.6 Nm; 0 at or below 300 rpm), the gear drum with gear 10 shown whole, the porthole wheels at their needles' angle times 28:30 and 48:30, still when the needle is still, and the four rev stages on their crossing frames (RL5 to RL14).
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-16 (rows marked 2026-12-01 not rechecked) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; step 1 done 2026-12-01; departures of boards v2, v3 to v3.2 and the R1 fixes logged |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\pagani_horologerie\references\` with `SOURCES.md` (URLs only, no image bytes); `D:\FH6\dashes\pagani_horologerie\research\` | 2026-12-01: Drive not mounted, so unverified; the D: folder holds copies of `RESEARCH.md`, `README.md` and `spec.md`. The ten reference photos are in `D:\FH6\dashes\pagani_horologerie\references\` |
| Penpot page | `07 · PaganiHorologerie` in the master file | exists; page and board IDs in [README.md](README.md) |
| Pre-build kit | [assets/clusters/pagani_horologerie/prebuild/](../../../../../assets/clusters/pagani_horologerie/prebuild/README.md), [manifest.json](../../../../../assets/clusters/pagani_horologerie/prebuild/manifest.json) | 4 items (section "Assets" of [SKILLS.md](SKILLS.md)) |
| Bespoke runtime assets and `ASSETS.md` | `assets/clusters/pagani_horologerie/` | plate v5.1 (`plate_cockpit_k*`), `needle_k*`, `hub_k*`, `crown_wheel_k*` and `port_bridge_k*`, three keys each, with `ASSETS.md` |
| Recipe | [pagani_horologerie.rs](../../../../../tools/asset-forge/src/recipes/pagani_horologerie.rs) | the hero-library recipe for the plate and sprites |
| Masters | `D:\FH6\dashes\pagani_horologerie\masters\` (Google Drive is the fallback) | the five hero masters and the dated plate versions |
| Ledger rows | `assets/ASSETS.md` lines 896 to 901 | 2026-12-01: the 6 pre-build files only |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed`, `g_lat`, `g_long`, `power`, `boost`, `tyre_temp`, `fuel`, `race_progress` |
| Goldens | `tests/golden/images/PaganiHorologerie_01_idle.png` to `_04_drift_braking.png`; copies in `D:\FH6\dashes\pagani_horologerie\renders\goldens-main\` | 4 files on the R1-fix build (2026-12-16, plate v5.1, sprites v5.2, board v3.4); the D: copies are `main`'s scaffold goldens |
| Renders, product page | `mockups/PaganiHorologerie/` (not in git); `D:\FH6\dashes\pagani_horologerie\renders\` | dash renders on the R1-fix build; dated plate renders on D: |
| Boards | `D:\FH6\dashes\pagani_horologerie\boards\` | v1, v2, v3, v3.1 to v3.5 and their review folders |
| Handover shots | `docs/handover-shots/cluster-pagani_horologerie-*.png` | before-after, states, board-vs-render, rev-stages-squint (2026-12-16) |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Hypercar is number 2 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
