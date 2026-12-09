# SuminagashiMarble: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `SuminagashiMarble` (`suminagashi_marble`), `ClusterTheme::SuminagashiMarble` |
| Build # and catalog row | build #42, catalog row 62 |
| Category and shelf | Abstract, shelf 4 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md); the family's pattern-setter is `KineticLiquidMetal` |
| Target | `concept`: no real car. The idea comes from the brief and the Abstract category, and one real object is named as the benchmark. [RESEARCH.md](RESEARCH.md) §1 names a real Echizen suminagashi sheet (the Hiroba workshop sheet, R1), with the 12th-century Nishi Honganji pages as the historical anchor |
| Views | cockpit only |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

## Who leads

Design Council hat **3C** (the phase 7 mapping puts sci-fi, retro, synthwave and abstract under 3C; [phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's Agent 3C mandate is written for `RetroCyber` and `SynthwaveOutrun` (chamfered VFD bezel, chevron rev arc); this dash takes the hat and its ownership of the Penpot page, the signature moments and the design section of the closing review, not those VFD details.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): inspect the five shipped goldens, the Drive `suminagashi_marble\references\` folder and the reuse gate before the first Penpot shape.
- **DESIGN_BAR §4**: the ten lamps fill outside-in and are the only part that strobes; the lacquered rim, the three stones and every unlit part stay at or under 0.20 relative luminance in `visual-review static`.
- **DESIGN_BAR §5**: raw-material-only SDXL prompts for the lacquer, water and washi (KPR9); the 1240 × 330 tray inside the 1440 × 560 cockpit envelope (AHP11); parked and dimmed GPU cost (OOP9); Jaffer and Lu et al. as primary sources for the maps (DGM10); the figure tested across 4-cylinder, V8, V12, EV and diesel rev ranges and a sibling check (DGM11); the maths pre-flight charts in RESEARCH.md before code (DGM15); goldens on lavapipe in WSL only (DGM13).
- **Family spec**: the physics sits under the readouts, comes to rest when the input stops, and never crosses the gear glyph; numerals in Exo 2; `shift` is the family default `#FF5A1F`; near-white stays under 15% of lit pixels. RESEARCH.md §3 finds the family's `fluidSlosh` spring wrong for ink rings (real rings do not overshoot): use `snap` (critically damped).
- **Target `concept`**: one benchmark, named in RESEARCH.md; every web search comes first (CATALOG, "Target").
- **Abstract category, "A render must show"**: "One abstract figure that is an exact formula of what the car is doing: calm at steady input, alive when driven, clean on black. No texture draws it." Category note: each figure follows its row in "Real geometry and maths", and the colour law applies.
- **Maths row** (CATALOG, "Real geometry and maths"): the ink-drop map C + (P − C)·√(1 + r² ÷ ‖P − C‖²) and Jaffer's tine line z·u^s with u = 2^(−1 ÷ c). Tests assert ring k's edge at √(100² + k·90²) (134.5 px for k = 1, 301.7 px for k = 10), ring area π·90², Jacobian 1, each map with its inverse returning the point. Pre-research correction (wins over the row): the 12 px spacing holds only at rest; combing brings rings 9 and 10 under 12 px from 1.213 g, so cap the comb (RESEARCH.md §4.4 proposes z = 72·tanh(60g ÷ 72)).
- **Psychedelic and Abstract rules** (CATALOG): the figure is the named model, still at idle; the colour law lets ring hue change by ring age only, from a ramp baked from `primary`, `secondary` and `accent`; gear, speed and lamps stay on their roles and red stays reserved. Baked assets dress the surface (lacquer, water sheen, washi) and never draw the ink: each ring edge is a closed line of 192 points put through the maps on the CPU.
- **Flash and telemetry** (CATALOG): only the lamp strip strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; the shift point is `Signals.shift_rpm`; per-gear entry rpm is learned live.
- **Risk line** (brief): no two ring edges closer than 12 px at rest, soft bands rather than hairlines; the stones are black and still so the rings never read as a target; the gear passes the blur gate with ten rings on the water; the figure is rebuilt every frame from ring areas, revs and force, never from a stored picture; perf about 0.15 ms.

## TJX's words

TJX has given no verdict on this dash itself. On its category and target (each recorded in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md)):
- 2026-11-28, on adding the Abstract category: "eight brand-new dashes on top of these".
- 2026-11-28 (section "Psychedelic and Abstract"): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane"; "very complex geomatry on some".
- 2026-11-28 (section "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-11-28 10:55 (section "Retro", applied to this dash in spirit by RESEARCH.md §9): "Yes and you can change for example needle color etc".

On the Fluid / Generative family, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) records no verdict.

## What it must never look like

- **Procedural-only parts** (tjx-verdicts, rejected early previews of 2026-11-23: "force it to use blender and comfyui, we want the best not subpar"). The ink is geometry by rule, so the tray rim, the three stones and the water sheen must be rendered hardware and ComfyUI surfaces, kept dim, with the live ink on top.
- **The concept-dash skeleton** the 2026-12-01 audit found across concept dashes: a gear lens in the middle, speed as plain text on the right, a row of small beads above, a wordmark below, speed and G as bare type on black, grey unlit beads with no form. This brief's starting layout (gear stone centre, speed stone right, lamps above) sits close to it; the stones must be real objects and the lamps must carry form when unlit.
- **A target**: concentric rings round a numeral read as a target. The stones stay black and still and the ring spacing follows the equal-area law, thinning outward.
- **A sibling**: `CymaticResonanceField` (grains on Bessel nodal lines on a tilted chrome plate), `HopfFibration` (linked circles on a torus), `GoldenAngle` (seeds), `VisionPetals` (overlapping glass circles), `KineticLiquidMetal` (a still liquid surface). This dash's tells: a wide horizontal tray that cuts the rings top and bottom, equal-area rings that thin outward, and the V cusps of the comb.
- **Ebru**: thick size, many colours and combs are a different craft; combing here is a breath of force that relaxes with it, never a cumulative comb pattern.
- **Shimmer**: hairline ring edges on the OLED; edges are soft bands.
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment works from telemetry: one ring per gear; a drop grows at the stone with its area linear in the revs from the gear's entry rpm to the shift point; every ring on the water is pushed outward by the exact drop map; in sixth gear five full rings and one growing ring lie on the water; a downshift drains the newest ring on `snap`; lateral and longitudinal force comb the rings into a feather (lateral stroke first, then longitudinal), relaxing as the force does; steady revs and no force move nothing; on the limiter only the lamps strobe and the newest ring holds a steady `shift` colour.
- The unit tests assert, without a GPU, the values of RESEARCH.md §4.5: edges 134.54 and 301.66 px, gap 13.74 px, ring area π·90², Jacobians 1 within 10⁻⁶, round trips within 10⁻⁹ px, 30.0 px per g at s = 90, first tray-cut ring k = 3, minimum combed gap at least 12 px with the capped comb at 0, 1, 2 and 5 g, and the fixed stroke order.
- Recognisable at thumbnail size: the black water tray in its lacquered rim, three black stones, light ink rings on black.
- Cockpit view only. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 (pre-research); step 1 checks and extends it |
| Brief copy | [spec.md](spec.md) | copy of the catalog brief; the catalog wins |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\suminagashi_marble\references\` with `SOURCES.md` (link in the CATALOG "Pre-research" table) | listed in RESEARCH.md §2 (R1 to R15); the Drive copy was not mounted on 2026-12-01, so its contents are unverified |
| Penpot page | `07 · SuminagashiMarble` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; page and board IDs not recorded |
| 4K masters | `D:\FH6\dashes\suminagashi_marble\masters\` (Drive fallback) | empty |
| Pre-build kit | [assets/clusters/suminagashi_marble/prebuild/manifest.json](../../../../../assets/clusters/suminagashi_marble/prebuild/manifest.json) | `urushi_lacquer`, `still_water_sheen`, `washi_paper_fibre` (computed, 4096² masters) |
| Recipe | [suminagashi_marble.rs](../../../../../tools/asset-forge/src/recipes/suminagashi_marble.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows, the prebuild README, manifest and sheet; no per-dash `ASSETS.md` yet |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/SuminagashiMarble_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-suminagashi_marble-*` | none |
| Renders | `mockups/SuminagashiMarble/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\suminagashi_marble\` with `research\`, `boards\`, `masters\`, `renders\` | `renders\goldens-main\` holds copies of the four scaffold goldens; the other three folders are empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
