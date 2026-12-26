# HakosukaS20 board R2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `02_full.png`, `glance_02\` and a probe. Findings and yes/no only.
Request: `requests\20261201-1800_HakosukaS20_board.md` (Round 2). Renders: `..\r2\`. References: ref_13, ref_14, ref_15, ref_20.

## R2 changes

| Change | Lands? | Evidence |
|---|---|---|
| Light condensed print, weight 300 | yes for weight; **no** for evenness | The print matches ref_20, but tach 30–60 and speedo 80–140 are dimmer than the rest (`02_full.png`). Tach "40" zone: 2.4:1 against 4.5 (re-gated with ground, `glance_02\`). Real print is uniform |
| Needles 5 px with a short tail | partly | The weight matches. The tips run through "40" and "120" (`02_full.png`), and "80" and "220" in 03. In ref_20 the tip stops in the ticks. The tails cross "X100" and "Km/h" |
| Smaller hub with a chrome ring | yes for size, no for material | It reads as a grey ring with a plastic dot, not ref_20's polished ring on a black disc |
| BRAKE and BEAM round lamps, CHG small lamp | yes | matches ref_20 and ref_13 |
| Drums at 168 px | yes for 0 and 240 | but the drum covers "Km/h", and the red arc meets the drum's corner |
| Logo box and title removed | yes | |

## Open questions

- **Q1, (a) drums against (b) needle only:** (a) shows speed twice, the fault TJX named on PorscheAnalog; ref_13 shows needle plus odometer only. (b) matches ref_13. Its cost: no speed digit, and a 5-digit odometer in the old slot can read as speed. The seat leans to (b) but is under 97% sure, so it is TJX's call. If a number is wanted, show it once, small, in the gear bay.
- **Q3, gear bay:** kept, as a departure from the car. Gear 12.7:1 (yes). A dark half-flap arc clips the top of the "4".
- **Q4, apart from PorscheAnalog:** yes on layout. The risk left is the bezel and slab look.
- **Q5, jewel row:** not on the car. Unlit, it reads as dark rivets. Keep it only as the shift strip.

## Does it read as the KPGC10 binnacle? Partly

1. **One rounded backing slab** (about 1420x540, #1A1A19) instead of ref_14/15's separate black cowls in a moulded dash. That is the forced backing panel in `tjx-verdicts.md`, and also a large lit burn-in area. Fix: separate cowls on true black.
2. **Bright polished bezel rings.** The real cowl lips are matte black (ref_14, ref_20).
3. **A thin red second hand to 70 on the tach.** It is not on the car and strikes through "70". Remove it, or document it as a shift marker.
4. **No limiter face wash in 03,** which the family spec asks for from 92%.
5. **The speedo band is a wide solid arc,** where ref_13 has a segmented yellow band from 100 to 200. If deliberate, log it.
6. **Flat vector faces with a diagonal sheen.** This needs the Blender plate (DESIGN_BAR §3, "never flat modern UI posing as retro").

## V lines and the static cap

- **V6:**
  - gear yes (12.7:1);
  - speed yes in (a) (8.0:1); in (b) there is no digit;
  - tach numerals **no** (2.4:1);
  - BRAKE/BEAM labels **no** (3.7:1).
- **V11 / #7C:** **no.** `static` p95 is 0.184, but the bezel's top highlight probes at p95 0.79, median 0.33 (region 1560,1586 120x8, confirmed by orch-reviewers). The tool merges it into one large area, so it does not list it.
- **V4, V5, V10, V13–V17, V19–V26:** NOT ASSESSED (board).
- **TV1:** no. **TV2:** no (closest to PorscheAnalog's "amateur hour" bezels and slab). **TV3:** no. **TV4:** NOT ASSESSED. **TV5:** partly. **TV6:** NOT ASSESSED.

## Open before Blender

1. Q1, (a) or (b) (TJX).
2. Even print brightness.
3. Needle tips stop in the ticks.
4. Drop the slab and the bright rims.
5. Remove the red second hand.
6. Limiter wash.
7. Labels to 4.5:1.
