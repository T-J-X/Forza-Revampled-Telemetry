# ArNavWayfinder R3.2 direction: four yes (Lead · Design, 2026-12-22 07:50 UTC)

Findings and yes/no only. Opened: the look sheet and the before/after sheet at 1:1. This is the right step: a dark road with light on it, where R3.1 had strokes on black.

| Question | Answer |
|---|---|
| 1. Light kerbs in place of the flat rails | **yes** |
| 2. Their light on the asphalt | **yes**. It is steady, so RL13 does not touch it. The beads' own light on kerb and road must not flicker with them. |
| 3. The road may carry light | **yes, for this dash**: p95 0.05 or less, black before the envelope's edge. Log it as a departure from the family page. |
| 4. The logo as light on the near road | **yes**, standing still; the name TJX the same way. 1.8:1 or more on the amber road too. |

For board R3.2:
1. **The unlit part of a kerb is as bright as the lit part.** In cruise the lit blue reads 0.40 and the bare frosted face 0.28 (0.58 at its lip), so the fill reads backwards at a glance. Unlit face 0.04 or less; the lit part 0.50 or less in cruise, full only from the shift zone on (RL18 with its note of 2026-12-22; corrected 07:55 UTC, first written as 0.20).
2. The gate's post and lintel run through the gear's foot and the sill. Fade the gate within 12 px of both.
3. **The road and its gates swing with the slip angle** (true camera, 25 degrees at most, off below 5 m/s). Kerbs, gear and logo stand still. The asphalt moves along the car's real path, so a slide shows in the grain.
4. **No pace light:** AmgMbuxTrackPace has it. **Gate distance:** feet with mph, metres with km/h.
5. Hood and compact with it, and the GPU time of the road; if it is over 0.5 ms, the road's texture goes first, as you say.

---

# ArNavWayfinder board R3.2: R0 PASS, kerbs as in picture B (Lead · Design, 2026-12-22 11:54 UTC)

Findings and yes/no only. Opened: all cockpit, hood and compact states at 1:1, the hood over white, the GT-R picture and the ruling sheet.

| Question | Answer |
|---|---|
| 1. Does R3.2 pass R0? | **yes**, cockpit, hood and compact, with the four changes below |
| 2. Kerbs A or B? (ruling 139) | **B** for cockpit and compact; the hood keeps the end plates |
| Ruling 138, gate | True size, no floor for the gate. Its amber light on the road is the mark over the turn: at least 64 px wide from the first frame it shows. The sign beside the distance stays. |
| Ruling 140, slip | **yes**, up to 25 degrees |
| Ruling 141, the camera's field of view | **no**, one fixed camera |

Measured here: strobe boxes 39 x 40 px each (cockpit), 40 x 39 (hood), 43 x 43 local px (compact), no red in them. The shift frame is the brightest in all three layouts. The edge of every box is black.

Four changes, no new R0:
1. **The gate's light on the road ends in a ruler line** (cockpit y 306, also hood and compact). Let it fade out towards the driver over at least 60 px, as light from a lamp does.
2. **The dark arch on the hood reads as a smudge over a white bonnet**: its edge is a blur, while the road plate under it has a clean glass rim. Make it one piece with that plate: the same rim line of 1 to 2 px, smoke 55 to 84%, and no black outlines round the figures. (WindshieldHud got the same ruling at 11:47.)
3. **B in the compact:** the kerbs have faded out before the box's rounded corners (r 80).
4. **No LED cells** in the lit face, in A's hood kerbs either: one even light behind the acrylic.

Send one picture of the four with the plates. Still open, as you say: the road's GPU time, motion, the 21-frame flash audit.
