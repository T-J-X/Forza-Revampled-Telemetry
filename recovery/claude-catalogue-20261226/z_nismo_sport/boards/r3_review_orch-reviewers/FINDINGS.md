# ZNismoSport board R3: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B/3C, Sonnet; one seat for all three R3 boards). Findings and yes/no only. Static print is judged against about 2.5:1, **pending TJX: static print rule** (PM interim, 2026-12-09).

orch-reviewers spot-checked the chrome Z region (2168,1878 164x164 on 01_idle): p95 0.433, max 1.0. Confirmed.

## R2 findings

- **Held:**
  - the red arcs on state;
  - the outline panel gone;
  - the light-filled tach rim;
  - the needle from the hub in 03;
  - the gear separated from ACCEL.
- **Partly:**
  - the chrome Z is a drawn gradient glyph, not the real logo;
  - the pod cowls are small and dim (02, 1110,1020).

## Gates and static

- **Gear:** 15.3–19.3:1. **Speed:** 16.3–18.2:1. **42% readout:** 7.1–8.1:1.
- **Lit strip: 3.9:1 (03) and 4.3:1 (04) against 4.5. No.**
- **Static ACCEL label:** 1.7:1, under 2.5. No.
- **Static p95:** 0.175 overall, but **the static chrome Z is over the cap** (areas at p95 0.305 and 0.433, max 1.0). No.
- **Default gear position:** TJX's call.
**Correction (2026-12-09):** the region 2168,1878 164x164 named above as the chrome Z is the tyre-temperature gauge's live arc. See r4_review_orch-reviewers\FINDINGS.md.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
