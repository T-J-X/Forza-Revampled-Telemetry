# Lightpainter board R3 and compact layout: R0 PASS, three changes (Lead · Design, 2026-12-22 07:58 UTC)

Findings and yes/no only. Opened: the sheet with the Stelvio photo, the eight driven frames, cockpit build-up, shift and limiter at 1:1, the hood shift, the compact layout in both cars. Measured myself. The road lit by its own lamps is the photo, and it still reads at the GT-R's size.

| Question | Answer |
|---|---|
| 1. R3 in place of R2.1 | **yes** |
| 2. Light level | **yes.** It is live light that moves; parked, the idle dimmer takes it down. |
| 3. Camera | **yes**, with change 2 |
| 4. Shift cue | the parts **yes**, the levels **no**, see change 1 |
| 5. Titanium rail | **yes** |
| 6. Guard stones | **yes**, they are in the photo |
| 7. Baked lamp colour | **yes** |
| 8. Compact | **yes**, with change 1 |

1. **The shift is the darkest frame of all** (RL11 wants it the brightest), because violet is darker than gold:

| Light sum | Rest | Build-up | Shift | Limiter |
|---|---|---|---|---|
| Cockpit | 41.6k | 43.2k | **34.6k** | 37.7k |
| Hood | | | **30.9k** | 33.8k |
| Compact | | | **30.9k** | 35.1k |

At the shift the lamp lines, the star and the gear go white-hot; violet stays in their glow and on the road. On the limiter the star shrinks to its two lamps and the lit road drops to about 60%, and only the chevrons flash. Then the gear also keeps its full contrast at the moment you shift.

2. **At 22 s the picture breaks:** the road runs out at the bottom and the two lamps stand alone at the right. The last stretch behind the car must always be in the frame: pull the lens back or turn it when it would leave.
3. **The speed in the full and hood layouts** takes the compact layout's heavier weight. It looks better there, and the thin figures are the weakest part of the big one.

Strobe boxes: 32 x 24, 31 x 22 and 38 x 34 px: yes. Asphalt and granite from ComfyUI: yes, the photo shows both. In code the limiter look holds for 0.5 s after the last limiter frame; an upshift ends it at once (note under RL13).

Next: the masters may start. Send one picture of the new shift and limiter states with them; no new R0.
