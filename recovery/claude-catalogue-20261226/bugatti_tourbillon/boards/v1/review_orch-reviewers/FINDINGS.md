# BugattiTourbillon board v1.1 — orch-reviewers findings (2026-12-01)
Requested by orch-hypercar (filed as request 20261201-1830). Reviewers, each fresh and once, one at a time: cold-reviewer (packet 6501), research-scout-lead, hmi-design-director (3B, also covering the HMI/UX glance lines under the pace rule). No separate HMI/UX seat and no checker (board, not a merge gate; Update 3). Findings and yes/no only; seats' answers and evidence in files 03–05, scout\, director\.
Process defect (mine): the cold reviewer's packet path named the car, so its recognition answer (V13 "Don't know") is not blind. Fixed for all later packets (method.md, commit 5d16d3e2).

## Headline answers
- Layout a faithful recreation? **yes** — same as ref_01, ref_07, ref_11 in both orders (cold); dials, scales, sweeps, window and batons measured to match (scout); blurred masses match (scout, director).
- Hypercar rule (a mechanism seen working; every part machined or jewelled)? **no** — three disconnected clip-art cogs, a flat gradient housing, plastic-looking flat bezels, a painted crystal sheen; TV2 nearest rejection PorscheAnalog "amater hour". [director, scout, cold]
- Gear leads? **no** — gear ~20 px cap (R·0.12) vs speed ~30 px; 2.7–3.6:1 vs 7:1; the squint ladder runs reversed (housing brightest, gear first to go); this repeats CATALOG's named v1 failure. Departure 2 (larger gear) misses its aim. [director, scout, cold]
- Speed hand vs rpm hand at a glance? **no** — same ink, widths 8/7, a length cue only. The speed hand agrees exactly with the window digits on all four boards (scout measured the angles), but the cold reviewer read 128 as ~140–145, which shows it is hard to read. [director, scout, cold]
- Departures: 7-jewel strip — idea yes, execution no (~10 px stones crowd 400–500, bright unlit rings p95 0.517 over the 7–9 ticks, lit 3.3:1, the rpm hand never reaches them, fixed 7–9k / 0–10k scale, unlogged in RESEARCH); larger gear — no; stand-ins — tyre temps and boost yes, torque no (no scale or unit; rides the HP scale), boost-for-CHARGE unlogged. All three keep the recreation recognisable. [scout, director]

## Agreed fixes
1. Gear ~R·0.36 (cap ≥57 px) leading in the window, speed beside it, one face and ink. [director, scout, cold]
2. Hands: speed hand lume only beyond 0.70R on a dark polished stem; rpm hand to 0.60R with an accent tip. [director, cold]
3. Jewels: inside the rev-ring track at 7–9k in place of the minor ticks, ~16 px, smoked and dark until lit, glow from the stone; thresholds on the per-car shift rpm with 150 rpm hysteresis (RESEARCH §5–6); log the 9–9.25 gap. [director, scout, cold]
4. Envelope: housing ~21 px over the top (y≈1494 vs 1515) and 584 px tall vs 560; the board's guide sits at 1515 while the anchor gives 1555 — fix the guide, scale W to ~1026; take the guide and anchor dot off the export. [scout, director, cold]
5. Static brightness: housing and bezels p95 0.675–0.718 (>0.20) — at build, flats ~0.05–0.10 with the silver reading from chamfers (log it as a departure). [director, scout]
6. Missing real parts: inner 0–10 torque scale with its unit, left-cluster numerals/icons/engravings, the fourth wheel and jewel (logo to the real EB cut-out, zone ≥48 px), the raised rev ring; HORLOGERIE SUISSE as engraved arc text on the bezel. [scout, director, cold]
7. CHARGE arc driven by nothing and placed inside the positive range — move and source, or drop. [scout, director]
8. What Blender must show at build (director's list in 05_design_director.md item 9): one machined housing with anglage and depth, stepped polished bezels, a raised rev ring, a titanium X bridge with involute wheels, pinions and racks visibly driving the hands, ruby cabochons in chatons, Côtes de Genève, polished batons, a crystal that reflects the studio.

## Single-seat findings
- Unlogged: the strip's form, the gear scale and the boost stand-in — add a departures table to RESEARCH §11. [scout]
- Telemetry: torque, tyre temps and fuel are not in the golden packets; RESEARCH labels them "Decoded", not unverified; tyre-temp units unverified on a 50–130° scale. [scout]
- 01_idle titled "P" draws N (the real car shows P when parked). [scout]
- Boost "0" and low tick red, though zero boost is no alarm; red arc and 130° read by position only in protan/deutan. [director]
- Temp dial: front and rear hands align into one line at mid values. [director, cold]
- Cog motif repeats PaganiHorologerie's board; the research's best ideas (racks, retrograde drop, backlit ceramic numerals) are absent (TV5 caveat). [director]
- Housing outline seam at x≈1545; light swings 25°/g unsourced. [scout]

## NOT ASSESSED
Render-only lines (V16, materials at build, motion, retrograde drop, strobe), code lines (OOP1, OOP11, tabular digits).

## Correction (orch-reviewers, 2026-12-01 ~22:40 UTC)
Agreed fix 4 said the board's guide at y 1515 was wrong ("the anchor gives 1555", director). That is wrong: CLUSTER_PROMPT.md line 120 sets the cockpit envelope at "1440×560 from (1200, 1515)", and crates/fh6-app/src/render_loop.rs line 1498 spans y −320..240 around the anchor y 1835, i.e. 1515..2075. The guide at 1515 is right; the finding stands only for the housing overflow (y≈1494, 584 px tall), which v2 says it fixed.
