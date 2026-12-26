# MclarenSlimDisplay board v1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `02_full.png` and `glance_02\`. Findings and yes/no only.
Request: `requests\20261208-2300_MclarenSlimDisplay_board.md`. Renders: `..\v1\`. Side by side: `v1\sheet_board_vs_real.png`.

## Request questions

1. **Reads as the McLaren full binnacle and the slim strip, never a sibling or Gt7HoodPro: no.**
   - **Cockpit:** the parts are there (orange ring, 6 at 12, a big orange gear, boxed MPH). But the real 720S is one lit display, with orange glow behind the tach, a red-to-orange arc and a rim-lit chrome needle. The board draws flat orange fills in a flat grey slab (luminance 0.10–0.12), the AmgOneF1 first-build pattern.
   - **The white needle cuts through the gear numeral** (`02_full.png`, confirmed). The real display keeps it clear.
   - **Hood:** 12 chunky white blocks and a rail read as the GT7 bonnet strip, not the real thin grey/red bar over a baseline scale.
2. **Carbon cowl as the legibility pad:** no as drawn. It is a flat vector slab (static p95 0.025) with no visible carbon. Legibility over a bright bonnet is NOT ASSESSED; a run over a bright backdrop would settle it.
3. **Fold not drawn, hinge unknown:** yes, acceptable for a board round. The fold frames are still to be fetched, and a fold or cross-fade is needed before a build.

## V lines and the static cap

- **V6:**
  - cockpit gear **no**: 5.6–6.4:1 against 7:1 (orch-reviewers re-gated 02 at 6.3:1 with ground);
  - speed and power yes (5.6–10.5:1);
  - hood gear and speed yes;
  - **hood rpm scale numerals no** (1.9–2.1:1 against 4.5).
- **V10:** **no.** The white needle and the MPH box outrank the orange gear in the blur. The gear should lead: brighten it, or dim the box outline.
- **V11 / #7C:** **no** for these static outlines at 0.888: the MPH box, the G-ball ring, the hood speed box and the hood baseline tick. Cockpit p95 is 0.182 otherwise. Fix: outlines to 0.20 or less, or make them live.
- **V12:** the red 8–9 limit is correct. The green tyre pads are lit with nothing wrong, which goes against the family's "alarm by exception".
- **V17:** no (flat slabs).
- **Backing panel:** the cluster-wide bezel slab (about 1280..2560 x 1555..2035) is not on the 720S, which is the forced backing panel in panel-context.md.
- **Dotted "LOGO" placeholder** in the right panel: it must not show in a final render.
- **Envelope:** yes (cockpit and hood).
- **TV1:** no. **TV2:** no (AmgOneF1 flat zones; PorscheAnalog's plastic bezel). **TV3:** no. **TV4:** NOT ASSESSED; the fold is the obvious moment. **TV5:** partly (part-for-part 720S). **TV6:** no.

## Open before Blender

1. The real display's light: glow behind the tach, the arc and a rim-lit needle (the Blender plate replaces the slab).
2. The needle clear of the gear.
3. Gear 7:1 and rank 1.
4. Static outlines to 0.20 or less.
5. The hood strip as the real thin bar, with the scale at 4.5:1.
6. Tyre pads dark unless there is an alarm.
7. The fold before the build.
