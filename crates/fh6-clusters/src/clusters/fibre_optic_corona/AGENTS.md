# FibreOpticCorona: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every value below, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `FibreOpticCorona`, `fibre_optic_corona` |
| Build #, catalog row | 69, row 33 |
| Category, shelf | Liquid Glass, shelf 8 (`catalog.rs`) |
| Family | Liquid Glass, spec [liquid-glass.md](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`: no real car; one benchmark object in `RESEARCH.md`. The pre-research named the 1970s fibre-optic table lamp, the Fantasia lamp, with the fused fibre-optic faceplate for rank 4 |
| Views | cockpit only |
| Pattern-setter | no (the family's is `LiquidGlass`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3A**, the Optical Glassmorphism director. Root AGENTS.md's 3A mandate binds this dash in full: clear synthetic sapphire (n_d 1.768, no frost) as real optical objects through `fh6_kit::OpticalGlass`; the light lives under the glass and the glass bends it; thin rims from one studio that swing with lateral G; optical maths in [optics.md](../../../../../docs/specs/optics.md); never a frosted or tinted panel, a painted rim, sheen or fresnel band, or a texture inside the glass.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five shipped goldens (`LiquidGlass` above all for refraction and dark-field rims), this dash's references and the reuse gate before drawing.
- DESIGN_BAR §4: only the 15-pod strip strobes; tips warm to the shift colour once and hold; unlit fibres and the faceplate grid are static parts at or under 0.20 relative luminance (the brief caps unlit fibres at 12%).
- DESIGN_BAR §5: DGM10 (NA, bend criterion and modal smear checked against Hecht and Senior, which the pre-research could not reach), DGM14, OOP rules for linear dimming, lavapipe goldens.
- The glass rule (CATALOG, "Glass, and the two glass categories"): the sapphire disc on the ferrule face is clear optical glass; its 1 px rim is the Fresnel rim of a real piece, never painted.
- Family spec: one piece per instrument with no backing panel; numerals where the lens tilts under 22°; a black core (alpha 0.92) under the numeral's glass; strip at most 42 px tall; gear Saira Condensed, speed Saira with tabular figures, labels Titillium Web 600 caps at least 22 px; all glass in one `LayerOptions::glass(0.0)` layer; the gear is the brightest thing.
- Liquid Glass asset rule (CLUSTER_PROMPT.md "Asset rules" and the family spec): the glass is maths, not PNGs; ComfyUI and Blender add environment, caustic and normal maps only, never a texture inside the glass.
- Liquid Glass "A render must show" (CATALOG Categories): clear glass that reads by how it bends and catches light; no frost, no flat tint, no painted rim.
- Real geometry and maths row: step-index fibres in a hexagonal faceplate; NA = √(n₁² − n₂²); H(k) = 3k(k − 1) + 1; a pulse along the true arc length of each Bézier fibre. Tests: n₁ 1.48 and n₂ 1.46 give NA 0.2425 and 14.03°; H = 1, 7, 19, 37, 61.
- Pre-research findings (CATALOG brief; they win): "600×260" are semi-axes (16.3 px tip pitch, against 8.1 px as full size); equal optical length is not reachable on an ellipse without loops, so use equal arrival time (T 120 ms); a lit end-glow shaft stays dark, so light along it is side glow and labelled `MODEL`; with 1.48/1.46, 60 of 96 fibres leak at their bends (need R ≥ 147 px), with PMMA none do, and the board picks the pair.
- Brief's Risk line: tip spacing at least 14 px, 2 px cores with SDF anti-aliasing, unlit fibres at most 12% luminance, lit fibres in primary only with white on the tips, the fibre texture rebaked only on a scale change; about 0.16 ms.
- Flash and telemetry (CATALOG): only the strip strobes; the 4000 px/s packet and the one-frame 60% tip flash are stylised intentional motion, dropped in reduced-flash mode.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread exists).

On its family (all from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- 2026-11-27, the `LiquidGlass` pilot direction: "exactly we want 2027 future not anything less just modern in all fairness".
- The first Liquid Glass render (flat-faced pills and a disc with thin rims; dated 2026-11-27 in CLUSTER_PROMPT.md step 5): "2027 future not anything less".
- A murky single-slab Liquid Glass (date not recorded there): "liquid ass".

On its target and every dash:
- 2026-11-28, CATALOG.md "Target": "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-11-23, tjx-verdicts.md: "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- One murky frosted slab ("liquid ass"), or flat-faced glass pills of today's phone widgets (tjx-verdicts, Rejected).
- A painted rim, sheen or fresnel band on the sapphire disc; a texture inside the glass.
- 96 hairlines that read as greeble or moiré on the WRGB panel (the brief's Risk); the rim pitch is 4.6 px over 210° of a 240 px ferrule, the worst spot (RESEARCH.md §4.4).
- Lit shafts that glow as bright as the tips (end-glow fibres are dark along their length), or a colour budget broken by lit fibres.
- Its siblings (RESEARCH.md §9 item 11): `LumenEtch` (one flat slab lit at etched graphics: no etched frost and no slab here), `LiquidGlass`, `VernierLoupe`, `SapphireMystery`, `ApertureNine`, `DichroicLouvre`. At thumbnail size this dash is a dark fan with a crown of bright points round one bright collar.
- The audit's findings across concept dashes (`D:\FH6\audit\2026-12-01\findings.md`): the repeated skeleton of a centre gear lens, plain speed text, a bead row and a wordmark; bare type on black; large empty black areas; grey unlit beads with no form. The audit has no section for this dash.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: fibres light in rpm order from the ferrule; on an upshift a packet runs out along every lit fibre and all tips reach 60% in the same frame; a downshift runs it inward onto the gear's sapphire disc; at the limiter only the pods strobe, the lit fibres hold steady and the tips warm to the shift colour; the lit faceplate cell follows the felt force and spreads to its six neighbours as grip goes.
- Its unit tests assert (RESEARCH.md §4.7): NA 0.2425 and 14.03° (full 28.07°); internal guided angle 9.430° and critical angle 80.570°; PMMA 1.49/1.40 NA 0.5100 and 30.66° if adopted; leak-free bend R/a ≥ 147.0 and ≥ 32.1; H = 1, 7, 19, 37, 61; modal smear 1.37% and 6.43%; pulse duration 120.3 ms for the 481.1 px fibre; tip pitch 16.28 px (semi-axes) against 8.14 px (full size); the five faceplate cell mappings of §4.6.
- Recognisable parts: 96 fibres from a polished ferrule to bead tips on a 210° elliptical arc, the gear on the 240 px sapphire ferrule face, the 15-pod strip above the arc apex, speed left of the ferrule, the 37-cell faceplate under it.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md); copy in `D:\FH6\dashes\fibre_optic_corona\research\` | written by pre-research, 2026-11-28 |
| Brief copy | [spec.md](spec.md) | the catalog wins where they differ |
| Sources | Drive `fibre_optic_corona\references\` with `SOURCES.md`, 13 entries (link in RESEARCH.md §2) | Drive not mounted on 2026-12-01: contents unverified |
| Reference photos | 13 entries in RESEARCH.md §2; the photos in entries 1 and 3 to 6 were not viewed by the pre-research | none saved locally |
| Penpot page | `07 · FibreOpticCorona` in the master file | not created |
| 4K masters | `D:\FH6\dashes\fibre_optic_corona\masters\` (Google Drive as fallback) | empty |
| Runtime assets | `assets/clusters/fibre_optic_corona/` | does not exist; no pre-build kit |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [recipes/fibre_optic_corona.rs](../../../../../tools/asset-forge/src/recipes/fibre_optic_corona.rs) | empty stub |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | [FibreOpticCorona_01_idle.png](../../../../../tests/golden/images/FibreOpticCorona_01_idle.png) and `_02` to `_04` | four scaffold goldens |
| Renders | `mockups/FibreOpticCorona/` (gitignored); `docs/handover-shots/cluster-fibre_optic_corona-*` | none; `D:\FH6\dashes\fibre_optic_corona\renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\fibre_optic_corona\boards\` | empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
