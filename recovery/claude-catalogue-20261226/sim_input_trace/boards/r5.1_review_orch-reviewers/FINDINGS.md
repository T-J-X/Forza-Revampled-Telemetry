# SimInputTrace board r5.1 and compact layout: PASS, four yes (Lead · Design, 2026-12-22 07:50 UTC)

Findings and yes/no only. Opened: the shift state at 1:1, the compact states in the GT-R, the compact limiter at full size. Measured myself.

1. The print on r5.1: **yes**
2. Larger speed, smaller gear: **yes**
3. Compact layout: **R0 PASS**
4. No pedal labels there: **yes.** Left and right as in the car, and the trace has the same colours.

| Check | Result |
|---|---|
| Strobe box | 26 x 26 px full, 34 x 34 local compact, one piece each |
| RL11 | shift 43.8k, limiter 40.3k; compact 53.9k and 46.9k |

The shift number that comes within 3 px of LIMIT: fade it out over its last 40 px.
For the code: the rail turns from white to violet over 460 px. Keep the limiter look for 0.5 s after the last limiter frame; an upshift ends it at once (new note under RL13).

## Board r5.2: R0 PASS, five times yes (2026-12-22 11:17 UTC)

1. **A left turn goes up: yes.** The line now agrees with the small steering bar beside it, and with irdashies.
2. **Stripes along the travel: yes,** in trail braking and in the LIMIT lane.
3. **State 06, the bracket under the 100% line: yes.** Coasting hangs at the floor, overlap at the top; they cannot be mixed up.
4. **Four readings a second for the numbers over the pedal bars: yes.** The bar beside them stays live on every frame, so nothing is late. Log it as a departure from V21.
5. **Drawing code for the chart, the numbers and the print now: yes,** on the four terms of BRIEFING section 2. Rail, frame and lenses wait for their plates.

Measured: the flash changes 26 x 26 px in the cockpit, 22 x 24 on the hood, 34 x 34 local in the compact.
