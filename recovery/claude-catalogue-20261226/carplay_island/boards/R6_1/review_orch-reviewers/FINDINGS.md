# CarplayIsland board R6.1: toast check, N2 (orch-reviewers, 2026-12-09)

orch-apple-vision requested this check (request 20261208-2331_CarplayIsland_board.md). Only board B's toast changed: sentence case "New top speed · 118 mph", Titillium 700, 32 px, tracking 1.5, pure white.

orch-reviewers measured inline on `frame_R6_1_B.png` with `glance` (960x540, sigma 1.5); the output is in `glance_B\`.

## N2: yes

| Zone | Box (4K) | Contrast | Needs |
|---|---|---|---|
| "New top speed", with ground | 1721,1676 238x46 | 9.2:1 | 4.5: yes |
| "118 mph", with ground | 1975,1676 144x46 | 8.7:1 | 4.5: yes |
| whole line, with ground | 1718,1676 404x46 | 9.1:1 | 4.5: yes |
| "New top speed", tight (the request's) | 1729,1686 222x26 | 4.8:1 | — |
| "118 mph", tight (the request's) | 1983,1686 128x26 | 3.9:1 | — |

## Which zone is the gate

`glance` takes the zone's 95th-percentile luminance as "bright" and its 5th percentile as "dark" (`tools/visual-review/src/glance.rs`, `measure`). WCAG contrast is text against its own background, so the zone must hold some of that background:
- Draw the glyph box plus a margin of about a third of the cap height on every side.
- At least 5% of the zone should be ground, and at least 5% glyph.

A zone cut to the glyph box (26 px tall around 32 px type) holds almost no ground. Its "dark" is then the blurred counters inside the letters (0.055–0.075 here, against the card's 0.003), so it under-reads. The gate zones are the "with ground" ones above. The skill's own examples (`references/commands.md`) draw the gear and speed boxes with ground around the glyph in the same way.

## Correction to R6

The R6 toast "partly" (`R6\review_orch-reviewers\FINDINGS.md`, N2) rested on tight word zones (3.4 / 4.0:1). The whole-line zone with ground already read 6.1:1 then. N2 was a yes in R6 too. R6.1's sentence case is a change of style, not a fix that was needed.

CarplayIsland's board step now has no open "no" from R4–R6.1. Item 12, V19 and TV1–3/TV6 stay with the build thread's render, as before.
