# LiquidMorph: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `LiquidMorph` (`liquid_morph`), display name "Liquid Morph" |
| Build # and catalog row | build #24, catalog row 56 (new) |
| Category and shelf | Abstract, shelf 2 |
| Family | Liquid Glass ([liquid-glass.md](../../../../../docs/design/families/liquid-glass.md)) |
| Target | `concept`: no real car. RESEARCH.md names the Liquid Glass morph of iOS 26 as Apple's SwiftUI sample shows it (the Landmarks badges flowing out of a toolbar button in one `GlassEffectContainer`, WWDC25 session 323) as the benchmark, and a liquid jet breaking into drops (Rayleigh, Savart) as the reference for the thread |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560); no hood variant |
| Pattern-setter | no (the family's is `LiquidGlass`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat 3A (Optical Glassmorphism and Apple CarPlay Ultra Director). Root AGENTS.md gives 3A separate drops of clear sapphire over OLED black, each a real optical object through `fh6_kit::OpticalGlass`, the light under the glass, thin rims from one studio, and liquid behaviour by smooth union; never a frosted or tinted panel, a painted rim or a texture inside the glass.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`LiquidGlass` above all) and the references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the thread strobes; it holds once formed and breaks only below 0.95 of the shift rpm or on a gear change; digits hold by hysteresis; the channel's etched ticks and labels stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: primary-source constants (DGM10); the sibling check against `LiquidGlass`, `VisionPetals` and `KineticLiquidMetal` (DGM11); the maths pre-flight in RESEARCH.md before coding (DGM15); goldens on lavapipe in WSL only.
- Family spec: one glass piece per instrument; light first and all glass in one `LayerOptions::glass(0.0)` layer; numerals where the lens tilts under 22°; a 0.92 black core under each numeral; the strobing strip at most 42 px tall; materialise by growing thickness, never opacity.
- Target `concept`: the benchmark is named in RESEARCH.md §1; Apple's blur and adaptive tint are dropped (Clear only).
- Category Abstract, "A render must show": "One abstract figure that is an exact formula of what the car is doing: calm at steady input, alive when driven, clean on black. No texture draws it."
- Psychedelic and Abstract rules (CATALOG.md): the figure solves its named equation; pattern, never constant motion; the colour law (hue may change only across the rank-4 figure for a quantity of the model; gear, speed, shift lights and tach on their roles; red reserved); baked assets never draw the figure.
- Glass rule (CATALOG "Glass, and the two glass categories"): clear optical glass from [optics.md](../../../../../docs/specs/optics.md); no frost, no flat tint, no painted rim, no fresnel band.
- Real geometry and maths row: the kit's smooth union (optics.md §2) and the Rayleigh–Plateau break-up; with the natural-log exponential smooth minimum two outlines a gap g apart touch when k = g ÷ (2 ln 2); kR = 0.697, a wavelength of 9.015 R (9.014 R exactly), one wavelength's volume makes a drop of 1.891 R; with g = 65 px they touch at 46.89 px; R = 9 px gives a pitch of 81.1 px and drops of 17.0 px.
- Brief's Risk line: glass with no straight edge can read as a grey smudge, so rims come from the kit's Fresnel, the light is under the glass and every numeral keeps its black core and passes the blur gate; cores stay still and necks never form over a digit; the strip spans at least 720 px (763 px as ten drops, about 817 px as the thread) and is at most 42 px tall in both states; if one group cannot take the thirteen pieces, stop and report it; est. 0.3 ms.
- Pre-research corrections: add a test "the ten drops never exceed 42 px tall"; the thread cannot form by raising the blend length (the strip grows to 49 to 57 px), so it is its own capsule; the row joins with a snap near +0.17 g and needs hysteresis; on braking the brief parts the row while the family spec fuses it (the brief leads; the handover says so). The kit's `Shape::Blob` holds up to 64 pieces, so thirteen fit.

## TJX's words

On this dash: none yet. `tjx-verdicts.md` does not name it, and no thread exists.

On its category (CATALOG.md): Abstract was added by TJX on 2026-11-28, "eight brand-new dashes on top of these"; on the Psychedelic and Abstract dashes, 2026-11-28: "the fluid ones i want real geomatry and maths going on", they "will be insane", and "very complex geomatry on some".

On its family (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- `LiquidGlass` pilot direction, 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- The first Liquid Glass render (flat-faced pills and a disc with thin rims): "2027 future not anything less".
- A murky single-slab Liquid Glass: "liquid ass".
- Early procedural-only previews, 2026-11-23: "force it to use blender and comfyui, we want the best not subpar".

## What it must never look like

- One frosted or tinted slab ("liquid ass"), or flat-faced pills of today's phone widgets.
- `LiquidGlass`: no cabochons over a rod, no caustic ribbon, no liquid-light caustic under the channel (`liquid_light.png` is `LiquidGlass`'s mark), no G lens.
- `VisionPetals`: separate lenses that overlap; the audit found its petals flat blue discs that turn muddy where they overlap.
- `VernierLoupe`: the audit found its speed in a bevelled rectangle, which the family rules out.
- `KineticLiquidMetal`: chrome with an oil film; here the glass is clear with no colour inside.
- A grey smudge on black, a neck crossing a digit, or a strip taller than 42 px.
- The audit's concept-dash pattern ("Seen across the concept dashes"): a gear lens in the middle, bare speed text, a row of small grey beads, empty black areas. The audit has no section for this dash.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- Signature moment, the thread: the lit drops run together from both ends and at the shift point the ten are one liquid thread 18 px thick; on an upshift it breaks back into ten drops at the Rayleigh–Plateau wavelength, new drops appearing by their lensing, never by a fade; only the thread strobes on the limiter. The three large drops join under acceleration and are three at a cruise, with join and part hysteresis.
- Unit tests, without a GPU: the touch at k = g ÷ (2 ln 2), 46.89 px for g = 65; kR = 0.697019 and λ = 9.0144 R; for R = 9 px a pitch of 81.13 px and drops of 17.02 px; one drop's volume equals one pitch of thread; the ten drops never exceed 42 px tall, joined or apart; the joined/apart state switches at +0.19 g up and +0.12 g down.
- Recognisable parts of the benchmark: separate rounded clear bodies that join through a smooth neck before contact and part again, on one plane.
- Cockpit view only. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; RESEARCH.md builds on the catalog brief, not the older `spec.md` copy |
| Sources | Drive `liquid_morph\references\SOURCES.md` (links in RESEARCH.md §2) | not verified on 2026-12-01 (Drive not mounted) |
| Reference photos | `D:\FH6\dashes\liquid_morph\references\` | none on D:; RESEARCH.md §2 lists 13 entries to fetch |
| Penpot page | `07 · LiquidMorph` | none yet |
| Masters | `D:\FH6\dashes\liquid_morph\masters\` | `prebuild-worktree\computed\` (sapphire caustic dome at 0 and ±25°, sapphire caustic puddle, a Young–Laplace profile, a mercury Fresnel LUT, a ferrofluid matcap), not on `main`; no bespoke master yet |
| Runtime assets | `assets/clusters/liquid_morph/` | none (folder does not exist on `main`) |
| Recipe | [liquid_morph.rs](../../../../../tools/asset-forge/src/recipes/liquid_morph.rs) | registered, empty |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's row) |
| Goldens | `tests/golden/images/LiquidMorph_0[1-4]_*.png` | four scaffold goldens |
| Renders | `mockups/LiquidMorph/` (local); `D:\FH6\dashes\liquid_morph\renders\` | `renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\liquid_morph\boards\` | empty |
| Research copies | `D:\FH6\dashes\liquid_morph\research\` | README.md, RESEARCH.md, spec.md |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
