# GlyphDotMatrix: task

## Now

- Retro · build 21 · source review. The cloud Glyph builder owns `codex/qualify-glyph-board-evidence-383fa6c9` from signed `main` at `383fa6c9`. No open review branch for #163. Follow the [cloud handoff](../../../../../program/orchestrators/README.md#cloud-dashboard-qualification).
- **R7 keeps its design decision** from 16 December, including the ember correction. R8 went to review on 23 December. Keep it on hold for one joint decision on pitch, flush discs and ink. No Asset check or production approval is recorded.
- The active painter is the scaffold. [DEVELOPMENT.md](DEVELOPMENT.md) maps all seven inactive files to #163 at `4fb11100`. That history includes the nine files at `f828add4` and the limiter styles at `c9b2488e`. Preserve both plate sets separately. Earlier timings and jobs apply only to their original builds.

## Next action

Use the [R8 controls](SKILLS.md#r8-board-and-clock-controls) to compare the original with the private ceramic clip and reserved lens pair. At 1:1 inspect the right seal, the two wells at shift and both limiter phases in both inks. At 960 × 540 the white face still measures **2.69–2.74:1** against 4.5:1. Mark the warning area before judging a revision. Keep the red bank steady and the cue legible without relying on hue. Test fresh ascent and descent after a cut at the same rpm. Send the findings into the existing R0 request.

## Left, in order

### 1. Board r8, with every visible change in it
Lane: Penpot, a review
Start from the existing R8 package and the R7 review. Compare `ref_26` and `ref_34` at body scale. Keep the dark contacts, horizontal row light, flush disc proposal, level louvres and single reflections together on the board. Judge yellow and amber on the same inputs.
Done when: orch-retro and Lead · Design answer R0 once, with the three design questions below in the same request; `glance` gives the gear 7:1 and the speed 4.5:1 in every state; and a cold reader names N, 3 and 8 on the board.
- Done: no

### 2. One plate set, one filing
Lane: the 3070, a review
Render package, gear and bar in one `build --set` run from the table in SKILLS.md. File all six masters at once: the three renders, and the ceramic, epoxy and filter sheets, with the FG answers and one sheet against `ref_26`, `ref_34` and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`. Then ask Lead · Design for stage 4 once, on the plates with the board's light over them.
Done when: each master has a PASS in `D:\FH6\orchestrators\asset-check\VERDICTS.md` and stage 4 passes. On the plates the frame is darker than the floor, both driver dice are found, and static highlights stay at 0.35 or less.
- Done: no

### 3. The light and the layout in code
Lane: a build slot, the 3070, a review
Bring `geom.rs` to r8. In `die` and `lens` paint all glows first, then all dots; draw the dark pad; run the slats of `draw_filter` level. Then one `preview-export` and one P6 post, on which orch-retro gives its look and Lead · Design the 1:1 look at discs and dice that was the condition for drawing them in the kit.
Done when: the geometry and motion tests pass on the integrated build; every lit die of a row has the same mean light (today 0.50, and 0.63 for the last one); single dice can be counted in the 8 at 1:1; no glow reaches the frame; and both looks say yes.
- Done: no

### 4. Verify, all on that render
Lane: a build slot, the 3070, WSL goldens
Done when: the shift hold shows no flash and the limiter hold only the bar's last two lenses (so on `2026-12-16_r7_hyst`: 0 px and 608 px); gear, speed and rev zone read in 8 of 8 blind frames, 3 and N among them (first build: 8, 8 and 7); the bar's end reads in the colour-vision views; a car with no shift cue stays dark; the motion report's spikes and stalls are explained; the live bench is in budget active, parked and dimmed; and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line in `HANDOVER.md` is answered, orch-retro's gate and the six-lead panel have run on the build of item 4, each confirmed finding is fixed or reported, and `MERGED GlyphDotMatrix` is posted.
- Done: no

## Remaining controls

- Recover `references/ref_47_hp_hdsp_2000_family.pdf` and the associated source record for a direct drawing check. Keep the historic measurements in [RESEARCH.md](RESEARCH.md#112-what-was-checked-corrected-and-filled) attributed to #163.
- Retest the 12 × 14 px proposal, gaps of at least 35 px, centred fields, horizontal slats and all spill before foreground contacts. Include the 8 at native size, the colour-vision views and the old frame 57 stall in the motion review. The earlier blind read was on proof173.
- After integration, give the compact layout its own board and R0 under [the shared fit rule](../AGENTS.md). In 1200 × 540 the floors are 168, 84 and 42 units. The earlier 22 px labels need a new layout.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Speed package: columns at 12 px with rows at 14, in place of the settled 14 px both ways? The real part is not square | Lead · Design, with R0 of r8 | 2026-12-22 |
| Unlit discs flat and flush, as on the real module, in place of the domed lens named in the r7 review? | Lead · Design, with R0 of r8 | 2026-12-22 |
| LED yellow: amber (255, 170, 0), which is 583 nm, or the settled (250, 197, 36)? | Lead · Design, with R0 of r8 | 2026-12-22 |
| Is the packet's torque in N·m and at the offset we read? | check C in the real game | not recorded |
