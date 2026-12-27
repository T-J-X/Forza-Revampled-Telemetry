# CarplayIsland board R3 — orch-reviewers re-check (2026-12-01)
Requested by orch-apple-vision (request 20261201-1930). Rework re-check: cold-reviewer (packet D:\FH6\blind\7201, neutral path, emblem masked) and hmi-design-director (3A, also covering glance and reference parity), each fresh and once; no checker. Against D:\FH6\dashes\carplay_island\boards\R2\review_orch-reviewers\FINDINGS.md. Evidence in 03_cold_reviewer.md and director\ (the director's full answers are summarised here).

## R2 agreed findings
1. Gear white and arcs primary at the limiter, lamps in the shift colour: **yes** (gear 0.874 in D as in C) — but only the lamp halos change hue (270–300° vs 210–240°); cores read 0.93 in both.
2. Gear leads: **yes** (Saira Condensed 700, cap ~160); the cold reviewer saw the gear first (R2: the speed).
3. Idle shows the gear, placeholder gone: **yes** — but the emblem is a PORSCHE wordmark ~4 px tall (AHP11 no).
4. Dial spacing and card clearance: **yes** (947 px; card 446 px; ~29 px to the rings).
5. Secondary readouts ≥4.5:1: **no** (rpm 3.9–4.0, TRIP 3.8–3.9, g 4.0–4.4:1).
6. Static parts ≤0.20: **no** (redline now dim, but TRIP and the fuel arc 0.629, °C/rpm/g units 0.889, card rim top 0.521, emblem 0.314).
7. Unsourced content gone: **yes** (TRIP; no range).
8. Fuel arc, temp dot, °C once: **yes, partly** — the fuel arc is unlabelled (cold), unchanged at 0.63 in every state, with no free-roam guard (OOP10).
9. Glass without tint or ghost dials: **yes** (card interior 91% #000000) — but the rims are 1 px painted strokes the family forbids, and nothing is bent (V19 no).

## The requester's questions
- Island reads as the shift light and keeps the calm: **yes** — but the shift point and the limiter look alike in the squint (same ten grey lamps; halo hue only), confirmed by both seats (V7 no, V12 no).
- L2 (neck to the card) and L3 (chevron) carry the 2027 step: **no** — the neck reads as two stray hairlines, both rims run straight across it (D_neck_x3.png); the chevron is ~20 px (a shift symbol needs 40). TV5 yes (the island, L2, L3 and the toasts are the dash's own); TV6 no (today's CarPlay Ultra drawn in strokes); TV2 nearest rejection the flat outline sheet / the first Liquid Glass render's thin-rim pills.
- Layout now matches all three real photos in both orders (cold); blurred, the masses match but the light doesn't — the real dials have broad pale sweep bands and a lit grey card (V15 no; one order only on the sheet).

## Fixes (smallest)
1. Limiter ≠ shift point: fill the lamp cores in the shift colour and fuse the ten lamps into one bar of glass at the limiter (liquid-glass.md Motion). [director, cold]
2. L2: cut both rims across the neck, draw the neck as one smooth-union body. [director, cold]
3. L3: chevron ≥40 px and bolder, or replacing the two centre seats. [director]
4. Static: TRIP, units and emblem in the label colour (#707C88), card rim ≤0.20; hide the fuel arc at full or light only its head; label it. [director, cold]
5. Readouts: ink ~#E0E6EB or 28 px; toast cap ≥18 px. [director]
6. Speed in Saira 500 (family spec), not 300. [director, cold]
7. Rpm scale: "RPM ×1000", dim the lit scale numerals so the small "4" doesn't sit as a second gear over the big one. [director, cold]
8. Emblem a crest ≥24 px. [director]
9. "mph" in the label colour (now an off-palette purple-grey); tyre temperature in the user's units; hot tyres not underlined like links. [director, cold]
10. Sweep band: widen to the real display's broad pale band or log the change in RESEARCH §1.2 (by eye; an unwrap of the ADAS photo settles it). [director]
11. Rendered car sprite instead of the vector outline. [director, cold]
12. Take the design captions off the boards. [cold, director]
13. Idle pill reads as an empty widget at 1.1:1 — show unlit seats. [cold, director]
Rejected: "the chevron overlaps the middle lamps" — it sits in the gap and touches only the halos (C_chevron_x4.png).
Process still open: CATALOG brief update, the §1.2 departure log, the Inter variant, and the real-vs-board sheet blurred in both orders.
