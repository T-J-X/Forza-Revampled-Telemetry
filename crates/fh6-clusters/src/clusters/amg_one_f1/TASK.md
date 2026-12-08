# AmgOneF1: task

Rule: from 2026-12-01 the dash's own thread (`Build AmgOneF1 dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-08

- Branch `claude/dash-amg_one_f1` (pull request #56) holds the built dash after the closing-review, design sign-off and review-panel fixes, with `origin/main` merged in; everything is pushed.
- TJX accepted render v4: "Yes, finish it". The design sign-off board answered no on the render set of `65324e14` (issue 108, 42 findings); the fixes are in, and what could not be fixed is reported in `HANDOVER.md`.
- The six-lead review panel ran once at `f76c07cf`: 57 findings, all confirmed or confirmed in part by the checker. The code and document findings are fixed; the hardware and asset findings are reported and listed under "Open after the merge".
- Final render on the RTX card: GPU 0.230 to 0.256 ms per state, sequence p99 0.256 ms; 0 px outside the envelope. Live bench of the final build: CPU per frame 0.553 ms p50 and 0.821 ms p99 (scaffold 0.589 and 0.878).

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, "AmgOneF1 (crop of 2026-12-01)": the grey slabs and the strip of grey studs under the screen read as placeholder hardware; the teal floor glow is a flat gradient; TJX's earlier verdict was that the first build was "nothing like the real life version". Both visual findings are items 2 and 3 below.

Design sign-off issue: 108 (2026-12-01): `DESIGN SIGN-OFF AmgOneF1: no`. The board re-checks once on the final render.

## What is left, in order

### 1. Push the local work
- Done when: `git rev-list --count origin/claude/dash-amg_one_f1..HEAD` prints 0 and `git status` is clean for the dash's files.
- Done: yes

### 2. Wheel bar reads as real hardware
The plates were re-rendered four times (v2 to v5): rounded alcantara grips, a 4 px twill tow, frosted near-flush lenses, a thin painted catchlight along the top edge that follows the light.
- Done when: a 1:1 crop and a 3× macro of the bar show weave, cup depth and suede relief, and a fresh cold read no longer calls them flat or placeholder.
- Done: no. The 3× macro shows the weave, the cups and the nap (`mockups/AmgOneF1/review/final_macro3x_04_bar_left.png`); at 1:1 the shoulders still read as a dark matte grip (V17 in the handover). No second cold read was run: the cold reviewer runs once. The review panel's technical artist and design director confirmed it at 3× and at glance scale (handover, "Review panel", findings 4 to 9 and 13): item 1 of "Open after the merge".

### 3. Floor glow and screen edge
The floor has a fan and rungs over the teal pool, and everything on the screen is clipped to the screen.
- Done when: `visual-review stretch` shows no screen light outside the screen panel, and a 1:1 crop shows the floor's grid.
- Done: yes

### 4. Cold-reviewer findings of the closing review
- Done when: every finding has a line in the handover with what was done, and the four audit skills' findings from the same run are recorded there too.
- Done: yes ("Review findings" in `HANDOVER.md`)

### 5. Re-render, re-measure, re-golden
- Done when: GPU p99 under 0.5 ms in all four states and the parked/dimmed bench, only the LED row flashes, static parts at or under 0.20, and the goldens pass twice.
- Done: yes (the final render is measured; the goldens were written again on lavapipe in WSL after the panel's fixes on 2026-12-08, checked twice, a second write byte-identical). The parked bench has CPU figures only: no tool times the GPU on a dimmed frame.

### 6. Closing checklist in the handover
- Done when: `HANDOVER.md` has the closing checklist with every line answered yes, no or NOT ASSESSED with evidence.
- Done: yes

### 7. Six-lead review panel
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with the handover naming all six reviewers and the checker.
- Done: yes (run once at `f76c07cf`; "Review panel" in `HANDOVER.md`; the gate's output is under "Merge gate" there)

### 8. Merge by rule 16
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 9. Board exports to the FH6 drive
- Done when: the folder holds a PNG per board named in the branch's `README.md`.
- Done: yes for v1 to v5 (`D:\FH6\dashes\amg_one_f1\boards\`; the four v5 boards exported again after the ring's end numerals moved); the four first-pass state boards were not exported.

## Open after the merge (for whoever picks the dash up next)

The numbers in brackets are the review panel's findings in `HANDOVER.md`.

1. **Asset pass v6 for the wheel bar** (4 to 9, 12, 13). New plates: a weave that reads as diagonal twill (the hero library's `mat::carbon` reads as a basket weave at a 4 px tow); no bright sliver at the bar's top-left corner (0.328, over the static cap, though the p95 holds); no specks along the top bevel; no notch at the bottom left; a contact line where the bar meets the shoulders; unlit lenses with a dark cup ring and a small key-side highlight (keep them pale grey, as on press photo 22C0211_054); shoulders lit enough for the alcantara's nap to show at 1:1; the alcantara tile re-seeded and vetted at 1:1 over the whole master (seed 52017's master holds invented shapes); one dimming in place of the rig's 0.55 times the runtime's 0.4. Board first.
2. **Static labels at the glance gate** (28, 29). Labels, units and the selector row are 2.1 to 3.6:1 at the blur gate because static parts stay under 0.20 luminance. A ruling is needed: raise the cap for small text, or accept it.
3. **Colour budget** (31). The navy cast and the teal floor (TJX: "Navy screen glow") keep the base hue under 80% of lit pixels and red over 5%. A ruling is needed.
4. **The shift row at the shift point** (2). The row strobes from the shift point, the convention of `common/tach.rs`; the tokens' note reads all lit at the shift point and a strobe at the limiter. A shared ruling is needed; the real car's behaviour is unverified.
5. **LED lens size** (30). A lens is 34 px across (the shift-symbol line asks for 40); larger lenses need new plates.
6. **Logo zone** (36). 140 × 24, small for a square emblem. A larger zone needs a board first.
7. **Hood path** (37). The OSD's theme step can put this cockpit-only dash on the hood; that path has no render and no review.
8. **The real screen's light** (26, 40). The newest cars' screen has a brighter blue-white ground and fine rays above the rail; both are logged as not built.
9. **Sibling comparisons** (46). The comparisons with two AMG siblings are missing from RESEARCH.md; the road edges' bend with lateral G overlaps the Superscreen's G-tilt.
10. **Board v5** follows the code for the rungs' width and the pedal fill's height (only the ring's end numerals were moved on the board first).
11. **Design sign-off re-check.** The board checks issue 108 once more on the final render.
12. **Real game.** The LED colours, the thresholds and the red-edge behaviour are this thread's reading; nothing was checked against the real game. The OSD-close case of DGM14 is not assessed.
