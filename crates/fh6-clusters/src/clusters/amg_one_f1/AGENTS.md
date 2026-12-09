# AmgOneF1: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread working on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md).

## Catalog row

| Field | Value |
|---|---|
| Dash and snake name | `AmgOneF1` (display name "AMG ONE F1"), `amg_one_f1`; nickname in the table: F1 shift lights |
| Build # and catalog row | build #16, catalog row 52 |
| Category and shelf | Hypercar, shelf 2 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Race Dash ([family spec](../../../../../docs/design/families/race-dash.md)) |
| Target | `recreation`: it rebuilds one named real display, the Mercedes-AMG ONE's free-standing driver display and the shift lights on its wheel, as closely as the sources allow. Step 1 produces a feature inventory of the real display and lists every deliberate change ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Target") |
| Views | cockpit only |
| Pattern-setter | no (the family's pattern-setter is `BoschDdu`) |
| Status, 2026-12-09 | built on the branch `claude/dash-amg_one_f1` (pull request #56, a draft); not merged. TJX held the merge on 2026-12-08 for new hardware; the wheel bar was rebuilt as v6, and the second six-lead review panel (2026-12-09, `ec821a36`) confirmed hardware and recreation gaps on it, so the hold stands. Next is a hardware round v7, board first, and a new panel. The catalog's build-order table holds the status on `main` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits that table.

## Who leads

Design Council hat **3B** (the phase 7 mapping puts the Race Dash family under 3B). Root AGENTS.md's 3B section names `BoschDdu` (a sharper 16-LED rev-limiter strobe and deeper carbon specular bevels), `Gt7HoodPro`, `PorscheAnalog` and `WindshieldHud`: for this dash that means motorsport lamp discipline and real carbon, with `BoschDdu` as the family's grid and lamp reference. The director owns the Penpot page, the signature moment and the design section of the closing review.

## Rules that bind it

- **Five-golden inspection and reuse gate** ([DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1): inspect the five shipped goldens and the dash's own references, and run `kit-and-prebuild-reuse-gate`, before any Penpot change or asset job.
- **AMG rule** (DESIGN_BAR §2 and CATALOG.md "The five AMG dashes"): no housing slab by default (`housing::default_for` returns `Some(false)` for this dash; the slab is an OSD toggle); red is the default accent; colours come from palette roles, never literal colours in `draw()`; slots the game does not send are dropped and replaced with original telemetry-driven ideas ("MBUX but better"); no AMG, Mercedes or "ONE" mark is drawn (the logo zone shows the driven car's logo); only the shift strip strobes, red is a steady ramp; deltas use `go` and `warning` with a sign.
- **What only this dash has** (CATALOG.md, "The five AMG dashes"): a floating screen under a row of shift lights; the wheel-rim shift lights are its alone. It must not take the style of `AmgMbuxSuperscreen`, `AmgMbuxSupersport`, `AmgMbuxClassic` or `AmgMbuxTrackPace`.
- **Behavioural fidelity** (DESIGN_BAR §4): the LED row follows the real wheel's order and thresholds; discrete cues switch on the threshold frame; readouts hold by `fh6_kit::Hysteresis`; no dead `---` boxes in free roam; static parts at or under 0.20 luminance in `visual-review static`.
- **Failure-mode gates** (DESIGN_BAR §5): 1:1 asset vetting and raw-material-only SDXL prompts (`KPR8`, `KPR9`); the 1440×560 cockpit envelope, 4-digit power and a square emblem in the logo zone (`AHP11`); a 3× macro crop of the LED lenses and bar (`AHP12`); parked and dimmed GPU cost (`OOP9`); `bezel::level_alpha` and `housing::shown` for parts over clear pixels (`OOP11`); goldens on lavapipe in WSL only (`DGM13`).
- **Recreation rule** (CLUSTER_PROMPT.md step 1): the dash must be recognisable as the AMG ONE's real display; where the brief invents something the real car does not have, the real car wins and the handover says so.
- **Family** ([race-dash.md](../../../../../docs/design/families/race-dash.md)): an honest race display; every lamp has a threshold, a priority and a real telemetry source; colour appears by exception; the gear is the only large moving element. The "pure professional" asset rule binds the Race Dash family (CATALOG.md, "Glass, and the two glass categories").
- **Category line** (Hypercar, CATALOG.md "Categories"): a render must show "A mechanism, movement or structure seen working. Every part looks machined, jewelled or raced." Here that is the carbon wheel bar with its 12 lens cups, rendered as hardware.
- **Maths row:** none; the dash has no row in "Real geometry and maths". Its own numbers are the LED thresholds in [RESEARCH.md](RESEARCH.md) (branch version).
- **Glass rule and colour law:** do not apply (Race Dash family, Hypercar category).
- **Flash and telemetry** (CATALOG.md "Flash and telemetry"): only the row strobes, 10 Hz at 50% duty, a 2 Hz breath in reduced-flash mode; the rev scale is numbered from the driven car's own maximum, never fixed at 11,000; the hybrid charge, deployment, drive program, aero state and DRS are not in the packet and are never drawn as live values.
- **Brief's Risk line** ([spec.md](spec.md)): with no documented graphics this is the AMG dash most likely to be invented, so no layout work before frame grabs are in `RESEARCH.md`, and the handover names the parts that are this thread's own design; position along the row and the fill order carry the LED message as well as colour; perf estimate 0.12 ms.

## TJX's words

On this dash (all recorded in the dash thread; the first two are also in the branch's `HANDOVER.md`):
- 2026-11-29, on the first build: "okay this looks nothing like the real life version".
- 2026-11-29, on board v3 beside the press photo: "Yes, recode it".
- On the v3.1 render (rendered 2026-11-30; the answer is recorded in the dash thread before board v4 of 2026-12-01): "Needs changes", then, as TJX's answer to the thread's question: "do research so it looks like the most moder version,Navy screen glow,Smooth thick red edges".
- 2026-12-01, on the v4 render: "Yes, finish it".

On the AMG dashes and the family:
- 2026-11-28: "multi versions of AMG MBUX i love this", "each version i want as close as possible" (CATALOG.md, "The five AMG dashes").
- On `AmgMbuxSuperscreen` boards v2 and v3 and the 2026-11-23 MBUX cluster (rejected; [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), "Rejected", which gives no further date): "It looks nothing like how it should"; "still not 100% the same"; "looks nothing like MBUX"; "So many ideas you had when researching why am I doing this".
- On `AmgMbuxSuperscreen` board v4, 2026-11-28 (tjx-verdicts.md, "Loved"): "It's so close to perfect".
- On the lit LED run of `Gt7HoodPro`, 2026-11-28 (tjx-verdicts.md, "Loved"): "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing".
- On the bar for every dash, 2026-11-27 (tjx-verdicts.md): "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-12-01, on all threads (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- **Flat grey zones on black.** The first build matched the photos' layout but drew it flat; TJX rejected it as "nothing like the real life version". Colours, glow, line shapes and type case must come from the real screen.
- **A part-for-part copy that misses the real look, or an MBUX that only loosely cites the car** (the rejected `AmgMbuxSuperscreen` boards v2 and v3).
- **Placeholder hardware.** The audit of 2026-12-01 found the grey slabs and the strip of grey studs under the screen read as placeholder hardware, and the teal floor glow as a flat gradient. The cold reviewer at the closing review (2026-12-01) found the carbon strip a flat repeated tile and the grey wings flat and untextured.
- **Glow outside the glass.** The cold reviewer saw the red road-edge glow spill past the screen's edge onto the surround; a real screen cannot light outside its glass.
- **Decoration that outshines data.** The cold reviewer found the red side curves the brightest, thickest element, carrying no data and heavier than on the real screen.
- **An always-lit red block** that reads as the limiter at low rpm (cold reviewer, glance_04).
- **Duplicated neighbours:** the next and previous gears shown in both the selector row and the bracket boxes (cold reviewer).
- **Invented hybrid data:** no battery, ERS, drive-program, aero or DRS values.
- **Sibling looks:** not the Superscreen's wide glass band and dusk sky, not the Supersport's round counter between wings, not the Classic's two tubes, not Track Pace's G-meter and timing column; not `BoschDdu`'s hooded body and outside LED columns ([RESEARCH.md](RESEARCH.md), branch version, five-golden notes).
- **Flat modern widgets** instead of a 2027 production car or a film's hero prop (tjx-verdicts.md, "What separates the two").

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main`, this folder holds both `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- This dash's own bar:
  - Signature moment: lights on the bar. The 12 LEDs fill left to right in their stages, all 12 take `shift` at the shift rpm, only the row strobes at the limiter (10 Hz, lit first frame; 2 Hz breath in reduced flash), and on an upshift the row clears and the gear enters with no other motion.
  - LED thresholds as computed in `RESEARCH.md` (branch): LED k lights at shift × (0.75 + 0.25 × k ÷ 12); the off-hysteresis is 120 rpm and a gear change drops it.
  - The rev scale is numbered from the car's own maximum and the drawn scale is capped (25,000 rpm on the branch), so a hostile `max_rpm` cannot loop thousands of dots.
  - Recognisable parts of the real screen: the straight top rail with its red block, the gear between bracket arcs with the selector row, the speed under the crest, the left three-row stack, the round right meter, the bottom bars, the teal floor and the red road edges; above all, the carbon bar with 12 domed lenses.
  - Cockpit view only.
- Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-09 (the v6 build on the branch) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md): step 1, the newest-screen research, the departures table, the measured inventory and the corrections after the review panel | current |
| Sources | `RESEARCH.md` §10 and "The most modern screen"; Drive `amg_one_f1\references\` with `SOURCES.md` (link in CATALOG.md "Pre-research") | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | Drive `amg_one_f1\references\` (press photos 22C0211_054 and _047 and copies); game cockpit frames kept uncommitted in the dash worktree's `mockups/AmgOneF1/refs/` | not in git (third-party images) |
| Penpot page | `07 · AmgOneF1`, IDs in the branch's `README.md` | exists |
| Masters | `D:\FH6\dashes\amg_one_f1\masters\` (`hero_amg_one_f1_wheel_bar\beauty_0..2.png`, `comfyui\amg_one_alcantara_nap.png`, both of v6; the rejected `comfyui\amg_one_alcantara_grip.png`, older rounds beside them, and the Drive copies in `masters\google-drive\`) | exists; the first review panel found stale folders of earlier rounds there (reported to the coordinator) |
| Runtime assets | `assets/clusters/amg_one_f1/`: `wheel_bar_0.png`, `wheel_bar_1.png`, `wheel_bar_2.png`, `ASSETS.md`, and `prebuild/` | in git |
| Ledger rows | `assets/ASSETS.md` (prebuild rows only on `main`); the per-folder `ASSETS.md` on the branch | the coordinator regenerates the shared ledger after a merge |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `main` has the scaffold row (`rpm`, `max_rpm`, `gear`, `speed`); the branch lists every input the dash reads |
| Goldens | `tests/golden/images/AmgOneF1_*.png` | written on lavapipe in WSL on 2026-12-09 for the v6 build, checked twice |
| Renders | the dash worktree's `mockups/AmgOneF1/`; `D:\FH6\dashes\amg_one_f1\renders\final_2026-12-09_v6\` (the v6 set), `2026-12-09_v6_hardware\` (plates at 1:1 and 6×, look-dev, logs, goldens' hashes), `final_2026-12-08_after_panel\` and `final_2026-12-08\` (the build before v6); handover shots `docs/handover-shots/cluster-amg_one_f1-*.png` | exist |
| Review images | `D:\FH6\dashes\amg_one_f1\review\` (the sign-off board's seat folders; `panel_closing\`, the first six-lead panel's answers and the checker's; `panel_v6\`, the second panel's) | exist |
| Boards | `D:\FH6\dashes\amg_one_f1\boards\` | PNG exports of v1 to v4, the four v5 state boards and the two v6 hardware boards |
| Research copy | `D:\FH6\dashes\amg_one_f1\research\` | exists |
| Scratch | `D:\FH6\dashes\amg_one_f1\renders\2026-12-08_evidence\` (the thread's old scratch folder, copied when `E:\fh6-scratch` was retired; the retired drive's own copy is `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\amg_one_f1\`: the before render, measurements, review texts, gate logs, golden hashes) | exists |
