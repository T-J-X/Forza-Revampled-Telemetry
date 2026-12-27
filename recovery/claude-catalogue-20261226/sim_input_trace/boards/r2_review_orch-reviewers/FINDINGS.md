# SimInputTrace board r2: first review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only. The board is `r2_04_drift_braking.png` (one state), pasted at 1200,1515.

orch-reviewers looked at a 1:1 crop of the centre (board 560,0 520x560):
- the gear "3" is about 1.6x taller than "74", but in the same white face with a gap of about 25 px;
- the speed sits on a lower baseline.
- So "374" is a real risk at glance, partly offset by the size step. Partly confirmed.

- **Q1, traces told apart without colour:** yes, partly. They differ by form and weight; the shift marks and COAST read.
- **Q2, gear and speed first, trace at rank 4:** yes. Gear 19.0:1, speed 15.8:1, trace 3.3:1 (5% ground not verified), throttle bar 11.9:1.
- **Q3, apart from BoschDdu and SimPitWall:** NOT ASSESSED.

## Findings

1. **Gear and speed may read as "374".** Add a separator, or give the speed a lighter weight or tone.
2. **Two rows stacked at the top:** 16 round LEDs and a dashed strip with 1–8 labels (about 1530–2310, 1575–1600). The strip is at p95 0.64, a static band over the cap, and redundant with the LEDs. Drop it or dim it.
3. **Static print over 0.20:** the strip labels (max 0.295), the in-trace "4 3" (about 0.25) and the TJX wordmark (0.245). This needs a second state to confirm with `static`.
4. **Signature:** the trace window is its own. The LED row and big gear/speed are generic, and RackFocus uses the same "3 / 74 MPH" layout. At thumbnail only the dim trace tells it apart.
5. **Brake area:** dark red at about 0.04; legible but low-energy.
6. **Envelope:** cockpit yes. Hood NOT ASSESSED.
7. **Material:** flat vector with flat green LED discs. The hold for plates applies (a hardware gap with no plate).

## TV lines

TV1, TV2, TV3 and TV6 are no. TV4 is partly. TV5 is yes.