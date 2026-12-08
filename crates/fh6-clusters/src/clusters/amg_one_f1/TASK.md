# AmgOneF1: task

Rule: from 2026-12-01 the dash's own thread (`Build AmgOneF1 dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-08

- Branch `claude/dash-amg_one_f1` (pull request #56) holds the built dash after the closing-review and design sign-off fixes, with `origin/main` merged in; everything is pushed.
- TJX accepted render v4: "Yes, finish it". The design sign-off board answered no on the render set of `65324e14` (issue 108, 42 findings); the fixes are in, and what could not be fixed is reported in `HANDOVER.md`.
- Final render on the RTX card: GPU 0.230 to 0.258 ms per state, sequence p99 0.257 ms; 0 px outside the envelope.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, "AmgOneF1 (crop of 2026-12-01)": the grey slabs and the strip of grey studs under the screen read as placeholder hardware; the teal floor glow is a flat gradient; TJX's earlier verdict was that the first build was "nothing like the real life version". Both visual findings are items 2 and 3 below.

Design sign-off issue: 108 (2026-12-01): `DESIGN SIGN-OFF AmgOneF1: no`. The board re-checks once on the final render.

## What is left, in order

### 1. Push the local work
- Done when: `git rev-list --count origin/claude/dash-amg_one_f1..HEAD` prints 0 and `git status` is clean for the dash's files.
- Done: yes

### 2. Wheel bar reads as real hardware
The plates were re-rendered four times (v2 to v5): rounded alcantara grips, a 4 px twill tow, frosted near-flush lenses, a coat band that follows the light.
- Done when: a 1:1 crop and a 3× macro of the bar show weave, cup depth and suede relief, and a fresh cold read no longer calls them flat or placeholder.
- Done: no. The 3× macro shows the weave, the cups and the nap (`mockups/AmgOneF1/review/final_macro3x_04_bar_left.png`); at 1:1 the shoulders still read as a dark matte grip (V17 in the handover). No second cold read was run: the cold reviewer runs once.

### 3. Floor glow and screen edge
The floor has a fan and rungs over the teal pool, and everything on the screen is clipped to the screen.
- Done when: `visual-review stretch` shows no screen light outside the screen panel, and a 1:1 crop shows the floor's grid.
- Done: yes

### 4. Cold-reviewer findings of the closing review
- Done when: every finding has a line in the handover with what was done, and the four audit skills' findings from the same run are recorded there too.
- Done: yes ("Review findings" in `HANDOVER.md`)

### 5. Re-render, re-measure, re-golden
- Done when: GPU p99 under 0.5 ms in all four states and the parked/dimmed bench, only the LED row flashes, static parts at or under 0.20, and the goldens pass twice.
- Done: yes (the final render is measured; the goldens were written on lavapipe in WSL on 2026-12-08, checked twice, a second write byte-identical)

### 6. Closing checklist in the handover
- Done when: `HANDOVER.md` has the closing checklist with every line answered yes, no or NOT ASSESSED with evidence.
- Done: yes

### 7. Six-lead review panel
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with the handover naming all six reviewers and the checker.
- Done: no

### 8. Merge by rule 16
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 9. Board exports to the FH6 drive
- Done when: the folder holds a PNG per board named in the branch's `README.md`.
- Done: yes for v1 to v5 (`D:\FH6\dashes\amg_one_f1\boards\`); the four first-pass state boards were not exported.

## Open after the merge (for whoever picks the dash up next)

1. **Static labels at the glance gate.** Labels, units and the selector row are 2.1 to 3.6:1 at the blur gate because static parts stay under 0.20 luminance. A ruling is needed: raise the cap for small text, or accept it.
2. **Colour budget.** The navy cast and the teal floor (TJX: "Navy screen glow") keep the base hue under 80% of lit pixels and red over 5%. A ruling is needed.
3. **Shoulders at 1:1.** The alcantara reads as a dark matte grip; a brighter key on the shoulders would lift the nap, against the static cap.
4. **LED lens size.** A lens is 34 px across (the shift-symbol line asks for 40); larger lenses need new plates.
5. **Design sign-off re-check.** The board checks issue 108 once more on the final render.
6. **Real game.** The LED colours and the red-edge behaviour are this thread's reading; nothing was checked against the real game.
