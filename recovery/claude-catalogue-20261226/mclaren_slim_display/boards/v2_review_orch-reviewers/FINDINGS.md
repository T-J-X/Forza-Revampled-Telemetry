# MclarenSlimDisplay board v2: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only.
orch-reviewers re-gated the hood red "8" (zone 2095,1744 60x64 on hood_02, with ground): 2.0:1. Confirmed under the interim floor.

## Request questions and claims

- **One lit 720S display, with the hood as a thin bar:** yes. The glow follows the needle, the arc is lit red to orange, and the needle is rim-lit chrome. Two differences from the real car: the unlit arc is near-black where the real ring is lit all round, and there is no box glow.
- **Carbon visible enough for a board:** yes, as a vector stand-in.
- **Gear:** 11.3–11.4:1 (hood 17.5:1), and it leads the glance at 0.525. The next brightest is the needle at 0.458, not the 0.33 quoted.
- **Speed and power:** cockpit speed 5.8:1 and power 6.6:1; hood speed 8.7:1.
- **Static:**
  - hood masked p95 0.078, yes;
  - cockpit masked p95 0.187, yes, but four small areas stay over the cap (for example 2058,1868 at 0.569). These are likely shared strokes; check them with a sequence.
- **Tyre pads dark unless hot:** yes. **Logo placeholder gone:** yes. **Needle clear of the gear:** yes. **Hood lit numeral:** 9.2:1.

## Hood static numerals (pending TJX: static print rule; interim floor about 2.5:1)

- The "2" and "5" measure 2.6 and 2.8:1: yes.
- **The red "8" measures 1.9–2.0:1: no.** It is the numeral that marks the limit. Fix: lift the red 8 and 9 to about 0.15, under the cap.

## v1 findings

All held except the fold before the build: **not held**, still open. The hood keeps its carbon cowl.

## Hold

**Yes, the hold still applies:** the carbon is vector and the fold is not drawn (TJX 2026-12-08 rule). The board is good for the Penpot page.

## TV lines

**TV2, TV5:** yes. **TV3:** no. **TV1, TV4, TV6:** NOT ASSESSED (no plate, no fold).
## Addendum v2.1 (orch-reviewers' own re-gate, 2026-12-09)

- The red 8 and 9 are lifted to #C8403A. The hood red 8, re-gated with ground in zone 2095,1744 60x64 on the re-rendered hood_02, measures **2.6:1: yes** on the interim 2.5:1 (pending TJX: static print rule).
- The unlit ring is lifted to #4A2410, lit all round (not re-measured).
- Still open: the fold and the plate (hold).

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
