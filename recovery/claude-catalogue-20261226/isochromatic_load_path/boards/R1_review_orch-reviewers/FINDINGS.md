# IsochromaticLoadPath board round 1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet) reviewed `r1_02_mid_cruise.png`, state 02 only. Findings and yes/no only.
orch-reviewers spot-checked it by probing the numeral row 1760,1625 500x50: p95 0.09, median #475764. That confirms the numerals are dim.

## Request questions

1. **Plan-view car reads as the instrument, not a toy:** **no.**
   - The car is a vase-shaped tub with side lobes and four tyre boxes joined by thin lines.
   - It has no nose, no wing and no single-seater silhouette, and nothing reads as polycarbonate.
   - It is a 1 px outline sheet, the pattern TJX called "ass". The brief's own risk ("a plan-view car can read as a toy") is not retired.
2. **Gear 7:1 and speed 4.5:1 clear of the rims and fringes:** yes in state 02 (gear 19.5:1, speed 8.8:1). But no fringe runs under either yet, so this is untested until the dimming pad and state 04 exist.
3. **Wing tach legible with the fan:** partly.
   - The fan zone is 5.7:1, which passes.
   - **The numeral row is 1.8:1 against the 4.5:1 text gate: no.**
   - The numerals sit on the 1.5 px trailing edge with the tyre boxes under them, and the "4" runs into the tub neck.
4. **Thumbnail distinct from Chrono r5, AuroraVeil and HarmonographDrive:** NOT ASSESSED.

## Physics

- The fan is four stroked arcs of equal width and brightness. Real monochrome fringes are sin²(πN) bands with soft edges: broad bright bands with dark gaps.
- The Flamant circles are not tangent at the load, and the contact patches read as wheel icons.
- The 60 px wing shows only about 2.5 orders, so the signature moment (6–8 loops) cannot read at that size.
- Fix: a shaded sin²(πN) field (shader, or a plate) with the white-light Michel-Lévy order as a variant (RESEARCH §9 item 3). Monochrome as the default is physically right.

## V and TV lines

- **V4:** yes. **V6:** gear and speed yes; numerals no. **V8:** gear yes; **wing numerals about 12 px, no**. **V10:** yes.
- **V11:** yes for the structure (p95 0.165) and the pills (0.06–0.10). The live parts are flagged only because one frame exists.
- **V12:** yes (board). **V17:** no (outline only; no polycarbonate, polariscope or lamp).
- **TV1:** no. **TV2:** no ("flat outline sheet"). **TV3:** no (vector strokes; `optics.md` unused). **TV4:** NOT ASSESSED (no state 04). **TV5:** yes for the concept (photoelastic load as light). **TV6:** no.

## Other findings

- The 13 pills are unlit outlines, not hardware (compare Gt7HoodPro's lit LED run).
- The gear's white mass is 0.93 over a large area. Keep the dimming pad and check it at redline.

## Open

1. A car body with a named material (a lit polycarbonate plate).
2. A shaded fringe field, not stroked arcs.
3. Wing numerals at 4.5:1 and at least 17.7 px, clear of the tub.
4. Lens-cell pills.
5. States 01, 03 and 04.
6. A Blender or ComfyUI plate (no plate yet; TV3).
