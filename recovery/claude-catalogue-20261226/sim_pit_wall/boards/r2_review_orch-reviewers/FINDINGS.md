# SimPitWall board r2: first review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only. The board is `r2_04_drift_braking.png` (one state), pasted at 1200,1515.
orch-reviewers re-gated the LIVE column itself (2445,1690 80x290): **4.4:1** (bright 0.175 on black). Confirmed.

- **Q1, pit-wall read:** yes. The g-g, the 24-sector envelope and the LIVE/MAX table read as an i2/M1 analysis screen. Gear 19.5:1, speed 15.9:1.
- **Q1, learned power curve:** **no.** The rail (1400,1570 1040x40) is 2.4:1, with no readable curve edge, and it is not tied to the rev bar's scale.
- **Q2, MAX held apart from LIVE:** yes. MAX is 1.6:1, a 1:1 read only, which suits a held value.
- **Q3, apart from SimInputTrace and BoschDdu:** yes, by layout (not side by side). Against Gt7CockpitPro and RackFocus: NOT ASSESSED.

## Findings

1. The LED row (1535,1520 740x45) uses green round cells in a pill. That is BoschDdu's CARTEK vocabulary, the one sibling echo. The fills are flat, and the row lights from the left (the open shared ShiftLights item).
2. The rail (1400–2440) and the gear ticks are not centred on the gear column at 1920, so the layout reads left-heavy.
3. **LIVE readouts at 4.4:1: no**, by a hair. Lift them about 3%.
4. **Static:** NOT ASSESSED (one frame). Send the 4 states.
5. **Envelope:** yes. The "TJX" mark is the logo zone.
6. **Density:** gear and speed can be found in under 150 ms. The table and the g-g sit under 0.2.
7. **Material:** all flat vector. The reference is a software screen, so flat is faithful, but it reads as widgets beside Gt7HoodPro.

## Recreation

The board is monochrome grey with one blue, while i2 uses dense colour-by-speed scatter and traces. That is a reported recreation gap, so the 2026-12-08 rule applies: hold for plates and a recolour.

## TV lines

TV1, TV3 and TV6 are no. TV2 is closest to the first Liquid Glass "phone widgets". TV4 is partly. TV5 is yes as an idea, with loose fidelity to ref_01.