# TreadSeismograph: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `TreadSeismograph`, `tread_seismograph` (`ClusterTheme::TreadSeismograph`) |
| Build #, catalog row | 63, catalog row 42 |
| Category, shelf | Apple Vision, shelf 8 of 8 |
| Family | ADAS & HUD, spec [adas-hud.md](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`: no real car; `RESEARCH.md` names the benchmark, the Göttingen record of the 1906 San Francisco earthquake on Wiechert's astatic horizontal seismograph (smoked paper), with the helicorder and Babbage's dynamometer car as hardware references |
| Views | cockpit + hood |
| Pattern-setter | no (the ADAS & HUD pattern-setter is `TeslaAdas`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3D** (ADAS, HUD and AR; phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root `AGENTS.md` Agent 3D, for `TeslaAdas`: a frameless top zone (speed, gear pill, rev bar) over a 3D perspective road with low-speed singularity guards. This dash keeps the frameless top zone and the low chase camera, and replaces the road scene with four world-anchored strip-chart ribbons.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and Drive `tread_seismograph\references\` before Penpot; `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the pod strip strobes; the 1 px chassis footprint and the rpm scale are static and stay at or below 0.20 relative luminance; the ribbons are flat and still at idle.
- DESIGN_BAR §5: asset vetting at 1:1 (the soot ground at ≤3%), envelope 1440×560 and 1760×400, primary-source constants (Gillespie ch. 5, DGM10), extreme specs, lavapipe goldens.
- Family spec `adas-hud.md`: a state machine, not scenery; one saturated hue for what is in the path, red only for imminent action; honesty rule: anything modelled is labelled as such.
- Target `concept`: one benchmark (the Göttingen 1906 record); the thread searches the web first.
- Apple Vision category, "A render must show": content at two or more real depths, which parallax proves, or graphics fixed to the world; spatial, not frosted. Category note: the four road ribbons are graphics anchored in the world behind the car; no glass panes.
- The glass rule binds the one glass part, the puddle segment: clear `fh6_kit::OpticalGlass` (water n 1.333), the brief's "fresnel rim" is the computed Fresnel, never a painted band.
- "Real geometry and maths" row: the quarter-car model, m_s z_s″ = −k_s(z_s − z_u) − c_s(z_s′ − z_u′) and its unsprung partner; one sample per 0.5 m with a peak hold; 300 kg sprung, 40 kg unsprung, 25 and 200 kN/m give modes at 1.369 Hz and 11.947 Hz; 256 samples cover 128 m.
- Pre-research corrections that win over the brief: the maths row, category note and Risk line are out of date; the real per-wheel fields (decoded since main `60c99c9`) drive the traces, and the quarter-car model is only the `MODEL` fallback and test oracle (exact 1.36865 and 11.94657 Hz). Puddle is a flag, not a depth; tyre slip angle is normalised, not an angle. CATALOG's "pure professional" line (CATALOG.md, "Glass, and the two glass categories") wrongly calls TreadSeismograph a Motorsport-category dash; it is Apple Vision, and the lead decides whether the Motorsport trait still applies.
- The Psychedelic/Abstract colour law does not apply.
- Brief's Risk line: four busy traces could steal attention from gear and speed. Clamp amplitude at 40 px, 2 px hairlines at alpha ≤140, never bloom the tracks, fade them over the last 40% of their length; flat and still at idle. GPU under 0.05 ms (about 2k vertices rewritten in place).

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its category, Apple Vision ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), `VisionSpatialGlass`, 2026-11-28): on the Penpot boards, "This is on path to being insane holy! Love this how it's going"; on a flat outline sheet, "This is ass". On the category's CarPlay dash (CATALOG.md, `CarplayIsland` brief, 2026-11-28): "apple vision style, carplay inspired".

On its family, ADAS & HUD: none recorded.

On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories". On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every dash (tjx-verdicts.md): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- A flat outline sheet ("This is ass", tjx-verdicts): the ribbons must sit at depth behind the car in the low chase view, scratched into a rendered soot ground, with rendered stylus pods.
- A glowing trail: ribbons never glow, never bloom, never bend with yaw (that is `Lightpainter`).
- Fake data: no synthesised road, no drawn rumble pitch implied as real (the teeth are a drawing convention at the chart's limit), no puddle "depth"; the quarter-car fallback is labelled `MODEL`.
- A lit navy road surface, 1990s flat-shaded boxes (family "Is not").
- Four busy traces outshining gear and speed.
- Its siblings (RESEARCH.md §1): `Lightpainter` (one glowing world-path trail), `GeodesicWell` (a grid surface bent by G), `ArNavWayfinder` (navigation on a predicted road). At thumbnail size this dash reads as four parallel seismograph lines.
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: the repeated skeleton, bare type on black, large empty black areas, formless grey unlit lamps.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- Signature moment "The kerb strike" in `mockups/TreadSeismograph/`: only the touched wheels' ribbons burst into teeth (abrupt onset, taper, inkMuted, no glow) and scroll back at road speed; wheelspin widens the driven ribbons into caution bands; lock-up turns the front pair into warning dashes; at the shift rpm every pod takes the shift colour; at the limiter only the pods strobe and the rpm trace runs flat at its right stop.
- Gear change: the time-mark lift, a one-bin gap across all four ribbons at the shift (RESEARCH.md §7), or the option the board picks.
- Both views with the low chase camera, inside 1440×560 and 1760×400, the 40 px clip in each view's own scale.
- Unit tests assert, without a GPU: undamped modes 1.36865 and 11.94657 Hz (±1e-4); at c_s 1,500 N s/m, ζ 0.2310 and 0.2599, f_d 1.3506 and 11.3740 Hz (±1e-3); 256 × 0.5 m = 128 m; the bin peak hold and fill between sparse packets; the airborne gap rule.
- Recognisable parts: a 1 px chassis footprint, four ribbons running back from the contact patches, ten 48×14 px stylus pods at y −292 filling outside-in, gear centre (Saira Condensed 800, cap 170), speed left (Saira Light, cap 112), a horizontal rpm scale with a stylus head and a 1.5 s trace scrolling up.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\tread_seismograph\references\` with `SOURCES.md`; R1 and R8 have direct URLs (RESEARCH.md §2) | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved; R13 is reference only, never traced |
| Penpot page | `07 · TreadSeismograph` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Masters | `D:\FH6\dashes\tread_seismograph\masters\` (Drive as fallback) | empty |
| Runtime assets | `assets/clusters/tread_seismograph/` with its `ASSETS.md` | none (folder does not exist) |
| Recipe | `tools/asset-forge/src/recipes/tread_seismograph.rs` | registered, empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed`; RESEARCH.md §5 lists the fields it must grow to |
| Goldens | `tests/golden/images/TreadSeismograph_*.png` | 8 scaffold goldens (4 cockpit, 4 hood) |
| Handover shots | `docs/handover-shots/cluster-tread_seismograph-*` | none |
| Renders | `mockups/TreadSeismograph/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\tread_seismograph\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 8 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
