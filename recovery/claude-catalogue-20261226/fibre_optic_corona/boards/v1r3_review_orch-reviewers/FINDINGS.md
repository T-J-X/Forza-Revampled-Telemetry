# FibreOpticCorona board v1r3: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). Its evidence: 3x crops `c1.png` and `c2.png` and glance on the four full frames. orch-reviewers has not re-measured it. Findings and yes/no only.
Request: `requests\20261208-1730_FibreOpticCorona_board.md`. Boards: `..\v1r3_*`. Reference: `references\01_commons_fiber_optic_lamp.jpg`.

## Request questions

1. **Clear glass that bends or carries light:** **no.**
   - The ferrule is a rim with a painted gradient around flat dark hex dots, with nothing refracted: "rims, not lenses".
   - The 37 hex cells are flat discs, not fused cores.
   - The gear and speed are flat type under no lens.
   - The family's central claim, "a dome is a lens" (liquid-glass.md), is absent.
2. **Skeleton its own:** NOT ASSESSED (RESEARCH §0 not read). By the image, a fan from one collar under a baseline is the lamp's own silhouette. The straight tip rail is what a sibling check must test.
3. **Gear "10" against the flat top r 100:** NOT ASSESSED; no frame shows 10. The numeral sits beside the ferrule, not in it, so the flag as worded does not match the board. Add a "10" frame.

## Fibre light: **fails**

- The lit shafts are uniform cyan lines along their whole length.
- The tips are a straight ruler of identical white dots (4K 1550–2200, y 1775–1790).
- This is the reverse of the lamp photo and RESEARCH §4.2, which show dark shafts and bright, varied end faces. No tip has a cone or sparkle, and the unlit weave moirés at 5x.
- Fix: dark shafts, light gathering at randomised tips and a crown, the tip row curved or irregular, and source-to-fibre bloom rising with throttle (RESEARCH §3).

## V lines and the static cap

- **V6:**
  - gear 18.6–19.2:1, yes;
  - speed 7.4–9.6:1, yes;
  - shift strip in cruise and redline, yes;
  - **in drift 4.4:1 against 4.5, no.**
- **V11 / #7C:** **no.** The ferrule rim reaches max 0.332 (1851,1950, p95 0.112); bring its highlight to 0.20 or less. The rest is under the cap. The 0.927 areas are a four-still artefact.
- **V17:** no. **V19:** no.
- **Other:**
  - a ghost "888" behind the speed is a 7-segment cue from another family (3C Retro) and does not belong in sapphire glass;
  - the PORSCHE wordmark;
  - the dashed envelope guide is a board aid.
- **V1–V5, V7–V10, V12–V16, V18, V20–V26:** NOT ASSESSED.
- **TV1:** no. **TV2:** no (first Liquid Glass render; the flat outline sheet). **TV3:** no. **TV4:** NOT ASSESSED (the fan width follows rpm, a start). **TV5:** yes for the idea. **TV6:** no.

## Open before Blender

1. Fibre light as carried light (dark shafts, bright varied tips, crown bloom).
2. Real lens behaviour at the ferrule.
3. Drop the ghost 888.
4. Rim under the cap.
5. Drift strip at 4.5:1.
6. Gear "10" frame.
