# T50Floodlit handover (draft, in progress)

Follows `program/HANDOVER_TEMPLATE.md`; filled in as the build goes. Renders and review images of this round are on the FH6 drive, `D:\FH6\dashes\t50_floodlit\renders\2026-12-16_first_build\` (the review folder is `T50Floodlit\review\`).

## Direction check

2026-12-16, first build (worktree `claude/t50-floodlit`, after the plate fix: round 3). Expectations frozen first in `D:\FH6\dashes\t50_floodlit\renders\2026-12-16_dc_expectations.md`; cold look in `2026-12-16_dc_cold_look.md`; cold-reviewer packet `cr7716\` (seed 7716, logo zone masked at 112,-73,56,56).

| Line | Answer | Evidence |
|---|---|---|
| V1 frozen expectations | yes | `2026-12-16_dc_expectations.md`, written before round 3 was opened (rounds 1 and 2 were broken renders, logged there) |
| V2 cold look, rejection patterns | yes | `2026-12-16_dc_cold_look.md`: (a) partly, (b) yes, (d) yes are findings; (c), (e) no. Note: the references were known to this chat from earlier steps, so the look was cold only for this round's render |
| V3 one fresh reviewer, findings recorded | yes | `cold-reviewer`, once; findings below |
| V4 gear or shift light in the first two | yes | "first the gear 4, second the round dial and its needle, third the speed 118" |
| V6 glance contrast | no | gear 10.2–14.5:1 and speed 13.3–14.5:1, yes in all six states; power 9.9–11.2:1 yes; lamp crescents 3.3–12.8:1 yes; dial numerals 2.0–2.1:1 against 4.5:1, no in every state (`review\glance_*`) |
| V10 fade order | yes | squint view: the gear, 118 and 104 last; numerals and labels go first (`review\glance_02_mid_cruise\02_mid_cruise_cockpit_squint.png`) |
| V13 unprompted recognition | no | "Don't know." (V13 is not fully blind: AGENTS.md reaches the subagent) |
| V14 inventory: layout, geometry, colour | no | layout and symmetry match (F1, F7, F8); scale direction and gap match (F2); face colour does not: render face median #191616 warm grey (`probe`), the board and RESEARCH §3 are a gunmetal sunburst under a cool #D6E8FF floodlight (F3); lamps are warm grey, not cool (F4); the scale shows 0–9 for the review car's 8700 rpm limiter, the real dial 0–13 (deliberate per-car scale, spec) |
| V15 coarse arrangement, both orders | yes | cold reviewer: same for R1, R2, R3 both ways round; `review\ref_sheet_blur.png` and `_swapped` |
| V16 board against render | no | `review\board_sheet.png`: the board's blue sunburst face, Eurostile numerals with block ticks outside them, `RPM x1000`, `OIL TEMP` lens, the gear ring, the left pane's tyre status and fuel and coolant bars, and the right pane's plain G meter and kW with a peak bar are missing or replaced |
| V17 materials named at glance | no | the knurl, bezel and gear cap read as machined metal; the face, the lamp lenses and the panes' content read as flat layers |
| V19 glass | NOT ASSESSED | no glass on this dash |
| V20 black floor | yes | `stretch`: 0 px outside the envelope plus 40 px; frame corners off; no rectangle edges seen in `review\stretch\02_mid_cruise_stretch8.png` |

Also measured (closing-review lines, recorded now): `static` p95 at most 0.198 (yes); `motion` idle still, 0 stalls, 1 spike at frame 10 (the pull starts: data); `flash --frames 30-41`: the two crescents 10 Hz, 3 on / 3 off, worst 10-degree field yes, strip height no (66 px against 42); 30 Hz in 689 px at the needle tip (the needle follows the 8640/8690 rpm limiter bounce) and in 91 px at the G-ball dot (the sequence's longitudinal G) are findings.

### Cold reviewer's findings

| # | Finding | Status |
|---|---|---|
| C1 | Ticks run into or through the numerals 0–4 | not fixed yet: change of round 4 |
| C2 | Numerals mid grey on dark grey, low contrast | not fixed yet: round 4 (also V6) |
| C3 | The red-zone mark reads as a "T" or "1" | not fixed yet: round 4 |
| C4 | A dark line beside the needle reads as a second needle | not fixed yet: round 4 (shadow softness and offset) |
| C5 | The gear cap looks like a vinyl record | not fixed yet: round 4 (finer spin, darker) |
| C6 | Face flat brown-grey; the real one a blue-grey sunburst with white numerals; 0–9 against 0–13 | not fixed yet: round 4 (sunburst under the cool flood); the scale stays per car |
| C7 | The unlit speed digits ("880", "892") are bright enough to read | not fixed yet: round 4 (ghosts dimmed to the real car's faint leading zeros) |
| C8 | Unlit lamp arcs look grey, not dark; no build-up order | not fixed yet: round 4 (darker smoked lens at rest); the build-up is the lamp warmth and the flood by the board, kept |
| C9 | Side panes plain boxes; unlabelled green bar and grey line; thin G target; small PEAK | not fixed yet: round 4 (the board's pane content) |
| C10 | The cluster is small in the frame | not fixed: the size and anchor are the catalog's cockpit envelope, the same for every dash |

### Decision

**Go with changes.** The concept (one floodlit dial in a knurled tube between two hooded panes, mirror symmetric) is what the board and the real car show, and the reviewer read the same layout as the real T.50 both ways round. The noes come from the first build not yet carrying the board: V6, V13, V14, V16 and V17 are fixed by drawing the board's face, scale and panes. Changes, round 4:
1. The sunburst face (`paint::Brushed`, `Grooves::Radial`, with `assets/classic/dial_sunburst_slate` where it fits) seen only where the cool #D6E8FF flood falls; the flood colour from the palette's secondary.
2. Numerals in the board's style (white, Eurostile lineage, upright, at 0.85 R) with block ticks outside them at 0.92–1.0 R; `RPM x1000` under the cap; the red zone drawn as a band, not a mark.
3. The needle's shadows softer and further from the blade; the gear cap's spin finer.
4. The unlit lamp lenses darker; the speed's ghost digits faint.
5. The panes as the board: left, tyre status, speed in its unit, fuel and coolant bars; right, the plain G meter, power with a peak bar.
6. The strobe kept within 42 px tall (the crescent's strobing span shortened); the needle held still on the limiter.
