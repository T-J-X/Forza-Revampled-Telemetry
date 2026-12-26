# R4k · Final drive on the R4i drawing

The 24 full board frames, 8 white bonnet fits and 8 GT-R fits were regenerated independently. Each was compared byte for byte with its approved source. Four compact limiter frames use the 85 percent white comparison as the source. The others use the later pearl at 0.60. The GT-R is 526 px across. The two larger views retain their 8 px white band. The two flashing bars cover 760 px before fitting.

| View | Byte matches | Glance checks |
|---|---:|---:|
| cockpit plain | 8/8 | 48/48 |
| hood plain | 8/8 | 48/48 |
| compact plain | 8/8 | 48/48 |
| gtr plain | 8/8 | 48/48 |
| hood white | 8/8 | 48/48 |

The earlier central 64-pixel GT-R sample measured 0.3660 against 0.1376. The shift led the whole frame by 7491.57 to 7462.07. Keep the brighter shift in the kit and rerun on the actual glass. At 0.90 drive the fitted frame lost the lead.

The distance and lap checks in measureLap9.log report the scaled and fixed-size surrounds separately. At 0.430 and 0.448 the lap read 4.3 and 4.2 with the scaled box. Over the same images a nine-pixel surround reads 5.1 and 5.2. The minimum over seven nine-pixel surrounds is 5.1. Keep both trials for the hardware check.

Only the drawing is approved in #217 and #276 with the agreed follow-ups. Compact implementation comes after the merge. The release, hardware and on-road checks are still separate.
