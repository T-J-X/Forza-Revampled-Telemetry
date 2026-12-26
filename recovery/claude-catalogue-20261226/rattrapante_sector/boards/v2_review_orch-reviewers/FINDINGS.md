# RattrapanteSector board v2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only.
orch-reviewers re-ran `static` over `cockpit_01`–`05` (region 1160,1475 1520x640).
- The over-cap areas are only the gear strokes (1925,1813 and 1894,1762) and the speed strokes (2365,1854–1910), live digits shared across the frames.
- The dial structure is at p95 0.182 (max 0.345), and the rest at or under 0.183.
Confirmed.

## Re-measured

- **Static p95:** cockpit 0.183, yes (hood 0.189 not re-run).
- **Gear:** cockpit 16.8–18.4:1, hood 16.1–16.2:1. **Speed:** cockpit 10.5–12.0:1, hood 10.3–10.5:1. All yes.
- **Baton chord at redline:** 3.1:1 cockpit and 3.0:1 hood. It passes the 3:1 graphic gate with no margin; at idle and cruise it is 1.4:1, dark by design.

## The 17 fixes

The legibility and static fixes held. The rest were not checked one by one: `precheck_orch-hypercar.txt` was not opened.

## Findings

1. **The dial and bezel read as vector, not watch hardware.**
   - The bezel is a gradient stroke and the dome a smooth hump; the window frame and hands are hairline vector.
   - Nothing reads as sapphire, steel or enamel.
   - This is the PorscheAnalog / straight-factory pattern.
2. **Speed is shown once:** yes.
3. **The split-seconds moment reads as a signature** in `filmstrip_cockpit.png`: yes. The split hand holds while the main hand falls, then they rejoin. It was judged on the downscaled view; the rejoin snap cannot show in a still.
4. **Gear window:**
   - The rim shows on the key-light side only.
   - On the hood the "5" sits right of the window centre and looks unmoored (orch-hypercar's item c).
5. **Coach labels:** −100 and −300 sit tight against numeral 7 (`crop_cockpit_02`, about 700–770, 170–200; orch-hypercar's item a).
6. **Hood:** "km/h" and "LAST 5 SHIFTS" collide with the outer rim (`crop_hood_03`, about 1480–1700, 370–410).
7. **"K. ARDEN" sample driver name:** use a neutral "DRIVER" on boards.

## TV lines

**TV1, TV2, TV3, TV6:** no (nearest: PorscheAnalog). **TV4:** yes (the split hand reacting to the shift). **TV5:** NOT ASSESSED.

## Hold

**Yes.** The hardware gap (findings 1 and 4) is reported, and no plate exists.
