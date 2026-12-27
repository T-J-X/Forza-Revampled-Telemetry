# LiquidMorph board round 1 — orch-reviewers findings (2026-12-01)
Requested by orch-abstract (request 20261201-1805). Reviewers, each fresh and once: cold-reviewer (packet D:\FH6\blind\6801, neutral path; logo zone not masked — my miss, see 03), hmi-design-director (3A, also covering the HMI/UX glance lines under the pace rule). Concept: no scout; no checker (board, not a merge gate). Only cruise and redline are drawn. Findings and yes/no only; answers and evidence in 03–04 and director\.

## The requester's questions
1. Does the hanging layout escape the shared skeleton and read apart from VisionPetals and VernierLoupe at thumbnail? **no.** Cruise is VernierLoupe's skeleton and the LiquidGlass golden's (lamp row over a 0–8 scale, round glass gear in the middle, a readout either side; director\siblings_thumb.png); the side drops' 110 px drop doesn't survive at thumbnail; only the redline state reads apart. It is clearly apart from VisionPetals. The hanging isn't real: the strand never touches the gear drop (V15 no: a drip blurs to a vertical chain, the board to a horizontal row). [director]
2. Do the drops read as clear glass on black, not glossy black buttons? **no.** Unlit rev drops read as black marbles, lit ones as opaque cyan discs (the rev light magnified to fill the drop), the big bodies as black lacquer with a painted cyan floor; numerals under the glass tear and kink rather than bend (the cold reviewer saw the same: "torn rather than cleanly bent"). TV2 nearest rejections: the first Liquid Glass render ("flat pills and a disc") and "liquid ass". [director, cold]
3. Does the fused thread read as "shift now" at a glance? **yes.** A full-width red bar is the strongest shape in the squint view and every cvd panel, and the cold reviewer read it as all lit at the limiter. Caveats: the thread (0.244) is dimmer than the cruise drops (0.271); it is flat with a rim only at its left end; red is the family's warning role, not its violet shift role. [director, cold]

## Agreed fixes
1. Numerals under the glass: bevels per RESEARCH §9.7 (36 px gear, 18 px speed/power, not 60), the fully magnified sample over the numeral box, a black core at 0.92, and delete the painted cyan pool — so figures bend instead of tearing (gear 5 tears right, 1s in 118 kink). [director, cold]
2. Rev row: nine labels 0–8 over ten drops at different pitches (94 vs 81 px), from a fixed 8,700 rpm — scale from the car's maximum, tie to the drops or remove; labels ~36 px up to the 0.20 cap (now 1.6–2.2:1). [director, cold]
3. The thread at the limiter: a glass capsule over a lit core brighter than the tach, rim along its length (now a flat red stripe). [director, cold]
4. Stages: six of ten drops lit at cruise, one cyan throughout; draw a stage 1–4 board and decide which light is tach and which is shift; keep cyan until the shift stage (the gradient turns red at 82%). [director, cold]

## Single-seat findings
- Abstract rule: the formula exists in RESEARCH §4 (k from longitudinal G, joins at 2 ln 2 × k, Rayleigh–Plateau thread) but the board ties the join to the redline state, not a G value — add braking, lateral and cruise-under-acceleration boards with the G printed. [director]
- The generator uses a normal-displacement fake (mag 12) and Schlick, not optics.md's Snell and exact Fresnel; banding in the upper half of every body; the pool's edge a hard horizon. [director]
- Red thread needs a logged family departure or the violet shift role. [director]
- Speed/power face loaded from a missing relative file (SairaSemiCondensed-Light) — Saira from assets/fonts with tnum. [director]
- The two gear numerals read as two weights; the wordmark at the bottom is cut by the frame edge; in the fused shape the readouts sit off-centre in their lobes; live horsepower as large as the speed. [cold]

## Confirmed
Gear 14.5–15.2:1, speed 8.2:1, power 5.7:1; sizes pass; rank order holds in squint (V10 yes); red only on the thread; TV4 yes.

## NOT ASSESSED
Idle, drift and shift-stage boards (not drawn); motion and the light swing; code lines.
