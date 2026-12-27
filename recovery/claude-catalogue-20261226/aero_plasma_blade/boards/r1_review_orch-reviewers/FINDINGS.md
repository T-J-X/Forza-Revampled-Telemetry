# AeroPlasmaBlade board R1 (hood only): review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3D, Sonnet). Findings and yes/no only.
orch-reviewers re-gated the gear over the daylight sky itself (`r1_hood_02_daylight`, 1830,1590 180x200): **1.7:1**. Confirmed.

1. **Daylight glance: no.** Gear 1.7:1, speed 1.8:1, strip 2.6:1 and MPH 1.7:1. The 8–10 px black keylines blur away into the 0.55 sky at 960x540. Use a wider keyline, or a dark disc behind the gear and speed.
2. **Discharge as the rpm scale: yes** at 1:1. The 20-step count needs motion.
3. **Planform: no.** A plain triangle with hairlines: no ogive, no vortex or flow, no depth. The Werle benchmark is absent from idle and cruise.
4. **Apart from the siblings:** NOT ASSESSED.

- **Dark ground:** gear 20.9:1, speed 18.8:1, strip 4.7:1 lit: yes. **MPH 1.6:1: no** (lift it to about 0.10).
- **Static:** the leading-edge line is at max 0.319 (1451,1540, thin). The hairlines are at 0.079, meeting the interim 2.5:1.
- **Envelope: no** on `r1_hood_03`. The vortex spirals sit outside x 1040–2800 (max 0.35); move them about 40 px inboard. The "147" crosses the fuselage hairlines (about x 1824 and 2016).
- **Painted optics:** the pods are flat squares with a halo, and the discharge is a line with bloom.
- **TV lines:** TV1, TV2, TV3 and TV6 are no (1 px rims, close to the flat outline sheet). TV4 is NOT ASSESSED. TV5 is yes in intent.
## r2 hood re-gate (orch-reviewers' own, 2026-12-09)

Crops of `r2_hood_02_daylight` and `r2_hood_03_redline` (1040,1540 1760x400) were checked by eye.
- **Daylight: yes.** Gear 19.7:1, speed 17.2:1, rpm strip 9.4:1 (1500,1600 300x120), and MPH 2.7:1 on the static print rule. The dark ogive does the job.
- **MPH on dark (redline):** 3.0:1, yes.
- **Envelope: yes.** No lit pixels left of x 1040 or right of 2800; the spirals are inside.
- **Planform:**
  - The wing reads as one delta body with a rim and streaks, an improvement on r1's hairlines.
  - The "ogee" leading edges still read as nearly straight lines at glance; the curvature is only visible near the root.
  - In daylight the smoked body is flat mid-grey (about #707070) against the sky, so it reads as a flat paper shape, not a smoked panel.
  - The 16 black lamp pills in daylight read as heavy black blobs, the strongest marks after the gear.
- **Still painted:** the pods and discharge (build item, as stated).

## r3 planform re-check (orch-reviewers' own, 2026-12-09)

Crop of `r3_hood_02_daylight` (1040,1540 1560x400) checked by eye.
- **Daylight gates unchanged: yes.** Gear 19.7:1, speed 16.9:1, MPH 2.6:1, strip 8.7:1.
- **1. Ogee: yes.** The S-curve reads clearly at glance (a convex root, a concave midspan and a flick at the tip), and the segments follow it.
- **2. Smoked glass: partly.** The body now grades from dark at the leading edge to light toward the trailing edge, so it no longer reads as flat paper. But at 1:1 no separate reflection band is visible, and the body is still opaque, with no sky showing through. It reads as a tinted panel, not clear glass.
- **3. Lamp pills: yes.** Faint grey with a thin rim; no longer the heaviest marks.
