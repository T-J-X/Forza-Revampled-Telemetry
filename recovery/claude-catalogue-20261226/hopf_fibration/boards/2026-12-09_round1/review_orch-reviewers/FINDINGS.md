# HopfFibration board round 1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). Findings and yes/no only.
orch-reviewers probed the redline tick itself on `hf_01` (2422,1922 17x17): **p95 0.287**. Confirmed over the cap.

## Request questions

- **Q1, the lean still reads:** yes. The shape changes without growing, and braking opens the other way (`hf_04` and `hf_05`). About 90% sure from stills.
- **Q2, lamp brackets as one shift strip:** **no.** Two groups sit far from the gear (x 1380–1550 and 2300–2480, y 1700–1870). The tach arc also turns orange at the shift point, so the cue is carried twice. Let the lamps be the only shift signal.
- **Q3, base sphere as the force instrument:** **no.** It is near-black and its 3 px dots are unreadable at glance (about 1574–1744, 1547–1716); the "0.4g" figure tells more.
- **Q4, rings made rather than plotted:** **no.** They are flat polylines with no light along the tube.

## Role checks

- **Signature:** yes. The Hopf torus with fibre colours is unlike any sibling.
- **Gates:** gear 18.7:1, speed 7.7–8.1:1, force 6.3–6.6:1. All yes, measured against true black. Not re-measured against the ring-lit ground.
- **Static: no** on the redline tick (2422,1922, 0.287). The digits flagged at 0.83–0.89 change between states, so they are the tool's warning. Ticks and label are at 0.194.
- **Envelope:** yes (about x 1356–2563, y 1542–2071), with only about 4 px left at the bottom. Hood: NOT ASSESSED.
- **Painted optics:** **yes, a finding.** The lamps have a fixed white offset dot (`hf_board.mjs` line 120), and the sphere has an off-centre highlight in its gradient (line 138).
- **Tach "4" and "5"** (about 1745–1760, 2007–2030) nearly touch the torus's lower rings.

## TV lines

**TV2, TV4 (intent), TV5:** yes. **TV3, TV6:** no. **TV1:** NOT ASSESSED.