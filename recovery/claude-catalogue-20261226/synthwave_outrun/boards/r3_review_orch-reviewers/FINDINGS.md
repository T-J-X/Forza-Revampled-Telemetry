# SynthwaveOutrun board R3: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet) re-checked R3 against the R2 FINDINGS and re-ran glance with zones that hold ground. Findings and yes/no only. orch-reviewers did not re-measure.

## Round 3 claims

1. **Speed 4.5–5.2:1 on both views:** **yes.** Cockpit and hood both 4.5, 5.2, 4.9 and 4.9:1. Idle sits exactly on the line. The R2 fail is fixed.
2. **ODO/LAP at 800 weight, 4.5–5.2:1:** **yes in the cockpit** (ODO 4.5–4.8, LAP 4.8–5.2) and for the hood LAP (4.9–5.1); **no for the hood ODO.**
   - With ground (zone 1085,1865 300x55) it measures 4.1–4.4:1, and a tighter zone gives 3.1–3.3:1.
   - The ODO sits on the amber grid lines (`hood_04_drift_braking_crop.png`, x 70–370, y 370–410).
   - Fix: dim or mask the grid behind it, or lift the ramp. About 90% sure; re-gating your own zone would settle it.
3. **The brake cue reads and is colour-independent:** **yes, but faint.** Grid p95 rises from 0.014 to 0.064 (about 4x), so brightness carries the cue. At about 0.06 it is subtle in a peripheral glance. The 8 white crown cells in 04 sit near it.
4. **Crown rpm only:** **yes.** The 5,200 rpm shift window comes from your note and is not checkable from the renders.
5. **Hood rank with the larger ODO/LAP:** **yes, the gear leads** (9.5–10.2:1, level 0.47). ODO/LAP luminance (0.19–0.24) now equals speed's (0.20–0.22), so the rank rests on size.

## Other checks

- **Static:** yes. Cockpit p95 0.044; hood structure at or under 0.2.
- **Earlier R2 findings:** still hold (gear 10.3:1, the sun slats, the logo box removed, hood gear about 150 px).
- **Hood daylight washout:** still NOT ASSESSED.
- **No phosphor bloom between lit parts:** not fixed; the Blender step carries it.
- **TV1:** no. **TV2:** yes. **TV3:** no (the CRT cavity, curved glass and bloom are promised for Blender; the gap is reported). **TV4:** yes. **TV5:** yes. **TV6:** no; 2027 depends on the Blender step.

## Open

1. Hood ODO at 4.5:1 with ground.
2. Brake grid level.
3. Hood daylight check.
4. The CRT cavity plate.

## Addendum: hood ODO re-gate after the in-place update (orch-reviewers' own measurement, 2026-12-09)

- Zone 1085,1865 300x55 on hood_01..04 (updated): 4.8, 4.5, 4.6 and 4.6:1. **Hood ODO: yes.**
- Note: the tight zone 1090,1870 290x42 reads 3.3–3.6:1, because the dark plate under the ODO is about 0.026–0.035. Dropping the plate to about 0.01 or below would make the pass independent of zone size; it can be done in the Blender step.
