# Gt7HoodPro: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- ✅ on `main`: the rebuild merged at `8251cbb` (PR #10) and the rev strip fix after it (PR #38, last commit `173ffb16`). Merged is not accepted: the "Design sign-off board" thread re-reviews every built dash cold, and a rework of a built dash runs on a `claude/rework-*` branch.
- Exists: [RESEARCH.md](RESEARCH.md), the Penpot page with v3 boards (behind the code), the recipe with the plate and tile, the module, 4 lavapipe goldens, [HANDOVER.md](HANDOVER.md) with a review panel on the fix.
- Open from the panel: materials at glance, ledger names, readability, type, the gear change, the product page, structure, the family spec (HANDOVER.md "Open, already on `main` before the fix").
- No thread is working on it today; no rework branch exists yet.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at 4K crops, mid cruise and redline): items 1 to 6 below. GPU p50 0.166 ms, p99 0.247 ms, within the limit.

Design sign-off issue: not opened yet (2026-12-01)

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
