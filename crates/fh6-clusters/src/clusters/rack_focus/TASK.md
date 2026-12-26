# RackFocus: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Branch `claude/dash-rack_focus`, draft pull request 174. The dash draws itself in three layouts (cockpit, hood, and the compact box of a cockpit whose envelope is 1200 wide or less). It is not reviewed yet.
- The barrel, stone and instruments are plate v2 (`recipes/rack_focus.rs`): 18 scenes, waiting for the graphics card. Until its pictures are in `assets/clusters/rack_focus/` the dash draws its plain hardware.
- Board r6 passed but for one hold (RL13: on the limiter only one jewel of 42 px or less may flash). The code does that; board r7 shows it.
- Built on `claude/limiter-hold` (pull request 183), which is not on `main` yet.

## What is left, in order

### 1. Thread, branch, research, reuse gate, first boards
- Done: yes (2026-12-15 to 2026-12-22; RESEARCH.md, boards r5 and r6)

### 2. Plate v2 under the film bar
Render the 18 scenes, cut them (`asset-forge build --set rack_focus`), check the caps on all three light keys (static parts 0.20, highlights 0.35 with p95 0.20) and FG1 to FG12 at 1:1 and 3x, put the measured paint curve into `barrel::paint_light`, write `assets/clusters/rack_focus/ASSETS.md`.
- Done when: Tools · Asset check and Lead · Design (stage 4) say PASS.
- Done: no

### 3. Board r7 (R0)
Both views and the compact box, drawn by the dash's own code with the real plates, so board and code cannot differ: 01, 02, 03, 04L on and off, 04 racked and sharp, the hood in daylight, the compact box in the GT-R and the Subaru.
- Done when: Lead · Design says PASS.
- Done: no

### 4. Verify
`preview-export`, goldens on lavapipe in WSL twice, `dash_gates`, the live bench with a parked run (tell TJX first), `glance`, `static`, `flash`, `motion`, `cvd`.
- Done when: every number is in `HANDOVER.md`.
- Done: no

### 5. Handover, closing review, panel, merge
`HANDOVER.md`, the closing checklist, `READY FOR GATE` to Orchestrator · Motorsport, the six-lead panel, then AGENTS.md rules 16 and 17.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Keep in mind

- `paint` in `face.rs` starts with one black pixel under the stone: the kit does not clear a frame that starts in a blurred layer. The coordinator's fix is on `claude/kit-layer-clear`; take the pixel out when it is on `main`, before the closing goldens.
- No ComfyUI picture is used. The obsidian's flow bands are computed (`recipes/rack_focus/stone.rs`), because the tile of 2026-11-29 had the seam fault (known since 2026-12-22).
- The tyre seats belong to the stone's picture and not to the sunk instruments', so that a temperature stays readable while the rest racks out.

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
