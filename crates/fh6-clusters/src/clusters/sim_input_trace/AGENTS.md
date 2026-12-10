# SimInputTrace: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the benchmark, the time base and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `SimInputTrace`, `sim_input_trace` |
| Build #, catalog row | 31, row 59 |
| Category, shelf | Motorsport, shelf 6 (`catalog.rs`) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md) |
| Target | `concept`: no real car; one named benchmark, the input-trace overlay sim racers run over iRacing, measured on the open-source irdashies "Input" widget (MIT) and checked against SimTrace and Marble Trace (RESEARCH.md section 1) |
| Views | cockpit (anchor (1920, 1835), envelope 1440 × 560) and hood (anchor (1920, 1760), envelope 1760 × 400) |
| Pattern-setter | no (the family's is `BoschDdu`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` is a copy of the brief; where the two differ, the catalog wins.

## Who leads

Design Council **3B** leads (family Race Dash, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`: classic analog and horology, plus GT7 and motorsport). Root AGENTS.md's 3B section names `BoschDdu`, the family's pattern-setter, for "a sharper 16-LED CARTEK rev-limiter strobe and deeper carbon specular bevels": the same LED and housing craft applies to this dash's 16-LED row and carrier.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`BoschDdu` above all) and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: the 16 LEDs fill in hardware order and engage on the exact threshold frame; only the LED row strobes, nothing in the trace window flashes; static grid lines, labels and the frame edge stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet `dark_anodised_carrier`, the LED sprites and `antiglare_matte_grain` at 1:1; measure GPU in both views and parked; keep goldens on lavapipe in WSL.
- The Motorsport category line: a render must show "Exact data on a strict grid in tabular figures. Shift lights that behave like real hardware. Nothing decorative."
- The "pure professional" asset rule (CLUSTER_PROMPT, "Asset rules", Race Dash): black, high contrast, exact data, strict grid alignment and tabular figures; real shift-light and limiter behaviour; no ornamental glow or sci-fi effects; ComfyUI and Blender serve material realism only (anti-glare matrix, CNC housing, LED lens caps, carbon).
- The family spec: nominal states neutral, colour only by exception; no lamp without a packet field behind it.
- No row in "Real geometry and maths"; its model is the time base (RESEARCH.md section 4).
- The brief's Risk line: three traces told apart by weight and style, not colour alone (throttle a solid 3 px line, brake a filled area, steering a 1.5 px line about the centre), each labelled; long polylines drawn as height-field ribbons or chunks of at most 8 segments, measured first; the window scrolls at constant speed, at rank 4 luminance, never blooms; about 0.3 ms.
- Pre-research corrections that win over the brief: resample by time into 64 Hz bins (512 bins = 8 s), not once a frame; a 1024-bin ring for the hood's 1500 px window; the hood needs its own LED row.
- The 97% rule: clutch, handbrake, slip ratio and kerb flags are decoded but not covered by the golden packets; they join only after the real-game check.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread has run). The catalog brief records the request it was made from: TJX, 2026-11-28, after the clean Gran Turismo variants, "some more sim like".

On the Race Dash family and the Motorsport category:
- TJX on the Gran Turismo 7 in-car multi-function meter as a benchmark (CLUSTER_PROMPT, "Asset rules", date not given in the source): "an insane example".
- On the rebuilt `Gt7HoodPro` "Bonnet Line" (2026-11-28, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "i like what you made"; on the lit LED run: "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- On the old `Gt7HoodPro` (date not given in the source): "shit".

On every dash:
- TJX, 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- TJX, 2026-11-23, on early procedural-only previews (tjx-verdicts.md): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- The old `Gt7HoodPro` ("shit"): swept ribbons, a glass gear pod, decorative lights.
- The Race Dash family's "Is not": a wireframe of outlined tiles, iOS-button pods, permanent decorative alarm lamps, five saturated hues at the limiter.
- Grey unlit beads with no form of their own (the 2026-12-01 audit, across concept dashes): the LEDs are rendered lens caps in a machined carrier.
- Traces told apart by colour alone, a trace window that flashes or blooms, or a scroll that moves at idle.
- An ABS or TC lamp (the packet has neither), or clutch and handbrake traces before the real-game check.
- Its siblings: `SimPitWall` (g-g diagram, power curve, channel table, the upshift marker on its rev bar), `RackFocus` (focal planes and defocus), `BoschDdu` (DDU housing, round gauge, beam). The thumbnail read here is a wide horizontal strip of scrolling lines.

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/SimInputTrace/sequence/`: every gear change drops a thin vertical line into the trace window in that frame, with the new gear's number above it; limiter time is hatched on the rev row; `COAST` marks the baseline with neither pedal pressed above about 5 m/s; on the limiter only the LED row strobes.
- Both views exist: the hood shows the 1500 × 110 window with gear and speed at its right end and its own LED row, inside 1760 × 400.
- Its unit tests assert, without a GPU, RESEARCH.md section 4: 64 Hz bins, 512 bins = 8 s, 1.953125 px a bin at 125 px/s; 1024 bins for the hood; a pedal step of 0.667 px in the 170 px window; LED pitch 49.867 px; LED thresholds 5,092 to 6,790 rpm in 113.2 rpm steps at a 7,000 rpm maximum; a 12-bin coast gap of 187.5 ms shown as `190 ms`.
- Recognisable parts of the benchmark: one dark strip where a green line and a red area alternate on one baseline, a pale steering line about the middle, the shapes sliding left at constant speed, live pedal bars and a big gear at the right edge where the lines are born.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written (pre-research, 2026-11-28) |
| Sources | Drive [`sim_input_trace\references\`](https://drive.google.com/drive/folders/1nN_hXAx0nuLtMF6kjJrl-rXeVRQM6wNA) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\sim_input_trace\references\` | irdashies, Marble Trace and SimTrace images (two naming sets, `01_` to `06_` and `ref_01_` to `ref_06_`) with `SOURCES.md` and `FETCHED.md`; references 7 to 10 are page figures still to capture |
| Penpot page | `07 · SimInputTrace` in the master file | not created; no page or board ID recorded |
| Masters | `D:\FH6\dashes\sim_input_trace\masters\` | a `prebuild-worktree\computed\` folder holds `aluminium_fresnel_lut` and `antiglare_matte_grain` masters; no bespoke masters yet |
| Runtime assets | [`assets/clusters/sim_input_trace/prebuild/`](../../../../../assets/clusters/sim_input_trace/prebuild/manifest.json) | pre-build kit: `README.md`, `manifest.json`, `sheet.png`, LED sprites; the manifest also lists the `dark_anodised_carrier` swatch and `antiglare_matte_grain` |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | rows for the prebuild files (seven shown in the packet); no folder `ASSETS.md` yet |
| Recipe | [`tools/asset-forge/src/recipes/sim_input_trace.rs`](../../../../../tools/asset-forge/src/recipes/sim_input_trace.rs) | registered, empty (11 lines) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/SimInputTrace_01_idle.png` to `_04_drift_braking.png` and `SimInputTrace_hood_01_idle.png` to `_04` | eight goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `mockups/SimInputTrace/` (gitignored); `D:\FH6\dashes\sim_input_trace\renders\goldens-main\` | no dash render yet; the D: folder holds copies of the eight scaffold goldens |
| FH6 drive | `D:\FH6\dashes\sim_input_trace\` with `research\`, `boards\`, `masters\`, `renders\`, `references\` | `research\` holds copies of `RESEARCH.md`, `README.md` and `spec.md`; `boards\` is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport is number 1 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
