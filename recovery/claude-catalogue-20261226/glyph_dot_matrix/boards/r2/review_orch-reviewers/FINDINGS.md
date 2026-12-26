# GlyphDotMatrix board r2 — orch-reviewers re-check (2026-12-01)
Requested by orch-retro (request 20261201-1945). Rework re-check: cold-reviewer (packet D:\FH6\blind\7401, neutral path) and hmi-design-director (3C, with glance lines and hardware parity), each fresh and once; no checker. Against D:\FH6\dashes\glyph_dot_matrix\boards\r1\review_orch-reviewers\FINDINGS.md. Evidence in 03_cold_reviewer.md and director\.

## The requester's questions
1. Does the speed package read as the real HDSP part? **yes for the arrangement** (V15 yes in both orders: dark package, pad rows, a die between each character pair, matching ref_26 and ref_34; the cold reviewer named it a discrete LED character chip) / **no for the material** (V17 no: the lid is a flat #15121B fill with a 6% sheen, pads flat rectangles). Is 118 read right? **yes at the glance, no in the five-second look** (remembered as "18": the grey driver die sits right beside the thin "1").
2. Rev head ≥3:1: **yes** (5.2 / 3.7 / 3.1:1). Dyno ≤0.30: **yes** (max 0.103). Dyno power dots readable: **no** (1.0:1; caption 1.2:1).
3. Anything left before the build thread? **yes** — below.

## r1 findings
Rev bar head full / body 50% / scale / redline **yes** · operating point in the LED colour **yes** · PI and AWD on 5x7 with an unslashed 0 **yes**, at 4.5:1 **no** (2.3, 2.9:1) · board leftovers gone **yes** · km/h ≤0.18 **yes** (0.113), but 1.4:1 · gear bloom inside each lens **yes** · intensity instead of alpha **yes** (37 die halos still at fill-opacity 0.45) · shift-dot colour step **yes** · BST/BRK labelled **yes** · flat unlit lenses without catchlight **yes** · housings as named material **no** · dyno readable **no** · right third finished **no**.

## Still open (smallest fix)
1. PI and DRIVE are static all session at 0.32 (>0.20) and 2.3–2.9:1 — draw at ≤0.18 and log a shy exception, or show bright for 3 s after a car change, then dim. [director, cold]
2. Driver die slabs grey at 0.10–0.21 beside the digits cause the "18" misread — darken to ~0.05. [director, cold]
3. Rev bar body: `lens()` dims the near-white core with the body, leaving grey centres — drop the core when k<1 (lifts the body above 2.2:1); light column 0 at idle (dark at N now). [director, cold]
4. Dyno: `I()` scales sRGB, so "0.14/0.30" measure ~0.05 — raise the power dots to ~0.25 luminance and probe them (director under 97% on the kit's Color::intensity mapping; color.rs settles it). [director, cold]
5. BRK row sits on the rev scale numerals — its own strip module with ≥10 px black gap. [director, cold]
6. Speed lid: a forward-canted filter sheen band (AN 1015) on the board; the Blender plate remains the real fix. [director, cold]
7. Tops: dyno and PI to 1600 (gear top). [director, cold]
8. Labels: scale numerals and BST 1.1:1, km/h 1.4:1 — raise within the static cap. [director, cold]
9. Shift thresholds hard-coded at 6,000–7,600 rpm — the build maps them to the car's shift rpm (family spec). [director]
10. Dot pitch: the board draws 14 px where RESEARCH §11.6 says 16, unlogged; still unconfirmed without the HDSP-2000 datasheet drawing. The OSD keys of §11.6 aren't in spec.md. [director]
Rejected cold-reviewer items: mixed dot shapes (round lenses on epoxy and square dice in the HP package are the real parts, RESEARCH C1); "no bond wires" (1 px wires are drawn) and "no legs" (not visible from the front); panels lit grey (0.002–0.004, and unlit dots are meant to show, C5); "stray marks" on the dyno (the crown and the operating point); "no redline" (red lenses and numerals mark it).

## Against TJX's bar
TV1 no, TV2 no ("straight factory": still procedural vector, though the speed package no longer reads "nothing like the real life version"), TV3 no, TV4 yes (outside-in pairs yellow → all red; bar dims past peak power), TV5 yes, TV6 no.
