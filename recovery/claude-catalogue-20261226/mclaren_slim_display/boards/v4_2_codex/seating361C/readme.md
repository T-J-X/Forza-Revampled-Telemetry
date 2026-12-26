# Housing switch study · 23 December

Both sides use the same bevel and opening from 4096 vertices per panel. The outer carbon and suede come off together. This sheet tests the design, including a simplified outer case for Sport and Compact. The lighting on the outer materials is a placeholder until the film comparison and the two hardware keys pass.

| Screen | Pixels removed outside the bevel | Identical interior pixels | Gear | Speed |
|---|---:|---:|---:|---:|
| Sport | 36504 | 716794 | 8.6 | 12.2 |
| Track | 75675 | 445994 | 19.7 | 13.2 |
| Folded | 64725 | 106184 | 13.4 | 12.8 |
| Compact | 10511 | 621584 | 8.9 | 16.5 |

Pixel equality is tested a pixel inside the aperture to exclude the outside antialiasing. Housing on has to cover all of housing off. See windows.json, frames.sha256, housing.png and the full size pairs ending in -one.png. The test lives in masters/v42/seatCmp361b.py, with its complete findings in seatCmp361b.log. The two prior exports, seating361 and seating361B, are the silhouette draft and a failed alpha composition. Do not promote either one.

All 77 zones per run passed except the original broad folded red sample. At full size the emitter is #ff5445 in both Track and Folded, per #313. In Folded the broad box crosses into green and blue. It returns 2.6 with the housing and 2.9 without. With x held inside the emitter and the background above it, the same picture returns 2.9 and 3.6. See beam-on.txt and beam-off.txt. This is a graphic with a 3.0 target. The thin slot beneath the bar is also lit by the scale and returns 2.5.

To isolate the outer material, the comparison in carbon/red-constant.png varies only the 64725 pixels removed when the outer frame is turned off. All 11 rows in carbon/sweep.csv keep the actual LED bytes. In the upper surround the 90% treatment reached 3.0, 70% reached 3.1 and 40% reached 3.3. Across both edges the 80% treatment first reached 3.0. The broad box stays under 3 even when the entire carbon backing is dark. Keep the approved red. Recheck the area just above the emitter closely on the actual brow in both keys with its actual material, and give the full set of measurements to Lead Design.
