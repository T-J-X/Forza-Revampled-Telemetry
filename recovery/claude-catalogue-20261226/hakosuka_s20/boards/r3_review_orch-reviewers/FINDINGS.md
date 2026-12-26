# HakosukaS20 board R3: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B/3C, Sonnet; one seat for all three R3 boards). Findings and yes/no only. Static print is judged against about 2.5:1, **pending TJX: static print rule** (PM interim, 2026-12-09).

## R2 findings

- **Held:**
  - the numerals are even (#787874);
  - the needle tips clear 40 and 120;
  - the slab is gone;
  - the red second hand is gone.
- **Limiter wash:** visible, but over-heavy; it tints every numeral red.
- **Hub:** partly (a grey ring with a dot).
- **Rim highlight:** the speedo rim (1994,1589) reaches a max of 0.615 at p95 0.184, a bright static highlight.
- **Flat faces:** no change; the Blender plate is still open.

## Gates and static

- **Gear:** 11.8, 14.5, 13.4 and 13.8:1 (14.3 was only the 02 value).
- **Odometer, the only live number: 3.2–3.7:1 against 4.5. No.**
- **Static print:** tach 40 2.2–2.6, speedo 120 2.3 and Km/h 1.8. All under 2.5, so no.
- **Static p95:** 0.170, yes.
- **Default (b)** (needle plus odometer, no speed digit): findings only. It makes the odometer the only number, and it fails.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
