# BoschDdu: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that works on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md), which hold the detail these four files point to.

## Catalog row

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this table, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `BoschDdu` (`bosch_ddu`), `ClusterTheme::BoschDdu` |
| Build # / catalog row | 4 / 12 |
| Category and shelf | Motorsport, shelf 2 (`catalog.rs`) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md), hero frames [heroes/race-dash/](../../../../../docs/design/heroes/race-dash/) |
| Target | `recreation`: it rebuilds the Bosch Motorsport DDU 10 as BMW fits it to the M4 GT3, as closely as the sources allow, and an owner recognises it; every departure is listed in `RESEARCH.md` |
| Views | cockpit only (the module also keeps a hood table at `HOOD_SCALE` 0.68 for the parts that clear the size floors) |
| Pattern-setter | yes (★), for the Race Dash family |
| Status on `main`, 2026-12-01 | ✅ done (merged 2026-11-28, PR #8). A rework by the design sign-off board is planned; see [TASK.md](TASK.md) |

## Who leads

Design Council hat **3B** (classic analog, GT7 and motorsport). Root AGENTS.md, Agent 3B, says for this dash: "a sharper 16-LED CARTEK rev-limiter strobe and deeper carbon specular bevels". The rebuild departed from that on research grounds: the real DDU 10 has 20 LEDs (10 + 5 + 5) and an anodised aluminium body, not carbon (`RESEARCH.md` rows 3, 4 and change G). The real display leads for a `recreation`.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: before any Penpot or asset work, inspect the five shipped goldens at 1:1; this dash's own goldens are one of the five, so a rework changes a benchmark every other thread reads.
- DESIGN_BAR §4, behavioural fidelity: the brow fills in hardware order, each stage switches on the threshold frame, and the rpm digits hold at the limiter by hysteresis; race panels fall back to free-roam data with no `---` boxes; static parts stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: the parked and dimmed GPU cost stays at or under 0.5 ms (§5.3 names this dash: it spiked past 0.5 ms on 3 to 10 % of frames while dimmed); goldens on lavapipe in WSL only (§5.5).
- Family spec, Race Dash: an honest race display; every lamp has a threshold, a priority and a real telemetry source; warnings outrank shift lights; "Is not" outlined tiles, iOS-button pods, permanent decorative alarm lamps.
- Target `recreation`: the DDU 10 layout, 2-6-2 brow, 5 + 5 side lenses and the rev gauge with its beam-lit gear must stay recognisable; changes are logged as `RESEARCH.md` changes A to L.
- Category Motorsport, "A render must show": exact data on a strict grid in tabular figures; shift lights that behave like real hardware; nothing decorative. Category note: the rebuild recreates the Bosch Motorsport DDU 10 race display.
- Real geometry and maths: this dash has no row in that table.
- Glass rule: not bound (no glass part; the face is opaque black glass with no optical effect, closing line 21 NOT ASSESSED).
- Psychedelic and Abstract colour law: not bound (Motorsport category).
- The "pure professional" asset rule binds the Race Dash family (CATALOG.md, "Glass, and the two glass categories").
- Brief's Risk line: do not slide back into the hero's dense boxed rectangle where ranks 2 to 5 share one weight; static structure at or under 20 % luminance; bloom only on pods, gear and bar; no `String` from `gear_string()` in the frame path.
- Flash: only the shift strip strobes (10 Hz, 50 % duty; the gentle 2 Hz breath in reduced-flash mode).

## TJX's words

On this dash itself: none on its design. The rebuild handover records "no TJX answer about the design arrived in the thread, so nothing of TJX's is quoted about it" (`HANDOVER.md`, header). The dash's own thread transcript was not found among this PC's sessions on 2026-12-01 (it ran as a cloud session).

Words that shaped its work:
- "never ever dont we always make in penpot first then code ?" (TJX, 2026-11-28 07:08 UTC, `HANDOVER.md` closing line 30 and `CLUSTER_PROMPT.md`). It came after this dash's first code and boards; board v2 followed it.
- "if a dash wants to use the cloud it can until it runs out of funds" (TJX, 2026-11-28, `CLUSTER_PROMPT.md`).
- "Constantly update the OSD when you add a new dash, dont forget also car brands do have to change when you change car or the user can add there name in the OSD" (TJX, 2026-11-29, `CLUSTER_PROMPT.md`).

On the family or category: the Race Dash family and the Motorsport category have no verdict of their own in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md). The project-wide bar applies:
- "exactly we want 2027 future not anything less just modern in all fairness" (TJX, 2026-11-27, `tjx-verdicts.md`).
- "force it to use blender and comfyui, we want the best not subpar" (TJX, 2026-11-23, `tjx-verdicts.md`).
- "Seriously make sure all threads are correct alot of work looks like shit" (TJX, 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`).
- "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (TJX, 2026-12-01, the brief of the thread "Dash docs + FH6 drive").

## What it must never look like

- Closest rejected patterns (`tjx-verdicts.md`, "Rejected"): procedural-only parts that look "straight factory"; flat modern widgets below the "2027 future" bar; a slab with blobs stuck on.
- The brief's risk: the v2 hero's dense boxed rectangle, dead lamps, boxed tiles and a fixed 0 to 9 scale.
- The family's "Is not": a wireframe of outlined tiles, iOS-button pods, permanent decorative alarm lamps, five saturated hues at the limiter.
- Its own review findings still open: the horizon band's hard ends read as empty blue boxes (cold reviewer finding 2, critique C3); the bead-blast grain does not show at full frame (C7); a maker or display was not named by the cold reviewer (V13).
- The audit of 2026-12-01: a thin grey outline around black with no bevel or depth; flat grey lozenge LEDs; a flat-gradient trapezoid under the gear; two empty blue bars under PEDALS and ENGINE; the name and logo both on the housing's lower edge.
- Siblings it must not be mistaken for: `ValkyrieLmp1` and `Gt7ModularTripod` (same family), and `Gt7HoodPro`, `Gt7CockpitPro`, `SimPitWall` in the Motorsport shelf. `AmgOneF1` and `SimInputTrace` cite this dash for the Race Dash grid; they must not become copies of it, and it must stay the DDU 10.

## Done means

- The Done rule (CATALOG.md, "The auto-chain", "Words with one meaning"): on a fresh `origin/main`, this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. That already holds; a rework is done only when its own closing review and review panel are in `HANDOVER.md` and it is merged by AGENTS.md rule 16.
- This dash's own bar:
  - Signature moment: the brow lights 2-6-2 in the stage colours on the threshold frame, all ten take the shift lamp at the shift point, and on the limiter the middle six strobe 3 on / 3 off while the outer pairs hold steady.
  - Views: cockpit, inside the 1440 × 560 envelope round (1920, 1835).
  - Values to assert in unit tests: brow LED shares of the shift rpm; the 0.35 s limiter peak hold (`PEAK_HOLD_S`); every live readout at 17.7 px cap or more; the beam clear of the gauge track's ends.
  - Recognisable parts: the arched housing with R 120 top and R 44 bottom corners, 10 top lenses in 2-6-2, 5 + 5 side lenses, the round gauge with a hairline ring and a band with a needle at its head, the gear in its perspective beam, four quarter panels with headers on angled rules, the light sensor dot.
- Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | Exists on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) (16 features, match table, changes A to L, gaps) | yes |
| Sources | the links inside `RESEARCH.md` (Bosch product pages, data sheets, manuals, BMW and McLaren documents, licensed sim manuals) | yes |
| Reference photos | Drive `bosch_ddu\references\` (unverified: the Drive app was not mounted on 2026-12-01); `D:\FH6\dashes\bosch_ddu\research\references\` | D: copy yes |
| Penpot page | `07 · BoschDdu`, page `b568ed3f-64cd-806f-8008-fd94834f5850`; board ids in [README.md](README.md) and `HANDOVER.md` | yes |
| Masters | Drive `FH6 WheelDash v2 - 4K Masters/bosch_ddu/` (bead-blast and housing beauties, listed in `HANDOVER.md`); `D:\FH6\dashes\bosch_ddu\masters\` holds runtime copies from the branches | Drive unverified; D: yes |
| Runtime assets | [assets/clusters/bosch_ddu/](../../../../../assets/clusters/bosch_ddu/ASSETS.md): `housing_0..2.png` and `ASSETS.md` | yes |
| Ledger rows | the folder's `ASSETS.md`; `assets/ASSETS.md` lines 783 to 786 | yes |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md), row `BoschDdu` | yes |
| Goldens | `tests/golden/images/BoschDdu_01_idle.png` to `_04_drift_braking.png` (made on the card, see TASK.md) | yes |
| Handover shots | `docs/handover-shots/cluster-bosch_ddu-*.png` (8 files) | yes |
| Renders | `mockups/BoschDdu/` (gitignored); `D:\FH6\dashes\bosch_ddu\renders\`; audit renders `D:\FH6\audit\2026-12-01\renders\BoschDdu\` | yes |
| Board exports | `D:\FH6\dashes\bosch_ddu\boards\` | empty |
| Race page work | branch `claude/project-thread-dz8c6d`, draft PR #47, worktree `%USERPROFILE%\Documents\Dash_Tools\wt\bosch_race` (`race.rs`, `common/lap.rs`, race goldens, handover section "Race page (2026-11-28)") | on the branch only |
| FH6 drive folder | `D:\FH6\dashes\bosch_ddu\` with `research\`, `boards\`, `masters\`, `renders\`, `review\` | yes |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport is number 1 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
