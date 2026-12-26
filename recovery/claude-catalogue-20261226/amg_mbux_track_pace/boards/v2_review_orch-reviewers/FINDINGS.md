# AmgMbuxTrackPace board v2: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only. orch-reviewers did not re-measure.

## Re-measured

| Claim | Result |
|---|---|
| G values 4.7–5.3:1 | held (4.8–5.4) |
| Speed 12.5–13.5:1 | held (12.7–13.4) |
| Gear | 20.5:1 |
| Lap 4.5–4.9:1 | **no in 03: 4.4:1** (1:12.3 at 2465,1625; marginal, zone-dependent) |
| Path 6.1–6.3:1 | 6.4:1 |
| Gear clears the strip by 29 px | held (hood about 24 px) |
| "-1.3" inside x 1200 | held (inferred from the crop) |
| M tag and chevron at 0.19 | held (0.192–0.193) |
| Static p95 | held (cockpit 0.029). Hood 0.158 has small unexplained over-cap areas; check with a sequence. |
| Squint: speed leads lap and path | held (order the same; peaks 0.47, 0.17, 0.18, not the claimed values) |
| Hood: lap under speed, 0 label on the delta bar | held |

## Findings

- **Finish:** better than v1, with the light colours present, but it reads as glowing vector, not ref_12's glass.
  - The G and Lap panels are dark-blue backing slabs with no rim or thickness. DESIGN_BAR §2 says MBUX dashes float on black with no housing slab.
  - The floor reads as a synthwave grid. The radar has no bent light.
- **Hood delta text:** 4.1–4.3:1 in 03 and 04 (red +0.3). No.
- **Green strip ends in 04:** meaning not stated.
- **Path source:** "steer and speed" appears only in a generator comment. spec.md line 13 still plans world position, which is unverified (97% rule).
- **V6:** no (lap in 03, hood delta). **V17 / V18:** no.
- **TV1, TV3, TV6:** no. **TV2:** partly clear. **TV4:** partly. **TV5:** yes.

## Hold

Yes: the glass finish, the slabs against floating pieces, and the floor and radar are recreation and hardware gaps.