# Gt7HoodPro: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then the module's [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md).

## Catalog row

| Field | Value |
|---|---|
| Dash and snake name | `Gt7HoodPro` · `gt7_hood_pro` (`ClusterTheme::Gt7HoodPro`, the default hood theme; shown to the user as "Bonnet Line") |
| Build # and catalog row | build #3 · catalog row 3 |
| Category and shelf | Motorsport · shelf 1 (the category's lead dash) |
| Family | Modern Digital 2027, spec [docs/design/families/modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation`: Gran Turismo 7's Bonnet View meter, the low band GT7 draws in the view our hood camera matches ([RESEARCH.md](RESEARCH.md)). It must be recognisable as that meter, part for part, with every departure listed |
| Views | hood |
| Pattern-setter | yes (★): the Modern Digital 2027 family's |
| Status on `main`, 2026-12-01 | ✅ merged (PR #10, then the rev strip fix, PR #38) |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3B** (Overhead AR Road-Map & GT7 Telemetry Director). Root AGENTS.md describes `Gt7HoodPro` as "a frameless swept tach, central gear/speed pod, 4-corner tyre slip and G meter", activated on Hood `[4]`. That text predates the rebuild as GT7's Bonnet View band; the review panel of 2026-11-28 recorded the mismatch as a coordinator request.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: this dash is one of the five golden benchmarks ("hood-view daylight legibility (black keylines, no box), dark-until-alert shift strip, compact hardware plinth").
- DESIGN_BAR §4: named as the example: the shift strip stays dark below its 93% alert threshold and switches cleanly to red across the alert band; free-roam fallback (the trip, never `---`); static parts at or under 0.20.
- DESIGN_BAR §5: lavapipe goldens only (the near-black glow step made card goldens fail on lavapipe, HANDOVER.md V26); daylight white-bonnet contrast (`OOP`); gear `10` in the suggested-gear tile (`DGM14`).
- Family spec: one compact meter, the gear the largest glyph, red only for limits, black keylines for hood legibility, scales mapped to the car's shift rpm. The spec and its hero frames still describe the old gull-wing design (panel finding, open).
- Target `recreation`: GT7's band leads; the house rules (ranks, flash, OLED black, palette roles, swappable font) outrank it.
- Category line, "A render must show": exact data on a strict grid in tabular figures; shift lights that behave like real hardware; nothing decorative. Category note: it leads Motorsport, and `Gt7CockpitPro` is its cockpit sibling.
- The "pure professional" asset rule binds the Race Dash family; this Motorsport dash of another family takes the Motorsport trait and keeps its own family's materials (CATALOG.md, "Glass, and the two glass categories").
- Real geometry and maths: no row. Its own maths: the lit share f = clamp((rpm − 0.93 × shift) / (0.07 × shift), 0, 1), tested in `alert_progress`.
- Brief's Risk line: over a bright bonnet or sky white digits lose their edge; every glyph, the divider and the logo carry a black keyline, with no dimming pad or box. Perf: three 1760 × 240 sprites cross-faded and about 140 SDF shapes, two bloom layers, 0.5 ms budget.

## TJX's words

On this dash (recorded in [HANDOVER.md](HANDOVER.md) and [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- "i like what you made" (2026-11-28, 05:17Z to 05:18Z, on the direction-check sheet `dc_board_before_after.png`).
- "shit" (same sheet, pinned on the old gull-wing render's gear pod).
- "nrautiful" and "amazing" (same sheet; HANDOVER.md says both were pinned on the new rev bar's lit LED run and its head; tjx-verdicts.md puts "amazing" where the lit LEDs meet the unlit smoked lenses).
- "this design is clean the two befores are so bad" (06:36Z, on the closing before-and-after sheet, pinned on the new redline state's lit run).
- "could be spaced better to the right not all the way" (on the red tile) and "could be spaced better to the left, not all the way" (on the speed digits), same sheet; both done in commit `b3f3039`.
- "never ever dont we always make in penpot first then code ?" (07:08Z, after the spacing went into code before the boards).

On its category: "its just clean" (2026-11-28; CATALOG.md category note), from "we already have Gt7HoodPro nearly finished id like some other variants of this as its just clean" (CATALOG.md, `Gt7CockpitPro` brief).

TJX's praise was given to the white run of the first rebuild. The rev strip fix (PR #38) made the run dark below the alert and red inside it; TJX has not commented on that change.

## What it must never look like

- The old `Gt7HoodPro`: cyan swept wing ribbons, a glass gear pod, diamond lights ("shit"; "the two befores are so bad").
- The family spec's "Is not": a SimHub template (thin arc, rounded-square gear box, candy tyre pills, crosshair), glossy gradient slabs, a hue on every widget.
- Flat grey widgets: the direction check found the slots, lamps, trip box and tyre pills read as grey rounded rectangles at glance size; the panel still found the black glass an even lifted grey and the carbon chip not nameable as carbon.
- A user-facing name that names another game: keep "Bonnet Line" for the user, `Gt7HoodPro` in code.
- Its siblings: `Gt7CockpitPro` (the same instrument for the cockpit view) and `Gt7ModularTripod` (GT7's round dials and paged centre panel, which belong to it and not to this dash).
- From the audit (2026-12-01): a main instrument that shows nothing in normal driving (the bar is dark at 5200 rpm); a car and tyre icon that reads as a dark mottled shape; a BOOST arc with no scale that reads as an empty bracket; an odometer pill with a bevel nothing else shares; telltales too small to read; a wide gap between the gear and THR, and a wordmark that floats at the far right.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md` and `mod.rs` has no `Scaffold::new`. It holds today. A merge is not TJX's acceptance; the design sign-off board decides on a rework.
- This dash's own bar:
  - Signature moments in `mockups/Gt7HoodPro/sequence/`: the rev alert (dark below 93% of the shift point, red from the left across the alert, full and strobing at 10 Hz at the shift point, starting lit, a fifth of the light in the dark phase) and the hand-over (the red tile names the next gear, brightens for one frame when it is taken and slides into the gear while the new gear rises, never blank or doubled).
  - Hood view at (1920, 1760) inside the 1760 × 400 envelope, legible over a bright bonnet by keylines alone.
  - Maths asserted without a GPU: `alert_progress` with the research values (limiter 8000, shift 7760: 7300 → 0.153, 7500 → 0.521); the recipe-versus-zone-table drift test.
  - Recognisable parts: the band with no panel, the 95-LED bar on the centre line, the steering dot, speed | divider | gear, the red suggested-gear tile, pedal bars either side, the tyre diagram, the round gauge with a box under it.
  - GPU under 0.5 ms (audit: p50 0.166 ms, p99 0.247 ms).
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | exists (2026-11-28, corrected by the rev strip fix) |
| Sources | RESEARCH.md: GT7's online manual (race screen, racing views, the multi-function display), the PDTools packet decode, the reference picture links | exists |
| Reference photos | Google Drive `gt7_hood_pro\references\` holds `SOURCES.md` (RESEARCH.md); the pictures are copyrighted and stay out of git | not verified on 2026-12-01; none on the FH6 drive |
| Penpot page | `07 · Gt7HoodPro`, v3 boards, IDs in [SKILLS.md](SKILLS.md) | exists; behind the code since the rev strip fix |
| 4K masters | Google Drive `FH6 WheelDash v2 - 4K Masters\gt7_hood_pro\` (`plate/beauty_0..2.png`, `suggest/beauty_0..2.png`, `gt7_hood_pro_forged_carbon.png`, `goldens_card/`) | not verified on 2026-12-01 (Drive not mounted) |
| Runtime assets | `assets/clusters/gt7_hood_pro/` (`plate_0..2.png`, `suggest_0..2.png`) | exist |
| Ledger | [assets/clusters/gt7_hood_pro/ASSETS.md](../../../../../assets/clusters/gt7_hood_pro/ASSETS.md); rows in `assets/ASSETS.md` | exist; master names do not match the Drive folders (panel finding) |
| Telemetry matrix row | [docs/TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md), `Gt7HoodPro` | exists |
| Goldens | `tests/golden/images/Gt7HoodPro_hood_*.png` (4) | exist, written on lavapipe by the rev strip fix |
| Handover shots | `docs/handover-shots/cluster-gt7_hood_pro-*.png` (8) | exist |
| `D:\FH6\dashes\gt7_hood_pro\research\` | HANDOVER.md, README.md, RESEARCH.md, spec.md, and `branch-gt7-hood-pro\` (the same four from the old worktree) | exists |
| `D:\FH6\dashes\gt7_hood_pro\boards\` | Penpot board exports | empty |
| `D:\FH6\dashes\gt7_hood_pro\masters\` | `runtime-branch-gt7-hood-pro\` (the runtime PNGs and ASSETS.md from the old worktree, not 4K masters) | runtime copies only |
| `D:\FH6\dashes\gt7_hood_pro\renders\` | `Gt7HoodPro\` (hood states, crops, sequence, `index.html`), `gt7-hood-pro\`, `goldens-main\`, `handover-shots\`, `main-checkout\` | exists |
| `D:\FH6\dashes\gt7_hood_pro\review\` | review images | exists |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport is number 1 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
