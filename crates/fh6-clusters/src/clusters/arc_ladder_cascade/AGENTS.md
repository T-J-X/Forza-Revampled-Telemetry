# ArcLadderCascade: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every value below, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `ArcLadderCascade`, `arc_ladder_cascade` |
| Build #, catalog row | 71, row 44 |
| Category, shelf | Sci-Fi, shelf 8 (`catalog.rs`) |
| Family | Sci-Fi (FUI / film dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car; one benchmark object in `RESEARCH.md`. The pre-research named the ten-stage Marx generator photographed firing at Maker Faire 2009 (Commons "Zap!.jpg", CC BY 2.0) |
| Views | cockpit only |
| Pattern-setter | no (the family's is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (sci-fi by the phase 7 mapping). Root AGENTS.md's 3C mandate is the VFD dialect of `RetroCyber` and `SynthwaveOutrun`; this dash speaks the family's FUI dialect (hairlines, procedural geometry, three-term neon) and takes none of the VFD parts. The 3C director owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five shipped goldens (`RetroCyber` for the family), this dash's references and the reuse gate before drawing.
- DESIGN_BAR §4: only the 15-pod crown strip strobes; the gaps hold a steady corona at the limiter; the log hides for EVs, which have no gear edges (RESEARCH.md §6); hairline plates and insulators stay under 0.20 relative luminance as static parts.
- DESIGN_BAR §5: DGM10 (RC ladder values and erection timing checked against Kuffel, Zaengl and Kuffel and Bluhm, which the pre-research did not read), DGM11 (shift-log window on low-revving cars), DGM14 (OSD close never replays a cascade), lavapipe goldens.
- Family spec (FUI dialect): one graphic language, rationed greeble, glitch only as an event (a missed shift may trigger it, never on the gear), the screen as a three-state machine, the sector boot; no hue-coded bargraphs; no glow on ranks 4 and 5 (the shift log is unglowing).
- Sci-Fi "A render must show" (CATALOG Categories): a piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance.
- Real geometry and maths row (CATALOG, Sci-Fi): the Marx generator and its RC charging ladder; V_out = n V₀; C dV_k/dt = (V_(k−1) − 2V_k + V_(k+1)) ÷ R. Tests: twelve stages of 100 nF at 50 kV erect to 600 kV and hold 1,500 J.
- Pre-research corrections (CATALOG brief; they win): R is the loop resistance per section (both rails); "1.1 k² RC" holds only to stage 5, and stage 12 of a 12-stage open-ended ladder is half charged at 59.0 RC, not 158.4; `car_profiles.json` has no shift rpm, so the log measures each upshift against `Signals.shift_rpm` (engine max rpm × the OSD's `ShiftPointPct`, tokens default 0.97).
- Brief's Risk line: spark arcs are flashes, so one 50 ms cascade per upshift, 2 px cores, under 3,000 px² of total arc area; reduced-flash mode swaps them for a 150 ms charge drain; the 260 px horseshoe keeps 90 px clear of the gear cap; about 0.1 ms with bloom on the charge, gear and strip only.
- Flash and telemetry (CATALOG): only the strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode; cascades no closer than 333 ms (RESEARCH.md §6); clutch and torque are decoded with offsets confirmed at check C, not verified in the real game; the kV readout is labelled `MODEL`.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread exists). No verdict is recorded on the Sci-Fi category or family.

On its target and every dash:
- 2026-11-28, CATALOG.md "Target": "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-11-27, CLUSTER_PROMPT.md step 5: "2027 future not anything less".
- 2026-11-23, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- Repeated flashing: the cascade is once per upshift and the limiter cue is a steady corona, never an arc.
- A flat framed rectangle, rainbow bargraphs, cyan-magenta-yellow at equal weight (family "Is not").
- Ornamental glow and boxes of numbers (tjx-verdicts, "What separates the two"): the charge front must read as the real diffusion profile, soft along the ladder.
- Procedural-only hardware, "straight factory": the gap balls and insulators are rendered parts.
- Its siblings (RESEARCH.md §9 item 9): `SolarisWarpCore` (two straight columns ringed by hoops), `NeuralCyberSynapse` (a branching tree), `AeroPlasmaBlade` (a glowing V), `EvaBioSync` (a monitor with hexagon cells); outside the category, `RattrapanteSector` also checks each upshift against the shift rpm, as a split hand and a dot group on a dial. This dash's log is a straight, time-ordered row of twelve impulse marks against one horizontal shift line, unglowing, with no dial, no dots and no hands.
- The audit's findings across concept dashes (`D:\FH6\audit\2026-12-01\findings.md`): the repeated skeleton of a centre gear lens, plain speed text, a bead row and a wordmark; bare type on black; large empty black areas; grey unlit beads with no form. The audit has no section for this dash.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar, the cascade on upshift: the charged stages fire through the gaps into the gear electrode as 2 px arcs, 50 ms in all, once per shift; the ladder then recharges along the real transient from the new rpm; the log gains a tick that says how close the shift was to the target (go within 150 rpm, caution if early, warning at the limiter); at the limiter only the strip strobes and the gaps hold a steady corona in the shift colour.
- Its unit tests assert (RESEARCH.md §4): 600 kV, 125 J per stage, 1,500 J, erected capacitance 8.333 nF; the 12-stage half-charge times 1.118, 4.419, 9.914, 17.569, 26.693, 35.437, 42.719, 48.463, 52.836, 55.992, 58.040, 59.047 RC; the slowest mode τ₁ = 63.409 RC; the continuum coefficient 1.0991; the rpm thresholds f_k of §4.4 for the chosen time map.
- Recognisable parts: twelve capacitor stages of two 1 px plates with a spark gap in a 220° horseshoe of radius 260 over the gear; the Saira Condensed 800 gear (cap 210) at the discharge electrode with a 1 px polished sphere rim; the straight 36 px 15-pod crown strip; speed right of the horseshoe foot; the unglowing shift-timing log.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md); copy in `D:\FH6\dashes\arc_ladder_cascade\research\` | written by pre-research, 2026-11-28 |
| Brief copy | [spec.md](spec.md) | the catalog wins where they differ |
| Sources | Drive `arc_ladder_cascade\references\` with `SOURCES.md` (link in RESEARCH.md §2) | Drive not mounted on 2026-12-01: contents unverified |
| Reference photos | 13 entries in RESEARCH.md §2 (Commons direct URLs for 1 to 10); not viewed by the pre-research | none saved locally |
| Penpot page | `07 · ArcLadderCascade` in the master file | not created |
| 4K masters | `D:\FH6\dashes\arc_ladder_cascade\masters\` (Google Drive as fallback) | empty |
| Runtime assets | `assets/clusters/arc_ladder_cascade/` | does not exist; no pre-build kit |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [recipes/arc_ladder_cascade.rs](../../../../../tools/asset-forge/src/recipes/arc_ladder_cascade.rs) | empty stub |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | [ArcLadderCascade_01_idle.png](../../../../../tests/golden/images/ArcLadderCascade_01_idle.png) and `_02` to `_04` | four scaffold goldens |
| Renders | `mockups/ArcLadderCascade/` (gitignored); `docs/handover-shots/cluster-arc_ladder_cascade-*` | none; `D:\FH6\dashes\arc_ladder_cascade\renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\arc_ladder_cascade\boards\` | empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Sci-Fi follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
