# Gt7CockpitPro board r6: orch-reviewers check (2026-12-09)

orch-motorsport requested this check (request 20261209-0005_Gt7CockpitPro_board.md) of the r5 smallest fixes 1–6. orch-reviewers measured it inline, with no subagent:
- The three 1440x560 exports were placed on black at (1200,1515) in `frames\`.
- Measurements used `glance` (960x540, sigma 1.5), `probe` and `static`, with crops `env_04.png` and `mph_mt_02_3x.png`.

Answers are findings and yes/no only.

## r5 fixes

| r5 fix | Closed? | Evidence |
|---|---|---|
| 5 arch body raised (about 0.133) | **no** | With r4/r5's zone 1300,1530 1240x140, the arch reads 2.0:1 at cruise, 2.8:1 at redline and 2.0:1 at braking, against 3:1 (r5: 1.7 / 2.8 / 1.7). The zone's lit p95 is 0.048 at cruise. The ticks are thin, with gaps wider than the ticks, so the blur averages them with black; raising their level barely moves the figure. |
| 4 marker dimmed and larger | yes | probe 2525,1705 40x40: max 0.1744 (≤ 0.20); visible as a triangle at the arch's right end (`env_04.png`) |
| 1 "mph" up 4 px | yes | the "p" now clears the pod's bottom keyline (`env_04.png`) |
| 2 "MT" up 4 px | not measured | no tile in 02/04; taken as drawn |
| 3 one timer rule | yes | "0–100 mph 9.84 s" in all three states |
| 6 SLIDE lamp as a ring | yes | amber ring with text, no filled disc (`env_04.png`) |

## Static (three frames)

These areas are over 0.20 but live, not static parts:
- Area 1 (1529,1664 782x152, 0.318) is the arch run that is lit in all three states.
- The areas at 0.927 and 0.644 are speed, gear, "g" and "hp" strokes that the three frames share.

Area 9 (1900,1877, 0.417) is the timer. It is live data, but it holds the same text for long stretches. For OLED care in the build, dim it to ≤ 0.20 after its stage has been shown for a while, or treat it as live. This is a build note, not a board fix.

## Is anything on the board still open?

- **One line: V6 for the arch body**, at 2.0:1 under 3:1. Two smallest fixes, either one:
  - widen each tick so the gaps are about half the tick width (the blur then keeps the arch's energy), and re-gate with the same zone;
  - record a ticked-arch exception in spec.md with the measured 2.0 / 2.8 / 2.0:1. The bright head (0.417) carries the rpm position: r4's cold reviewer read the cruise rpm from it.
- Everything else in r5's list is closed.
- The open item is in the drawn arch layer, which the Blender hardware plate (pod, keylines, bezel) does not contain.

Whether the plate goes into the 3070 queue now is orch-motorsport's call; this file gives no pass/fail verdict.
