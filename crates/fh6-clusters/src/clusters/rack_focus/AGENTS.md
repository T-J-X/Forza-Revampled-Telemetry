# RackFocus: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `RackFocus`, `rack_focus` (`ClusterTheme::RackFocus`) |
| Build #, catalog row | 58, catalog row 38 |
| Category, shelf | Motorsport, shelf 8 of 8 (last in the Motorsport shelf) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md) |
| Target | `concept`: no real car; the idea comes from the brief and the Motorsport category, and `RESEARCH.md` names one real benchmark (a Cooke S4/i 50 mm cine prime at T2 performing a rack focus) |
| Views | cockpit + hood |
| Pattern-setter | no (the Race Dash pattern-setter is `BoschDdu`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3B** (classic analog, horology, GT7 and motorsport; the phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md) maps the Race Dash family there). Root `AGENTS.md` Agent 3B is the GT7 telemetry director; for the family pattern-setter `BoschDdu` it asks for a sharp LED rev-limiter strobe and deep carbon specular bevels. This dash keeps that discipline and drops the housing: its depth is optical, not machined.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and the Drive `rack_focus\references\` before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: the pod strip follows real shift-light logic (0 ms attack, outside-in, strobe on the strip's own clock); the laps tile falls back cleanly in free roam (no `---`); the 1 px rim and 18/255 crescent stay at or below 0.20 relative luminance as static parts.
- DESIGN_BAR §5: asset vetting at 1:1, envelope (1440×560 cockpit, 1760×400 hood), 4-digit power, square emblems, parked/dimmed GPU cost, gear `10`, lavapipe goldens.
- Family spec `race-dash.md`: honest race display, every lamp with a threshold, a priority and a real source; warnings outrank shift lights; `race` (Saira Condensed) for values, `text` labels; colour only by exception. This dash departs from the family's machined housing by brief: the slab is implied by its rim alone.
- Target `concept`: one benchmark named in `RESEARCH.md` (the Cooke S4/i rack); the thread searches the web first and may name a better target.
- Motorsport category, "A render must show": exact data on a strict grid in tabular figures, shift lights that behave like real hardware, nothing decorative.
- The "pure professional" asset rule (CATALOG, "Glass, and the two glass categories"): no ornamental glow or sci-fi effects; ComfyUI and Blender serve material realism only.
- "Real geometry and maths" row (CATALOG): thin-lens defocus, blur circle c = f² ÷ (N(s_f − f)) · |s − s_f| ÷ s, σ = c ÷ 4; 50 mm at f/2 focused at 5 m blurs an object at 2.5 m to 0.2525 mm. The unit tests assert it without a GPU.
- Pre-research corrections that win over the brief (CATALOG brief, "Checked by pre-research"): 13 taps at quarter resolution, not 9 at half; plane 1 blurs half as much as plane 2; the mechanism is an iris pull; scale 0.99, not 0.97; dim to 70%, not 35%; TC/ABS lamps become SPIN/LOCK labelled `MODEL`; the family's TC threshold 0.15 should be about 1.0 in FH6's normalised slip.
- The glass rule and the Psychedelic/Abstract colour law do not apply (Race Dash family, Motorsport category).
- Brief's Risk line: data vanishing when wanted (mid-corner tyre temps) and the focus change itself drawing the eye. User thresholds in the OSD, critical alarms exempt, at most one transition per 1.2 s, ranks 1–3 never touched. Hood: the slab widens to 1760×400 and the plane 2 tiles move to the wings.

## TJX's words

On this dash: none recorded (tjx-verdicts names no verdict on it; it has no thread).

On its category, Motorsport (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), all on `Gt7HoodPro`, 2026-11-28):
- Loved: "i like what you made"; on the lit LED run: "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- Rejected, on the old gear pod: "shit".

On the Race Dash benchmark (CLUSTER_PROMPT.md, Asset rules, no date given there): the Gran Turismo 7 in-car multi-function meter is "an insane example".

On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories".

On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every dash (tjx-verdicts.md): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); on procedural-only previews (2026-11-23): "force it to use blender and comfyui, we want the best not subpar".

## What it must never look like

- Procedural only. The brief says "procedural only"; TJX rejected procedural-only dashes as "straight factory" (tjx-verdicts, 2026-11-23). The slab, rim and pods need bespoke ComfyUI and Blender assets (RESEARCH.md §8).
- The old `Gt7HoodPro`: cyan swept ribbons, a glass gear pod, diamond lights (rejected).
- A wireframe of outlined tiles, iOS-button pods, permanent decorative alarm lamps, five saturated hues at the limiter (race-dash.md, "Is not").
- Depth made with plates or boxes. Depth is parallax, a dimming step and defocus only.
- Plane 2 so soft or dim that the tyre temperatures vanish mid-corner (RESEARCH.md §4: at 35% a 5 px numeral falls to 8.6% of its sharp luminance).
- A rack that pops into peripheral vision: no 0.97 scale (21 px corner motion), no more than one transition per 1.2 s.
- Lamps named TC or ABS: FH6 sends no assist state.
- Its siblings (RESEARCH.md §9): `SimPitWall` owns the friction circle and the analysis table; `Gt7ModularTripod` owns translucent panels and thin lines; `BoschDdu` owns the arched display and the machined housing. RackFocus must not grow a G-envelope or panels; Δ best lives inside a tile, never as a row.
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines still apply as warnings: one repeated skeleton (gear lens in the middle, plain speed text, a row of beads, a wordmark), bare type on black with no instrument round it, large empty black areas, and unlit shift lights as grey beads with no form.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": on a freshly fetched `origin/main`, this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment works in `mockups/RackFocus/sequence/`: at combined G ≥ 0.85 g or brake ≥ 0.35 plane 2 racks out (σ 0 → 8 px on the iris-pull model, emphasized decelerate), plane 1 follows at half, gear, speed and pods stay sharp, lit alarms stay sharp; release below 0.5 g and brake below 0.35 for 400 ms, never before 1.2 s; rack back in on exit.
- Gear change: the outgoing glyph defocuses as it leaves; the incoming glyph is never blurred.
- Both views exist: cockpit (slab 1400×500) and hood (slab 1760×400, tiles on the wings).
- Unit tests assert, without a GPU: c(50 mm, f/2, 5 m, 2.5 m) = 0.2525 mm; σ = c/4; σ0 = 0, σ1 = 4.00, σ2 = 8.00 px at full rack and 2.00, 4.00 at half; parallax ÷ blur diameter = t/A; breathing 1.0 m against 1.2 m = 1.0088; the rack state machine thresholds above.
- Recognisable parts: no frame, a 1 px `light`-driven top rim and an 18/255 crescent, 10 slim 34 px pods, the `race` 800 gear at cap 250, speed at cap 112, the 60-segment bar with per-car numerals, corner-ticked tiles (laps, tyres, G-ball, inputs), SPIN/LOCK/FUEL/LIM/TYRE lamps.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; the dash thread checks and extends it |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\rack_focus\references\` with `SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (the Drive app was not mounted); RESEARCH.md says no image bytes were saved |
| Penpot page | `07 · RackFocus` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Masters | `D:\FH6\dashes\rack_focus\masters\` (Drive as fallback) | empty |
| Runtime assets | `assets/clusters/rack_focus/` with its `ASSETS.md` | none (folder does not exist) |
| Recipe | `tools/asset-forge/src/recipes/rack_focus.rs` | registered, empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none name `rack_focus` |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/RackFocus_*.png` | 8 scaffold goldens (4 cockpit, 4 hood) |
| Handover shots | `docs/handover-shots/cluster-rack_focus-*` | none |
| Renders | `mockups/RackFocus/` (gitignored) | none on `main` |
| FH6 drive | `D:\FH6\dashes\rack_focus\` with `boards\`, `masters\`, `renders\` | `boards\` and `masters\` empty; no `research\` folder; `renders\exciting-napier-8fa678\RackFocus\` holds a `preview-export` set dated 2026-11-22 (states, crops, 60-frame sequence, `index.html`) from the scaffold era |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport is number 1 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
