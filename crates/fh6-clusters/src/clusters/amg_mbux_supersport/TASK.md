# AmgMbuxSupersport: task

Rule: from 2026-12-01 the dash's own thread ("Build AmgMbuxSupersport dash") owns this file and keeps it current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01 (evening)

- On `main`: ◐ in progress; `mod.rs` is the scaffold, the goldens are the scaffold's.
- On the branch `claude/project-thread-yw1el9` (draft PR #21, head 2f8a4d6): the built module with board v5 in code, the direction check (go with changes), the closing fixes, the design sign-off fixes (issue #110), the live bench, and `HANDOVER.md` with V1–V26 and the closing checklist. GPU sequence p99 0.482 ms (RTX card).
- Next: the closing six-lead panel on 2f8a4d6, its fixes, the goldens written again on lavapipe in WSL (the look changed after the last write), the merge gate, `READY FOR MERGE`, the merge.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`: "The strongest of the set at first look." Check the small labels ("x1000/min", "MODEL") for contrast (item 3).

Design sign-off issue: #110, `DESIGN SIGN-OFF AmgMbuxSupersport: no`, 40 findings on f60900f; fixes reported on the issue after the panel.

## What is left, in order

### 1. Land the closing fixes cleanly
- Done when: the worktree holds no Vulkan-switch change, and the fixes are in a pushed commit with a new render.
- Done: yes (1c48c7d, 2f8a4d6; the Vulkan switch undone after each golden run).

### 2. Fix the orchestrator's findings on f60900f
(1) "x1000/min" unreadable on the halftone; (2) sparks as punctuation; (3) the ribbon's tip merging with the wall glare.
- Done when: a 3x crop of `03_redline_strobe` at 4K (1332, 1787, 420 × 140) shows the label readable, no mark beside a numeral, and a distinct tip.
- Done: no. (1) and (2) are fixed (the unit moved onto black below the floor corner; sparks start near the wall with no round head); (3) is reported in the handover: the walls carry the rpm and the gate's burn marks the limiter.

### 3. Close the contrast noes
- Done when: `glance` and `probe` give at least 4.5:1 for small text and 3:1 for large text in every state, with `static` still passing.
- Done: no. The data passes (gear, speed, torque and power values, the rest gate now a thicker bar). The static legends ("lb ft", "hp", "mph", "x1000/min", "MODEL", "M") stay under the OLED static cap of 0.20 and so under 4.5:1 at glance scale: reported as a trade-off (handover V6).

### 4. Make the Blender and ComfyUI work read as materials
- Done when: a 3x crop names each material, and the 02 against 04 key-swing diff is visible on a sheet.
- Done: no. The hills are filled silhouettes lifted by load (the ridge-line sprite dropped). The tunnel needs a new Blender pass (a 4K re-render with denoising, stronger key swing, the 12 o'clock seam fixed): reported (V17, F21, F27, F39).

### 5. Match the real floor
- Done when: `probe` on the floor matches the photos' chroma and hue range, and long lane lines meet at the vanishing point.
- Done: yes (OKLCH C 0.105, hue 238 at 1800,1900 240x60 on 02; seven faint lane lines converge on the vanishing point).

### 6. Replace the bottom band with a telemetry-driven idea
- Done when: board and render show it, and the handover lists the drop and its replacement.
- Done: no. Reported: the space holds the logo zone (TJX's logo rule); a telemetry idea there is open.

### 7. Fit the right arc inside the scrim
- Done when: the cockpit composites show the arc and its value over black in every state.
- Done: no. The arc is inside the dash's envelope (stretch: 0 px outside); in the composite it lies past the shared scrim's dome edge. Reported for the scrim fit (shared code).

### 8. Settle the cold reviewer's open points
- Done when: each has a line in the handover.
- Done: yes (handover "Visual review", "Review skills" and the sign-off list: the label rule logged as RESEARCH change 12; the centre arch, the limiter cue fixed by the burning gate, the neighbour gears in grey, the rings in blue).

### 9. Close the carried items
- Done when: each is fixed or reported in the handover with its reason.
- Done: yes (each is in the handover's closing checklist or the review-skills list).

### 10. Goldens on lavapipe in WSL, twice
- Done when: `cargo test -p fh6-clusters amg_mbux_supersport` passes twice in a row on lavapipe and the goldens are committed.
- Done: no (written and checked twice on 1c48c7d, committed in a518474; the look changed in 2f8a4d6, so they are written again after the panel).

### 11. Verify and measure
- Done when: every number is in `HANDOVER.md` with its real output.
- Done: yes (dash_gates, GPU per state and sequence, the live bench with the scaffold baseline, the parked bench). The OSD live view was not exercised in this thread: reported.

### 12. Finish the handover and the closing review
- Done when: every closing line 1–44 is answered yes, NOT ASSESSED with a reason, or reported.
- Done: yes (handover "Closing review" on 2f8a4d6), except line 40, which is item 13.

### 13. Six-lead review panel and the merge
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no.

### 14. Design sign-off issue #110
40 findings on f60900f. Fixed on 2f8a4d6: F1, F3, F4, F5, F7, F10, F14, F15, F16, F19, F23 (feather), F24, F28, F29, F30, F31, F32, F35, F37, F38. Logged: F18, F36, F39. Reported (open): F2 (static cap), F6 (scrim), F8, F9, F11, F12, F13, F17, F20, F21, F22, F25, F26, F27, F33, F34, F40.
- Done when: the board posts `DESIGN SIGN-OFF AmgMbuxSupersport: yes`, or each remaining no is reported in the handover.
- Done: no.

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
