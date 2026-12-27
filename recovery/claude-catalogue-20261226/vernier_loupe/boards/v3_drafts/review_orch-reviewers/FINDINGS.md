# VernierLoupe v3 drafts: re-review (orch-reviewers, 2026-12-09)

Two seats, one after the other: seat 1 `hmi-design-director` (3A), seat 2 `hmi-ux-lead`, both Sonnet. Findings and yes/no only, against `v2_drafts\review_orch-reviewers\FINDINGS.md`.

orch-reviewers checked three things itself: a 2x crop of the cockpit 02 loupe (1700,1580 440x420), `sheet_v3b`, and a probe above the hood envelope.

## v2 findings

- **Hero / glance read: yes** (both seats). The centred 5240 and 8640 is the largest lit numeral string, and the rank reads loupe, gear, speed.
  - Loupe reading 11.5–13.4:1 (cockpit) and 9.5–10.9:1 (hood); gear 17:1; speed 11:1.
- **Two rpm readouts:** closed (the foot rpm is gone).
- **Clipping:** closed. No printed numerals; in 03 the "8" and "0" come within a few px of the ring.
- **Off-centre gear at +340: yes** (seat 2). One saccade from the end of the shift arc.
- **Hood: yes** (seat 2). Wide, low and frameless in one row, and the 4 digits read at glance.
  - The probe above y 1540 on hood 03 (1040,1500 1760x40) finds 3.07% lit, max 0.44, #1D1A28. That is the limiter arc's crown and glow, and it confirms both seats' note.
  - Lower the row about 10 px, or trim the arc.
- **Limiter: yes.** The ring, beads and rod all turn lilac at once, and they are redundant under CVD by shape and area.
- **Optics: partly.** The seats differed; this is orch-reviewers' reading at 2x.
  - The ticks *are* compressed and shortened toward the rim: the edge falloff is on the board, so that much is checkable.
  - The digits are flat, with no curvature toward the rim.
  - No 1x print is shown under the lens to check the ×2.5 against.
  - For the code to verify against, add a 1x/×2.5 pair (or an inset), and bend the digits' outer strokes slightly at ×3.13.

## New findings

1. **TV5, three round loupes: no** (seat 1). With the loupe, the two round satellites read as the LiquidGlass pilot's gear dome tripled. Seat 1's suggestion is to keep the loupe the only round lens:
   - speed as a short straight vernier slider window;
   - gear as a square-edged or cut-corner sapphire prism.
   Seat 2 found only a minor which-is-which risk, since position and the MPH label disambiguate.
2. **Cruise lilac shift mark: no,** not usefully visible. It is about 12x4 px at the end of the ring (about 2085,1870). Lengthen it, brighten it, or put it on the beads. It is also static at 0.434, over the 0.20 cap, so dim it if it is enlarged.
3. **Static:** the loupe disc flags at 0.91 across 02 and 03 (1721,1585 372x399), most likely the live reading and the ring sharing strokes. Settle it in the 8-state Penpot run.
4. **CVD, ring hue:**
   - Under protan and deutan the cyan ring turns blue-lilac, close to the limiter lilac. Under tritan they separate poorly.
   - The beads' fill and brightness carry the cue, so it is acceptable, but don't let ring hue be the only cue.
5. **TV lines** (seat 1):
   - TV1, TV2 (closest to "phone widgets", from the three-dome row), TV5 and TV6: no.
   - TV3 and TV4: NOT ASSESSED. The lilac fusion is promising; it needs the sequence.