# HakosukaS20 board r6 (2026-12-22)

Asked for by TJX on 2026-12-22 ("start board r6 now"), after Lead · Design's answers 179 to 183. A drawing: it settles layout, print, sizes, colours and states. The metal, the vinyl and the glass become real in the one Blender round that follows.

Sources in `src\` (`.txt`, scratch tools, not in the repo): `print.js` and `digits.json` (the car's own figures, traced from `ref_20`), `gen_r6.js` (print, windows, pointers, lamps), `compose_r6.py` (cowls, cone, lamp light, logo), `board.sh`, `checks.sh`. Printed results in `checks\`.

## Pictures

| File | State |
|---|---|
| `01_rest` | 900 rpm, N, 0 mph |
| `02_cruise` | 5,200, 4th, 118 mph |
| `02a_build_up` | 8,300, 5th, 146 mph; the shift point is 8,439 (0.97 x 8,700, the default) |
| `02b_shift` | 8,500, 5th, 149 mph, the review's held shift |
| `03_limiter_on`, `03c_limiter_off` | 8,680, 5th, 152 mph: the jewel lit and dark, the line round the gear steady |
| `03b_limiter_no_strobe` | the same with the strobe switched off: the jewel steady |
| `04_drift_handbrake` | 7,100, 3rd, 74 mph, BRAKE lit |
| `05_kmh`, `06_mph_double`, `07_kmh_double` | the other three speed faces; `05` also has the car's own zone at 7,500 rpm |
| `08_face_light_dark` | Face light "Dark": the print stays, at 0.195 |
| `proof_car_r5_r6`, `faces_mph_kmh_doubled`, `states_sheet`, `beside_film`, `on_the_carbon_cover` | sheets |

## The car and r6

T is the radius where the ticks end: 491 px on `ref_20`, 110 px here. The car is measured on the photo named, r6 is the generator's own number.

| Part | The car | r6 |
|---|---|---|
| T as a share of the face radius | 0.67 (`ref_21`) | 0.64 |
| Long ticks: start, width | 0.786 T, 0.026 T | 0.786 T, 0.039 T |
| Short ticks: start, width | 0.863 T, 0.013 T | 0.855 T, 0.026 T |
| Coloured band | 0.90 T to T, the ticks run through it | 0.88 T to T, the same |
| Numerals: nearest edge, height | 1.07 to 1.08 T, 0.205 T | 1.07 T, 0.243 T |
| X100 and RPM: centre, height | 0.49 and 0.79 T, 0.136 and 0.168 T | the same |
| BRAKE and BEAM: centre, height | 1.08 T, 0.075 T | 1.055 T, 0.113 T (12 px floor) |
| Their lamps: centre, across | 1.225 T, 0.175 T | 1.265 T, 0.175 T |
| Screws: out, above the pivot, across | 0.51, 0.06, 0.12 T | the same |
| Pointer: tip, tail, width | 0.89 to 0.91, 0.30, 0.047 T | 0.885, 0.29, 0.047 T: it ends where our wider band starts |
| Hub collar across | 0.307 T | 0.316 T |
| Trip window | 0.86 x 0.29 T, 0.35 T above | the same |
| Odometer window | 0.89 x 0.33 T, 0.40 T below | the same |
| Second thin tick beside the speedometer's 0 | 0.056 T clockwise (`ref_13`) | 0.058 T |
| Small gauge sweep | 23 degrees each way (`ref_21`, OIL) | the same |

Every numeral on every face stands 8.0 px or more outside the ticks and the band, 4.1 px or more inside the edge and 6.0 px or more from the next one (`checks\numerals.txt`).

## Places (4K px)

| Part | Where |
|---|---|
| Rev counter, speedometer | (1610, 1815), (2230, 1815); face r 172, cone to 206, ring to 209, lip to 248, foot 251 |
| Small gauges: AMP, OIL, TEMP, FUEL | (1280, 1729), (1280, 1901), (2560, 1729), (2560, 1901); face r 55, foot 80 |
| Gear slot | 98 x 218 at (1871, 1686); figure 134 px high in the dial's own lettering, shaded like a drum |
| Limiter jewel | (1661, 1893), lens r 14, in the freest spot of the sheet: 14 px to the nearest print (`checks\gaps.txt`) |
| Logo or name | 230 x 17, centre (1920, 2028) |
| Pane of black glass on the cover | 12 px outside every mark, one flowing outline, 1464 x 526 |
| Smallest gap between two parts | 10.0 px |

## Light

- Print and ticks: one constant level, 0.45. Yellow 0.30, red 0.07 at rest.
- Rev zone: yellow over the 500 rpm before the live shift point, red from there to the last tick. Build-up warms it over the last 1,500 rpm and throws light on the sheet inside it.
- Shift: the zone burns fully from the yellow to the limiter, with a weaker spill beyond, and two lamps light the ends of the gear slot. Steady, and the brightest state.
- Limiter: the ends of the slot go out, a lit line runs round the gear, steady, and the figure keeps its light. The zone steps down to 55 %. The jewel is the one strobe: 28 px, white when lit, dark when off. In code the line and the zone read `sig.limiter_held`, the jewel `sig.on_limiter`.
- Hardware alone: p95 0.047, peak 0.35, brighter than 0.20 on 0.6 % of it (`checks\hardware_only.txt`). The key moves with lateral G.
- The cone mirrors the print upside down, soft and strongest at the top, as on `ref_21`, and picks up the zone's and BRAKE's colour.

## Out of this round

The compact layout: it comes after the merge with a board of its own (shared rules, 2026-12-22).

## The fresh reader (one run, 2026-12-22 21:01, before the last changes)

Packet `D:\FH6\blind\2261\`, the logo masked, neutral names. It could not name the car: "Don't know", and said that its start text had shown it our branch name.

| It said | Answer |
|---|---|
| All eight gears right; speeds within 6 mph; rest, cruise, shift and the lit limiter in the right zone | kept |
| At the shift "the digit turning from white to amber is the only shift cue I could see, and it is easy to miss"; the dark half of the limiter looked the same | fixed: lamps at both ends of the slot (6.5:1 at the glance), a line round the gear on the limiter (3.5:1 or more) |
| Mirrored figures on the cone "read as a second, garbled set of numbers" | fixed: soft, uneven, strongest at the top |
| Hubs are flat grey discs | improved: dark cap in a brighter ring; the ring keeps the metal cap of 0.35 |
| Bands and names olive | fixed: the photo's hue, a little brighter |
| The unlit lens "looks like a brown button" and crowds the 100 | fixed: dark glass, moved to the freest spot of the sheet |
| The 4 is flat white and nearly touches its window | fixed: smaller, shaded like a drum, a wider slot |
| The needle's tip blends into the band | fixed: it ends where the band starts |
| The grain of the vinyl is coarse | improved; the Blender round makes the real one |
| Faces even and flat, no glass | open: the sheet, the glass and the hood's shadow come in the Blender round. The face has to stay dark, or the print falls under 2.5:1 |
| Numerals thicker and duller than the car's | on purpose: the car's own thin stroke passes the glance nowhere |
| Dials float as separate rings | on purpose: no slab (ruled at r2 and r3); the cover's black glass joins them (`on_the_carbon_cover.png`) |
| AMP and TEMP: the needle covers the middle mark | as on the car |
| Small gauges and counters cannot be read at a glance | they are second-rank print; each passes 2.5:1 |
