# T50Floodlit board v3: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only.
orch-reviewers re-ran `static` over the five `full_0*.png` (region 1200,1515 1440x560). The static dial numerals around the arc read **p95 1.000** (areas 1, 2 and 4–10, for example 1859,1603, 2034,1648 and 1740,1734). TYRE STATUS is 0.41 and POWER 0.60. Confirmed.

## v2 items 1–9

| Item | Held |
|---|---|
| 1. Placed lamps, falloff, lit lip | **yes** (lit from one side; the lip is thin at 1:1) |
| 2. Smooth colour change | **yes** (a soft orange wash; flashing NOT ASSESSED from stills) |
| 3. Two soft needle shadows | **no**: one soft band; a second shadow is not separable (`needle`, 1680,1780 at 3x) |
| 4. Spun cap, bigger gear | **yes** (gear 15.8:1) |
| 5. Brushed face, machined bezel | **no**: the bezel is a dark vector ring, the face has procedural streaks, and nothing reads as metal (PorscheAnalog pattern, softened; plates not rendered) |
| 6. 271° sweep | yes by eye (not unwrapped) |
| 7. Arched panes | **yes** |
| 8. No crown dots | **yes** |
| 9. LOGO placeholder out of `full_*` | **yes** |

## Gates and static

- **Gear:** 15.8:1. **Speed:** 6.1:1. Both yes.
- **Static: no.** The overall p95 of 0.096 hides it: the white static dial numerals (8–13) sit at 1.0, TYRE STATUS at 0.41 and POWER at 0.60. Naming them is not dimming them, and static white numerals are a burn-in risk. Fix: dim the numerals and labels to about 0.20 or less. Under the interim rule (pending TJX: static print rule), they then need only about 2.5:1.

## New in v3

- In `crop_05` the needle at 11k crosses the OIL TEMP label.
- The numerals use Oxanium 800, heavier than ref_01's slim grey-white.

## Hold

**Yes:** item 5 is an open hardware gap. The light and geometry are fit to carry into the plates; fix item 3 on the board first.

## TV lines

**TV1, TV3, TV6:** no. **TV2:** not yet clear of PorscheAnalog. **TV4, TV5:** partly.

## v3b re-gate (orch-reviewers' own, 2026-12-09)

`static` over the five re-rendered `full_0*.png` (1200,1515 1440x560), with `specks_3x.png` (1730,1570 300x140 at 3x of `full_02`):

- **Numerals: yes.** Dimmed (#777A7F), and no longer flagged.
- **Static: still no.** The remaining over-cap areas are not specks:
  - **OIL TEMP legend:** 1907,1650 31x23, **p95 0.834**. White static text.
  - **Major tick marks:** 1747,1669, 1800,1617, 1866,1584 and 2009,1601, **0.67–0.70**. The white major ticks by 8, 9, 10 and 12. The flagged part of each is only what the needle never covers across the five states; the whole tick is the same white.
  - Area 1 (1895,1773) is the gear: live.
- Fix: bring the major ticks and the OIL TEMP legend to 0.20 or below, as the numerals were.
- **TYRE STATUS and POWER at 1.4–1.6:1:** the submitter's figure, a no on the interim 2.5:1 (see the message reply).

## v3c re-gate (orch-reviewers' own, 2026-12-09)

- **Static:** the OIL TEMP legend is no longer flagged. The major ticks (1745,1667, 1797,1614, 1865,1582, 2009,1599) now read **p95 0.204, max 0.207**, a hair over 0.20; one step darker clears them. The rest is the live gear and 2–3 px specks (1240,1913, 1391,1913, 2476,1945).
- **TYRE STATUS and POWER:** removed. Nothing left to gate.
- **Two shadows (item 3): yes.** `z_shadows05.png` (state 05, needle between the lamps) shows a soft band on each side of the needle.
- **OIL TEMP crossing:** the reason holds. ref_01 has the legend on the needle's path under 10–11.

## v3d re-gate (orch-reviewers' own, 2026-12-09)

- **Static: yes.** Only the live gear (1895,1773) and three 2–3 px specks (1240,1913, 1391,1913, 2476,1945) remain over the cap; the ticks, numerals and legends are under it.
- **Glance (submitter's run):** numeral 10 is 2.4:1 in one state against the interim 2.5:1, a marginal no; the rest are 2.5:1 or better. Gear and speed are yes.
- **Still open:** item 5 (machined bezel and brushed face), so the hold for plates stands.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
