# F35HelmetHmd: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the facts, the mappings and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `F35HelmetHmd`, `f35_helmet_hmd` |
| Build #, catalog row | 28, row 18 |
| Category, shelf | Sci-Fi, shelf 3 (`catalog.rs`) |
| Family | ADAS & HUD, spec [adas-hud.md](../../../../../docs/design/families/adas-hud.md) (moved here from Sci-Fi on 2026-11-21: it shares the flight-path marker, boresight and horizon) |
| Target | `recreation`: it rebuilds the "virtual HUD" page of the F-35 Gen III Helmet Mounted Display as closely as the public sources allow; step 1 produces the feature inventory (RESEARCH.md R1 to R10, C1 to C8) and lists every deliberate change |
| Views | cockpit (anchor (1920, 1835), envelope 1440 × 560) and hood (anchor (1920, 1760), envelope 1760 × 400) |
| Pattern-setter | no (the family's is `TeslaAdas`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` is a copy of the brief; where the two differ, the catalog wins.

## Who leads

Design Council **3D** leads (family ADAS & HUD, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`). Root AGENTS.md describes 3D as the "Tesla FSD 3D Multi-Car ADAS & Vector Visualisation Director", with a background in autonomous-vehicle visualisation; its written mandate covers `TeslaAdas`, so this dash takes the family's HUD grammar: thin monochrome strokes, a boresight and a flight-path marker whose gap reads without numbers.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the two pieces beside the gear's box strobe (10 Hz, 50% duty, each at most 42 px with its glow; Lead · Design, 2026-12-22, `RESEARCH.md` 11.13); the `SHIFT` and `LIMIT` cues are steady; static strokes (scale ticks, boxes, brackets) stay at or under 0.20 relative luminance, and print holds one constant 0.40 after the Air & Space photo (ruling A).
- DESIGN_BAR §5: measure GPU in both views and in the parked state, keep goldens on lavapipe in WSL, check the hood envelope (1760 × 400) and the 4-digit fit.
- The target rule (CATALOG, "Target"): a `recreation` rebuilds its real display; the order of authority puts the real display first, then the brief, then the family spec, then the category.
- The Sci-Fi category line: a render must show "A piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance." The category note: the real helmet and head-up display conventions lead; the Sci-Fi category adds no film styling.
- The family spec: HUD members follow collimated aviation symbology; the honesty rule (no map, route or traffic data presented as sensor data).
- No row in "Real geometry and maths"; the mappings are kinematics only (RESEARCH.md sections 4 and 5).
- The brief's Risk line: ladder at alpha 140 with only ±2 rungs, no halo below rank 3, exaggerated and sprung roll and pitch with the baseline removed, the hue lifted to OKLCH L ≥ 0.80 so the gear passes 7:1, only generic HUD conventions, never an exact copy of a real aircraft's format; hood: tapes (boxes) at ±560 and a 760 × 150 attitude window; under 0.06 ms.
- Pre-research corrections that win over the brief: boxes, not tapes (Lockheed's published view, R4 and R5); the flight-path marker cages at the window edge (about ±20°), not ±35°.
- The asset rule (CLUSTER_PROMPT, "Asset rules"): one bespoke ComfyUI and one bespoke Blender asset, visibly used; RESEARCH.md section 8 offers three gaps for a stroke display and leaves open how the rule applies.

## TJX's words

TJX has given no verdict on this dash, on the ADAS & HUD family or on the Sci-Fi category (`tjx-verdicts.md` names none of them; no thread has run). RESEARCH.md section 9, D8 carries over "TJS's 'change needle colour' idea" to the stroke colour, weight and halo.

On every dash:
- TJX, 2026-11-23, on early procedural-only previews ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-11-27 (CLUSTER_PROMPT step 5): "2027 future not anything less".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A filled green box or a full-canvas white wash: v1 drew both, and the brief bans them.
- The LCD helmet's green glow over the whole frame (RESEARCH.md R7): the dash recreates the OLED helmet, lit strokes only, true black elsewhere.
- A flat outline sheet of thin shapes with no hierarchy (tjx-verdicts, "This is ass"): the gear and the `SHIFT` box must win the glance, the ladder stays at alpha 140.
- A copy of a real aircraft's format, weapon symbology, or any maker or program mark (Lockheed, Collins, Elbit).
- Its sibling `WindshieldHud`: that dash keeps the civil-car AR grammar and no pitch ladder; this one owns the ladder, the boresight and the winged flight-path marker.
- Procedural-only work ("straight factory").

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/F35HelmetHmd/sequence/`: the rev line grows from both ends of the scale to the gear's box; at the shift rpm the four corner brackets close to a box round the gear and a boxed `SHIFT` lights steady under it; on the limiter the cue reads `LIMIT` and only the two pieces where the line meets the box strobe; in a drift the flight-path marker slides along the horizon line by β at 18 px/° (hood 14), caged at ±256 px; below 5 m/s the marker fades out over 120 ms.
- Both views exist and fit their envelopes; the hood shows ±1 rung in its 150 px window.
- Its unit tests assert, without a GPU, RESEARCH.md section 5: at 18 px/° (cockpit), β = 14.04° and 252.7 px at (5, 20) m/s; −6.84° and −123.2 px at (−3, 25); 45° and caged at 256 px at (10, 10); 18 px per real degree of pitch (hood 14); `#3CFF7A` at OKLCH L 0.879 and 15.8:1 on black.
- Recognisable parts of the real page: a boxed speed on the left and a boxed value on the right, a heading scale, a winged flight-path marker over a thin pitch ladder, positive rungs solid and negative dashed, all in one hue on nothing.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written (pre-research, 2026-11-28) |
| Sources | Drive [`f35_helmet_hmd\references\`](https://drive.google.com/drive/folders/1dm7hCqjKcMTlh98BuBOBtl-_U7sQOW93) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\f35_helmet_hmd\` | no `references\` folder; RESEARCH.md section 2 lists 14 images for the PC to fetch |
| Penpot page | `07 · F35HelmetHmd` in the master file | not created; no page or board ID recorded |
| Masters | `D:\FH6\dashes\f35_helmet_hmd\masters\` | a `prebuild-worktree\computed\` folder holds `hmd_stroke_glow_master.png` and `antiglare_matte_grain` masters (colour, height, normal); not on `main`, no bespoke masters yet |
| Runtime assets | `assets/clusters/f35_helmet_hmd/` | does not exist; no pre-build kit (procedural only by the brief) |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [`tools/asset-forge/src/recipes/f35_helmet_hmd.rs`](../../../../../tools/asset-forge/src/recipes/f35_helmet_hmd.rs) | registered, empty (11 lines) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/F35HelmetHmd_01_idle.png` to `_04_drift_braking.png` and `F35HelmetHmd_hood_01_idle.png` to `_04` | eight goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `mockups/F35HelmetHmd/` (gitignored); `D:\FH6\dashes\f35_helmet_hmd\renders\goldens-main\` | no dash render yet; the D: folder holds copies of the eight scaffold goldens |
| FH6 drive | `D:\FH6\dashes\f35_helmet_hmd\` with `research\`, `boards\`, `masters\`, `renders\` | `research\` holds copies of `RESEARCH.md`, `README.md` and `spec.md`; `boards\` is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Sci-Fi follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
