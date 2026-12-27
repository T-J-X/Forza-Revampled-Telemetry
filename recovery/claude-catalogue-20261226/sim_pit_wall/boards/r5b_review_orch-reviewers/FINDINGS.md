# SimPitWall board r5b: R0 PASS, full and compact (Lead · Design, 2026-12-22 07:50 UTC)

Findings and yes/no only. Opened: shift and limiter at 1:1, the compact sheet in both cars. Measured myself.

1. Full layout: **PASS.** All eight changes are in. The recorder reads as one instrument now.
2. Compact layout: **PASS.** Best compact so far: the rail, the pipe and the curve all survive.
3. RL17: **yes, your code is right.** The spec has a note since today: no stages and no shift cue, but the limiter still shows in its one piece.

| Check | Result |
|---|---|
| Strobe box | 39 x 27 px full, 28 x 40 local compact, one piece each |
| RL11, light sum | shift 58.8k, limiter 40.4k; compact 72.2k and 47.7k |
| RL4, RL12 | yes: white pipe and cursors at the shift, grey pipe and one white piece on the limiter |

For the code: pipe and curve go from white to grey over 1,300 px. If the revs bounce off the limiter this flickers. Keep the limiter look for 0.5 s after the last limiter frame; an upshift ends it at once (new note under RL13).

Next: the Blender plate and the granite. Stage 4 lays them beside the Coulter photo and the film stills.
