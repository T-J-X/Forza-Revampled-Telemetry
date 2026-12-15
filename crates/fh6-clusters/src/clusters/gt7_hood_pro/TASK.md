# Gt7HoodPro: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- ✅ on `main`: the rebuild merged at `8251cbb` (PR #10) and the rev strip fix after it (PR #38, last commit `173ffb16`). Merged is not accepted: the "Design sign-off board" thread re-reviews every built dash cold, and a rework of a built dash runs on a `claude/rework-*` branch.
- Exists: [RESEARCH.md](RESEARCH.md), the Penpot page with v3 boards (behind the code), the recipe with the plate and tile, the module, 4 lavapipe goldens, [HANDOVER.md](HANDOVER.md) with a review panel on the fix.
- Open from the panel: materials at glance, ledger names, readability, type, the gear change, the product page, structure, the family spec (HANDOVER.md "Open, already on `main` before the fix").
- No thread is working on it today; no rework branch exists yet.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at 4K crops, mid cruise and redline): items 1 to 6 below. GPU p50 0.166 ms, p99 0.247 ms, within the limit.

Design sign-off issue: [#100](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/100), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF Gt7HoodPro: no`, 30 confirmed findings on the build of `main` 5fbe5a14.

## What is left, in order

### 1. Decide what the bar shows in normal driving
The audit: the rev bar is dark at 5200 rpm and lights only at the limiter, so the main instrument shows nothing in normal driving. That is GT7's behaviour as RESEARCH.md reads it (point 10) and what DESIGN_BAR §4 names, and TJX's praise was on the lit run before the fix. Settle it with the design sign-off board: confirm GT7's alert range from a race or pull video (RESEARCH.md gap; the panel suggested 85% against the tokens' 93%), and decide whether the dark bar needs a cue of its own in cruise. Record the decision and the reason.
- Done when: the decision is quoted in HANDOVER.md with its video source, and the board and the code agree with it.
- Done: no

### 2. A car and tyre icon that reads at a glance
The audit: a dark mottled shape; the panel: the carbon chip is not nameable as carbon (no clear coat), the tyre lenses read as grey pills. Rebuild the chip and lenses in Blender so body and tyres read at 100%.
- Done when: a cold reader names the car and its four tyres in the full 4K hood frame.
- Done: no

### 3. Give the BOOST arc a scale
The audit: no scale, an empty bracket at mid cruise; the boost marks are 1 to 2 px (panel). GT7's own gauge carries a thin scale and no digits (RESEARCH.md point 2): mark it so it reads at a glance without breaking the static cap.
- Done when: at 100% the arc reads as a boost gauge at cruise, and `visual-review static` stays at or under 0.20.
- Done: no

### 4. Bring the odometer pill into the band's language
The audit: a heavy bevel that nothing else shares. The panel measured the trip digits at 3.7:1, against the 4.5:1 the closing table claims.
- Done when: the trip window matches the band's other hardware, and the trip digits measure 4.5:1 or more at the glance gate.
- Done: no

### 5. Readable telltales
The audit: the two round icons beside BRK and THR are too small to read; the panel: the lit limiter lamp is mostly a hue change. Make both lamps read by shape and light, not hue alone.
- Done when: a cold reader names both lamps, and the `cvd` sheet shows the limiter lamp's state.
- Done: no

### 6. Balance the right side
The audit: a wide empty gap between the gear and THR, and the wordmark floats at the far right with nothing to anchor it. TJX's pins moved the tile right and the speed left; keep those spacings while closing the gap.
- Done when: the board and the render show the right group anchored, with TJX's spacing kept.
- Done: no

### 7. Close the panel's open findings
From HANDOVER.md, "Open, already on `main` before the fix": black-glass faces an even lifted grey; doubled highlights when the light swings (L3); lit LEDs hiding the lens glint; data labels about 2.3:1; the tile's white digit about 2:1 on its salmon face (#FF5C67 against GT7's #E8090E); the steering dot always-on cyan; stamped keylines; speed and gear in two faces (cap ratio 0.66); the fading tile "^4" beside the new "4" reading "44" in frames 42 to 47 (TJX's approved hand-over, left for TJX); product page headline on llvmpipe times and a 0% base-hue badge; one plate sprite so parts cannot move apart; the rail and dot missing from the `zones()` test; opaque grey faces in the no-assets fallback; no 1 px floor when `fit` scales down; token values copied into constants.
- Done when: each is fixed, or written in HANDOVER.md with the reason it stays.
- Done: no

### 8. Fix the asset ledger
Master names in `assets/clusters/gt7_hood_pro/ASSETS.md` do not match the Drive folders; the Drive carbon master is the raw ComfyUI output; the recipe duplicates `lane::write_previews` and drops a preview silently; retire `assets/gt7_hood_pro_plate.png` and its 4k copy (shared, through the coordinator).
- Done when: the ledger names match the masters on the FH6 drive and the v1 plate is gone from `main`.
- Done: no

### 9. Bring the Penpot boards up to the code, then keep the board first
The v3 boards still show the thousand marks, the tinted alert zone, a lit run below the alert and the violet alert. Update them before any rework code ("never ever dont we always make in penpot first then code ?", TJX, 2026-11-28).
- Done when: the boards match the code at the rework's start, and their timestamps precede its first code commit.
- Done: no

### 10. Update the family spec and the 3B brief
`docs/design/families/modern-digital.md`, its hero frames and root AGENTS.md's 3B text still describe the old gull-wing design. This is shared: ask the coordinator.
- Done when: the family spec and the 3B text describe the Bonnet View band, cited by commit here.
- Done: no

### 11. Re-measure and re-read after the fix
The rev strip fix was not timed on the PC's card, and V4, V5, V14, V15 and V16 predate it. Run a GPU time on the card (active and parked), a new blind read, the reference sheet and the board comparison.
- Done when: each line has a fresh yes or no with evidence in HANDOVER.md.
- Done: no

### 12. Review telemetry for the steering dot
`steer` is 0 in every review state, so the dot's travel can only be unit-tested (request 3). Shared: ask the coordinator for a steer value in `04_drift_braking` and a sweep in the sequence.
- Done when: a render shows the dot off centre, or the coordinator's answer is recorded.
- Done: no

### 13. Boards and masters on the FH6 drive
Export the boards to `D:\FH6\dashes\gt7_hood_pro\boards\` and copy the 4K masters (`plate/beauty_0..2.png`, `suggest/beauty_0..2.png`, the forged carbon) to `masters\`.
- Done when: both folders hold the files, hash-checked against their sources.
- Done: no

### 14. Rework through the design sign-off board and merge
Follow the board's cold findings on a `claude/rework-*` branch through steps 1 to 10 of CLUSTER_PROMPT.md, run the six-lead panel on that build, and merge by AGENTS.md rule 16.
- Done when: the rework is on `main` and the board's sign-off is in HISTORY.md.
- Done: no

### 15. Fix the design sign-off board's findings (issue #100)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 30 findings. Each is a checklist item on [issue #100](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/100), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (cold-reviewer, HMI/UX) The rev bar is dark below the alert, which starts at 93% of the shift point, so rpm cannot be read below the red state.
- F2 (cold-reviewer) The bar has no numerals, scale marks or redline mark, and no rpm figure is shown anywhere (`c_02_left.png`).
- F3 (cold-reviewer) On a still frame, "high" and "limiter" differ only in brightness.
- F4 (cold-reviewer, design director, HMI/UX) The BOOST, BRK, THR, mph and trip labels fail the blur gate.
- F5 (cold-reviewer, HMI/UX) The limiter telltale differs from its off state mostly by hue.
- F6 (cold-reviewer, design director) The boost arc has four engraved marks and no numerals, so its reading cannot be told (`c_02_left.png`).
- F7 (cold-reviewer, design director) The steering dot sits at the centre in every state and frame, and it has no label.
- F8 (cold-reviewer, HMI/UX) The trip box reads "0.0 mi" in every image.
- F9 (HMI/UX) Hood legibility over a bright backdrop has not been measured.
- F10 (research scout) The tyre diagram (about 128x165 px) and the boost arc (about 123 px across) are smaller than GT7's (about 210x214 px and 164 px, `RESEARCH.md:19-20`).
- F11 (cold-reviewer) The speed is set in a wide, thin face (Michroma) and the gear in a heavier one (Orbitron 600), so the two do not read as one weight (`c_02_left.png`).
- F12 (cold-reviewer, in part) The left group (car chip, boost, trip box, lamp, BRK) is denser than the right group (THR, lamp, wordmark) (`c_02_left.png`, `c_02_right.png`).
- F13 (design director, research scout) `RESEARCH.md` does not cite the five-golden benchmark inspection.
- F14 (research scout) `RESEARCH.md:78` says the Drive folder `gt7_hood_pro\references\` holds `SOURCES.md`.
- F15 (research scout) The boost scale "x100 kPa, -1 to 2, like GT7's boost gauge" (`RESEARCH.md:48`) has no citation.
- F16 (design director) The family spec contradicts its own pattern-setter.
- F17 (cold-reviewer, design director, technical artist) The forged-carbon car chip reads as marble or camouflage, with no clear coat: grey mottled patches of about 25 to 40 px with blue-teal flecks and no coat streak (`c_chip_02_4x.png`).
- F18 (technical artist, design director) The flat black-glass faces (the chip's canopy, the trip face) are an even lifted grey with no reflection band.
- F19 (technical artist, in part) A straight vertical line runs down the chip's centreline at the nose (`c_chip_02_4x.png`, `seat_artist\asset_car_nose_6x.png`).
- F20 (technical artist) The source plate and tile clip to white. `probe --straight` gives max 1.0000 in `assets/clusters/gt7_hood_pro/plate_0.png` and `suggest_0.png`, and the recipe's comment at `:52` says the chamfers still clip. In the render the static parts peak at 0.649…
- F21 (design director, research scout; in part) The black keyline is built from 8 or 12 offset glyph copies.
- F22 (HMI/UX) The strip strobes from the shift point, about 97% of the limiter, not at the limiter.
- F23 (cold-reviewer, design director) During the upshift hand-over the tile's "4" sits beside the new gear "4", and at frame 46 it touches it.
- F24 (cold-reviewer) On the frame the gear is taken (frame 42) the tile turns pale pink and its figure washes out: `FLASH_ALPHA` 0.4 of white ink goes over the tile's face (`mod.rs:164-166`, `888-893`; `c_f42.png`).
- F25 (HMI/UX, in part) There is no resume guard after the dash is hidden (OSD, menu, pause).
- F26 (research scout) Two display constants have no source and no inference label.
- F27 (research scout) The sibling check and the extreme-car tests are incomplete.
- F28 (technical artist) There is no prebuild folder and no no-prebuild note.
- F29 (technical artist) The master names in `assets/clusters/gt7_hood_pro/ASSETS.md` do not identify the Drive files.
- F30 (technical artist, in part) Whether the recipe reproduces the runtime files byte for byte is not assessed; it needs an asset-forge job.

- Done when: every item is ticked on issue #100, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF Gt7HoodPro: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
