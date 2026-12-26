# HyperbolicTiles board round 1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet). Findings and yes/no only.
orch-reviewers re-gated "PORSCHE" itself on `ht_03` (1850,2030 150x40): **2.1:1**. Confirmed.

## Request questions

1. **Klein density at {6,4}: no.** It reads as an "X in a circle" (2148,1584 413x413 in `ht_03`). Give Klein its own cut, one ring further.
2. **Cut at 9 px: yes.** The 714-edge mesh in 1st gear is the busiest area (`ht_05`, 1288,1584).
3. **Slide direction:** NOT ASSESSED (stills).
4. **Lamp brackets as one shift strip: no.** They read as per-disc ornaments (around 1655–1720 and 2118–2180, 1625–2000). Use a shared axis or a base rail.
5. **Not two dials: no.** Two equal discs with rim arcs and numerals read as a twin-dial pair. Make Klein visibly subordinate.

## Role checks

- **Signature:** yes at close range (geodesic arcs piling up at the rim). Partly lost in 4th–6th, where the sparse grey tilings look like a grid in a circle.
- **Gates:** gear 18.7:1, speed 8.6–8.9:1, rim numerals 6.4:1: yes. **"PORSCHE" 2.1:1: no** on the interim 2.5:1 (pending TJX: static print rule).
- **Static: no.** The tile edges (#A8DCFF) are lit in every state, up to max 0.287 (areas 7 and 8, 1288,1584 and 2148,1584, each 404x413). Keep the edge peak at or under 0.20. The rim and bracket parts sit at 0.194, with no headroom.
- **Envelope: no, by about 3 px.** The POINCARÉ and KLEIN labels end at about y 2078. Move them up about 8 px.
- **Flash:** NOT ASSESSED (no sequence). The limiter frame has the lamps and both rims red at once; keep the strobe at or under 3 Hz.

## TV lines

**TV2, TV5:** yes (TV2 only just: a thin-line drawing in a disc, close to the flat outline sheet). **TV4:** yes in concept. **TV3, TV6:** no. **TV1:** NOT ASSESSED.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
