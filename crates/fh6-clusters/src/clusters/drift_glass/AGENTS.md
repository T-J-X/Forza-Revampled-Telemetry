# DriftGlass: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md). Where they and this file differ, they win. A thread on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). The work itself lives on the branch `claude/project-thread-jqvmgb` (draft PR #24); on `main` this folder still holds the scaffold.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `DriftGlass` (`drift_glass`) |
| Build # · catalog row | 13 · 5 |
| Category · shelf | Motorsport · 5 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Modern Digital 2027 ([family spec](../../../../../docs/design/families/modern-digital.md)) |
| Target | `concept`: no real car. `RESEARCH.md` names one real benchmark that the visual review uses. Here it is the Racelogic DriftBox (the D1GP DOSS meter), with the Formula Drift 2026 judging view (Race Data Labs UDSM) and real race-dash LED bars as the redesign's references. |
| Views | cockpit only |
| Pattern-setter | no |
| Status on `main`, 2026-12-01 | ◐ in progress (scaffold `mod.rs`, no `RESEARCH.md` or `HANDOVER.md` on `main`) |

## Who leads

Design Council hat **3B** (the phase 7 mapping: Modern Digital 2027 sits with classic analog, GT7 and motorsport). Root `AGENTS.md` names 3B the overhead AR road-map and GT7 telemetry director (`WindshieldHud`, `Gt7HoodPro`, `BoschDdu`, `PorscheAnalog`): a frameless swept tach and a central gear and speed pod on `Gt7HoodPro`, a sharper 16-LED rev-limiter strobe on `BoschDdu`. For this dash that means: motorsport data discipline and shift lights that behave like real hardware, in the Modern Digital family's materials.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and the Drive `drift_glass\references\` before Penpot and before any asset job.
- DESIGN_BAR §4: the 15-LED bar fills and flashes in the real hardware's order (MoTeC, AiM, Haltech practice in `RESEARCH.md` §2.2 and §15.2); discrete steps switch on the threshold frame; LEDs 1 and 15 are warning lamps that win over the shift stages; the result card stays empty until a scored run (no `---`, no fake values); static parts stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: asset vetting at 1:1 and raw-material SDXL prompts (`KPR8`, `KPR9`); envelope 1440×560, 4-digit power and square-emblem checks (`AHP11`); parked/dimmed GPU cost (`OOP9`); edge transitions (`DGM14`: the bar stays dark over a new gear, gear `10` fits); goldens on lavapipe in WSL only (`DGM13`).
- Family ([modern-digital.md](../../../../../docs/design/families/modern-digital.md)): frameless, one contrast hue, shy micro-labels, the scale mapped to the car's shift rpm; red never for structure.
- Target `concept`: one named real benchmark in `RESEARCH.md`; every departure from the brief listed in the handover.
- Motorsport category, "A render must show": "Exact data on a strict grid in tabular figures. Shift lights that behave like real hardware. Nothing decorative."
- Category note (brief): the helmet visor as housing. TJX overruled the visor on 2026-11-29 ("too ai", below); the v3 board drops it, and the handover lists that as a departure from the category note.
- "Real geometry and maths" row (CATALOG, "Other categories"): sideslip kinematics, β = atan2(v_lat, v_long); the tests assert β = 45° when v_lat = v_long and 0 with no lateral velocity.
- Glass: the window's cover glass is the one glass part. It follows [optics.md](../../../../../docs/specs/optics.md) (polycarbonate was added on the branch in `24b49375`; it is not on `main` yet). It stays clear: no grey veil, no frost.
- Telemetry honesty (CATALOG "Flash and telemetry"): β, the path and the run use verified fields (local velocity, acceleration, speed, rpm); rumble flags and tyre slip are decoded but not verified against the golden packets, so anything driven by them is verified first or labelled `MODEL`.
- Brief's Risk line: a tinted shell over a bright scene can read as a grey box, and a slip display that flickers at slide transitions distracts. The v3 answer: no tinted shell; β hysteresis and the tokens' springs.

## TJX's words

On this dash:
- "no do reesarch this design is too ai" (2026-11-29, the dash thread, on the v2 board; recorded in `RESEARCH.md` §15 on the branch).
- On the first build of v3 (2026-12-09): "okay so this kinda sucks, for the drift dash, i want to see angle, how close to a kerb etc dope as fuck epecially in chase cam etc but it should be implemented so much better." TJX chose chase cam first with the cockpit too, the kerb as live contact plus a learned map, and "All of it, start over".
- On the v4 semicircle angle gauge: "okay no this is some bs". On the v3 board: "remmeber this giant slab, if you can make it not a slab and incorperate the drifiting car cheffs kisss".
- On the v6 work: "im switching you to fable because you are so close" (2026-12-09).
- These words set the rank order (`RESEARCH.md` §16.5): the car and the angle lead, and the gear is the largest numeral after the angle, always above the speed.

On its family (Modern Digital 2027), from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- `Gt7HoodPro` rebuilt plate (2026-11-28): "i like what you made"; on the lit LED run: "nrautiful"; where lit LEDs meet unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- The old `Gt7HoodPro` (glass gear pod, swept ribbons): "shit".
- `AmgMbuxSuperscreen` board v4 (2026-11-28): "It's so close to perfect"; "Just don't lose the clouds they look sick and will animate nice".

On its category and target:
- The GT7 in-car multi-function meter: "an insane example" (CLUSTER_PROMPT.md, asset rules, Race Dash family).
- "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search" (2026-11-28, CATALOG.md, Target).
- "2027 future not anything less" (2026-11-27, CLUSTER_PROMPT.md step 5).

## What it must never look like

- The v2 board TJX rejected: a glossy smoked helmet visor, a hexagon gear lozenge, neon cyan with lime at hero size, a light pipe with comet heads, a 180° fan, a symmetric everything-on layout (`RESEARCH.md` §15.1).
- The old `Gt7HoodPro`: a glass gear pod and swept glowing ribbons ("shit"). v2 had both.
- Early procedural-only previews: "straight factory" (tjx-verdicts "Rejected").
- 15 pills in an arc: real shift lights are a straight row of discrete LEDs in their own housing.
- A grey veil over the judge's window, a tarmac that reads as noise, a flat LED bar, a car too dark to read (the four first cloud assets the thread rejected at 1:1 on 2026-11-29).
- Siblings it must not be mistaken for (`RESEARCH.md` §15.4): `TeslaAdas` (road ahead with traffic), `Lightpainter` (light trails), `Gt7HoodPro` and `BoschDdu` (race-dash grammar with a rev strip or tiles as the signature).
- Audit 2026-12-01: on the board export the cluster fills a small part of the frame.
- The v3 "giant slab" (a framed window with tiles and a 15-LED bar) and the v4 semicircle angle gauge ("some bs"). From v6 on the dash is frameless: the drifting car is the dash.
- A gear smaller than the speed (R0 on v6, 2026-12-15): measure glyph heights on the export, in every view.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment reads in `mockups/DriftGlass/`: the top-down car turned by β inside its own drift lines, the angle arc at the car agreeing with the angle figure and PEAK, and the learned kerb with its gap (v7 board, `BOARD.md`).
- The rev light lives in the drift lines' two edges (RESEARCH §16.3, replacing the 15-LED bar): 7 stages from the tail end, the shift steady in `shift` with the roundel rim lit, the limiter on `Signals::on_limiter` strobing thin white at 10 Hz, and the flash audit passing (RL13).
- The maths row's values are asserted in unit tests (`beta_is_45_degrees_when_lateral_equals_longitudinal` exists on the branch).
- Three views (TJX: chase cam first): cockpit inside 1440×560 round (1920, 1835); hood inside 1760×400 round (1920, 1760); chase at the chase anchor and scale with the soft black backing (D0). In the chase view the rev edges keep their stroke widths unscaled, so they pass 4.5:1 at the glance like the cockpit's.
- The OSD carousel shows the dash, the logo zone follows the car's brand, and the custom name shows (TJX, 2026-11-29: "Constantly update the OSD when you add a new dash, dont forget also car brands do have to change when you change car or the user can add there name in the OSD").
- The rest is CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | `RESEARCH.md`, branch `claude/project-thread-jqvmgb` only; copy in `D:\FH6\dashes\drift_glass\research\branch-slot-8-drift\` | written, §1 to §15 |
| Sources | `RESEARCH.md` §13 and §15; Drive `drift_glass\references\` with `sources.md` (photos 1 to 41) | Drive not mounted on 2026-12-01, so unverified here; eight photos are in `D:\FH6\dashes\drift_glass\renders\scratch-slot-8-drift\mockups\references\DriftGlass\` |
| Penpot | page `07 · DriftGlass` (`0642f537-df59-8061-8008-fdd49305139b`), v3 board IDs in `BOARD.md` on the branch | v3 "the judge's line"; v2 kept as `REJECTED v2 …` |
| Board exports | `D:\FH6\dashes\drift_glass\renders\scratch-slot-8-drift\mockups\DriftGlass\board\` (four states) | `D:\FH6\dashes\drift_glass\boards\` is empty |
| Masters | `D:\FH6\dashes\drift_glass\masters\asset-forge-slot-8-drift\` (cloud job folders) and `masters\runtime-branch-slot-8-drift\`; Drive `FH6 WheelDash v2 - 4K Masters\drift_glass\` | Drive copy unverified |
| Runtime assets | `assets/clusters/drift_glass/` on the branch: `tarmac.png` (ComfyUI), `bar_0..2`, `frame_0..2`, `glass_0..2`, `car_0..2` (Blender), `ASSETS.md` | not on `main` |
| Recipe | [`tools/asset-forge/src/recipes/drift_glass.rs`](../../../../../tools/asset-forge/src/recipes/drift_glass.rs) | empty on `main` (11 lines); 649 lines on the branch |
| Ledger rows | `assets/clusters/drift_glass/ASSETS.md` on the branch | none in `assets/ASSETS.md` on `main` |
| Telemetry matrix | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) row `DriftGlass` | `main`: `rpm`, `max_rpm`, `gear`, `speed` (scaffold); the branch holds the observed set (`6d997a0`), not yet reconfirmed |
| Goldens | `tests/golden/images/DriftGlass_0{1..4}_*.png` | the scaffold's four on `main`; copies in `D:\FH6\dashes\drift_glass\renders\goldens-main\` |
| Renders | `mockups/DriftGlass/` | no build render exists; the "before" set is in the branch worktree's `mockups/_before/DriftGlass/` |
| Module (branch) | `mod.rs`, `drift.rs`, `geom.rs`, `hardware.rs`, `BOARD.md`, `HANDOVER.md` | first build; the logo-zone change `fd18ec2` not compiled |
| FH6 drive | `D:\FH6\dashes\drift_glass\` with `research\`, `boards\`, `masters\`, `renders\` | filled 2026-12-01 (see HISTORY.md) |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport is number 1 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
