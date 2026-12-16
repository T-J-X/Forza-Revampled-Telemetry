# HopfFibration: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every value below, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `HopfFibration`, `hopf_fibration` |
| Build #, catalog row | 67, row 71 |
| Category, shelf | Abstract, shelf 7 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car; one benchmark object named in `RESEARCH.md`. The pre-research named Niles Johnson's raytraced image "Hopf Fibration.png" (Commons, CC BY 4.0) for the look, and Commons "Torus-vill-24.svg" for the geometry check |
| Views | cockpit only |
| Pattern-setter | no (the family's is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (abstract dashes fall under 3C in the phase 7 mapping). Root AGENTS.md's 3C mandate is written for `RetroCyber` and `SynthwaveOutrun` and does not bind this dash. The 3C director owns the Penpot page, the signature moments and the design section of the closing review (phase 7 `AGENTS.md`).

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five shipped goldens, this dash's references and the reuse gate before drawing.
- DESIGN_BAR §4: only the ten lamps strobe; the rim arc holds a steady `shift` colour; static parts at or under 0.20 relative luminance (the fixed rim ellipse and its numerals are static).
- DESIGN_BAR §5: DGM10 (every maths value checked against the sources of RESEARCH.md §10), DGM11 (rev ranges and siblings), DGM15 (pre-flight charts: per-car zoom, aliasing of thin far strands, GPU budget), lavapipe goldens.
- Family spec: the figure sits under the readouts and is still at idle; near-white under 15% of lit pixels.
- Target `concept`: one benchmark in `RESEARCH.md` (done; step 1 confirms it).
- Abstract "A render must show" (CATALOG Categories): one abstract figure that is an exact formula of what the car is doing, calm at steady input, alive when driven, clean on black; no texture draws it.
- Abstract colour law (CATALOG, "Psychedelic and Abstract"): ring hue may vary only for a model quantity (the base longitude φ, RESEARCH.md §5), from a ramp of primary, secondary and accent; red stays off the rings; the colour budget is measured outside the figure's `Geom` zone.
- Real geometry and maths row: the Hopf fibration by stereographic projection from (0, 0, 0, 1); fibres over latitude θ weave a torus of ring radius 1/cos(θ/2) and tube radius tan(θ/2); tilted by τ the tube runs from sin(θ/2)/(cos(θ/2) + sin(τ/2)) to sin(θ/2)/(cos(θ/2) − sin(τ/2)). Its tests: every projected fibre but the far pole's is an exact circle; two fibres link once (±1.0000); θ = 90° gives √2 and 1, 40° gives 1.0642 and 0.3640, 110° gives 1.7434 and 1.4281; at θ 40°, τ 25° the tube runs 0.296 to 0.473; a 22.5° turn maps fibre k onto fibre k + 1.
- Pre-research findings (CATALOG brief, "Checked by pre-research"; they win): no maths correction; `spec.md` is stale on the far-pole margin (it says 15°; the catalog's 36° is right, computed 36.67°) and on the rim arc (the catalog's fixed ellipse wins); fit the zoom to the torus outline, not the 16 rings, because the tilted fit changes the scale 73% to 120% at 1 g; draw in 2-segment chunks, because 8-segment chunks put the wrong ring on top at up to 12 of 282 crossings.
- Brief's Risk line: rings have width, depth shading and a soft glow, so the figure looks made, not plotted; no ring brighter than 35% of the gear; θ stops at 110° and the tilt cap 2 asin(cos(θ/2)/2) keeps every ring away from the far pole.
- Flash and telemetry (CATALOG): only the lamps strobe, 10 Hz at 50% duty, 2 Hz breath in gentle mode; `Signals` gives one shift rpm, so "per-gear thresholds" need a learned table.

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread exists).

On its category and family:
- 2026-11-28, CATALOG.md "How this catalog was made" (the Abstract category was added that day): TJX asked for "eight brand-new dashes on top of these", psychedelic and abstract, "fluid / animations", "apple vision style".
- 2026-11-28, CATALOG.md "Psychedelic and Abstract": "the fluid ones i want real geomatry and maths going on", the psychedelic and abstract ones "will be insane", and "very complex geomatry on some".
- 2026-11-28 08:13, CATALOG.md `KineticLiquidMetal` brief (the family's pattern-setter): its first board "looks not abstract enough it's boring".
- 2026-11-28, CATALOG.md "Target": "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

On every dash:
- 2026-11-27, CLUSTER_PROMPT.md step 5: "2027 future not anything less".
- 2026-11-23, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A wire drawing of thin plotted lines (the brief's Risk); the closest rejected pattern is the `VisionSpatialGlass` flat outline sheet, "This is ass" (tjx-verdicts, Rejected). Rings need width, depth shading, over-and-under gaps and a soft glow.
- Procedural-only output, "straight factory": the tube look must come from a bespoke Blender asset and the studio from a bespoke ComfyUI asset.
- Motion at idle or a figure that pumps on a gear change (zoom fitted to the rings breathes during the slide).
- A figure brighter than the gear, or a dense figure that crowds the gear and speed.
- Its siblings (RESEARCH.md §9 item 10): `GoldenAngle` (flat seed spirals), `KaleidoscopeMirror` (mirror field of chips), `LorenzButterfly` (one open trajectory), `HarmonographDrive` (2D ink curve), `GeodesicWell` (lattice in a well), `HyperbolicTiles` (two flat discs). Thumbnail test: a doughnut of crossing rings with a dark hole, still at idle.
- The audit's findings across concept dashes (`D:\FH6\audit\2026-12-01\findings.md`): the repeated skeleton of a centre gear lens, plain speed text, a bead row and a wordmark; bare type on black; large empty black areas; grey unlit beads with no form. The audit has no section for this dash.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar, the lean: θ follows the revs from 40° at idle to 110° at the shift point, the torus grows from a thin band to a fat one and the view keeps its size; the felt force tilts the circle 25° per g so the torus swells toward the side the car is pushed while every ring stays an exact circle; an upshift slides every ring one place (22.5°) over 300 ms on `snap` and the last frame equals the first; at the limiter only the lamps strobe.
- Its unit tests assert (RESEARCH.md §4): the Hopf map identity; near pole to the unit circle, far pole to the z axis; R, r, lean θ/2, R² − r² = 1, outer × inner = 1 at 40°, 90° and 110°; the tilt table; caps 56.05° and 33.33° and nearest approach 36.67°; the swell at ψ + 90°; the turn maps fibre k to k + 1 and is an isometry only at τ = 0; Gauss linking ±1.0000; every projected fibre a circle (residual below 1e-9), plain and tilted.
- Recognisable parts: ten lamps on a straight line at y −300, the gear at (0, −180), speed and felt-force number either side, the 16-ring torus at (0, +70) in a 720×330 box, a fixed lit rim ellipse with Barlow Semi Condensed numerals.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md); copy in `D:\FH6\dashes\hopf_fibration\research\` | written by pre-research, 2026-11-28 |
| Brief copy | [spec.md](spec.md) | stale on the 15° margin and the rim arc; the catalog wins |
| Sources | Drive `hopf_fibration\references\` with `SOURCES.md` (link in RESEARCH.md §2) | Drive not mounted on 2026-12-01: contents unverified |
| Reference photos | 13 URLs in RESEARCH.md §2 | none saved locally |
| Penpot page | `07 · HopfFibration` in the master file | not created |
| 4K masters | `D:\FH6\dashes\hopf_fibration\masters\` (Google Drive folder as fallback) | empty |
| Runtime assets | `assets/clusters/hopf_fibration/` | does not exist; [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md) says it reuses the `liquid_glass` studio plate (seed 77203) |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [recipes/hopf_fibration.rs](../../../../../tools/asset-forge/src/recipes/hopf_fibration.rs) | empty stub |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | [HopfFibration_01_idle.png](../../../../../tests/golden/images/HopfFibration_01_idle.png) and `_02` to `_04` | four scaffold goldens |
| Renders | `mockups/HopfFibration/` (gitignored); `docs/handover-shots/cluster-hopf_fibration-*` | none; `D:\FH6\dashes\hopf_fibration\renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\hopf_fibration\boards\` | empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
