# PorscheAnalog: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then the module's [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md).

## Catalog row

| Field | Value |
|---|---|
| Dash and snake name | `PorscheAnalog` · `porsche_analog` (`ClusterTheme::PorscheAnalog`, shown as "Porsche Analog") |
| Build # and catalog row | build #2 · catalog row 7 (the module's README still says build #3; the catalog wins) |
| Category and shelf | Retro · shelf 1 (the category's lead dash) |
| Family | Classic Analog, spec [docs/design/families/classic-analog.md](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation`: the Porsche 911 (992) five-tube cluster, the 992.1 analogue rev counter and the 992.2 Classic view with its rotated Track scale ([RESEARCH.md](RESEARCH.md)). It must rebuild that display as closely as the sources allow, so an owner recognises it, with every departure listed |
| Views | cockpit |
| Pattern-setter | yes (★): the Classic Analog family's, and the reference for rendered physical hardware |
| Status on `main`, 2026-12-01 | ✅ merged, and rejected by TJX on 2026-12-01 (see below) |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3B** (Overhead AR Road-Map & GT7 Telemetry Director; the phase 7 mapping gives 3B classic analog and horology too). Root AGENTS.md asks of `PorscheAnalog`: crisp 992 GT3 Weissach dial ticks, an illuminated needle hub and a sequential shift ring.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: this dash is one of the five golden benchmarks ("Blender-rendered hardware depth, anisotropic metal, dauphine needle, lume, period realism"). TJX now calls the merged dash "amater hour", so the benchmark does not meet its own line until it is reworked.
- DESIGN_BAR §3, the Retro rule: faithful, realistic period hardware through optics.md, Blender and ComfyUI; OSD `config.extra` keys for the needle colour, the backlight colour and the dial face colour, listed in `spec.md`, `mod.rs` and `HANDOVER.md`. Today the dash has `PorscheAnalogScale`, the four tube keys and `PorscheAnalogNumerals` (White or Heritage); the needle takes the palette's primary and there is no dial face key.
- DESIGN_BAR §4: the shift ring follows the real hardware's order; digits hold at the limiter; static rings and bezels at or under 0.20 relative luminance.
- DESIGN_BAR §5: lavapipe goldens only; 3× macro crops of the hub, the gear porthole and the needle glow (`AHP12`); square emblems in the logo zone (`AHP11`); edge transitions (`DGM14`: OSD close, lights dark over a new gear, gear `10`).
- Family spec: every finish a height or tangent field under one moving light; true-black faces; depth from stacked layers; no navy or grey dial faces; no digits under a needle path; no ghost 8s on analog faces.
- Target `recreation`: the real 992 display leads; the house rules (ranks, flash, OLED black, palette roles, swappable font) outrank it.
- Category line, "A render must show": one named instrument or display technology of its era, drawn as that technology really looks: realistic old-school meters faithful to the real period hardware, never stylised UI. Category note: Retro by TJX's word (below).
- Real geometry and maths: this dash has no row.
- The glass rule binds the Liquid Glass family and category, not this dash; its crystals and the cyclops still use `fh6_kit::OpticalGlass` (closing line 21).
- Brief's Risk line: the hero frame failed the ≤42 px strobe strip and ≥720 px span, put the speed 506 px from the gear (Z2 allows ≤420) and flooded the face red; the remaining risk was the two-rate scale misreading at mid-range. The built dash replaced the two-rate scale and the visor (RESEARCH.md changes E and F) and logged the speed distance as change L.

## TJX's words

On this dash:
- "yes because i looked back at the porshe cluster and thats amater hour" (2026-12-01, in the "Design sign-off board" thread; the audit `D:\FH6\audit\2026-12-01\findings.md` records it as "amater hour", "Rework first").
- No TJX answer arrived in the build thread on 2026-11-27 ([HANDOVER.md](HANDOVER.md), header). The emblem logo fix of 2026-11-28 ran on a "go" from TJS relayed by the coordinator; the words are not recorded.

On its category (Retro):
- "like retro we already have recreation of the Porsche 911 (992) five-tube cluster" (2026-11-28; CATALOG.md, this dash's category note).
- "Yes these old school ones that look realistic is what I'm looking for", "Retro" (2026-11-28 10:53; CATALOG.md, "Retro wish").
- "Yes and you can change for example needle color etc" (2026-11-28 10:55; CATALOG.md, "Retro wish").

On its family: none recorded. General verdicts ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): procedural-only previews looked "straight factory"; "force it to use blender and comfyui, we want the best not subpar"; flat widgets fall short of "2027 future not anything less".

## What it must never look like

- What the audit saw on `main` (4K crop, mid cruise): five dials overlapping like stacked coasters, where the real 992 sets its dials into one binnacle; dark glossy plastic bezels with one thin highlight and no machined metal or depth between bezel, chapter ring and face; flat dark grey faces with no printed-ink look or crystal reflection; a gear lens like a black ball pasted over the tach's 3 o'clock side, covering the scale; the speed shown twice; a G dial of concentric rings with BRK and THR arcs that are hard to see.
- Rejected patterns closest to it (tjx-verdicts.md): procedural or flat vector parts that read as "factory"; materials that show only at 2× zoom; a cluster that looks nothing like the real display.
- Family "Is not": navy or grey dial faces, knurled grey rings, a flat red blade on a red pivot dot, Forza's stock gauge scaled up.
- Its own reviews: light metal bezels read as "aftermarket chrome" (builds 3 to 5); a polished hub read as a dark square; the cyclops read as "a glass button stuck on"; the gear read third, after the rev counter and the speed (V4 no).
- Siblings it must not be mistaken for, and that must not copy it: `HakosukaS20` (a 1971 Japanese panel), `T50Floodlit` (one dial, no tubes), `AmgMbuxClassic` (twin round dials that read as a Mercedes screen), `PaganiHorologerie`, and `Gt3RsApogee`, which takes the GT3 RS "out of this world" and does not repeat this recreation.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md` and `mod.rs` has no `Scaffold::new`. It holds, but TJX rejected the result; for this dash, done also means the design sign-off board's rework is merged and signed off.
- This dash's own bar:
  - Recognised by an owner as the 992 cluster: the rev counter in the middle, five tubes set as the real car sets them, the Track scale with the shift rpm at 12 o'clock, "1/min x 1000", the red band from the limiter, a slim needle on a domed hub cap with a short tail.
  - Signature moment: the shift ring fills to 12 o'clock and the needle stands at 12 in the same frame (the plumb line of the brief); only the crest strobes at 10 Hz; the gear change with its rim flash.
  - Materials that read at 100% in the cockpit composite: machined bezels, printed dial faces, a crystal with reflections, a lacquered needle.
  - Retro OSD keys for needle, backlight and dial face colour.
  - Cockpit view at (1920, 1835) inside the 1440 × 560 envelope; GPU under 0.5 ms (the audit measured p99 0.399 ms).
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | exists (2026-11-27): 17 features, changes A to M, gaps |
| Sources | RESEARCH.md (Porsche newsroom, press kits, model pages, the WKD 992 manual, Rennlist, reviews) | exists |
| Reference photos | `D:\FH6\dashes\porsche_analog\research\references\` (`SOURCES.txt` and 4 photos, copied from the main checkout's `mockups\references\PorscheAnalog\`) | exists, not in git |
| Penpot page | `07 · PorscheAnalog`, IDs in [SKILLS.md](SKILLS.md) | exists, 4 states |
| 4K masters | Google Drive `FH6 WheelDash v2 - 4K Masters\porsche_analog\` (list in HANDOVER.md "Assets and masters") | not verified on 2026-12-01 (Drive not mounted) |
| Runtime assets | `assets/clusters/porsche_analog/` (31 PNGs: tach, side, far, hub, window at 3 azimuths; needle, pointer at 8) | exist |
| Ledger | [assets/clusters/porsche_analog/ASSETS.md](../../../../../assets/clusters/porsche_analog/ASSETS.md); rows in `assets/ASSETS.md` | exist |
| Telemetry matrix row | [docs/TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md), `PorscheAnalog` | exists |
| Goldens | `tests/golden/images/PorscheAnalog_*.png` (4, cockpit) | exist |
| Handover shots | `docs/handover-shots/cluster-porsche_analog-*.png` (11) | exist |
| `D:\FH6\dashes\porsche_analog\research\` | HANDOVER.md, README.md, RESEARCH.md, spec.md, `references\` | exists |
| `D:\FH6\dashes\porsche_analog\boards\` | Penpot board exports | empty |
| `D:\FH6\dashes\porsche_analog\masters\` | 4K masters | empty |
| `D:\FH6\dashes\porsche_analog\renders\` | `PorscheAnalog\` (states, crops, composites, sequence, `index.html`), `goldens-main\`, `handover-shots\`, `main-checkout\`, `fix-f\`, `phase-5-render-kit-d6906d\` | exists |
| `D:\FH6\dashes\porsche_analog\review\` | review images | exists |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Retro follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
