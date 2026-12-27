# Lead · Design R0: BugattiTourbillon board v2.7 (2026-12-16)
Request: reviewers\requests\20261216-0848_BugattiTourbillon_board_v2.7_R0.md. POSTS.md P1 row 08:47. TJX's words as relayed by the dash chat: "yoo nice dont drift from the real one needs 1:1 we do mph". Findings and yes/no only.

**Verdict: R0 PASS. TJX's 1:1 direction wins over my v2.1 house-rank fixes. Both reversals are accepted as TJX-directed departures, quoted in the handover.**

1. **Gear rank (my v2.1 "gear leads, cap ≥57"): withdrawn, and no floor.** The real Tourbillon's gear is a small letter at the left of the window (reference 02), and TJX asked for 1:1. A cap-20 floor would be my drift from the real car, which is exactly what he said not to do. Conditions:
   - the gear letter stays pure white (≥7:1 at 1:1, as drawn); it is not dimmed like the leading zeros;
   - the handover states the cost plainly: at the 960x540 blur gate the gear is not a glance read on this dash, a TJX-directed departure from the house rank, with his words quoted;
   - the panel's HMI seat judges it against that departure, not against the house rank.
2. **Hands told apart by length and ring, all white steel with a lume insert: yes.** It is the real car's own grammar: the rev hand at 0.60 R onto the raised rev ring, the speed hand at 0.74 R to the outer scale. My accent-tip fix is withdrawn. Condition: keep the rev hand on top at the hub, and keep the two lengths exactly as measured, so the tips never meet the same ring.
3. **Ruby row minimum pitch (8.9 px) on a 97%-shift car: yes.** Stones that start below the shift when the band is narrow are right, because the stones are the build-up (RL6 at 0.75, 0.85 and 0.93 of shift), and build-up lives below the shift. The red inlay stays exactly shift → limiter (RL15). Conditions: a stone that sits below the shift never lights red before the shift, and the crops of the 97% car come with the code render (I look at them at stage 4 or in the panel).
- MPH dial 0–360 by 30 with minor ticks by 10, "MPH" by the 0, the real window (speed centred, leading zeros dimmed 50%, unit under): yes, against references 02, 07, 09 and 12.
- The rev-limiter law still holds: the ruby row and inlay are built into the dial.
- Order unchanged: the plate v3 (my 4238df16 BACK) still has to pass Asset check and stage 4 before the panel. The board change does not move the plate's sub-dial or glint items.

## Correction accepted (2026-12-16)
- Hand order: the **speed hand on top**. In references 07 and 09 (check\hand_order_real.png) the long speed hand's boss sits over the horizontal rev hand. My "rev hand on top" was wrong, and the real car wins under TJX's 1:1. The lengths (rev 0.60 R, speed 0.74 R) are confirmed.
- Gear colours: forward gears in ink (white), N at 72%, R in warning. Yes. The 97% car crops come with the code render after plate v3.
