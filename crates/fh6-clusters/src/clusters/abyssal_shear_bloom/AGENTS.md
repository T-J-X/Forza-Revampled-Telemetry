# AbyssalShearBloom: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every value below, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `AbyssalShearBloom`, `abyssal_shear_bloom` |
| Build #, catalog row | 66, row 47 |
| Category, shelf | Psychedelic, shelf 7 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car; step 1 names one benchmark object in `RESEARCH.md` that the visual review measures against. The pre-research named it: the Commons photograph "Lingulodinium polyedrum bioluminescing in surf" (2011, CC BY-SA 3.0) |
| Views | cockpit only |
| Pattern-setter | no (the family's is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (the phase 7 mapping puts sci-fi, retro, synthwave and abstract under 3C, and the family is Fluid / Generative). Root AGENTS.md's 3C mandate (chamfered VFD bezel, chevron arc, ghost 888, octagon bay) is written for `RetroCyber` and `SynthwaveOutrun` and does not bind this dash. What binds the 3C director here: owning the Penpot page, the signature moments and the design section of the closing review (phase 7 `AGENTS.md`).

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens, this dash's `RESEARCH.md` and its references, and run the reuse gate before drawing.
- DESIGN_BAR §4: only the 13 photophores strobe; every cue switches on its threshold frame; nothing static brighter than 0.20 relative luminance (`visual-review static`). The wing rims and lens are static parts.
- DESIGN_BAR §5: DGM10 (shear, flash and decay constants checked against the cited lab papers), DGM11 (extreme car specs and sibling check), DGM15 (fluid pre-flight charts in `RESEARCH.md`: per-car scale, emitter aliasing, GPU budget, before code), lavapipe goldens (§5.5).
- Family spec: the physics lives under the readouts and comes to rest when input stops; the fluid never crosses the gear glyph; near-white under 15% of lit pixels; flipbook fallback only as the same model at lower resolution.
- Target `concept`: one benchmark, named in `RESEARCH.md` (done by the pre-research; step 1 confirms it on the image).
- Psychedelic "A render must show" (CATALOG Categories): a figure that is the solution of a named equation, driven by telemetry and still at idle; colour only where the model produces it.
- Psychedelic colour law (CATALOG, "Psychedelic and Abstract"): hue may vary only on the rank-4 figure and only for a model quantity; the colour budget is measured outside the figure, whose zone the `Geom` table names; baked assets dress the surface and never draw the figure; red stays reserved.
- Real geometry and maths row: Navier–Stokes by Stam's Stable Fluids, light where shear passes a threshold; emission ∂e/∂t + u·∇e = k·max(γ̇ − γ̇₀, 0) − e/τ; the shear-to-light step is one more dispatch (route c). The row's tests: rigid rotation gives γ̇ = 0, pure shear gives γ̇ = s, the projection never adds energy, no forcing gives a black lagoon.
- Pre-research corrections (CATALOG brief, "Checked by pre-research"; they win over the brief): use the general shear form √(2u_x² + 2v_y² + (u_y + v_x)²) because 12 Jacobi iterations leave 66% of peak divergence; replace the uniform G slosh and the radial pressure ring (both projected away) with yaw acceleration and fans of directional splats; τ 0.10 s and about 5/s dissipation in the lagoon so a slip vortex fades in about 0.5 s; puddle is a 0/1 flag per wheel; the "decoder extension" lines are stale (combined slip, rumble and puddle are decoded, offset confirmed at check C).
- Brief's Risk line: clip every solver pass to the three rects, 12 warm-started Jacobi iterations, about 0.12 to 0.18 ms; switch to the flipbook if `bench-render` passes 0.3 ms; lagoon light is rank 4 and never feeds the emissive buffer; the sea settles to black with a strain threshold so fp16 noise never sparkles at idle.
- Flash and telemetry (CATALOG): only the shift strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode; anything not decoded or derived exactly is labelled `MODEL` (the plankton, γ̇₀, any depletion reserve).

## TJX's words

TJX has given no verdict on this dash itself (`tjx-verdicts.md` does not name it; no thread exists).

On its category and family:
- 2026-11-28, CATALOG.md "Psychedelic and Abstract": "the fluid ones i want real geomatry and maths going on", the psychedelic and abstract ones "will be insane", and "very complex geomatry on some".
- 2026-11-28 08:13, CATALOG.md `KineticLiquidMetal` brief (the family's pattern-setter): its first board "looks not abstract enough it's boring".
- 2026-11-28, CATALOG.md "Target": "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

On every dash:
- 2026-11-27, CLUSTER_PROMPT.md step 5: "2027 future not anything less".
- 2026-11-23, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) (early procedural-only previews): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- 2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A screensaver or animation that moves at idle, or fluid crossing the gear (family "Is not").
- Procedural-only output that reads "straight factory" (tjx-verdicts, Rejected): the photophores and the plankton grain must be real Blender and ComfyUI assets.
- A lit area or a fill: the benchmark is a black sea with one thin torn band of light. Light only where shear passes γ̇₀; eddy cores dark.
- Noise that only looks like physics (colour law rule 1), or a texture that draws the plankton figure (rule 5).
- A radial "pressure ring" or a uniform slosh drawn as an effect: both are removed by the projection (`RESEARCH.md` §4.6).
- Its siblings (`RESEARCH.md` §9 item 10): `IsochromaticLoadPath` (nested fringe loops), `SuminagashiMarble` (ink rings), `KineticLiquidMetal` (chrome oil-slick blob), `FaradayMandala` (reflected-light crystal), `AeroSmokeTunnel` (streamlines round a car). This dash reads as thin emissive lines and sparks on black with dark eddy cores; at thumbnail size, two glowing wings and a dark strip that lights only at four corners.
- The audit's findings across concept dashes (`D:\FH6\audit\2026-12-01\findings.md`, "Seen across the concept dashes"): the repeated skeleton of a gear lens in the middle, plain speed text, a row of small beads and a wordmark; bare type on black; large empty black areas; grey unlit beads with no form. The audit has no section for this dash.

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: shear is the only light source; constant speed on smooth tarmac gives a black lagoon and two steady lit jet flanks; a tyre slide tears a glowing vortex pair at that wheel's paddle that fades in about 0.5 s; each upshift fires one burst of directional splats outward through both wings; at the limiter the jet tips roll into steady eddies at the wing ends and only the photophores strobe.
- Its unit tests assert, without a GPU (`RESEARCH.md` §4.8): γ̇ = 0 for rigid rotation and γ̇ = s for pure shear in interior cells; γ̇ = 2a for pure strain; Gaussian jet flank peak 0.8578·U/w at y = w/√2; one splat's peak shear 1.2131·F/R; Lamb–Oseen peak at r = 1.339 r_c; steady emission k·τ·(γ̇ − γ̇₀); kit decay 0.9375 per 60 Hz frame at τ 0.25; zero emission after the settle time with no forcing; projection energy ratio ≤ 1 on fixed seeds; a uniform impulse keeps under 1% after an exact projection; a vortex dipole keeps 100%.
- Recognisable parts: two mirrored 600×180 wake wings with 1 px glass rims, the gear in a clear lens, tabular speed, 13 photophore lozenges at y −296, a 900×80 lagoon with four wheel paddles.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md); copy in `D:\FH6\dashes\abyssal_shear_bloom\research\` | written by pre-research, 2026-11-28 |
| Brief copy | [spec.md](spec.md) | the catalog wins where they differ |
| Sources | Drive `abyssal_shear_bloom\references\` with `SOURCES.md` (link in RESEARCH.md §2); copies of `SOURCES.md` and `FETCHED.md` in `D:\FH6\dashes\abyssal_shear_bloom\research\references\` | Drive not mounted on 2026-12-01: its contents are unverified |
| Reference photos | R1 to R14 are URLs in RESEARCH.md §2; one image on D: (`ref_13_webgl_fluid_simulation_screenshot.jpg`) | the benchmark R1 is not saved yet |
| Penpot page | `07 · AbyssalShearBloom` in the master file | not created |
| 4K masters | `D:\FH6\dashes\abyssal_shear_bloom\masters\` (Google Drive folder as fallback) | empty |
| Runtime assets | `assets/clusters/abyssal_shear_bloom/` | does not exist; no pre-build kit |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [recipes/abyssal_shear_bloom.rs](../../../../../tools/asset-forge/src/recipes/abyssal_shear_bloom.rs) | empty stub |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | [AbyssalShearBloom_01_idle.png](../../../../../tests/golden/images/AbyssalShearBloom_01_idle.png) and `_02` to `_04` | four scaffold goldens |
| Renders | `mockups/AbyssalShearBloom/` (gitignored); `docs/handover-shots/cluster-abyssal_shear_bloom-*` | none; `D:\FH6\dashes\abyssal_shear_bloom\renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\abyssal_shear_bloom\boards\` | empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
