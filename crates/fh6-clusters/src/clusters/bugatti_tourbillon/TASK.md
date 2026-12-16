# BugattiTourbillon: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-16 (11:45 UTC)

- Status on `main`: ☐ (the scaffold). On branch `claude/admiring-cray-fd889f` (draft PR #135), `07720e40` holds the dash at board v2.7 with plate v3 and the lacquer hands.
- Board: v2.8 (orch-hypercar's gate pre-walk) got Lead · Design's R0 at 11:27, all yes except RL13. v2.8a fixes RL13 and Name mode; the re-check was asked at 11:39 (`D:\FH6\dashes\bugatti_tourbillon\boards\v2.8a\`).
- Code and recipe for v2.8a are written and checked on the build lane. They are not committed until the re-check passes.
- Then, in order:
  1. plate v3.1 and the new sprites on the 3070 (behind merge jobs);
  2. preview-export with logo zones Name, Both and a Toyota (car 247), and the live bench;
  3. one commit;
  4. one Asset check row for plate v3.1 and all the sprites;
  5. Lead · Design's stage 4;
  6. goldens twice on WSL lavapipe, `dash_gates`, the closing review and R1-READY to orch-hypercar.
- The six-lead panel is orch-hypercar's to run after R1-READY.
- Weekly cap at about 14:30 UTC (Project Lead, 12-16): by 14:15 at the latest, write the exact next step here, commit the work in progress as TJX, push, and release every gpu-lock seat (BRIEFING, "Before the weekly cap"). The panel picks up from there after the reset (12-22 13:00 UTC).

## What is left, in order

### 1. Look at the real cluster (step 1)
- Done: yes (RESEARCH.md §11, orch-hypercar, 2026-12-01; v2.7 measurements on reference 02 and the MPH plate of reference 12).

### 2. Run the reuse gate (step 1b)
- Done: yes (RESEARCH.md §11.5).

### 3. Draw the board (step 2)
- Done: yes (boards v1.1 to v2.8a; Penpot page `07 · BugattiTourbillon`; v2.8a R0 PASS, Lead · Design 2026-12-16 11:39).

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
