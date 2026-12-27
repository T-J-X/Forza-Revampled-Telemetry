# Gt3RsApogee board v3 — orch-reviewers re-check (2026-12-08)
Requested by orch-supercar (request 20261201-1930). Rework re-check, one seat under the pace rule: hmi-design-director (3B, covering design, glance and parity), fresh and once; no cold reviewer, no checker. Against D:\FH6\dashes\gt3_rs_apogee\boards\v2\review_orch-reviewers\FINDINGS.md. Evidence in director\.

## v2's questions — now all yes
1. Reads as the RS's own face, not PorscheAnalog: **yes** — 5 at 12, 0 at lower left, red bars at 9–10 lower right, low yellow 100-rpm track, white Saira Condensed numerals, "1/min × 1000" (v15_dial.png); sibling.png shows no turned face, tubes or red numerals.
2. Rim craft reads rpm without a needle: **yes** — 11.3:1 idle, 10.4:1 cruise; the two nearest numerals light.
3. Ball and plot stay rank 4: **yes** — gear 20.1–20.5:1 and last to fade; plot readouts 7.9–8.3:1; nose symbol 0.787 → 0.211.

## Agreed fixes
1 yes · 2 yes (48 px craft with keyline, dim flown arc; flat until Blender) · 3 no — logged, not changed · 4 yes (no jargon; readouts Saira Condensed ~20 px cap) · 5 yes (foreshortened meridians, reachable red pole caps, three needles, rate scales) · 6 yes (logo in the dial's lower dead zone) · 7 yes (static p95 0.306 → 0.190) · 8 yes (strip dark until shift, lit caps with core and rim, nothing lit above y 1515).

## Single-seat findings
Major bar length yes (~0.128R) · 02 plot full ellipse fixed yes · lone "1" at rest gone yes · K7 citation **no** (RESEARCH lines 21 and 84 still say "Cited" to the premiere release; only §11.8 corrects it) · §2 stale "no image files yet" **no** (line 74) · yaw rate marked MODEL **no** (no MODEL anywhere in gen_v3) · heading figures **no** (in 04 "00" and "03" collide at the ball edge, "33" under the prograde marker) · busy ball centre **no** (04).

## The two logged departures
- Readouts from the gearing learned each frame: **reason holds** — the shared review states fit no single gearing (visual-review key), and within each frame the readouts agree (implied shift ~8,440 rpm in all three).
- Speed cap ~81 px "to stay inside the car's window": **reason does not hold** — on photo 01 the window is ~0.26R tall with ~0.17R digits; the board's window is already ~0.41R with 0.33R digits, so it is the 236 px gear above, not the car's window, that limits the speed. Glance is unharmed (13.2–13.9:1). (By eye on the photo, under 97% on each figure; the board's window is ~1.6x the car's either way.)

## Checklist
V6 no (dial numerals 2.3:1, a lit numeral 3.9, "NEUTRAL" 4.4, ball needle at idle 2.6, shift index 1.7, micro-labels 1.6–3.2) · V8 yes · V10 no (the plot's "SHIFT AT" block lasts as long as the speed in the squint, outlasting the rank-3 numerals and shift index) · V11 no (ROLL/YAW RATE, PITCH, TRANSFER and the nose symbol at 0.211, over 0.20) · V12 no (the ball's red pole caps are red with no state meaning in every state — agreed fix 5 asked for them, so the two rules conflict; states read by brightness in cvd) · V15 no both orders (masses match, but the car's brightest ring is its white numerals and bars, the board's a grey ring around a white gear) · V17 no (placeholder gradients; fix 9 waits for Blender).
TV1 no · TV2 no (layout no longer PorscheAnalog's, but its flat faces and plastic-looking rings, and the procedural-only look, remain) · TV3 no · TV4 yes (the transfer burn: vis-viva brightness, assist from the landing rpm, blue capture) · TV5 yes · TV6 no as drawn.

## Still open (smallest board fix)
1. The apogee mark at the shift rpm is ~6 px at 1.7:1 — the signature moment doesn't show: a 10x18 ceramic-white tab at R 250–262, static at 0.20, turning the shift colour at capture.
2. Numeral band lifted to #242423 against the family's true-black faces, capping numerals at 2.3:1 — band ~#0A0A0A, numerals at 0.20.
3. At 03 the plot says "SHIFT NOW / AT 148 MPH" while speed reads 152 — drop the "AT" line during capture.
4. "TO SHIFT +73" has no unit — "+73 MPH".
5. 02's "SHIFT AT 191 MPH" exceeds the RS's ~184 mph top speed (shared review data) — note it on the board.
6. Text rendered with LCD-style colour fringes by headless Chrome — re-render with greyscale anti-aliasing.
7. Static labels 0.211 → 0.19.
8. The red pole caps vs "colour means state": decide and log (e.g. dim the caps to a non-alert dark red, or log them as a physical FDAI marking).
9. RESEARCH lines 21, 74, 84; the yaw-rate MODEL mark; the heading-figure collisions and busy ball centre in 04.
