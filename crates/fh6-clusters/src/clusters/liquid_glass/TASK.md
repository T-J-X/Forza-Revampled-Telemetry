# LiquidGlass: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- ✅ on `main` since 2026-11-27 (close `a40b0192`, merged with `af87bf4`). Merged is not accepted: the "Design sign-off board" thread re-reviews every built dash cold, and a rework of a built dash runs on a `claude/rework-*` branch.
- Exists: [RESEARCH.md](RESEARCH.md), the Penpot page `07 · LiquidGlass` (4 states per view), the recipe and its two runtime assets, the module, 8 goldens, [HANDOVER.md](HANDOVER.md).
- Missing: a six-lead review panel, reference photos, board exports and masters on the FH6 drive.
- No thread is working on it today; no branch or pull request is open for it.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at a 4K mid-cruise crop): items 1 to 3 below.

Design sign-off issue: [#97](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/97), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF LiquidGlass: no`, 45 confirmed findings on the build of `main` 5fbe5a14.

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

### 12. Fix the design sign-off board's findings (issue #97)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 45 findings. Each is a checklist item on [issue #97](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/97), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (Director F8, UX F1, Cold · C8) The labels and units fail the blur gate. On `02_mid_cruise.png` POWER measures 2.3:1, BOOST 2.1:1, MPH 2.2:1 and the RPM label 2.3:1, against 4.5:1 (`SC\glance_02\`). The rpm digits pass at 4.6:1, the gear at 17.0:1 and the speed at 14.2:1. The checker did…
- F2 (Director F5, UX F12, Cold · C5) The rpm readout's last "0" is drawn in the static ink, so "5200" reads as "520" plus a grey digit.
- F3 (UX F3 · C10) The shift-now cue is dimmer than the stage before it.
- F4 (UX F4 · C11) The red stage is the dimmest lit stage in luminance.
- F5 (Cold · C35) In a still of the strobe's dark phase the limiter lights read dim violet, close to off, and nothing in the row turns red.
- F6 (Cold · C34) The unlit shift lights are thin, faint outline dashes that nearly vanish at glance size (`SC\blind_strip_sheet.png`; `SC\rod_unlit_3x_02.png`, top).
- F7 (Cold · C37, in part) At a glance the rev bar stays one blue on the limiter.
- F8 (Cold · C38) The rev bar has no numbers on its marks, its unfilled part and marks are faint (unlit graduations at alpha 0.3, `mod.rs:957`), and the red end is about 3% of the rod (`SC\rod_unlit_3x_02.png`).
- F9 (Cold · C33, in part) The cluster fills about the middle third of the width and the bottom quarter of the frame, and its small parts are hard to read in one look.
- F10 (UX F5 with OOP6 · C12, confirmed in code) In the hood view the open parts have no black backing.
- F11 (UX F9 · C16, in part) Gear 10 in the lens is unverified. No gear-10 render exists, and `crates/fh6-clusters/src/common/hero_gear.rs` has no two-character fit.
- F12 (UX F11, Cold · C17, in part) The info capsule's right tip reaches the scrim's skirt.
- F13 (Cold · C39) The rpm readout sits loose under the speed capsule, outside any piece.
- F14 (Cold · C40) The small lens under the gear has no label, so its purpose is not clear from the image.
- F15 (Cold · C42, in part) The speed capsule is tight. "118" fills about two thirds of the inner height, and "MPH" sits about 20 px above the lower rim (`SC\speed_foot_02_1x.png`).
- F16 (Director TV6, UX TV6, Scout TV6; the Artist answered yes · C18, in part) At glance scale the dash is a pill, a disc and a pill on one plane under a thin bar (`D:\FH6\dashes\liquid_glass\renders\LiquidGlass\02_mid_cruise_crop.png`).
- F17 (Director AHP1, Scout F1 with AHP1 and V14 · C20) No five-golden inspection and no reference photos are on record.
- F18 (Scout F2 with AHP8 · C21) The shift-light staging has no source. `RESEARCH.md` mentions the cabochons only at line 51, and neither benchmark (CarPlay Ultra, Liquid Glass) has shift lights. The strip lights from frame 21 (6354 rpm, 73% of the limiter).
- F19 (Scout F3 with DGM11 · C22) The overlap with the sibling VernierLoupe is not checked.
- F20 (Scout F4 · C23) `CATALOG.md:817` cites Lucid Gravity Clearview and points to the module's `RESEARCH.md` for sources.
- F21 (Scout F6 · C25) `RESEARCH.md:51` cites A13 for pieces that "merge like liquid".
- F22 (Cold · C44) The dash shows no warnings, fuel or temperatures, so nothing but revs tells the car's state.
- F23 (Director F1 with OOP2, UX F10, Artist F3 with V20 · C1) On the limiter the strip's bloom spills outside the envelope plus 40 px.
- F24 (Director F2 with OOP3 and V18 · C2) The key glint on the gear lens is brighter than the gear numeral and has a clipped core.
- F25 (Director F3 with V18 · C3, in part) On the limiter the fused cabochon bar is not lit end to end.
- F26 (Director F6, UX V11 with OOP5 · C6) Glass glints that never change are over the 0.20 static cap in the cockpit.
- F27 (Director F7, Artist F2 with V18, AHP12 and OOP4 · C7) Under braking the gear lens becomes a lemon with a doubled rim.
- F28 (Director OOP1 · C19) Dim marks over transparent pixels are dimmed by alpha, not by light: the red zone `roles.warning.fade(0.28)` (`mod.rs:940`), the unlit graduations `roles.ink.with_alpha(0.3)` (`mod.rs:957`) and the ribbon core `.fade(0.35)` (`mod.rs:1020`, `:1026`).
- F29 (Artist F1 with V18, KPR8, KPR9 and OOP4; Cold · C27) Streaks from the studio plate show in the rim bands.
- F30 (Artist F4 · C28, in part) The unlit rod's body reads graphite grey. The region 2340,1600 120x14 of `02_mid_cruise.png` has 1352 of 1680 px lit, p95 0.071 and max 0.127 (`SC\rod_unlit_3x_02.png`).
- F31 (Artist F6 · C30) The caustic tile `assets/clusters/liquid_glass/liquid_light.png` clamps to flat white with stepped edges at the cusps and shows moiré rings in the darks at 3x (`SC\ll_3x.png`).
- F32 (UX F6 with V12 · C13) The product page's colour badges are out of budget.
- F33 (Cold · C41) On the gear lens the key glint sits about 50 px left of the top of the "4", and small marks sit on the rim at its left and right (`SC\gear_02_1x.png`).
- F34 (Cold · C36, in part) At glance size the lit pods read as flat coloured dashes next to the glass lenses below.
- F35 (Cold · C43) The capsule insides are flat black with a thin rim and one highlight line, and read more as outlined pills than as thick glass.
- F36 (Director F4; UX V23 saw the same slide · C4, in part) On an upshift the new numeral moves instead of staying still.
- F37 (UX F2 · C9) There is no hysteresis at the shift point.
- F38 (UX F7 with V22 · C14) The bead flashes on the limiter. `flash.txt:22-23` lists areas 17 and 18 at the bead (12 and 11 px, 8.6 Hz), and the bead rim's tint follows the strobe (`SC\bead_30-34.png`). The field and height checks still pass. The cause is not proven.
- F39 (UX F8, Cold · C15) The bead stays white with a red halo after the car leaves the limiter.
- F40 (Checker, from UX F6's evidence · C45) Cockpit · Drift braking measures 0.505 ms of GPU, over the 0.5 ms budget per cluster.
- F41 (Scout F7 with DGM11 · C26, in part) The module's own tests use only an 8700 rpm span (`mod.rs:1881`).
- F42 (Artist KPR1 · C31) There is no prebuild manifest: no `assets/clusters/liquid_glass/prebuild/` folder, and `PREBUILD.md:3` leaves LiquidGlass out because the dash had already started.
- F43 (Artist KPR4 · C32) The Blender studio is a hand-written bpy constant (`STUDIO`, recipe `:170`), not the hero library's rig.
- F44 (Artist F5 with KPR7 · C29) An asset of the rejected pilot is still in the repo: `assets/liquid_glass_caustic_lens.png`.
- F45 (Checker, from Scout V16 and the Artist's Drive masters line · C46) Two NOT ASSESSED answers could have been answered.

- Done when: every item is ticked on issue #97, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF LiquidGlass: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
