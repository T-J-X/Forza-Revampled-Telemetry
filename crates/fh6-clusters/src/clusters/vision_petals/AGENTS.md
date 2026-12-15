# VisionPetals: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md). Where they and this file differ, they win. A thread on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). The work lives on the branch `claude/dash-vision_petals` (draft PR #58); `main` holds the scaffold and the pre-research ([RESEARCH.md](RESEARCH.md) sections 1 to 10). The branch's `RESEARCH.md` adds sections 11 to 14, which win where they differ.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `VisionPetals` (`vision_petals`) |
| Build # · catalog row | 15 · 51 |
| Category · shelf | Abstract · 1, the category's lead dash (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Liquid Glass ([family spec](../../../../../docs/design/families/liquid-glass.md)) |
| Target | `concept`: no real car; one named real benchmark. Here: the Breathe animation of Apple Watch, read through Apple's patent US 11,069,255; the Vision Pro Mindfulness flower is a second reference for depth only (`RESEARCH.md` §1). |
| Views | cockpit only |
| Pattern-setter | no (the family's is `LiquidGlass`) |
| Status on `main`, 2026-12-01 | ◐ in progress (scaffold `mod.rs`, pre-research `RESEARCH.md`, no `HANDOVER.md` on `main`) |

## Who leads

Design Council hat **3A** (the phase 7 mapping for the Liquid Glass family). Root `AGENTS.md` names 3A the optical glassmorphism and CarPlay Ultra director: separate drops of clear synthetic sapphire over OLED black, each a real optical object through `fh6_kit::OpticalGlass`, the light under the glass, thin rims from one studio, never a frosted or tinted panel, a painted rim or a texture inside the glass.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and the Drive `vision_petals\references\` before Penpot and assets (done on the branch, `RESEARCH.md` §11.2).
- DESIGN_BAR §4: the ten beads fill outside-in on exact thresholds and only they strobe at the limiter (10 Hz, starting lit); the flower holds still at d = R with steady `shift` rims; static labels, numerals and the logo at or under 0.20 relative luminance.
- DESIGN_BAR §5: `DGM11` (car specs, siblings; done in §11.3 and §11.4), `DGM14` (gear `10` fits the gear lens, beads dark over a new gear), `OOP9` parked GPU cost, `AHP11` envelope and square emblems, goldens on WSL lavapipe only.
- Family ([liquid-glass.md](../../../../../docs/design/families/liquid-glass.md)): separate clear pieces over black; light lives under the glass; domes are lenses; numerals where the lens tilts under 22°; a black core under numerals; the strip at most 42 px tall; all glass in as few `LayerOptions::glass(0.0)` layers as the design allows.
- Glass rule (CATALOG "Glass, and the two glass categories"): clear optical glass through `OpticalGlass` and [optics.md](../../../../../docs/specs/optics.md); no frost, no flat tint, no painted rim, no fresnel band. The branch adds "Stacked floating pieces" to optics.md §8 (`00b3205a`), not on `main` yet.
- Target `concept`: one named benchmark; every departure listed in the handover.
- Abstract category, "A render must show": "One abstract figure that is an exact formula of what the car is doing: calm at steady input, alive when driven, clean on black. No texture draws it."
- Psychedelic and Abstract rules (CATALOG): the figure solves a named equation; pattern, never constant motion; colour law: hue on the rank-4 figure only for a model quantity, from a ramp baked from the palette; gear, speed, beads and tach on their roles; baked assets never draw the figure.
- "Real geometry and maths" row: a rosette of N equal circles; petal centres at d(cos φ_i, sin φ_i), φ_i = 90° + 360° · i ÷ N, d = R · (rpm − idle) ÷ (shift − idle) clamped to [0, R]; the flower turns by 360° ÷ N · d ÷ R; light under k petals is T^min(k, 6). Tests assert: at d = R every petal passes through the centre; the bounding radius is d + R; the rosette is unchanged by a turn of 360° ÷ N; for N = 6 at d = R neighbouring centres are R apart; two petals pass the square of one; below idle d is 0, never negative.
- Pre-research corrections in the brief: sapphire loses 7.7% per face, so a petal passes about 0.852; Apple's patent gives 6 circles for one minute and 8 for two, partly transparent and darker where they overlap; after an upshift the flower closes by about 25 to 40%. The branch's step 1 adds departures D1 (darker overlaps, against the shipped Watch's lighter ones) and D2 (no cap at six petals' depth), both to be listed in the handover.
- Brief's Risk line: blades round a centre are `ApertureNine`'s; ten overlapping panes can go grey (absorption only, the gear on its black core); glass is the costly paint (far petals as rims only if ten discs pass 0.3 ms). The direction check looks at gears 1 and 2 first.

## TJX's words

On this dash: no verdict on its design yet.

On its family (Liquid Glass), from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- `LiquidGlass` pilot direction (2026-11-27): "exactly we want 2027 future not anything less just modern in all fairness".
- The first Liquid Glass render (flat-faced pills and a disc with thin rims): "2027 future not anything less".
- A murky single-slab Liquid Glass: "liquid ass".

On its category (Abstract): added by TJX on 2026-11-28 as "eight brand-new dashes on top of these" (CATALOG.md, Categories). For Psychedelic and Abstract (2026-11-28, CATALOG.md): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane"; "very complex geomatry on some".

On its target: "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search" (2026-11-28, CATALOG.md).

## What it must never look like

- "liquid ass": one murky, frosted or tinted slab instead of clear separate pieces.
- The first Liquid Glass render: flat-faced glass pills and discs with thin rims, like today's phone widgets.
- Audit 2026-12-01 on the 2026-11-29 render: petals that read as flat blue discs with scratch rings, not clear sapphire, turning muddy where they overlap; petals that do not show the gear without reading the numeral; speed and rpm as bare text; a small G bead far left; the shared concept skeleton (a gear lens in the middle, plain speed on the right, a row of small beads above, a wordmark below) that VernierLoupe, FaradayMandala and KineticLiquidMetal also show.
- The cold reviewer's findings on the first build (seed 51291): glossy clip-art bubbles rather than glass, numerals 4 and 5 missing on the arc, glare across the gear, petals the same blue as the arc, a weak pale-lilac limiter, unlit beads reading as grey dots, no recognition of the benchmark.
- Siblings (`RESEARCH.md` §11.3): `ApertureNine` (blades), `KaleidoscopeMirror` (sectors twice the gear), `LiquidMorph` (drops that merge: petals never share a blob group), `LiquidGlass` (rod and capsules), `VisionSpatialGlass` (stacked panes), `GoldenAngle`, `FaradayMandala`, `CymaticResonanceField`.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment, "the bloom": closed at idle; the petals part with the revs and turn by one petal pitch; at the shift point every petal passes through the middle and the flower holds still with steady `shift` rims; on an upshift a new petal unfolds out of petal 0 while the flower closes by 15 to 42%; only the beads strobe.
- The petal count is the gear (neutral the closed disc, reverse one petal pointing down), and reads at a glance at gears 1, 2, 6 and 10 and in the near-closed eighth gear.
- The maths row's values asserted in unit tests without a GPU (the branch has `at_the_shift_point_every_petal_passes_through_the_middle`, `the_rosette_is_unchanged_by_a_turn_of_one_pitch`, `the_opening_is_zero_below_idle_and_never_a_nan` and others).
- The cockpit view, inside the 1440×560 envelope round (1920, 1835).
- The OSD carousel shows the dash, the logo zone follows the car's brand, and the custom name shows (TJX, 2026-11-29: "Constantly update the OSD when you add a new dash, dont forget also car brands do have to change when you change car or the user can add there name in the OSD").
- The rest is CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) on `main` (sections 1 to 10); sections 11 to 14 on the branch only; copies in `D:\FH6\dashes\vision_petals\research\` and `research\branch-vision_petals\` | written |
| Sources | `RESEARCH.md` §10; Drive [`vision_petals\references\`](https://drive.google.com/drive/folders/1amdBgHG9WRPwdpXzqlIZ-6ZpEvr9vV0M) with `SOURCES.md` and `ref_01` to `ref_12` | Drive not mounted on 2026-12-01, so unverified here |
| Penpot | page `07 · VisionPetals` (`e49e5e49-ddfa-80ee-8009-04f6443b9d0d`); v1 board IDs in the branch's `README.md`; board v2 drawn after the cold review | v2 board IDs not recorded |
| Board exports | `D:\FH6\dashes\vision_petals\boards\scratch-vision_petals\` (v1, v1b and v2 exports) | copied from `E:\fh6-scratch\vision_petals`; `boards\` holds nothing else |
| Masters | `D:\FH6\dashes\vision_petals\masters\asset-forge-vision_petals\` (ComfyUI dusk plate, six Blender cube faces), `masters\runtime-branch-vision_petals\studio_env.png`, `masters\prebuild-worktree\` | `studio_env.png` may be incomplete (the resample was cancelled) |
| Runtime assets | `assets/clusters/vision_petals/studio_env.png`, untracked in the branch worktree | no `ASSETS.md` yet |
| Recipe | [`tools/asset-forge/src/recipes/vision_petals.rs`](../../../../../tools/asset-forge/src/recipes/vision_petals.rs) | empty on `main`; 479 lines on the branch (ComfyUI dusk panorama, Blender studio environment) |
| Ledger rows | none in `assets/ASSETS.md` | none |
| Telemetry matrix | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) row `VisionPetals` | `rpm`, `max_rpm`, `gear`, `speed` (scaffold) |
| Goldens | `tests/golden/images/VisionPetals_0{1..4}_*.png` | the scaffold's four; copies in `D:\FH6\dashes\vision_petals\renders\goldens-main\` |
| Renders | first build of 2026-11-29: `D:\FH6\dashes\vision_petals\renders\VisionPetals\` (four states, cockpit composites, crops, sequence, `index.html`); review images in the branch worktree's `mockups/VisionPetals/review/` | the direction-check fixes are not rendered |
| Module (branch) | `mod.rs` (zone table, 13 unit tests), `HANDOVER.md` | fixes compile at `9a963ab1` |
| FH6 drive | `D:\FH6\dashes\vision_petals\` with `research\`, `boards\`, `masters\`, `renders\` | filled 2026-12-01 (see HISTORY.md) |
