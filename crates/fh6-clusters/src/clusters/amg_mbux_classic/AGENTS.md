# AmgMbuxClassic: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `AmgMbuxClassic` (two tube dials), `amg_mbux_classic` (`ClusterTheme::AmgMbuxClassic`) |
| Build #, catalog row | build #38, catalog row 61 |
| Category, shelf | Supercar, shelf 5 (`catalog.rs`); one of the five AMG dashes |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation`: it rebuilds one real display, the **Classic** menu of the second-generation MBUX driver display on AMG cars (AMG GT C192, SL R232, C 43 / C 63, CLE 53), as closely as the sources allow, with a feature inventory and every deliberate change listed. The key photo is a 3000 × 2000 Car and Driver photo of a 2025 AMG GT 63 Pro in Classic (R1 in [RESEARCH.md](RESEARCH.md)). |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). No hood variant. |
| Pattern-setter | no (the family's is `Gt7HoodPro`; the AMG dashes start from `AmgMbuxSuperscreen`'s shared notes) |
| Status, 2026-12-22 | in build on `claude/dash-amg-mbux-classic` (PR 145): board v3.5 has its R0 PASS, plates v4 and the code are in work. `main` still holds the scaffold. |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3B** (the phase 7 `AGENTS.md` maps Modern Digital 2027 to 3B, the hat of `Gt7HoodPro`, the family's pattern-setter). The AMG rules below bind the design on top of the family.

## Rules that bind it

- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens, the Drive `amg_mbux_classic\references\` folder and R1, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §2, the AMG MBUX rule:** no housing slab by default (`housing::default_for` is `Some(false)`; the slab is an OSD toggle only); detached elements on `#000000`; **red is the default accent**; palette roles stay swappable with no literal colour in `draw()`; red is a steady ramp and only the shift strip strobes; slots Forza does not send are dropped and replaced by original telemetry-driven ideas ("MBUX but better"), never dead spacers or fake numbers.
- **[CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The five AMG dashes":** this dash recreates the Classic menu only, told apart by two tube dials, and only it has the two tubes with light needles. The logo zone shows the driven car's logo, so no AMG or Mercedes mark is drawn. Its `RESEARCH.md` opens with its deliberate changes (it does). It reads the `Shared AMG MBUX notes` in [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md) before searching.
- **DESIGN_BAR §4, the rev limiter:** it is part of the rev counter's scale. The red zone from the live shift point to the live limiter brightens in three steps and turns into one hot, still block at the shift point. On the limiter it steps back, and one warm white block just past it strobes; nothing else ever does. Still light follows Lead · Design's terms for a recreation (scale print at one level of 0.75 or less, the ring at 0.68), so the dash is on the Face light list (`common::face_light`), which takes both down at Dim and Dark.
- **DESIGN_BAR §5:** envelope 1440 × 560 and a 4-digit peak power on the Trip page (`AHP11`); a square emblem in the logo zone under the page (`AHP11`); a fuel gauge that stays dim and empty when the game sends no fuel, or free roam's full tank that never moves (`OOP10`); goldens on lavapipe in WSL (`DGM13`).
- **Family spec:** map every scale to the car's shift and redline; red for structure is allowed only because this is an AMG MBUX dash.
- **Target `recreation`:** the real display leads. Features 1.1 to 1.18 of RESEARCH §1 are matched or listed as departures.
- **Category Supercar, "A render must show":** a named car whose recognisable display parts are there; a production screen or dial, not a race logger.
- **Real geometry and maths:** this dash has no row. The dial maths of RESEARCH §4 still get unit tests.
- **Flash and telemetry:** only the limiter's block strobes (10 Hz at 50% duty, a 2 Hz breath or steady: the driver's `LimiterStyle`). rpm, speed, gear and power are verified; `fuel` and the tyre temperatures are decoded, not verified: confirm them at check C, and say so in the handover.
- **Brief's Risk line:** two equal dials pull the eye from the gear: the gear numeral is the brightest thing on screen and the dial faces stay under 20% luminance. Twin round dials are also what `PorscheAnalog` and `PaganiHorologerie` use, so this one must read as a Mercedes screen, not as hardware: follow the frame grabs for the lens, the needle and the type. The scale numerals carry the reading without colour. Estimated 0.15 ms.

## TJX's words

- **On this dash:** none recorded. TJX's verdicts page does not name it, and it has had no thread.
- **On the AMG dashes,** 2026-11-28: "multi versions of AMG MBUX i love this", "each version i want as close as possible" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The five AMG dashes"; the brief repeats "as close as possible").
- **On an MBUX dash,** 2026-11-28: "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter" and "So many ideas you had when researching why am I doing this" ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "The bar").
- **On `AmgMbuxSuperscreen`, the AMG sibling,** from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): on boards v2 and v3 and the 2026-11-23 MBUX cluster, "It looks nothing like how it should", "still not 100% the same", "looks nothing like MBUX"; on board v4 (2026-11-28), "It's so close to perfect" and "Just don't lose the clouds they look sick and will animate nice".
- **On customising,** 2026-11-28 10:55: "you can change for example needle color" (recorded as TJS in [RESEARCH.md](RESEARCH.md) §5).
- **On every dash:** 2026-11-27, on the Liquid Glass pilot's direction: "exactly we want 2027 future not anything less just modern in all fairness"; 2026-11-23: "force it to use blender and comfyui, we want the best not subpar" (both tjx-verdicts.md); 2026-11-28: "never ever dont we always make in penpot first then code ?" (CLUSTER_PROMPT.md); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- An MBUX that "looks nothing like MBUX", and equally a part-for-part copy that brings no idea of its own (both rejected, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).
- Physical hardware: machined rings such as T50Floodlit's `dial_ring_480` or the LFA's `titanium_ring_480` would make it read as a gauge, which the brief's risk forbids. It is a screen: thin bright rings, light needles with no hub, cap or tail.
- The audit's findings on the AMG siblings: `AmgMbuxSuperscreen`'s flat grey road wedge, a logo sitting on the road, a gear alone at the bottom right far from the driver's centre of view, scales too faint beside strong red; `AmgOneF1`'s grey slabs and grey studs reading as placeholder hardware and its flat gradient glow; `AmgMbuxSupersport`'s small labels to be checked for contrast.
- A sibling at thumbnail size: `PorscheAnalog` and `PaganiHorologerie` (twin round hardware dials), `CarplayIsland` (two dials with a glass pane and island between them), `AmgMbuxSupersport` (its orange fire walls; this dash's Engine Data caps stay small and soft, RESEARCH §9 item 4), `AmgMbuxTrackPace` (the driven-line map is its alone).
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar (board v3.5, R0 PASS by Lead · Design and orch-supercar on 2026-12-22, full and compact): an AMG GT owner recognises Classic. Speedometer left and rev counter right, both sweeping 261° from −130.5°. A thin bright ring round a dark face that mirrors a dusk landscape. Slanted figures at the width of the car's own. A needle of red light, with no hub, over a fan of hairlines. Speed inside the left dial, gear inside the right one. Fuel and the hottest tyre in the open bottoms of the rings. Between the dials the car's Trip page (the menu until it first moves), P R N D and the logo of the car being driven. Housing off and AMG red by default.
- Signature moments: the hairlines behind the needle keep glowing over 26°, so a pull lights the dial and an upshift shows how far the revs fell. And the rev limiter is the scale itself; the table at the top of [lights.rs](lights.rs) has its states and levels.
- Unit tests assert, without a GPU: the scales of every car, with the red zone and the limiter's block on them at limiters from 4,500 to 60,000 rpm ([geom.rs](geom.rs); 8,700 gives the board's 9,000, with the zone from 114.2° to 121.8°); the rev states, RL2, RL5 to RL11, RL13 and RL15 to RL17 ([lights.rs](lights.rs)); the needles at 60, 120 and 144 Hz ([hands.rs](hands.rs)); the trip's figures ([page.rs](page.rs)); the inks against the board's colours ([draw.rs](draw.rs)).
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-22 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | measured off the photos for board v3.5; its two lists of deliberate changes are current |
| Board | `D:\FH6\dashes\amg_mbux_classic\boards\v3_5\` (generator `gen5.mjs.txt`, 11 states, `compact\`, `dim\`) | v3.5, R0 PASS 2026-12-22 (`review\R0_v3_5\R0.md`) |
| Recipe | [amg_mbux_classic.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_classic.rs) | plates v4: the dusk landscape (ComfyUI), the ring, the two dial faces that mirror the landscape, the page's picture and its frame (Blender) |
| Runtime assets and `ASSETS.md` | `assets/clusters/amg_mbux_classic/` | empty until plates v4 pass Tools · Asset check and Lead · Design's look check; plates v3 left git with the code that loaded them |
| Masters | `D:\FH6\dashes\amg_mbux_classic\masters\hero_amg_mbux_classic_*\` (v1 in `masters\plates_v1\`) | v3; v4 is in the graphics queue |
| Code | [mod.rs](mod.rs) lists its files | board v3.5: every part that is light or print. The ring, the faces, the page's picture and all glow that falls on them wait for the plates |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | updated with the build |
| Goldens | `tests/golden/images/AmgMbuxClassic_*.png` | the scaffold's until they are rewritten on WSL lavapipe |
| Posts and status | `D:\FH6\dashes\amg_mbux_classic\POSTS.md`, `STATUS.md` | P1 and P2 posted |
| Reviews | `D:\FH6\dashes\amg_mbux_classic\review\` | R0 of v3.5, plates v1 to v3 sheets |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
