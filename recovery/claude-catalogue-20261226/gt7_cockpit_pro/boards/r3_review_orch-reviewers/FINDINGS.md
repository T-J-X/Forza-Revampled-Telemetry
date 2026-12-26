# Gt7CockpitPro board r3 — orch-reviewers findings (2026-12-01)
Requested by orch-motorsport (request 20261201-1955). Reviewers, each fresh and once: cold-reviewer (packet D:\FH6\blind\7001, neutral path, name zone masked) and hmi-design-director (3B, also covering the glance lines and the reference parity under the pace rule). No checker (board, not a merge gate). Only cruise, redline and braking boards exist. Findings and yes/no only; answers and evidence in 03–04 and director\.

## The requester's questions
1. Does the arch read as GT7's rev strip made for the cockpit? **At redline yes, at cruise no.** At redline the tick cells, the steering dot over the crest and the all-at-once colour change read as GT7's; blurred, the masses match GT7 in both orders (V15 yes). At cruise the arch is unlit (p95 0.0081, 1.0:1): the cold reviewer could not read any rpm at 118 mph in 4th or 74 in 3rd. Told apart from Gt7HoodPro at thumbnail: **yes**. RB keeps the readout language: **yes**. [director, cold]
2. Gear, speed and alert run under 150 ms; lower row quiet? **Gear and speed yes** (17.3–17.6:1, 9.9–11.2:1, read first by the cold reviewer). **Alert run no** (1.9–2.0:1; the white throttle fill, p95 0.29, outshines it in the squint). **Lower row no** — not quiet (static outlines 0.25–0.46, over the 0.20 cap; the fuel arc as bright as the arch in squint) and not legible (figures 2.2–3.1:1; lamp letters ~10 px). [director, cold]
- Board A (dark until the alert) against the quality audit: **no** — it repeats the audit's fault on the merged Gt7HoodPro: in normal driving the dash's main instrument shows nothing. Smallest fix: a white lit run at ~35% over 9% unlit ticks, the whole run switching to `warning` at 93% of the shift point (keeps GT7's all-at-once change; a GT7 video frame can still overrule). [director, cold]
- Suggestion tile safe at a glance: **no** — digit 3.3:1; at redline the red "6" beside the "5" reads as "56" or as the gear (cold); its meaning is still open (GT7's box suggests a downshift, this shows gear+1). White digit on darker enamel or a black keyline; hold until the sign-off board settles its meaning. [director, cold]

## Agreed by both seats
- The lower row is outlines with no values: the fuel semicircle has no fill or needle, the tyre chip is empty outlines, the lamps' letters are tiny; by spec it is outline-only — the flat outline sheet pattern ("This is ass"; TV2 no). Fill the values, outlines ≤0.15, values full ink at cap ≥26. [director, cold]
- Static data: the lap line, hp and N·m are identical in every state (not live); no free-roam board; the odometer string "000007.3" is GT7's own (R2) — copied, not generated, with leading zeros and no unit. [director, cold]
- "mph" sits outside the pod, touching its bottom edge — move it inside, as GT7 does. [director, cold]
- Reads as a sim overlay, not a 2027 display (TV6 no; the family's "Is not: a SimHub template"). [director, cold]

## Single-seat findings
- Collisions: the arch runs into the tops of the BRK and THR slots and passes 15–25 px above the pod's top corners (AHP3 no) — start the slots at y ≥240 or end the arch at a 30° half-angle; narrow the pod top to ~700 px or lower it. [director]
- Throttle fill at ~60% ink so it stays below the alert run. [director]
- Arch scale: modern-digital.md maps it to the shift rpm, RESEARCH §4 to max rpm — pin the shift point at the crest (§7's crest idea gives the dash a moment of its own; TV4 no today). The horizon under the arch (RESEARCH §5) is missing. [director]
- Unverified fields (tyre temp and slip, slip lamps, fuel, distance, torque): the CATALOG brief keeps them off until verified in the real game; RESEARCH §5 says "offset confirmed at check C" — confirm check C was a real-game check, else drop them and put back the G puck the brief names (nothing shows G now). [director]
- Under braking the whole centre box washes dark red behind the numerals; the BRK bar's red tip on white is ambiguous; the blue-dot line at the top has no label. [cold]

## NOT ASSESSED
Idle, warning-stage and strobe-off boards; motion; finish and hardware (Blender step); 1000+ hp and emblem sizing.
