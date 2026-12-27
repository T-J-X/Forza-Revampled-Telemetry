# Small print at GT-R size · 23 December

The approved R4K drawing and four alternate letter treatments use the same 526-pixel opening. No counter, gear, horizon or cap changed. The folders type_distance and type_axes hold the whole set of reports. The first includes square surrounds. The second limits each sample to its own label, using the exact character extents of the colour change. The tool reduces by four then blurs at sigma 1.5, equivalent to six source pixels.

With a six-pixel square surround in shift, even R4K gave 2.2 on MPH and 2.4 on ODO. The 5th-percentile dark readings were 0.0408 and 0.0209. A larger square brought the neighboring live numbers into the ODO zone. Keep these diagnostics along with the normal acceptance tests.

The second run expands along x alone on MPH, and along y alone for ODO, mi and LAP. The comparison cannot include a live number beside ODO or above MPH. The range was 4, 6, 8, 9, 10, 12, 15 and 18 pixels. Here are the results for the nine-pixel surround already used on the lap counter. The original type also passes at eight through eighteen. Its two narrowest surrounds do not hold enough background. Read every sweep in type_axes/surround.csv.

| State | Ink | MPH | ODO | mi | LAP |
|---|---|---:|---:|---:|---:|
| shift | approved | 2.7 | 2.8 | 2.9 | 3.2 |
| shift | low | 2.1 | 2.2 | 2.2 | 2.3 |
| shift | heavy | 2.3 | 2.4 | 2.4 | 2.4 |
| shift | quarter | 2.4 | 2.5 | 2.5 | 2.6 |
| shift | mid | 2.6 | 2.8 | 2.8 | 2.9 |
| cruise | approved | 2.8 | 2.8 | 2.9 | 3.2 |
| cruise | low | 2.1 | 2.2 | 2.2 | 2.3 |
| cruise | heavy | 2.2 | 2.4 | 2.4 | 2.5 |
| cruise | quarter | 2.4 | 2.5 | 2.5 | 2.6 |
| cruise | mid | 2.6 | 2.8 | 2.8 | 2.9 |

Approved is R4K. Low uses the normal 0.195 limit. Heavy adds a dark key, with more weight on the fixed letters. Quarter and mid set the upper limits at 0.25 and 0.30. Even with three sigma of actual road around ODO and LAP, the original stroke at 0.195 stays under 2.5. The 0.30 study passes these checks, as does the approved lettering. The full hood also misses ODO at 0.195, even after the heavier stroke. See letters_light/comparison.png, letters195_weight/comparison.png, inkStudy.log and weight195.log.

Keep the original until Lead Design rules on #332. These are design measurements. Recheck the rendered pictures behind glass when the case is approved.
