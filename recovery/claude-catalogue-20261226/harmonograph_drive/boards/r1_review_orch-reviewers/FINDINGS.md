# HarmonographDrive board r1: first review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). Findings and yes/no only. The board is `r1_02_mid_cruise.png`, one state, cockpit only.
orch-reviewers probed below the envelope itself (1200,2076 1440x84): **2.09% lit, max 0.56**. The overflow is confirmed.

1. **Gear on the off-centre bob reads first:** yes. Gear 19.4:1, speed 8.3:1.
2. **Ink on a card, not an engraved dial:** mostly yes. The star rosette still echoes a guilloche; keep the rail and bobs as the identity.
3. **Skeleton broken:** partly. The hanging lamps (about 1690–2130, 1560–1640) still read as a bead row; unlit, so NOT ASSESSED lit.
4. **One machine:** partly. The rods read as pendulums, but the card has no mount to the rail and the rpm arcs hang free.
5. **Sibling distance:** yes against LorenzButterfly, KaleidoscopeMirror and VisionPetals. The brass-rim bobs are close to the watch-dial siblings.

## Findings

- **Envelope: no.** The rpm arcs' "0" foot and the "× 1000 r/min" caption run to about y 2150. Pull them up about 80 px.
- **Figure and caption:**
  - The figure zone is 4.4:1, a near miss on 4.5:1.
  - **The caption "4th · 1.66 : 1 · GRIP" is 1.9:1.** It is live text against 4.5:1; raise it.
- **Static: no**, with one state only:
  - the scale numerals at 0.444;
  - the steel rail at p95 0.42;
  - the rev channels at 0.39;
  - the brass rims, mixed with the live numerals.
  - Dim them, and send a second state.
- **Burn-in:** the figure is lit in every state (p95 0.289, max 0.632). Let it drift or ink-fade, and keep its mean low.
- **Calm:** yes at this state. Check first gear (high k) and limiter jitter next round.
- **Flash:** NOT ASSESSED.
- **Painted optics:** the bob rims are a painted brass gradient, and the faces and rail are flat. Fix: a dim Cycles plate of the pendulum and rail.

## TV lines

TV2, TV4 (intent) and TV5 are yes. TV3 and TV6 are no. TV1 is NOT ASSESSED.