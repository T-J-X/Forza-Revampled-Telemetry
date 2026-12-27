# CarplayIsland board R2 — orch-reviewers findings (2026-12-01)
Requested by orch-apple-vision (request 20261201-1700). Reviewers, each fresh and once: cold-reviewer (blind packet 6101), hmi-design-director (3A), research-scout-lead, hmi-ux-lead. No checker ran (board review, not a merge gate; pace rule Update 3). Findings and yes/no only. Files 03–06 hold each seat's answers; evidence paths are in them.

## The requester's questions
1. Reads as the real CarPlay Ultra twin-dial cluster with one added part (the island)? **yes** (director, scout; cold reviewer: layout same as themes-01 and themes-03 in both orders). Cold reviewer could not name it unprompted ("Don't know"): V13 no.
2. Island reads as the shift light (rank 1–3) without breaking the calm? **no** (director, HMI/UX). The island itself works: dark at rest, 6 lamps in C, 10 at the limiter, 10.9:1, reads by count. What breaks it: at the limiter both arcs and the gear turn violet (cold reviewer: "reads as a theme change, not an alarm"); the limiter differs from the shift stage only by a faint halo; the end lamps sit outside the capsule and don't move with it in D.
3. Real layout (gear in the tach, one card) over the brief's (gear in the pane)? **yes** (director, scout: WWDC24 10112 and every twin-dial photo put the gear in the tach).

## Findings agreed by two or more seats
- Gear changes colour at the limiter (#978DFC, 3.8:1), against liquid-glass.md line 35. Keep it white; arcs stay primary; light all ten seats in the shift colour. [director, HMI/UX, cold]
- Gear does not lead: same Saira 300 120 px as the speed; family and LiquidGlass golden use Saira Condensed 700. [director, HMI/UX, cold]
- Idle hides the gear behind "PARKED" and a literal "CAR LOGO" placeholder; FH6 sends no Park state. Show the gear; put a real test emblem in the slot. [all four]
- Dial spacing 840 px vs the real 947 px (×1.328), unlogged; the card runs 20 px into the dial rings (real clearance 28 px); card corner rx 84 vs ~29 real. [director, scout]
- Secondary readouts fail glance: rpm readout 2.6–2.9:1, FUEL 2.2–2.4, g 2.1–2.4, odometer 1.9–2.0, mph 2.4; caps ~14 px (under 17.7). [HMI/UX, director (20/18 px), scout, cold]
- Static parts over the 0.20 cap: orange redline band and 7/8 numerals 0.461, labels 0.314, "0" numerals 0.889, card rim 0.24–0.275, car stroke ~0.63. Light the redline only when rpm reaches it. [HMI/UX, director]
- Content without a source: "1,250 mi" is the photo's own odometer (packet has session distance only → TRIP); FUEL range shown from idle without EST (RESEARCH §5 item 11). [director, scout, HMI/UX]
- Fuel arc and temperature dot of the real display missing (R1 had the fuel arc; dropped unlogged); tyre temperature shown twice in different units (84° / 82°C). [director, scout, cold]
- Glass: tinted fills (α 0.022–0.03) and 0.55-opacity ghost dials shifted outward; optics.md says clear and inward, sapphire T≈0.85; rim highlight identical in B and D. [director, scout]
- Reads as today's CarPlay Ultra theme 01 plus a Dynamic Island (TV6 no); the research's own ideas (L2, L3, speed-trace route, toasts, top-speed dot) are absent (TV5 no for the dash as a whole). [director, scout, HMI/UX]

## Single-seat findings
- Resting seats in A/B read as a page indicator — draw them unlit. [cold, HMI/UX]
- 0–8 ring around the big "4" reads like a gear selector, not an rpm scale; unlit scale numerals 1.3:1; outer tick ring near invisible. [cold, HMI/UX]
- Hot tyres (orange) and normal (blue) same grey in the luminance view: warning by hue only; TYRE 104°C stays grey in D. [HMI/UX, scout]
- Evidence: R2_sheet_real_vs_board.png captioned Aston but uses themes-01, cropped so the real dials are Ø247 vs the board's Ø420; one order, no blur. Rebuild from the ADAS photo @438,367,1084,403 at 1.328, both orders. [scout]
- Process: RESEARCH commit 62704234 (08:51) is after R1 (08:34) and R2 (08:44): no record the 5-golden inspection came before Penpot (AHP1). [scout]
- CATALOG's CarplayIsland brief still says Ø400 at ±390, gear in the pane, rings — update it and log the R2 departures in RESEARCH §1.2. [scout]
- Board type shows Saira and Titillium only; RESEARCH §10.6 item 3 asks for both type sets. [scout]

## NOT ASSESSED (needs a render)
V16, V17/V19 glass refraction, V11 across a sequence, strobe phases, binnacle fit and scrim, materials (TV1 finish, TV3).
