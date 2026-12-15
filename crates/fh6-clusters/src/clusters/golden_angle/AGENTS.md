# GoldenAngle: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `GoldenAngle`, `golden_angle` (`ClusterTheme::GoldenAngle`) |
| Build #, catalog row | 60, catalog row 69 |
| Category, shelf | Abstract, shelf 6 of 9 |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car; `RESEARCH.md` names the benchmark, the dried sunflower head with 89 clockwise and 144 anticlockwise spirals on Wikimedia Commons (`Sunflower_fibonacci_jg_89_144.jpg`) |
| Views | cockpit + hood |
| Pattern-setter | no (the Fluid / Generative pattern-setter is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note, a pre-build kit is on `main` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3C** (the phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md) maps sci-fi, retro, synthwave and abstract there). Root `AGENTS.md` Agent 3C names only `RetroCyber` and `SynthwaveOutrun` and gives a VFD mandate; none of that hardware applies here. The director owns the Penpot page, the arms and the closing design review; the look comes from the family spec and the brief.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and Drive `golden_angle\references\` before Penpot; `kit-and-prebuild-reuse-gate` over the pre-build kit.
- DESIGN_BAR §4: only the ten lamps strobe; unlit seeds sit at 6% and are static at idle, so they must stay at or below 0.20 relative luminance; seeds fade up over 80 ms and never flicker.
- DESIGN_BAR §5: vet `seed_bead_26` and `bead_inner_sparkle` at 1:1 (KPR8), envelope 1440×560 and 1760×400, the fluid/generative pre-flight charts (DGM15), extreme specs and sibling check (DGM11), lavapipe goldens.
- Family spec `fluid-generative.md`: live physics under the readouts, still at idle; dark material, one hard light; "Is not" a screensaver or animation that moves at idle.
- Target `concept`: one benchmark (the counted Commons head); the thread searches the web first.
- Abstract category, "A render must show": one abstract figure that is an exact formula of what the car is doing, calm at steady input, alive when driven, clean on black; no texture draws it.
- Psychedelic and Abstract colour law (CATALOG): hue may vary only on the field, for a quantity of the model; the brief allows the hue to follow n mod 21 through the palette ramp. Gear, speed, lamps and bar stay on their roles; red stays reserved. Baked assets dress the bead; they never draw the field.
- "Real geometry and maths" row: Vogel's model, seed n at radius c√n and angle n · α, α = 360° ÷ φ² = 137.5078° plus 0.25° per g of lateral force; at α = 360° · p ÷ q the seeds stand in q spokes beyond radius c·q ÷ (2√π). Values: seeds within ρ number (ρ ÷ c)² to within one; 34 spokes at +0.557 g, 89 at +0.081 g, 55 at −0.213 g, 21 at −1.460 g; 275 seed centres in the 1100 × 400 ellipse at c = 20, outermost seed 754.
- Pre-research corrections that win over the brief: build 856 seeds, not 850 (hood 1,592, not 1,550); add 18/47 at +1.458 g to the row; reword the "13 to 55 nearest neighbours" line; check the g_lat sign at step 1 because left corners show weak arms at road G.
- The glass rule does not bind it (Abstract category, Fluid / Generative family).
- Brief's Risk line: hundreds of bright beads would swamp the gear (unlit 6%, lit ≤35% of the gear, core and pads true black); a field that swirls in every corner distracts (arms form over 300 ms, never spin; low-pass, ±0.03 g deadband, slew limit on the outer seed); perf about 0.15 ms.

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its family, Fluid / Generative (CATALOG.md, Categories and the `KineticLiquidMetal` brief, 2026-11-28): on the pattern-setter's first board, 08:13: "looks not abstract enough it's boring"; 08:20: "Let's have all 3 as seperate clusters".

On its category, Abstract (CATALOG.md, Categories and Phase 3 log, 2026-11-28): TJX asked for "eight brand-new dashes on top of these", psychedelic and abstract, "fluid / animations", "apple vision style". On the Psychedelic and Abstract categories (CATALOG.md, 2026-11-28): "the fluid ones i want real geomatry and maths going on"; they "will be insane", with "very complex geomatry on some".

On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories". On every dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- A screensaver: seeds that drift, spin or shimmer at steady input; the field moves only with G and the lit share with rpm.
- A boring abstract figure: the closest rejected work is the Psychedelic pattern-setter's first board ("looks not abstract enough it's boring"). The arms must read on the board at the states that matter: rest, 34 spokes, 21 spokes, the curled arms between.
- Flat vector dots: the bead is a rendered domed crystal (Blender sprite), lit from under; procedural-only is rejected (tjx-verdicts, early previews).
- One baked hue: the kit's amber bead locks the field to one colour and fights random palettes (RESEARCH.md §8 gap).
- Beads swamping the gear, or seeds crossing the true-black core and pads.
- Its siblings (RESEARCH.md §9 item 10): `KaleidoscopeMirror` (mirror copies of loose chips, straight seams), `LorenzButterfly` (one open 3D curve), `HarmonographDrive` (one damped ink line), `VisionPetals` (a few overlapping glass circles), `HyperbolicTiles` (tiles to a rim), `CymaticResonanceField` (a field of many small parts, named as a reference in the brief). GoldenAngle is the only one made of hundreds of identical points with no line, whose topology changes from spirals to rays with lateral G.
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: the repeated skeleton (gear lens in the middle, plain speed text, a row of beads, a wordmark), bare type on black, large empty black areas, formless grey unlit lamps.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- The arms in `mockups/GoldenAngle/` and the sequence: a calm sunflower at rest, spokes and curled arms in corners (different left and right), the field breathing ±6% with longitudinal G, nothing moving at steady speed on a straight; at the limiter only the lamps strobe and lit seeds hold a steady `shift` colour.
- Gear change: one ring sweeping core to rim in 250 ms (RESEARCH.md §7 option 1) or the option the board picks.
- Both views: cockpit ellipse 1100 × 400 and hood ellipse 1500 × 300, the hood core size decided (RESEARCH.md §9 item 7).
- Unit tests assert, without a GPU: α₀ = 137.5077640500°; ⌊(ρ/c)²⌋ seeds within ρ (25, 100, 225, 756, 1,406 within 100, 200, 300, 550, 750 px with seed 0); 275 centres inside the cockpit ellipse at c = 20, outermost 754; 313 and 843 at c 18.8; hood 279 and 1,364; outermost over ±3 g at c 18.8 reaches 855 and 1,591; the convergents at +0.557, +0.081, −0.213, −1.460 g and 18/47 at +1.458 g; ray radius c·q ÷ (2√π) (34 → 192 px, 21 → 118, 55 → 310, 89 → 502).
- Recognisable parts: domed crystal seed beads in a Vogel field cut to an ellipse, the gear (Exo 2 800, cap 160) on a true-black Ø200 core, speed and power on mirrored black pads, the light bar with Barlow Semi Condensed numerals, ten lamps outside-in.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\golden_angle\references\` with `SOURCES.md`; direct Commons URLs in RESEARCH.md §2 | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved |
| Penpot page | `07 · GoldenAngle` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Pre-build kit | `assets/clusters/golden_angle/prebuild/` (`manifest.json`, `README.md`, `sheet.png`, `sprites/seed_bead_26_0..2.png`) | on `main`; `bead_inner_sparkle` is master-only |
| Masters | `D:\FH6\dashes\golden_angle\masters\` (Drive as fallback) | empty |
| Recipe | `tools/asset-forge/src/recipes/golden_angle.rs` | registered, empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | six rows for the pre-build files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/GoldenAngle_*.png` | 8 scaffold goldens (4 cockpit, 4 hood) |
| Handover shots | `docs/handover-shots/cluster-golden_angle-*` | none |
| Renders | `mockups/GoldenAngle/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\golden_angle\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 8 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
