# LumenEtch board v1r3: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). Its evidence: 1:1 and 3x crops and glance on the four full frames. orch-reviewers has not re-measured it. Findings and yes/no only.
Request: `requests\20261208-1730_LumenEtch_board.md`. Boards: `..\v1r3_*`.

## Request questions

1. **Clear glass that bends or carries light:** **no.** There is no slab: no polished face edges, no 6 px thickness offset, no frosted etch, no refraction. The gear is a flat, opaque pale-blue fill with a hard edge (`v1r3_03`, 1750,1600 300x330 at 3x).
2. **Skeleton its own:** NOT ASSESSED (§0 not read). What shows is the generic layout (gear centre, speed left, tyre plan and wordmark right, bottom ticks), so the plaque idea does not show.
3. **The lit sill reads as edge-lit glass:** **no.** 17–40 thin cyan ticks, each with a halo and a bead at the bottom: LED needles, not a slot feeding a clear panel.
4. **Rpm as light rising from the sill:** **no.** It is a count of lit ticks. The brief's I = exp(−h/λ) etch falloff is not visible anywhere.

## V lines and the static cap

- **V6:** gear 17.4:1 and speed 7.8–9.6:1, yes. **The rev strip is 1.0–2.5:1, no.** Part of that is the zone size (1–3 px stems in a 1300x70 zone), but the strip does not hold 3:1 in squint either.
- **V11 / #7C:** **no.** The first sill tick (1316,2019) is lit in every state at p95 0.44; cap it or let it drain. The tyre plan (0.073), wordmark (0.074), hairline (0.031) and ghost 888 (0.040) are under the cap.
- **V12:** partly (amber on drift and braking, violet shift).
- **V16:** no. v1r3 differs from v1r2 only in the wordmark and label dimming.
- **V17:** no. **V19:** no.
- **V1–V5, V10, V13–V15, V18, V20–V26:** NOT ASSESSED.
- **TV1:** no. **TV2:** no (flat outline sheet; the tyre plan outlines). **TV3:** no ("procedural only"). **TV4:** NOT ASSESSED ("light pours in" is not shown). **TV5:** the idea (an edge-lit etched plaque) is its own; the board does not carry it. **TV6:** no.

## Open before Blender

1. The slab: two 1 px polished edges offset 6 px, the lit slot with hot spots (references 10, 16, 18, 23–25), and a frosted etch with exp falloff.
2. The gear as a frosted etch with a 1 px cut line.
3. The sill as engraved lines lit from the slot.
4. Rev strip at 3:1.
5. First tick under the cap.
6. Tie the hairline above the gear to the top edge, or drop it.
7. The tyre plan as filled frosted shapes, or drop it.
