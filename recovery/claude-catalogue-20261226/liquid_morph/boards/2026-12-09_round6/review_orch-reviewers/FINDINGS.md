# LiquidMorph board round 6: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A/3C, Sonnet). Findings and yes/no only.
orch-reviewers spot-checked the board's `z_gear_stage_3x.png`: a dotted 1 px inner ring around a flat, sharp "4", with nothing behind the lens bent. Confirmed.

## Round-5 open items

1. **Bars refracted at the drop edge: no** (about 85% sure). They are straight bands with a small step at the rim, with no curvature and no dispersion (`z_bars_edge_3x.png`).
2. **Real lip step: no.** The dotted 1 px ring is still there (`z_gear_stage_3x.png`).
3. **1.15x:** not clipped, yes. **Real optics: no.** The glyph is drawn larger (180 against 124 px); nothing behind the lens is magnified.
4. **Bridge as clear glass: no.** A cyan kink stays at the apex (`z_join_braking_3x.png`); the grey haze is gone.
5. **Rpm numerals:** yes, live (6.5–7.1:1). The unlit numerals are 2.9–3.4:1.
   - **MPH 4.1:1 and HP·PEAK 4.0:1:** they pass on the interim 2.5:1 for static print (**pending TJX: static print rule**) and fail the old 4.5:1.
   - **HP·PEAK still sits outside the ±720 envelope** (cut off in `lm6_crop_cruise.png`): no.
6. **OpticalGlass or a Blender plate:** NOT ASSESSED (canvas board).

## Gates and static

- **Gear:** 14.0–14.2:1. **Speed:** 8.6–9.2:1. **Power:** 6.6–7.4:1. All yes.
- **Labels:** 0.194, yes.
- The rpm "0" numeral is lit in every state at 0.555 (1496,1533). Check it with a sequence for burn-in.

## TV lines

**TV1, TV2, TV3, TV6:** no. **TV4, TV5:** yes.

## Common thread

No lens on the board shows real glass: no sampled bend, no dispersion, no thickness-dependent Fresnel. This is the same point Shibuya v1r10 and Sapphire v1r6 failed on.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
