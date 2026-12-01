# LiquidGlass: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- ✅ on `main` since 2026-11-27 (close `a40b0192`, merged with `af87bf4`). Merged is not accepted: the "Design sign-off board" thread re-reviews every built dash cold, and a rework of a built dash runs on a `claude/rework-*` branch.
- Exists: [RESEARCH.md](RESEARCH.md), the Penpot page `07 · LiquidGlass` (4 states per view), the recipe and its two runtime assets, the module, 8 goldens, [HANDOVER.md](HANDOVER.md).
- Missing: a six-lead review panel, reference photos, board exports and masters on the FH6 drive.
- No thread is working on it today; no branch or pull request is open for it.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at a 4K mid-cruise crop): items 1 to 3 below.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Give the unlit shift lights a form of their own
The audit saw the unlit cabochons as small dark dashes; the cold reviewer of 2026-11-27 read them as "a row of keys". Make an unlit cabochon read as a glass lens at glance size (materials check E1) without breaking the static cap.
- Done when: a `glance` and a cold read of `01_idle` and `02_mid_cruise` name the unlit cabochons as glass lenses, and `visual-review static` stays at or under 0.20.
- Done: no

### 2. Give the rpm readout and the logo a place in the glass language
The audit: the rpm figure and the logo float under the lenses with no drop of their own. Decide on the board whether each gets its own piece or a clear anchor, and keep the foot row drawn after the glass so no rim bends it.
- Done when: the Penpot board shows the decision, and the render matches it in both views.
- Done: no

### 3. Restore GPU margin
The audit measured p99 0.461 ms; the merged tree measured 0.489 ms in `04_drift_braking` (0.011 ms under the limit). Find the margin before adding anything.
- Done when: every state and the sequence p99 are under 0.5 ms on the PC's card in both views after the rework, parked/dimmed included (`OOP9`), and the margin is recorded in HANDOVER.md.
- Done: no

### 4. Fade the studio plate in the inner rim band
The streaks the cold reviewer read as scratches are reflections of the ComfyUI plate between 22° and 28° of tilt. In the recipe's `environment()` step, fade the dim plate within about 56° of the viewer while keeping the bright strips (HANDOVER.md "Known issues / debt"). Re-run the cloud Blender step, then the goldens.
- Done when: `probe` finds no plate silhouette in the gear lens's inner rim band or at the capsules' right ends, and the recipe test for the clear cone passes.
- Done: no

### 5. Run the six-lead review panel
The dash merged before the panel rule. Run it once on the reworked build (`fh6-visual-review` `references/panel.md`), write `## Review panel` in HANDOVER.md, and remove `liquid_glass` from `BEFORE_THE_PANEL` in `crates/fh6-clusters/tests/review_panel_gate.rs`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes with `liquid_glass` off the list.
- Done: no

### 6. Get the two rule questions answered
V6 (static labels at the 20% cap fail the blur gate at 2.2 to 2.5:1) and V12 (the one-accent colour budget against clear glass with white numerals) are open. Put both to the coordinator with the evidence and record the answer here.
- Done when: the answer is quoted in HANDOVER.md and the dash follows it.
- Done: no

### 7. Retire the rejected first pilot from shared files
`data/design_tokens.json` still holds the `3_LiquidGlass` frosted-slab block and `glass.caustic.asset` (the old `assets/liquid_glass_caustic_lens.png`); `crates/fh6-clusters/src/kit/liquid_glass.rs` is a frosted plate. A sibling could copy the rejected look from them. This is shared code: ask the coordinator.
- Done when: the coordinator has scheduled or done it, and this item cites the commit.
- Done: no

### 8. Reference photos and the sibling check
Save reference frames of CarPlay Ultra and Apple's Liquid Glass (with TJX's permission for downloads) to `D:\FH6\dashes\liquid_glass\research\` with a `SOURCES.md`, and add a sibling-uniqueness section to RESEARCH.md against the seven Liquid Glass siblings and the concept dashes that copy its skeleton (audit).
- Done when: the photos and `SOURCES.md` exist and RESEARCH.md has the section.
- Done: no

### 9. Hood legibility over a bright bonnet and the game frame
NOT ASSESSED at the close: the glass bending the real game frame, the hood view over a bright bonnet, reduced-flash mode, the show at the game's frame rate. Assess them in the real-game run or with renders that keep alpha.
- Done when: each has a yes or no with evidence in HANDOVER.md.
- Done: no

### 10. Boards and masters on the FH6 drive
Export the Penpot boards to `D:\FH6\dashes\liquid_glass\boards\` and copy the 4K masters (`studio_env_master.png`, the six `studio_*.exr`, `studio_plate_master.png`, `liquid_light_master.png`) to `masters\`.
- Done when: both folders hold the files, hash-checked against their sources.
- Done: no

### 11. Rework through the design sign-off board
Follow the board's cold findings on a `claude/rework-*` branch, through steps 1 to 10 of CLUSTER_PROMPT.md, Penpot first, and merge by rule 16.
- Done when: the rework is merged and the board's sign-off is recorded in HISTORY.md.
- Done: no
