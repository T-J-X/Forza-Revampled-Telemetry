# StarSailOrigami board R2: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). Findings and yes/no only.
orch-reviewers spot-checked `lens_3x.png` (1740,1720 160x200 of `R2_C_shift_glint.png`): the in-lens sail ends in a straight vertical cut inside the curved rim. Confirmed.

## Re-measured

- **Locked slab:** 0.102, so R1's 0.2232 is fixed.
- **Gear:** 20.7:1. **Speed:** 8.9:1.
- **Wings:** peak 0.25 in C and 0.10 in D.
- **Rims:** 0.17–0.19.
- **Pod bar:** 3.7–4.1:1 (passes the 3:1 graphic gate; single pods not isolated).

## Request questions

1. **Depth by occlusion and lens shift:** partly. The occlusion is real (B rest against B parallax). **The lens shift is not optics:** the in-lens sail is a flat offset copy, cut straight about 25 px inside the rim, with no curvature, edge distortion or Fresnel rim.
2. **Wings and capsule as one object:** partly. The wings leave from under the capsule and the idle pleats hug it, but the glass bends nothing.
3. **Gear outranks wings and pods:** yes.
4. **Static ≤ 0.20:** yes. The areas over the cap are the live gear "4" and the speed chip; check the speed chip with the digits masked.
5. **Hood margin:** yes (about 42 px; right side not probed for A and B).

## R1 items

- Slab, rims and rank: held.
- Idle pleats now read as film: yes.
- Film look (V17, V19): no; deferred to Blender and ComfyUI.

## TV lines

- **TV1, TV3, TV6:** no. **TV2:** pieces separate, not yet a real lens. **TV4, TV5:** yes.

## Fix

Clip the in-lens sail to the capsule's rounded outline, with a 1.18x radial warp growing toward the edge and a Fresnel rim.
