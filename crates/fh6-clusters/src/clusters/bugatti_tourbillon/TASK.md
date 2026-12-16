# BugattiTourbillon: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-16 (13:40 UTC)

- Status on `main`: ☐ (the scaffold). Draft PR #135, branch `claude/admiring-cray-fd889f`.
- **Board first** (TJX, 13:20, in Lead · Design's chat: "it does wowrk biy biulding a board first is usually better when this complex"). No code or recipe change beyond what the plate renders need until the board passes R0.
- Board v2.9a (`D:\FH6\dashes\bugatti_tourbillon\boards\v2.9a\`, Penpot page `07 · BugattiTourbillon` at y 20560 and 25300) carries Lead · Design's four fixes, with the 13:27 plate at 1:1 beside ref 02. **Its blind read fails** (`review\v2.9a\BLIND_2526.md`): gear and speed 8/8; revs called high 0/6; the rpm hand is lost in the X's bright bevels. R0 has not been asked.
- The code and recipe of v2.9a are committed as work in progress: the release build compiles and renders. The dash tests, the recipe tests, clippy, `dash_gates` and the goldens have **not** run on it.
- **TJX at 13:36: "your missing fdepth, materials, cluster accuracy".** Ref 02 was traced (`boards\\v2.9b\\MEASURED.md`). The v2.9a hull, all four openings, the rev ring, the window and the left carrier are wrong; the dial centres and radii are right.
- **Exact next step, board v2.9b:**
  1. The recipe's plate is rewritten from the trace (one sculpted casting with real openings, sunk dials, raised rev ring over an open movement, screwed tabs, left carrier). It has not been compiled. Build and test it on the build lane, then render it on the local lane (both queued at 13:38, normal priority).
  2. Move the board's prints to the traced radii: rev numerals 0.52 R, tick ring 0.705 to 0.77 R, red line 0.47 R, the window's new shape. Wider tapered hands, and the halo only round the lit part of the red line.
  3. Composite the plate at 1:1 beside ref 02, post it to TJX, then a new blind read (revs high in at least 7/8, the rpm hand 8/8) and Lead · Design's R0.
  4. Then code, the gates, goldens twice on WSL lavapipe, and R1-READY to orch-hypercar.

## What is left, in order

### 1. Look at the real cluster (step 1)
- Done: yes (RESEARCH.md §11, orch-hypercar, 2026-12-01; v2.7 measurements on reference 02 and the MPH plate of reference 12).

### 2. Run the reuse gate (step 1b)
- Done: yes (RESEARCH.md §11.5).

### 3. Draw the board (step 2)
- Done: no. The realism rework reopened it: v2.8a passed R0 at 11:39, v2.9 was held at 12:54, and v2.9a fails its blind read (13:35).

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
- Asset check 12-16 (Check 4): plate v3.2 and the 14 sprite stems PASS at 9efbe36f. Nit: 2-23% of the movement sprites' pixels clip at 255 (rack k1 23%), so bake `cap_highlights` into the next re-render.
