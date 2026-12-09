# LfaV10Nurburgring: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `LfaV10Nurburgring` (`lfa_v10_nurburgring`), `ClusterTheme::LfaV10Nurburgring` |
| Build # and catalog row | build #47, catalog row 10 (a rebuild: the v1 module is at commit `21e8a06`, `crates/fh6-clusters/src/legacy/lfa_v10_nurburgring.rs`) |
| Category and shelf | Supercar, shelf 4 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md); pattern-setter `PorscheAnalog` |
| Target | `recreation`: the Lexus LFA meter (2010 to 2012, standard and Nürburgring Package) rebuilt as closely as the sources allow; the real display leads, and every deliberate change is listed |
| Views | cockpit only |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

## Who leads

Design Council hat **3B** (classic analog and horology; [phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's 3B mandate for the family's `PorscheAnalog` asks for crisp dial ticks, an illuminated needle and a sequential shift cue; here the real LFA meter sets every one of those.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): the five goldens at 1:1, the Drive `lfa_v10_nurburgring\references\` folder and the reuse gate before Penpot.
- **DESIGN_BAR §4**: behavioural fidelity to the real meter: the Rev Indicator's green and amber stages and the red band switch on their thresholds; the Rev Peak ghost holds about 0.5 s; only the shift strip strobes; the ring and static marks at or under 0.20 luminance.
- **DESIGN_BAR §5**: AHP11 envelope and a square emblem in the logo zone; AHP12 macro crops of the ring slots and the needle; OOP9 parked GPU cost; DGM10 every figure from the manual, the press kit or a photo; DGM11 scales from a 4,500 rpm diesel to 12,000+ rpm and an EV; DGM14 gear 10 in the centre stack; DGM13 lavapipe goldens.
- **Target `recreation`** (CATALOG, "Target"; CLUSTER_PROMPT step 1): a named car's display must be recognisable as that display; where the brief invents a concept the real car does not have, follow the real car and note the change.
- **Category note** (brief): "The Lexus LFA's own instrument leads: its single central ring, its needle and its numerals, as step 1 finds them. This brief's ring is where the design starts, not where it ends."
- **Supercar category, "A render must show"**: "A named car whose recognisable display parts are there. A production screen or dial, not a race logger."
- **Family spec**: the face takes a steady red wash from the red zone, never flashing (the LFA is the family's own precedent); static surfaces at or under 20% luminance; numerals never under a needle path; the needle on a spring with feed-forward.
- **Flash and telemetry** (CATALOG): only the shift strip strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; the scale end comes from the driven car's maximum rpm; lap, tyre temperature, fuel, torque and distance are decoded, offset confirmed at check C (the brief's "not yet decoded" is out of date, RESEARCH.md §5).
- **No maths row**; the tests assert the two real scales and the ghost of RESEARCH.md §4.
- **Risk line** (brief): v1 drew an opaque panel of text lists with an off-palette yellow arc; a rotating scale under a moving needle misleads; the red bath stays a steady ramp at 30% alpha or less and counts in the red-area budget; perf about 0.15 to 0.2 ms.
- **What the pre-research found** (RESEARCH.md, headline): the real meter is a motor-driven ring over an LCD and colour TFT; a scale that changes with the drive mode (AUTO linear with 6 at the top; SPORT white face with 8 at the top and a compressed low range); a one-shot Rev Peak afterimage of about 0.5 s; a user-set green then amber Rev Indicator; a red band in the red zone; a stopwatch; the ring slides to the right when the menu opens. The brief's attack-mode rotation, four motion ghosts, 16-LED shelf, 363 ms and 92% are inventions.

## TJX's words

TJX has given no verdict on this dash itself. On its category, family and target:
- 2026-11-28, on the AMG dashes of the same Supercar category (CATALOG, "The five AMG dashes"): "multi versions of AMG MBUX i love this", "each version i want as close as possible".
- On the rejected MBUX recreations ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), "Rejected"): "It looks nothing like how it should"; "still not 100% the same"; "looks nothing like MBUX"; on having to supply the ideas: "So many ideas you had when researching why am I doing this".
- On the first `AmgOneF1` build, a recreation (`D:\FH6\audit\2026-12-01\findings.md`): "nothing like the real life version".
- 2026-12-01, on the merged `PorscheAnalog`, the Classic Analog pattern-setter (same audit file): "amater hour".
- 2026-11-28 (CATALOG, "Target"): "each chat though should first web search".

## What it must never look like

- **Not recognisable as the LFA meter**: the rejection that runs through the MBUX and `AmgOneF1` verdicts above. An owner must know it at a glance: the single moving silver ring, the white SPORT annulus with 8 at the top, the centre stack of speed, gear and mode.
- **The brief's inventions shipped as LFA**: a throttle-triggered rotating scale, four ghost wedges, a 16-bar LED shelf, a crest inside the ring (RESEARCH.md §9).
- **The v1 module**: an opaque panel of text lists with an off-palette yellow arc (brief's risk).
- **The rejected `PorscheAnalog`** (audit of 2026-12-01): dark glossy plastic bezels with one thin highlight, flat grey faces, a gear lens pasted over the scale, speed shown twice.
- **A flashing red face**: the real band is opaque and some sources say it flashes; the house rule makes it a steady ramp at 30% alpha or less.
- **A sibling**: `ValkyrieLmp1` (a wheel OLED with a blue tach and ten blue LEDs), `PaganiHorologerie` (twin analogue dials with skeleton portholes). The tell: one central round TFT dial in a single moving metal ring with a white SPORT face.
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The real meter's moments work from telemetry: the needle keeps up with the V10's rate (spring with feed-forward); the Rev Indicator's green and amber stages and the red band appear as steady fills on their thresholds; on an upshift or a lift the Rev Peak ghost holds the peak about 0.5 s in the needle's opposite colour and fades; only the strip strobes at the limiter (the ring's lit slots, or the brief's shelf if the board keeps it, RESEARCH.md §7); opening the OSD slides the ring to the right by about 0.23 of its diameter.
- The unit tests assert, without a GPU, the scale rules of RESEARCH.md §4.1 (scale end E = ceil(1.1 × max_rpm ÷ 1000) × 1000; AUTO 0 at the bottom and E at +120°; SPORT with the top numeral from the learned peak-power rpm, the knee at half of it, and the real car's 4,000 rpm knee and +60° end) and the ghost rule of §4.2.
- SPORT is the default face and AUTO a setting; every departure from the real meter is listed in the handover.
- Cockpit view only. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28; photos 1 to 3 seen in the PC browser that day |
| Brief copy | [spec.md](spec.md) | copy of the catalog brief; the catalog wins, and the real meter wins over both |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\lfa_v10_nurburgring\references\` with `SOURCES.md` | 13 references listed in RESEARCH.md §2 (Commons photos, owner's manual, booth video); no image bytes saved; Drive not mounted on 2026-12-01, contents unverified |
| Penpot page | `07 · LfaV10Nurburgring` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; IDs not recorded |
| 4K masters | `D:\FH6\dashes\lfa_v10_nurburgring\masters\` (Drive fallback) | empty |
| Pre-build kit | [manifest.json](../../../../../assets/clusters/lfa_v10_nurburgring/prebuild/manifest.json) | `spun_titanium` (Blender disc swatch), `titanium_ring_480` (496 px sprite, three keys) |
| Recipe | [lfa_v10_nurburgring.rs](../../../../../tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | six rows for the prebuild folder (README, manifest, sheet, three ring sprites); no per-dash `ASSETS.md` yet |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/LfaV10Nurburgring_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-lfa_v10_nurburgring-*` | none |
| Renders | `mockups/LfaV10Nurburgring/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\lfa_v10_nurburgring\` with `research\`, `boards\`, `masters\`, `renders\` | `renders\goldens-main\` holds the four scaffold goldens; the rest is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
