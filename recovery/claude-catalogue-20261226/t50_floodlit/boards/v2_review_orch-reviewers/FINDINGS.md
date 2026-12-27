# T50Floodlit board v2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `dial_02.png` (1600,1515 640x560 of `full_02_mid_cruise.png`). Findings and yes/no only.
Request: `requests\20261208-1800_T50Floodlit_board.md`. Boards: `..\v2\full_01..04`, `crop_*`. References: ref_01 (night), ref_08 (day).

## Request questions

1. **Floodlit by hidden lamps, not backlit:** **no.** The face is an evenly lit blue-grey disc with hard-stepped ray wedges and concentric bands (`dial_02.png`, confirmed). It has no lamp-side falloff and no lip highlight, where ref_01 shows a broad right-hand glow. Nothing places the lamps. The pre-check's own R5 and R6 asked for this.
2. **Lamp change to the shift colour without flashing:** **no.** In 03 an orange wash in stepped wedges plus a rim line, not a light source changing colour. Seven red dots on the pod crown sit on top; the car has no lights there (pre-check R13 logs this departure). Flashing is NOT ASSESSED from stills.
3. **Gear on the hub cap leads:** partly.
   - The gate passes: 10.3–13.0:1.
   - In the squint view the cluster fades as one cool smear.
   - The digit is about 55 px in a hub of about 98 px, against the spec's hub R 102 and cap 150.
   - The hub is a flat dark disc, where pre-check R3 asked for a spun cap with a bright rim.
4. **The needle's two computed shadows as the signature:** **no.** At 4x the needle is a hard white line with no penumbra and no second shadow, so the signature does not exist at glance scale. R14's soft shadow (about 4 px blur, opacity capped at 0.3) is not drawn.

## Reads as the real T.50 tach? **No**

- The layout matches: 0–13, OIL TEMP, RPM x1000, both panes.
- ref_01 and ref_08 show a spun, anisotropic brushed face, a chunky machined bezel and a lit lip. The board has a stepped vector face and a flat dark bezel: TJX's PorscheAnalog pattern, "flat faces, plastic bezels".
- The sweep is about 295° where the photos show about 271° (pre-check R1).
- The panes are straight-edged, where the real ones curve round the pod (R12).
- A dashed "LOGO" placeholder sits on the face (`dial_02.png`).

## V lines and the static cap

- **V6:** gear yes; speed yes (5.6–6.8:1). The shift dots and labels were not measured.
- **V8:** gear about 55 px, yes. The pane labels at about 10–14 px are borderline.
- **V10:** **no** (the panes persist as strongly as the gear in squint).
- **V14:** **no** (the sweep).
- **V15, V16:** no.
- **V17:** no.
- **V11 / #7C:** structure p95 0.029, yes. Over the cap: the TYRE STATUS label (0.60) and the chapter numerals 8–13 with their tick blocks (0.72–0.83). They are legible marks, acceptable only if named; a sequence would separate them from live strokes.
- **V12:** partly yes.
- **V1–V5, V7, V9, V13, V18–V25:** NOT ASSESSED (board).
- **TV1:** no. **TV2:** no (PorscheAnalog). **TV3:** no. **TV4:** no (the shadow signature is not there). **TV5:** partly. **TV6:** no.
- Process note: the seat's `glance` wrote into the repo's gitignored `mockups/review/`. Future briefs pass `--out`.

## Hold

There are no plates for the face, bezel or hub. Under TJX's 2026-12-08 rule ("best of the best"), these hardware and recreation gaps hold the dash for new plates.

## Open

1. Floodlit falloff and a lit lip, from placed lamps.
2. Lamps that change colour smoothly.
3. The needle's two soft shadows.
4. A spun hub cap and a larger digit.
5. A brushed face and a machined bezel (plates).
6. Sweep 271°.
7. Curved panes.
8. Decide or remove the crown dots.
9. Remove the LOGO placeholder from the face.
