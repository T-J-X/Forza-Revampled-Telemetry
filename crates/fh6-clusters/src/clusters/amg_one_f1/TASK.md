# AmgOneF1: task

Rule: from 2026-12-01 the dash's own thread (`Build AmgOneF1 dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: the scaffold `mod.rs`, the pre-research [RESEARCH.md](RESEARCH.md), [spec.md](spec.md), the prebuild kit and the scaffold's four goldens. Status ◐.
- On the branch `claude/dash-amg_one_f1` (draft PR #56, pushed head `d4007818`): the built dash to board v4, step-1 and newest-screen research, the wheel-bar assets, `README.md` with the Penpot IDs and a `HANDOVER.md` draft.
- In the dash worktree only (4 local commits, not pushed, plus an uncommitted `mod.rs` edit): the 25,000 rpm cap, the lavapipe goldens, the LED glow fix, the power-ring spring and the handover shots.
- TJX accepted v4: "Yes, finish it". The closing review started; the six-lead panel has not run; nothing is merged.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, "AmgOneF1 (crop of 2026-12-01)": the grey slabs and the strip of grey studs under the screen read as placeholder hardware; the teal floor glow is a flat gradient; TJX's earlier verdict was that the first build was "nothing like the real life version". Both visual findings are items 2 and 3 below.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Push the local work
Commit the uncommitted `mod.rs` edit with its fixes, then push the four local commits and it to `claude/dash-amg_one_f1`, so PR #56 holds the goldens and the gate fixes.
- Done when: `git rev-list --count origin/claude/dash-amg_one_f1..HEAD` prints 0 and `git status` is clean for the dash's files.
- Done: no

### 2. Wheel bar reads as real hardware
The audit and the cold reviewer found the bar's carbon a flat repeated tile and the grey wings flat and untextured. Make the bar, its lens cups and the alcantara shoulders read as machined and raced at glance scale (Blender hero library; vet at 1:1 and in a 3× macro, `AHP12`).
- Done when: a 1:1 crop and a 3× macro of the bar show weave, cup depth and suede relief, and a fresh cold read no longer calls them flat or placeholder.
- Done: no

### 3. Floor glow and screen edge
The teal floor reads as a flat gradient (audit), and the red road-edge glow spills past the screen's edge (cold reviewer). Give the floor the grid and dot mesh the newest-screen research found, and clip every glow to the screen.
- Done when: `visual-review stretch` shows no screen light outside the screen panel, and a 1:1 crop shows the floor's grid.
- Done: no

### 4. Cold-reviewer findings of the closing review
Settle each finding from 2026-12-01 at `27bb4c33`, fix or say why not in the handover: the red curves heavier than the real screen's and brighter than the data; the red block lit at low rpm; neighbour gears shown twice (selector row and bracket boxes); the left stack looking frozen; the third stack label unreadable; small, dim labels ("Torque", "Boost", "Power", "hp", "mph", "BRK", "THR", "READY", the 100/50/0 scale); the yellow pointer outside the ring; the thin dim brake bar.
- Done when: every finding has a line in the handover with what was done, and the four audit skills' findings from the same run are recorded there too.
- Done: no

### 5. Re-render, re-measure, re-golden
After items 2 to 4, render on the RTX card under `gpu.lock`, re-run `glance`, `flash --frames 30-41`, `static`, `stretch`, `cvd`, and rewrite the goldens on lavapipe in WSL (twice, byte-identical).
- Done when: GPU p99 under 0.5 ms in all four states and the parked/dimmed bench, only the LED row flashes, static parts at or under 0.20, and the goldens pass twice.
- Done: no

### 6. Closing checklist in the handover
Walk CLUSTER_PROMPT.md's closing checklist line by line (V1–V26, the four audit skills, design critique, accessibility, rust-review) and write each answer with its evidence into `HANDOVER.md`, including the parts that are this thread's own design (LED lit colours and the red-edge width are unconfirmed by any source).
- Done when: `HANDOVER.md` has the closing checklist with every line answered yes, no or NOT ASSESSED with evidence.
- Done: no

### 7. Six-lead review panel
Run the panel on the final build: the six seats at once (design director with the 3B hat) and the checker; fix each confirmed finding or report it; write `## Review panel` and post `REVIEW PANEL AmgOneF1`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with the handover naming all six reviewers and the checker.
- Done: no

### 8. Merge by rule 16
Merge `origin/main` into the branch, run the dash's tests, its goldens twice, `dash_gates` and the workspace gate, post `READY FOR MERGE`, fast-forward `main`, post `MERGED AmgOneF1 · <sha>`, then rule 17 for PR #56.
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 9. Board exports to the FH6 drive
Export the v3 and v4 boards and the state boards to `D:\FH6\dashes\amg_one_f1\boards\`.
- Done when: the folder holds a PNG per board named in the branch's `README.md`.
- Done: no
