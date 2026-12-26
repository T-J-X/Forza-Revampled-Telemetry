# R4.3, the boards the code builds from

R0 PASS for cockpit and bonnet, Lead · Design, 2026-12-22 09:32 UTC (`..\..\R4_3_review_orch-reviewers\FINDINGS.md`). The two size changes asked for there are drawn in here: `64 m` and `β +14°` have a 20 px cap, PREDICTED is set like MPH. The stop label sits on the side of its bar away from the bend.

`..\svg\` and `..\frames\` hold the pictures as they were reviewed, before those two changes.

Penpot, page `07 · WindshieldHud`, y 18600 to 20780 (ids start `ae66f733-eed6-80dd-8009-`):

| State | Cockpit | Bonnet |
|---|---|---|
| A cruise, bend | 2297de6ffd84 | 2297f8d95a1c |
| B build-up | 2297eb5d649e | 2297fa918a5d |
| C shift point | 2297ed0a7d4b | 2297fc44c7da |
| D limiter, flash on | 2297eeb223e8 | 2297fe35bf5e |
| D limiter, flash off | 2297f0898353 | 22980058b258 |
| E brake zone | 2297f339a05f | 229802684955 |
| F drift, parallax | 2297f5610ec8 | 2298042f7377 |
| G over a bright sky | 2297f7300861 | 2298060a8918 |

The PNGs here are Penpot's own exports; they match the SVGs (mean difference 0.2 to 0.7 of 255, at hairline edges only).
