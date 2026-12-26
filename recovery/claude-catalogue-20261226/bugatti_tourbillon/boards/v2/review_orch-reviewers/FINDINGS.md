# BugattiTourbillon board v2 — orch-reviewers re-check (2026-12-01)
Requested by orch-hypercar (request 20261201-2000). Rework re-check: cold-reviewer (packet D:\FH6\blind\7301, neutral path — a clean blind test) and hmi-design-director (3B, with the glance lines and parity), each fresh and once; no checker. Against D:\FH6\dashes\bugatti_tourbillon\boards\v1\review_orch-reviewers\FINDINGS.md. Evidence in 03_cold_reviewer.md and director\.

## The requester's questions
- Does the gear now lead? **yes** — gear cap ~57 px vs speed 32 px, 13.0–16.2:1, last to fade in the squint; the cold reviewer: "the gear and speed were the easiest things to read in every glance".
- Can the speed and rpm hands be told apart at a glance? **no** — drawn apart (dark speed stem with lume beyond 0.70R; rpm hand to 0.60R with an amber tip), but the rpm head measures 2.3:1, both stems carry the same bright 1.2 px hairline, and in the luminance view both tips read the same; the cold reviewer still found them hard to tell apart (worst at idle and drift).
- Does the strip read as jewels in the track? **no** — it sits in the track at 7–9k, 16 px, dark until lit, but dark it reads as rivets (each setting ring #8A8F96 ≈0.27) and lit as small amber beads; each stone sits at 7.0–9.0k yet lights at 7.2–9.0k.

## v1.1 agreed fixes
1 gear yes · 2 hands drawn yes / glance no · 3 jewels partly · 4 envelope **no** (housing top at y 1505, 10 px above 1515 — CY 1749 − cR 244; bottom and sides fit) · 5 static brightness **yes** (static p95 0.179 vs live 0.803) · 6 missing real parts **no** (torque scale with unit, four wheels with rubies, raised rev ring and HORLOGERIE SUISSE done; fuel 1/4 and 3/4, the mirrored temperature scale, the icons, "1/250" and HYBRIDE RECHARGEABLE still missing; logo a 44 px block under the hub, crossed by both hands) · 7 CHARGE arc **yes** (dropped, no red at zero boost) · 8 Blender list **no** (named in the gen2 header, not written into RESEARCH or spec.md).
Layout matches ref_01, ref_07, ref_11 in both orders (cold) and blurred against ref_11 in both orders (director, V15 yes); the real car is bright silver, the board dark (a logged departure).

## Fixes (smallest)
1. Housing 10 px over the top: TOP = 1515 + 24, or cut cR by 10.
2. rpm head: widen the amber tip to ~7 px over 0.40–0.60R; take the shared hairline off the speed stem.
3. Stones: place each at `rvA(thr)` so it lights at its own rpm; dim the setting ring to ≤0.10 and give each stone a smoked-ruby table so it reads as a jewel when dark.
4. Family limiter: add the steady red face wash from 92% (classic-analog.md), or log it as a departure; log the dark-stem / amber-tip hand split in §11.x.
5. Logo: a ≥48 px zone at the 9 o'clock EB cut-out, clear of the hands.
6. Movement: remove the 8-tooth pinion that reads as a snowflake, mesh the rack with a wheel, show what drives the hands; remove the painted 7% "crystal" band (or make it a studio reflection at build).
7. Left satellite: fuel 1/4 and 3/4, the mirrored temperature scale, the icons; the temperature "90" is hidden under a hand at cruise.
8. Labels: km/h 1.7–1.9:1, rev numerals 2.2:1, TOURS MINUTE 2.5:1 (~7 px) — raise.
9. Power scale ends at 1000 hp (1000+ hp cars pin the hand) — end at the car's peak or log the cap; window digits heavy (600/700) where the real ones are light (AHP5).
10. spec.md still describes "one Ø520 skeleton dial, no satellites" — rewrite to the recreation; write the Blender part list into RESEARCH §11.x.
Rejected cold-reviewer items: the turned numerals follow the real car (ref_07); the red arc's length follows RESEARCH §11.2 item 8.

## Against TJX's bar
TV1 no, TV2 no (nearest PorscheAnalog "amater hour": flat faces, plastic bezels, clip-art cogs), TV3 no on the board (SVG; Blender to come), TV4 NOT ASSESSED (wheel rotation and rack travel show only in motion), TV5 yes, TV6 no.
