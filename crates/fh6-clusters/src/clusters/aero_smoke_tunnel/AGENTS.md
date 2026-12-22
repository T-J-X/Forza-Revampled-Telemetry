# AeroSmokeTunnel: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `AeroSmokeTunnel`, `aero_smoke_tunnel` (`ClusterTheme::AeroSmokeTunnel`) |
| Build #, catalog row | 59, catalog row 35 |
| Category, shelf | Psychedelic, shelf 8 of 8 |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `concept`: no real car; `RESEARCH.md` names the benchmark, Van Dyke's *An Album of Fluid Motion* Fig. 1, Hele-Shaw flow past a circle (photograph by D. H. Peregrine) |
| Views | cockpit only |
| Pattern-setter | no (the Modern Digital pattern-setter is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3B** (the phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md) maps Modern Digital 2027 there). Root `AGENTS.md` Agent 3B owns `Gt7HoodPro`, the family pattern-setter: a frameless swept tach, a central gear and speed pod, GT7 discipline. This dash takes the family's frameless discipline and the crown ribbon over modern11 diamonds; its Psychedelic figure is the flow.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and Drive `aero_smoke_tunnel\references\` before Penpot; `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the diamond strip strobes; streamline ink is live data, but the silhouette and any static rake must stay at or below 0.20 relative luminance.
- DESIGN_BAR §5: asset vetting at 1:1 (the smoke grain must never draw the lines), envelope 1440×560, the fluid pre-flight charts (DGM15: per-car zoom, aliasing, slope law and GPU budget) and the sibling check (DGM11), lavapipe goldens.
- Family spec `modern-digital.md`: frameless, gear the largest glyph, red only for limits, one contrast hue, shy micro-labels, the arch mapped to the car's shift rpm; "Is not" a SimHub template or glossy gradient slabs.
- Target `concept`: one benchmark (Van Dyke Fig. 1); the thread searches the web first, including for a plan-view car smoke image (RESEARCH.md §1).
- Psychedelic category, "A render must show": a figure that is the solution of a named equation, driven by telemetry and still at idle; symmetry, interference or morphing; colour only where the model produces it. Category note: Psychedelic through a closed-form flow, family stays Modern Digital 2027.
- Psychedelic and Abstract colour law (CATALOG): hue may vary only on the rank-4 figure and only for a physical quantity of the model; the lines are ink at ≤22% luminance, the stagnation fan `warning` at ≤30%, red never used. Baked assets dress the surface and never draw the figure.
- "Real geometry and maths" row: Joukowski potential flow round an ellipse, ζ = z + c² ÷ z, F(z) = U(z e^(−iα) + a² e^(iα) ÷ z) + iΓ ÷ (2π) · ln(z ÷ a), smoke lines ψ = Im F = constant. For semi-axes 90 and 36: ψ constant on the ellipse, shoulder speed 1.4 U, uniform far field.
- Pre-research corrections that win over the brief: α = −β in the body frame and positive Γ is clockwise; "line spacing as 1/U" is a mapping and needs a clamp; the yaw-rate vortex is negligible (1.15°), the exact replacement is the rotating-frame term; the Föppl pair's strength is fixed by its position, not yaw rate; a 180 px car does not fit the 900×200 window; Forza's yaw sign needs check C.
- The glass rule does not apply (Modern Digital family, Psychedelic category).
- Brief's Risk line: flowing dashes in peripheral vision can pull attention from ranks 1–3 and be mistaken for real aero data. ≤22% luminance, no emissive, contours still at constant β, dashes stop at rest, hidden in the race and zen density tiers, an explicit FLOW · MODEL tag.

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its family, Modern Digital 2027 ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- `Gt7HoodPro`, 2026-11-28: "i like what you made"; "nrautiful"; "amazing"; "this design is clean the two befores are so bad". The old `Gt7HoodPro`: "shit".
- `AmgMbuxSuperscreen` board v4, 2026-11-28: "It's so close to perfect"; "Just don't lose the clouds they look sick and will animate nice". Rejected boards v2 and v3 and the 2026-11-23 MBUX cluster: "It looks nothing like how it should"; "still not 100% the same"; "looks nothing like MBUX"; "So many ideas you had when researching why am I doing this".

On its category, Psychedelic (CATALOG.md, "Psychedelic and Abstract", 2026-11-28): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane", with "very complex geomatry on some". On the Psychedelic pattern-setter's first board (CATALOG.md, `KineticLiquidMetal` brief, 2026-11-28 08:13): "looks not abstract enough it's boring".

On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories". On every dash (tjx-verdicts.md): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- A screensaver: lines that move at idle or whose contours wobble at constant β. Only the dashes move, and they stop at rest.
- Fake CFD or aero data: no Cd, lift or pressure numbers; every modelled part (spacing, fan brightness, Föppl pair, bound Γ) carries MODEL.
- A texture drawing the smoke lines. The ComfyUI grain is alpha modulation of ≤3% along computed lines.
- Glow on the flow: the lines are ink at ≤22%, no emissive.
- A SimHub template (thin arc, rounded-square gear box, candy pills) or glossy gradient slabs (family "Is not"); the old `Gt7HoodPro`'s swept cyan ribbons.
- Its siblings (RESEARCH.md §9 item 7): `AeroPlasmaBlade` (Sci-Fi, hood) draws nine hairlines over a delta-wing chord peeling off a tip; `IsochromaticLoadPath` draws loops inside a plan outline at the tyres; `SuminagashiMarble`'s yaw vortex winds ink rings. Here every line is outside the body, closed-form ψ, with a stagnation fan and no glow. CATALOG's dropped concept `VortexStreetWake` was "the same smoke tunnel as `AeroSmokeTunnel`".
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: one repeated skeleton, bare type on black, large empty black areas, unlit shift lights as formless grey beads.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- Signature moment "Crossflow" in `mockups/AeroSmokeTunnel/sequence/` and the drift state: the free stream swings to α = −β while the silhouette keeps its heading, the stagnation point walks to the windward flank, the lines bend round the turn centre (rotating-frame term); heavy braking shows the pale amber stagnation fan (steady, ≤30%); dashes stop at standstill; at the limiter only the diamonds strobe.
- Gear change: the smoke-wire pulse timeline (RESEARCH.md §7, G1) or the option the board picks.
- Cockpit view only, inside 1440×560; the flow window sized so the car has upstream and wake (RESEARCH.md recommends 900×420).
- Unit tests assert, without a GPU: a = 63, c² = 1701; ψ spread on the ellipse ≤ 1.1 × 10⁻¹³ for α ∈ {0°, 20°, 90°}, Γ ∈ {0, 150}; max surface speed 1.400000 U at (0, ±36); 3.500000 U at α = 90°; 2.12897 U at α = 30°; far field |u| = 0.99991 at (5000, 300); the ψ values of RESEARCH.md §4.2; stagnation points (±84.5723, ±12.3127) at α = 20°; θ_s = −10.92° at Γ = 150.
- Recognisable parts: a 1 px brand-tinted plan silhouette by class, smoke streamlines as ψ contours with 1 ÷ |u| weight, drifting dashes, the crown ribbon tach (7→14 px) over modern11 diamonds, Saira Condensed 800 gear at cap 200, speed at cap 112, a shy FLOW · MODEL tag.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\aero_smoke_tunnel\references\` with `SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved |
| Penpot page | `07 · AeroSmokeTunnel` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Masters | `D:\FH6\dashes\aero_smoke_tunnel\masters\` (Drive as fallback) | empty |
| Runtime assets | `assets/clusters/aero_smoke_tunnel/` with its `ASSETS.md` | none (folder does not exist) |
| Recipe | `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs` | builds the plate and the rev light of both layouts; no render accepted yet |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/AeroSmokeTunnel_*.png` | 4 scaffold goldens (cockpit) |
| Handover shots | `docs/handover-shots/cluster-aero_smoke_tunnel-*` | none |
| Renders | `mockups/AeroSmokeTunnel/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\aero_smoke_tunnel\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 4 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
