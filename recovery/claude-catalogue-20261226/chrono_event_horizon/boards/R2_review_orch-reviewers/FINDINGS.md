# ChronoEventHorizon board r2 — orch-reviewers findings (2026-12-01)
Requested by orch-sci-fi (request 20261201-1706). Reviewers, each fresh and once, one at a time: cold-reviewer (blind packet 6301), hmi-design-director (3C), research-scout-lead, hmi-ux-lead. No checker (board, not a merge gate; pace rule Update 3). Findings and yes/no only; each seat's answers and evidence paths are in files 03–06 and the folders director\, scout\, ux\.

## The requester's questions
1. Does the lensed disk read as a tach at a glance, or as decoration? **As a sweep yes, as a scale no** (all four seats). The lit mass shows the rpm band (cold reviewer read gear, speed, lights and zone right on all four boards). The value can't be read: black-cut numerals 1.2–1.8:1, ticks 1.1–1.4:1, the unlit-side numerals (5, 6 at cruise; nearly all at idle) vanish, only 2–6 are drawn with no redline value, and the lit edge is a 25–40 px slanted feather where inner rings end ~12:30 and outer ~1:30.
2. Does the disk out-shout the gear and the strip in the squint view? **Gear: no** (gear 0.995 vs disk 0.31–0.33; 16–21:1). **Strip at shift: yes** (HMI/UX: inner disk 0.333 vs pods 0.252 over many times the area; the director saw the strip hold as a bar — the measurement settles it). Pods also sit under the tokens' "shift ≥7:1 on black".
3. Mistaken for a sibling at thumbnail? **No** (director, scout: thumb_siblings / v16_siblings_thumb). The real risk instead: **it doesn't read as a black hole** — V15 no in both orders from director and scout: the references' thin bright edge-on band through the shadow, the lensed hump and the underside ring are missing; blurred, it reads as a teal half-disc fan (TV6: director/scout no, HMI/UX yes — a lensed-disk tach is no current product's layout; agreed TV5 yes, own idea).

## Agreed by two or more seats
- G readout outside the envelope: "0.36 G" ink to 4K y ~2091, envelope ends 2075 — raise 20–30 px. [director, scout, HMI/UX]
- Static over the 0.20 cap: "MPH" and "G" 0.262; the tach-origin band from 7 o'clock 0.227 (static whenever the engine runs, and the whole arc when parked). [director, HMI/UX]
- Idle: the N (198 px tall) meets the photon ring (Ø~195) at its corners and the near band runs behind it; catalog says a 230 px shadow, the board draws 184 — shadow ≥230 or ring ≥12 px clear; RESEARCH §11.4 item 3 recommends cap 170 with m 0.85–1.15. [director, scout, HMI/UX, cold]
- Finish reads as vector line art: ~40 concentric hairlines read as record grooves, no filaments, no white-hot inner edge; G funnel a 1 px grey wireframe ("This is ass" pattern); pods flat boxes. TV1/TV2/TV3 no. [director, scout, HMI/UX, cold]
- Rpm scale fix: numerals as ink outside the band by the ticks (≤0.20 static, lit numeral lifts), ticks ≥4x24 px, lit edge one crisp radial with a bead. [director, HMI/UX]
- Shift-light staging unseen: dark pods show coloured ghosts, unlit centre pods magenta-tinted like shift; no board for 75/85/93% — add one. [cold, director, HMI/UX]

## Single-seat findings
- Arch drawn as a plain semi-ellipse, 74–95 px off the computed lensed hump; underside image (r 3–6 r_s) missing — at 78° with a 50 px offset it needs −189..−264 px, past the −240 envelope: recheck the inclination; bright near band (B1) replaced by the α0.06 dead zone, which is also the encoded-alpha dimming OOP1 forbids (use Color::intensity). [scout, director]
- Concentric rings can't show the brief's DistanceTraveled advection or the upshift shear step: draw sheared spiral filaments brightest near 4.78 r_s. Doppler lift only reaches mint, not white. [director]
- Magenta redline ticks in every state, idle included, against the request's own V12 claim; sci-fi.md reserves magenta for "the top tach zone" — orch-sci-fi to rule (director under 97%). [director; cold saw the two magenta ticks]
- Board decisions (78°, 50 px offset, m 0.80, gear cap 200) are not in RESEARCH (§9/§11.6 still say 84°, 20 px, 0.85–1.15, cap 170) and the CATALOG brief still says 1100x190; idle measures m≈0.84. Add a §12 of decisions; state one rpm mapping f and the per-car numeral rule. [scout]
- Board 04's yaw sign (AngularVelocityY) and rear slip are not in the golden packets — show the covered fallbacks; board 04 also has no braking or slip cue that reads at the gate. [scout, HMI/UX]
- "Dark until 75%" strip threshold has no source; RESEARCH still says flux peak 4.083 r_s in two places after the correction to 4.776; η, QNM constants and the M87 distance cited "via search snippet". [scout]
- SOURCES: 9 files, SHA-256 match; ref_03b is a byte duplicate; link ESO's usage page for CC BY 4.0. [scout]
- Gear ring broken near 10 and 2 o'clock; the "4" appears to lean; speed and G crowded right, left and bottom empty. [cold]
- Gear-10 risk: "10" ~250 px against a 184–212 px shadow (estimate). [HMI/UX]

## Confirmed on the boards
RESEARCH §4 optics recomputed independently to 4 figures (scout). Gear legible 16–21:1, speed 8.3–8.9:1, magenta only at shift in cvd (HMI/UX). Black floor clean, 0 px outside the envelope + 40 (director). TV4 yes (mass is rpm, ring closes at shift, bright side flips with yaw).

## NOT ASSESSED (needs a render or more boards)
Strip stages 75/85/93%, strobe and WCAG 2.3.1, motion and the advection, cockpit fit and scrim, materials.
