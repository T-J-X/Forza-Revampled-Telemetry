# GeodesicWell board R2.3 (2026-12-22, 08:28 UTC)

R2.2 passed (Lead · Design, 5 yes). R2.3 makes its two changes, and one I found while measuring:

| Change | Result |
|---|---|
| The road runs from the ball to the sheet's horizon, behind the gear | 2.6:1 to 11.4:1 over 21 zones in the three layouts (limit 2.5:1) |
| The ghost 8s behind the speed are gone | digits keep their three fixed cells, so the units digit never moves |
| BOOST PSI and LAP are larger, in the MPH's typeface (cap 16 to 27 px) | 2.5:1 to 3.6:1. They were really 1.7:1 on R2.2: my zone there had caught the digits above |

How the road is laid: 1.5 s of travel at the present speed and yaw rate, then straight on as the sheet's own
geodesic. It never predicts a turn past 80 degrees. It has a dark bed, so it reads the same on the dark sheet and in
the lit cup.

Other checks on these frames: gear 19.1 to 20.7, speed 8.1 to 14.1, boost and lap 8.4 to 9.5, MPH 3.0 to 3.7; the
strobe's box is 38 x 28 px at most (limit 42); printed ink 0.191 (limit 0.20). Boost reads "no" under braking
because it is hidden there. Numbers: `selfcheck/`. Generator: `sources/gen_r23g.js`.

The limiter cup's 0.5 s hold (RL13 note) is code, not board: it goes into `motion.rs` with a bouncing-revs test.

## The compact layout in two cockpits (09:10 UTC)

`P2_R23_compact_on_cars.png`: redrawn at each car's scale, 1:1 over a real game frame. At the GT-R's size (0.438x, the
tightest car), six states: gear 15.3 to 17.3, speed 6.6 to 8.9, MPH 2.7 to 3.6. The road still reads as a road.

## One stretch of road that does not read (09:18 UTC)

Hood, hairpin: the last stretch to the right of the lap time (560 to 680 px from the anchor) measures 1.2:1 against a
limit of 2.5. The road fades out behind the lap time's dark pool there, and it is the far end of a 25 m corner. The
other 21 road zones in all three layouts are between 2.6 and 11.4. The lap time itself keeps 9.1:1. I leave it: a road
drawn over the lap time would cost a number to save a line.
