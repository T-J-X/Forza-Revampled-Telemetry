# Tourbillon live type at native size

## Decision

Keep the original. Changing the size alone did not clear the agreed limits of 7 for the gear and 2.5 for the unit across the eight samples. The speed stays at 5.5 to 7.1 throughout. The larger gear also competes with the speed.

All trials used the same instrument layers and the same state packets as the 16 Penpot exports. The local test build used Barlow Condensed 600, TJX and a 9,400 rpm limit. The driver-facing materials and branch were left untouched.

| Alternative | Gear size | Unit size | Gear in original box | Gear in wider box | Unit in original box |
| --- | --- | --- | --- | --- | --- |
| Original | 26.5 | 13.0 | 3.5–4.2 | 4.3–4.6 | 2.0–2.9 |
| B | 35.5 | 16.5 | 3.6–4.6 | 5.0–5.9 | 1.8–2.4 |
| C | 39 | 18 | 4.2–5.2 | 5.6–6.7 | 1.7–2.2 |
| D | 41.5 | 17.5 | 4.3–5.7 | 6.1–7.3 | 1.7–2.2 |

## Reproduction

The control matched all eight 4K premultiplied exports under live122/on by file hash. compare.py then verified every channel. Across the 24 additional frames, differences were confined to the two small text areas. Coverage was unchanged. See changed-B.json and changed-CD.json. size-options.png is the 1x comparison from visual-review sheet. candidate.rs is the test source and previous holds the instrumentation before the experiment.

Each fixed folder contains eight visual-review glance reports. The original rectangles were 1832,1883,24,26 and 1903,1916,32,15. The additional rectangles at 1830,1880,34,32 and 1902,1919,36,18 test the effect of including more background. The preliminary numbers folders included a wider print rectangle too close to the digits. Exclude those runs from the decision. All three alternatives missed at least one state even in the larger gear area.

The experiment is isolated to the review output. The unmodified production readout is the only one to take to the hardware and legibility reviews.
