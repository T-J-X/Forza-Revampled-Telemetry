# CarplayIsland: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `CarplayIsland` (`carplay_island`), display name "CarPlay Island" |
| Build # and catalog row | build #18, catalog row 53 |
| Category and shelf | Apple Vision, shelf 2 |
| Family | Liquid Glass ([liquid-glass.md](../../../../../docs/design/families/liquid-glass.md)) |
| Target | `inspired`: keep the named, recognisable parts of the Aston Martin CarPlay Ultra twin-dial cluster, measured from the real display, and list every departure with its reason |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560); no hood variant |
| Pattern-setter | no (the family's is `LiquidGlass`) |
| Status | in build on `claude/dash-carplay_island` (PR #144) since 2026-12-16; `main` still holds the scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat 3A (Optical Glassmorphism and Apple CarPlay Ultra Director). Root AGENTS.md gives 3A an authentic iOS 26 / CarPlay Ultra Liquid Glass look: separate drops of clear sapphire over OLED black, each a real optical object through `fh6_kit::OpticalGlass`, the light under the glass, thin rims from one studio, and liquid behaviour by smooth union; never a frosted or tinted panel, a painted rim or a texture inside the glass.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- **Board R8.1 is the design** (R0 pass, Lead · Design, 2026-12-22; ids in [README.md](README.md)). Where the brief, `spec.md` or an older line here differs, the board wins; RESEARCH.md §10.7 lists what changed and why.
- DESIGN_BAR §4: only the island's middle piece strobes (36 × 14 px); digits hold by `fh6_kit::Hysteresis`; static tick rings and labels stay at or under 0.20 relative luminance, except the printed numerals, which copy the real cluster's (Lead · Design, 2026-12-22: 0.45 or more).
- Light levels (Lead · Design, 2026-12-22): the front of the light in a scale is 0.75 at most and constant, whatever the revs; the shift point is the brightest frame; on the limiter the bar falls to about half its shift level and only the middle piece goes white-hot.
- DESIGN_BAR §5: vet every texture at 1:1; check the envelope, 4-digit power and a square emblem in the logo zone; goldens on lavapipe in WSL only.
- Family spec: one glass piece per instrument, light first and all glass in one `LayerOptions::glass(0.0)` layer, numerals under a flat face, a 0.92 black core under every figure on a pane, pieces at rest at least 3 blend lengths apart, the strobing piece at most 42 px on its longest side, glow included.
- Target `inspired`: keep two round dials with a panel between them, the value as a rising band with no needle, white numerals, speed left and revs right; list every departure (RESEARCH.md §1.2 and §9).
- Category Apple Vision, "A render must show": "Content at two or more real depths, which parallax proves, or graphics fixed to the world. Spatial, not frosted." Here that is the dials in their seats, the pane before them and the island nearest, moved by lateral G at 0, 2 and 4 px per g.
- Glass rule (CATALOG "Glass, and the two glass categories"): clear optical glass from [optics.md](../../../../../docs/specs/optics.md); no frost, no flat tint, no painted rim, no fresnel band.
- Real geometry and maths row: the island's glass opens with the light inside it and closes behind it on a critically damped spring, x(t) = x_T + (c₁ + c₂t)e^(−ωt), c₁ = x₀ − x_T, c₂ = v₀ + ωc₁, ω = 14 rad/s, half width 92 to 400 px; the light under each tyre follows a rigid car's weight transfer (RESEARCH.md §10.8); refraction at the cut edges per optics.md §4.
- Brief's Risk line: two round dials are what `AmgMbuxClassic` has; no Apple logo, no app icons, no Apple symbols and no word "CarPlay" on the dash; clear glass over black can read as a grey box, so tint by absorption only and keep every figure on a black core; budget est. 0.25 ms.
- The light is never on a spring of its own that could trail the revs: the stages read the raw rpm, and the front of the rev scale is fed forward by the rpm rate (RESEARCH.md §4 and §9 Q1).

## TJX's words

On this dash: "apple vision style, carplay inspired" (TJX, 2026-11-28, recorded in the dash's brief in CATALOG.md).

On its family and category (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- `LiquidGlass` pilot direction, 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- First Liquid Glass render (flat-faced pills and a disc with thin rims): "2027 future not anything less".
- A murky single-slab Liquid Glass: "liquid ass".
- `VisionSpatialGlass` boards (Apple Vision), 2026-11-28: "This is on path to being insane holy! Love this how it's going".
- A `VisionSpatialGlass` flat outline sheet: "This is ass".
- Early procedural-only previews, 2026-11-23: "force it to use blender and comfyui, we want the best not subpar".

## What it must never look like

- One frosted or tinted slab with pieces stuck on it ("liquid ass"), or flat-faced glass pills in the style of today's phone widgets ("2027 future not anything less").
- A flat outline sheet of the glass pieces ("This is ass").
- A copy of `AmgMbuxClassic` at thumbnail size: the glass pane, the island and the wide bands of light must separate the two on the sibling sheet.
- A copy of `LiquidGlass` or `VisionSpatialGlass`: no rev tunnel and no sky (those are `VisionSpatialGlass`'s).
- Any Apple mark, app icon, SF Symbol, the word CarPlay, the green Aston livery or the "Made in Great Britain" script.
- Clear glass that reads as a grey box over black.
- The audit's concept-dash pattern (D:\FH6\audit\2026-12-01\findings.md, "Seen across the concept dashes"): a gear lens in the middle, bare speed text, a row of small grey beads, large empty black areas. The audit has no section for this dash.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- The island: a 184 px capsule at rest with one dim bar of light in it, opening as one piece from 75 % of the shift rpm to 800 px at the shift point, closing in one motion on an upshift, and only its middle piece strobing on the limiter.
- Three real depths that parallax proves.
- Hardware that reads as metal and glass at 1:1: turned aluminium seats, a machined channel with light in it, cut sapphire edges that mirror one studio.
- Unit tests that assert, without a GPU: the glass is within 5 % after 4.74386 ÷ ω = 0.33885 s and never closes past the light; every part stays inside the envelope, and the compact layout inside its box; the front of the light never passes 0.75; the scale and its zone hold for limiters from 4,500 to above 20,000 rpm; the four stages switch on the frame the revs cross their point.
- Recognisable parts: two round dials with wide lit bands and no needle, the panel between them with the car from above and its tyre temperatures, white numerals, speed left and revs right with the gear in the middle, the speed paired with a fuel arc (a trip distance when the game sends no fuel).
- A compact layout of 1200 × 540 px for the car's own instrument opening.
- Cockpit view only. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; spec.md is older than the catalog brief, which wins |
| Sources | Drive `carplay_island\references\SOURCES.md` (folder link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive not mounted) |
| Reference photos | `D:\FH6\dashes\carplay_island\references\` | 11 Apple and Aston images (with 2x copies and a `lowres\` folder) |
| Penpot page | `07 · CarplayIsland` in the master file | boards R1 to R8.1; R8.1 passed R0 on 2026-12-22 (ids in README.md) |
| Masters | `D:\FH6\dashes\carplay_island\masters\` | `prebuild-worktree\envs\studio_env\` (studio cube faces and soft plate); the cabin plate and the R7 studio of 2026-12-09; the R8.1 plates are next |
| Runtime assets | `assets/clusters/carplay_island/` | the R7 `studio_env.png`; the R8.1 plates are next |
| Recipe | [carplay_island.rs](../../../../../tools/asset-forge/src/recipes/carplay_island.rs) with `dial.rs` and `car.rs` | cabin plate (ComfyUI), studio, dial seats, scale light, car (Blender) |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | ten inputs, checked by `dash_gates` |
| Goldens | `tests/golden/images/CarplayIsland_0[1-4]_*.png` | four scaffold goldens |
| Renders | `mockups/CarplayIsland/` (local, gitignored); `D:\FH6\dashes\carplay_island\renders\` | `renders\goldens-main\` holds copies of the four scaffold goldens |
| Boards | `D:\FH6\dashes\carplay_island\boards\` | R2 to R8_1, sources and PNGs |
| Research copies | `D:\FH6\dashes\carplay_island\research\` | README.md, RESEARCH.md, spec.md |
| Handover | [HANDOVER.md](HANDOVER.md) | frozen expectations and the first direction check |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Apple Vision is number 3 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
