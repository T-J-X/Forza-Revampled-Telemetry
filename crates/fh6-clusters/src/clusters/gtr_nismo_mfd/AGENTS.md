# GtrNismoMfd: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the measured parts, the departures and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `GtrNismoMfd`, `gtr_nismo_mfd` |
| Build #, catalog row | 30, row 58 |
| Category, shelf | Retro, shelf 6 (`catalog.rs`) |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired`: it keeps named, measured parts of the Nissan GT-R (R35) combination meter and its Multi Function Meter, and lists every departure with its reason (RESEARCH.md section 1, "Parts kept" and section 9); the game cars are the 2020 and 2024 GT-R NISMO |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560) |
| Pattern-setter | no (the family's is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` still describes four slots of 250 × 200; the catalog brief has six slots of 240 × 150. The catalog wins.

## Who leads

Design Council **3B** leads (family Modern Digital 2027, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`: classic analog and horology, plus GT7 and motorsport). Root AGENTS.md's 3B section names `PorscheAnalog` for "crisp 992 GT3 Weissach dial ticks, an illuminated needle hub and a sequential shift ring": the same craft of rendered dials applies here, under the Retro rule.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §3, the Retro rule: faithful, realistic period hardware (real faces, printed scales, needles with hubs and shadows, glass reflections, the display technology as it really lit) through optics.md, Blender and ComfyUI; OSD `config.extra` keys for the needle colour, the backlight or display colour and the dial face colour, listed in `spec.md`, `mod.rs` and `HANDOVER.md`; gear, speed and shift lights readable in every choice.
- DESIGN_BAR §4: the lamp row follows the real upshift logic (AUTO: yellow about 700 rpm before the red zone, red just before it; MANUAL: green from about 500 rpm before the set point); only the lamp row strobes; static rings at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet `carbon_twill_surround` and `tach_ring_460` at 1:1, prompt ComfyUI for raw material only (never "gauge" or "dial"), render a 3× macro of the ring and hub, measure GPU parked too, keep goldens on lavapipe in WSL.
- The Retro category line: a render must show "One named instrument or display technology of its era, drawn as that technology really looks: realistic old-school meters faithful to the real period hardware, never stylised UI".
- The target rule (CATALOG, "Target"): an `inspired` dash keeps the named parts measured from the real display and departs on purpose, each departure with its reason.
- The family spec: the scale belongs to the car (mapped to its shift rpm); no red for structure outside the AMG dashes (the NISMO red chapter is a face print: the handover notes it, RESEARCH.md section 9, item 6).
- No row in "Real geometry and maths"; its mappings (tach angle, boost arc, thresholds) are in RESEARCH.md section 4.
- The brief's Risk line: the gear at the dial's upper right is off the centreline (either large and bright enough to win the glance, or moved to the centre with the reason in the handover); every gauge on the same 240 × 150 grid, none blooms; the real graphics from manuals and frames, not memory; about 0.22 ms.
- The asset rule (CLUSTER_PROMPT, "Asset rules"): one bespoke ComfyUI and one bespoke Blender asset, visibly used as rendered hardware.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread has run). The catalog brief records the request it was made from: TJX, 2026-11-28, Skyline and Nismo twists, "some retro and some modern".

On the Retro category:
- TJX, 2026-11-28 10:53, on the `SkylineR34Mfd` research (CATALOG, "Retro wish"): "Yes these old school ones that look realistic is what I'm looking for", "Retro".
- TJX, 2026-11-28 10:55 (CATALOG, "Retro wish"): "Yes and you can change for example needle color etc".
- TJX, 2026-12-01, on the merged `PorscheAnalog` (`D:\FH6\audit\2026-12-01\findings.md`): "amater hour".

On the Modern Digital family's pattern-setter `Gt7HoodPro` ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- On the rebuilt "Bonnet Line" (2026-11-28): "i like what you made"; on the lit LED run: "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- On the old `Gt7HoodPro` (date not given in the source): "shit".

On every dash:
- TJX, 2026-11-23, on early procedural-only previews (tjx-verdicts.md): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- Flat or stylised UI posing as retro, or faint textures on vector shapes: the tach, its ring and the pods must read as rendered hardware in the full frame.
- The merged `PorscheAnalog` that TJX called "amater hour", and the old `Gt7HoodPro` (cyan swept ribbons, a glass gear pod, diamond lights) that TJX called "shit".
- A free page of mismatched widgets: six slots on one grid and one light, drawn in the real MFM styles (needle-less filled arcs, 20 s line graphs, vertical bars, digital values), not horizontal bars.
- A three-dial cluster: the real one has five instruments (speedometer, tach, separate round gear pod, fuel, coolant).
- `SkylineR34Mfd`'s language: black faces with italic numerals, a navy MFD with green flat bars, cyan tiles (RESEARCH.md, "How it differs"). This dash is upright bold numerals, a carbon tach in a toothed ring lit blue at the roots, amber needles, blue LCD windows. It must also not be mistaken for `ZNismoSport` or `Gt7ModularTripod` at thumbnail size.
- Gauges for data the packet does not carry (oil and water temperatures and pressures, torque split, fuel flow): they are dropped and replaced (RESEARCH.md section 5).

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/GtrNismoMfd/sequence/`: the custom page (six slots the driver fills in the OSD, `GtrNismoMfdSlot1` to `GtrNismoMfdSlot6`, sharing one light and one grid); at the shift rpm the tach ring takes a steady `shift` colour and the gear window's frame lights; on the limiter only the lamp row strobes; on an upshift the gear changes at once with a 1.12 → 1.0 entry (or the LCD segment change the research recommends).
- The Retro OSD keys exist and are documented: needle, face, backlight (RESEARCH.md section 9, item 8 proposes `GtrNismoMfdNeedle`, `GtrNismoMfdFace`, `GtrNismoMfdBacklight` and more).
- Its unit tests assert, without a GPU, RESEARCH.md section 4: θ = −133° + 231° × rpm ÷ max_rpm; boost −2 psi → −0.141 kgf/cm² (−15.6°), 5.6 psi → 0.394 (+29.1°), 16 psi → 1.125 (+83.3°); the upshift thresholds scaled to the car; torque 619.7 N·m from 441.3 kW at 6,800 rpm.
- Recognisable parts kept: the toothed carbon tach with blue-lit tooth roots and a machined ring about 26 px wide at Ø460, amber needles over black hubs, the blue LCD quadrant with digital speed, the round blue gear pod at the upper right, the three-colour upshift logic, the MFM's palette grammar.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written (pre-research, 2026-11-28) |
| Sources | Drive [`gtr_nismo_mfd\references\`](https://drive.google.com/drive/folders/1LMb4_yYfLh6wlFjzcu_Tjy7EOZKLIzmi) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\gtr_nismo_mfd\references\` | 14 images (`ref_01_01_us2024_cluster_lit.jpg` to `ref_14_14_8inch_display_gtr.jpg`) with `SOURCES.md` and `FETCHED.md`; a sharp NISMO tach close-up is still missing |
| Penpot page | `07 · GtrNismoMfd` in the master file | not created; no page or board ID recorded |
| Masters | `D:\FH6\dashes\gtr_nismo_mfd\masters\` | a `prebuild-worktree\computed\` folder holds `aluminium_fresnel_lut` and `antiglare_matte_grain` masters; not on `main`, no bespoke masters yet |
| Runtime assets | [`assets/clusters/gtr_nismo_mfd/prebuild/`](../../../../../assets/clusters/gtr_nismo_mfd/prebuild/manifest.json) | pre-build kit: `README.md`, `manifest.json`, `sheet.png`, sprites `tach_ring_460_0.png` to `_2.png`; the manifest also lists the `carbon_twill_surround` swatch |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | six rows for the prebuild files; no folder `ASSETS.md` yet |
| Recipe | [`tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`](../../../../../tools/asset-forge/src/recipes/gtr_nismo_mfd.rs) | registered, empty (11 lines) |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/GtrNismoMfd_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `mockups/GtrNismoMfd/` (gitignored); `D:\FH6\dashes\gtr_nismo_mfd\renders\goldens-main\` | no dash render yet; the D: folder holds copies of the four scaffold goldens |
| FH6 drive | `D:\FH6\dashes\gtr_nismo_mfd\` with `research\`, `boards\`, `masters\`, `renders\`, `references\` | `research\` holds copies of `RESEARCH.md`, `README.md` and `spec.md`; `boards\` is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Retro follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
