# AmgOneF1: task

Rule: from 2026-12-01 the dash's own thread (`Build AmgOneF1 dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-09

- TJX held the merge on 2026-12-08: "New hardware images we want best of the best" (relayed by the coordinator; with TJX's rule of that day, a dash with reported hardware or recreation gaps does not merge).
- Branch `claude/dash-amg_one_f1` (pull request #56, a draft) holds the v6 build at `77177f1e`, pushed: new wheel-bar plates and alcantara master, lens caps of 40 px, the row steady at the shift point and strobing at the limiter, ignition sweep, downshift entry, glass-edge catch, labels at cap 18.
- v6 render on the RTX card: GPU 0.249 to 0.276 ms per state, sequence p99 0.278 ms; flash audit yes (40 px); static parts at or under 0.20; goldens written on lavapipe in WSL, checked twice, a second write byte-identical. Live bench: CPU per frame 0.702 ms p50 (scaffold 0.677); p99 1.141 ms (scaffold 1.263) on a PC busy with other builds.
- The second six-lead review panel ran on the v6 build on 2026-12-09 (`ec821a36`): 52 findings, 49 confirmed or confirmed in part, hardware and recreation gaps among them (`HANDOVER.md`, "Second panel"). Not merged: TJX's hold of 2026-12-08 applies. Next: a hardware round v7, board first, then a new panel, which needs the project manager's OK.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, "AmgOneF1 (crop of 2026-12-01)": the grey slabs and the strip of grey studs under the screen read as placeholder hardware; the teal floor glow is a flat gradient; TJX's earlier verdict was that the first build was "nothing like the real life version". Both visual findings are items 2 and 3 below.

Design sign-off issue: 108 (2026-12-01): `DESIGN SIGN-OFF AmgOneF1: no`. The board re-checks once on the final render.

## What is left, in order

### 1. Push the local work
- Done when: `git rev-list --count origin/claude/dash-amg_one_f1..HEAD` prints 0 and `git status` is clean for the dash's files.
- Done: yes

### 2. Wheel bar reads as real hardware
The plates were rebuilt as v6 on 2026-12-09: a plain bar whose ends run under the grips, a twill that steps along diagonals, 40 px lens caps with a frosted lip round a smoked face, a new alcantara master copied from the material with no seam repaint.
- Done when: a 1:1 crop and a 3× macro of the bar show weave, cup depth and suede relief, and a fresh cold read no longer calls them flat or placeholder.
- Done: no. The second panel (2026-12-09) confirmed: unlit lenses are even grey discs with no key highlight; the grips are value-matched to the carbon with a flat cut end and no contact shadow; the carbon has no sharp clear coat and reads as a staircase; a stray 1 px line sits in the bar's lower bevel; the real yoke's upswept grips are not built. These are the next hardware round.

### 3. Floor glow and screen edge
The floor has a fan and rungs over the teal pool, and everything on the screen is clipped to the screen.
- Done when: `visual-review stretch` shows no screen light outside the screen panel, and a 1:1 crop shows the floor's grid.
- Done: yes

### 4. Cold-reviewer findings of the closing review
- Done when: every finding has a line in the handover with what was done, and the four audit skills' findings from the same run are recorded there too.
- Done: yes ("Review findings" in `HANDOVER.md`)

### 5. Re-render, re-measure, re-golden
- Done when: GPU p99 under 0.5 ms in all four states and the parked/dimmed bench, only the LED row flashes, static parts at or under 0.20, and the goldens pass twice.
- Done: yes for the v6 build (rendered and measured on 2026-12-09; the goldens written again on lavapipe in WSL, checked twice, a second write byte-identical). The parked bench has CPU figures only: no tool times the GPU on a dimmed frame. The benches' CPU p99 was over 1 ms for the dash and the scaffold alike on a busy PC.

### 6. Closing checklist in the handover
- Done when: `HANDOVER.md` has the closing checklist with every line answered yes, no or NOT ASSESSED with evidence.
- Done: yes

### 7. Six-lead review panel
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with the handover naming all six reviewers and the checker.
- Done: yes, twice: at `f76c07cf` (2026-12-08) and on the v6 build at `ec821a36` (2026-12-09); both are in `HANDOVER.md`. The second did not pass the build for a merge.

### 8. Merge by rule 16
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 9. Board exports to the FH6 drive
- Done when: the folder holds a PNG per board named in the branch's `README.md`.
- Done: yes for v1 to v5 and the two v6 boards (`D:\FH6\dashes\amg_one_f1\boards\`); the v6 exports predate the lenses' lip stroke and the rim-catch note on the boards; the four first-pass state boards were not exported.

## Open after the merge (for whoever picks the dash up next)

The numbers in brackets are the review panel's findings in `HANDOVER.md`.

1. **Hardware round v7 for the wheel bar** (second panel, 1 to 4, 8, 9): lenses with a face darker than its ring and a key-side highlight; grips lighter than the carbon, with a rounded end, a contact shadow and a nap that shows at 1:1; a sharp clear coat over a darker, lower-contrast weave; no stray line in the bevel; one key for every highlight; the yoke's upswept grips, or a logged reason. A 16-bit alcantara master and the refiner in the cache key (5, 6).
2. **Static labels at the glance gate** (28, 29). Labels, units and the selector row are 1.9 to 2.4:1 at the blur gate at cap 18, because static parts stay under 0.20 luminance. A ruling is needed: raise the cap for small text, or accept it.
3. **Colour budget** (31). The navy cast and the teal floor (TJX: "Navy screen glow") keep the base hue under 80% of lit pixels and red over 5%. A ruling is needed.
4. **The shift row at the shift point** (2). Fixed in this dash on 2026-12-09: steady at the shift point, a strobe at the limiter (tokens `revStages`). `common/tach.rs` still strobes from the shift point: a shared ruling. The real row lit is not seen in any source (searched: AMG 6:29 onboard, carwow, press text).
5. **LED lens size** (30). Fixed on 2026-12-09: 40 px at pitch 54.
6. **Logo zone** (36). 140 × 24, small for a square emblem. A larger zone needs a board first.
7. **Hood path** (37). The OSD's theme step can put this cockpit-only dash on the hood; that path has no render and no review.
8. **The real screen's light** (26, 40). The newest cars' screen has a brighter blue-white ground and fine rays above the rail; both are logged as not built.
9. **Sibling comparisons** (46). The comparisons with two AMG siblings are missing from RESEARCH.md; the road edges' bend with lateral G overlaps the Superscreen's G-tilt.
10. **Board v5** follows the code for the rungs' width and the pedal fill's height (only the ring's end numerals were moved on the board first).
11. **Design sign-off re-check.** The board checks issue 108 once more on the final render.
12. **Real game.** The LED colours, the thresholds and the red-edge behaviour are this thread's reading; nothing was checked against the real game. The OSD-close case of DGM14 is not assessed.
13. **Second panel's screen findings** (10 to 13, 15, 17, 21, 22, 28 to 30): the lit blue's chroma and a brightness step at the shift point; the navy cast's banding; an edge cue that reads at 1:1; the logo zone's level (0.211) and size; the red block over the rev fill's head and the red edges' level at idle; unit caps under 17.7 px; the screen's light against the real one. Each needs a board first.
