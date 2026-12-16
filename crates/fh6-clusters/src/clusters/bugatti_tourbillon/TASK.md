# BugattiTourbillon: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-16 (11:30 UTC)

- Status on `main`: ☐ (the scaffold). On branch `claude/admiring-cray-fd889f` (draft PR #135) the dash is built: `b40389d2` replaced the scaffold with board v2.7 (1:1 with the real cluster in mph, TJX 2026-12-16).
- Board: v2.7 passed Lead · Design's R0 on 2026-12-16 (`D:\FH6\dashes\bugatti_tourbillon\boards\v2.7\`).
- Assets: plate v3 (clous and an even ComfyUI frost on the sub-dials, glints on a soft knee) and white lacquered hands, rendered on the 3070; Asset check and Lead · Design's stage 4 on plate v3 and every sprite are filed in one row.
- Gates: recipe tests, clippy and `dash_gates` (15/15) green on 2026-12-16; goldens on WSL lavapipe, the live bench and the closing review are in progress (HANDOVER.md).
- The six-lead panel is orch-hypercar's to run, planned for about 13:30 UTC (Project Lead).

## What is left, in order

### 1. Look at the real cluster (step 1)
- Done: yes (RESEARCH.md §11, orch-hypercar, 2026-12-01; v2.7 measurements on reference 02 and the MPH plate of reference 12).

### 2. Run the reuse gate (step 1b)
- Done: yes (RESEARCH.md §11.5).

### 3. Draw the board (step 2)
- Done: yes (boards v1.1 to v2.7; Penpot page `07 · BugattiTourbillon`; v2.7 R0 PASS).

### 4. Blender and ComfyUI assets (steps 3 and 4)
- Done: no, until Asset check passes plate v3 and the sprites, and Lead · Design passes stage 4.

### 5. First build and direction check (step 5)
- Done: yes (the first code render, 2026-12-16; TJX: "yoo nice dont drift from the real one needs 1:1 we do mph", which became board v2.7).

### 6. Build the dash (step 6)
- Done: yes (`b40389d2`; no `Scaffold::new`; `dash_gates` warm-frame allocation green).

### 7. Test the maths (step 7)
- Done: yes (`cargo test -p fh6-clusters --lib bugatti`: 23 passed).

### 8. Verify (step 7)
- Done: no (goldens twice on lavapipe, live bench active, scaffold and parked, flash audit on the held limiter, product page).

### 9. Product page, handover, closing review and panel (steps 8 to 10)
- Done: no.

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
