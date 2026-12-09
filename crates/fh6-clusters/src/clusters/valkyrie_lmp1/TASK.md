# ValkyrieLmp1: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: merged at `fbbd50a` (PR #19); the Done rule holds. TJX has given no verdict on it; the "Design sign-off board" thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: [RESEARCH.md](RESEARCH.md) (six passes), [HANDOVER.md](HANDOVER.md) (closing review, audit lines, six-lead panel), Penpot boards v1 to v3.1, the ComfyUI-restyled forged carbon and the Blender wheel face (three keys per view), the module, eight goldens (cockpit and hood) from main's WSL lavapipe regeneration.
- Missing: reference photos stored anywhere, a `references\SOURCES.md`, board exports on disk, a render of the 0 to 12 counter, of 1000+ hp, of a square emblem and of gear 10.
- Thread "Build ValkyrieLmp1 dash" is archived (Finished). Its branch `claude/project-thread-rck9qi` was re-created by a push after the merge at `fbbd50a` and holds nothing `main` lacks. A rework runs on a new branch.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at a 4K crop of mid cruise; the design sign-off board's cold review replaces it where they differ). Each finding is an item below (items 1 to 5).
- The housing's forged carbon reads as blurred grey camouflage: no chopped-fibre flakes, no specular change between flakes.
- The gold knurled rings look pasted on: no contact shadow, the same light all the way round.
- The eight top buttons and two corner buttons are flat grey lozenges with no legend, light or travel.
- The screen is a generic arc tach with TC and ABS as plain text. As a recreation it needs a side-by-side with the real wheel display.
- The trace panel is small and its title is longer than the trace.
- GPU p50 0.255 ms, p99 0.260 ms.

Design sign-off issue: [#95](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/95), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF ValkyrieLmp1: no`, 49 confirmed findings on the build of `main` 5fbe5a14.

## What is left, in order

### 1. Forged carbon that reads as chopped fibre
The audit sees blurred grey camouflage; the panel found the face darker and coarser than R1's silver-grey marble, with SDXL marks on the left shoulder and no coat band (V18 C1, panel "Face finish"). Re-run the restyle (`hero::texture::restyle_texture`) for a finer, brighter marble with flake-to-flake specular change, re-seed the tile, add a coat band, and keep the face under the static cap.
- Done when: a full-frame `02_mid_cruise_cockpit` crop shows separate flakes with their own highlights, a 1:1 crop of the left shoulder shows no SDXL marks, and `static` p95 stays at or under 0.2.
- Done: no

### 2. Gold rings seated in the face, with clean knurl
The audit: no contact shadow and the same light all round. The panel: the knurl aliases at 3x, has a seam at 9 o'clock in key 1, and the spun caps' streak runs across the key and doubles under G (V17, V18, AHP12, OOP3).
- Done when: a 3x crop shows no aliasing or seam, the rings cast a contact shadow, their light changes round the ring and between `02` and `04`, and AHP12 and OOP3 answer yes.
- Done: no

### 3. Buttons that read as hardware
The eight top and two corner buttons read as flat grey lozenges with no legend, light or travel (audit). Their count and places match the 1 + 8 + 1 smoked LED lenses, which are dark unless lit; check which parts the audit means on its render first. Decide on the board what they carry when unlit, then render them in Blender.
- Done when: a full-frame crop shows each button as a physical part with its own light, and the design director seat agrees.
- Done: no

### 4. A side-by-side with the real wheel display, and the screen's own look
The audit calls the screen a generic arc tach with TC and ABS as plain text. Save R1 and R2 into `references\` with `SOURCES.md`, make a `visual-review sheet` of R1, R2 and the render, and decide on a board which real screen parts come in (R1's red C-arc and outlined digits are the alternatives not taken; the ghosted neighbour gear was left out).
- Done when: the sheet is in the handover with its findings, AHP2 is answered against it, and the board records each part taken or left with its reason.
- Done: no

### 5. A trace panel that earns its place
The trace is small and its caption "THR BRK STR · 4 S" longer than the trace (audit); brake and steer differ by width and position, not luminance (DGM8).
- Done when: the trace is larger than its caption on the board and the render, and the `cvd` luminance view tells brake from steer.
- Done: no

### 6. A hood layout of its own
The hood view is the cockpit layout at 0.7; the brief's shoulders spread to the 1760 x 400 envelope and a 3 s trace (panel, HANDOVER "Changes").
- Done when: a Penpot hood board and the hood renders show the layout filling the hood envelope, with `glance` gear 7:1 and speed 4.5:1 in all four hood states.
- Done: no

### 7. Render the cases the review car never shows
The 0 to 12 counter (an 11,100 rpm car), a 1000+ hp readout, a square emblem in the logo zone (hood zone 19.6 px), gear 10 and the Name and Both logo modes are unit-tested or laid out, not rendered (AHP11, DGM14, panel).
- Done when: renders with `--car` of a high-revving 1000+ hp car and a square-emblem brand, and a gear 10 frame, are in the handover with their checks.
- Done: no

### 8. The gear entry clears "RPM x1000"
The shared `HeroGear` entry (24 px slide, 1.12 scale) overlaps the label for two frames (V23, DGM5). Ask the coordinator for a per-dash entry size, or move the label on the board.
- Done when: `review/upshift.png` frames 42 to 44 show no overlap.
- Done: no

### 9. Small print and the logo zone
Rank-4 and rank-5 print stays under 4.5:1 at the blur gate (DGM2); the brand wordmark is about 12 px tall (HMI-F3).
- Done when: the board sets a logo zone that gives a wordmark at least the size AHP11 asks, and `glance` on the labels is recorded.
- Done: no

### 10. Real-game check C, then the lap and tyre parts
Lap, distance, tyre-temperature and slip-ratio fields need a real capture; then board v3's tyre-temperature pips and lap delta come back and TC and ABS stop being derived (RESEARCH pass 4, HANDOVER requests).
- Done when: check C's results are in the handover and the lamps read `tyre_slip_ratio` with the "derived" label gone.
- Done: no

### 11. Shared-code requests followed up
A configurable `GBall`, a `common::label` chin helper, `preview-export --housing on|off`, the power peak kept across a view switch, `restyle_texture`'s cache check before connecting (HANDOVER "Requests for shared code").
- Done when: each request has the coordinator's answer recorded in the handover.
- Done: no

### 12. Masters and board exports on D:
Copy the Drive masters listed in the handover into `D:\FH6\dashes\valkyrie_lmp1\masters\` once Drive is mounted, and export boards v1 to v3.1 to `boards\`.
- Done when: both folders hold the files and the hashes of the masters match the ledger.
- Done: no

### 13. Rework by the design sign-off board, then a new panel
Run the rework on a `claude/rework-*` branch: direction check, closing review, the six-lead panel, goldens on WSL lavapipe written by the thread, merge by AGENTS.md rule 16.
- Done when: `REVIEW PANEL ValkyrieLmp1` and `MERGED` are posted for the rework, and the handover quotes TJX's verdict if TJX gives one.
- Done: no

### 14. Fix the design sign-off board's findings (issue #95)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 49 findings. Each is a checklist item on [issue #95](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/95), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (UX, cold) Data labels, the trace and the encoder arcs fall below the glance-gate minimums in every state.
- F2 (cold) The tach numerals are small and dim: cap 26 at `PRINT_ALPHA` 0.48, held there by the static cap (`mod.rs:119-123`) (C52).
- F3 (UX, director) The hood view is the cockpit layout at 0.7, not a hood layout.
- F4 (UX) Hood text is small. Labels come out at cap 11.2, lamp legends at 12.6 and the MPH unit at 16.8, all under 17.7 px; the rev numerals at 18.2 (C9).
- F5 (cold, checker) The outermost tunnel ring runs through the bottom of the RPM x1000 label.
- F6 (UX) The friction circle is small and its rings are faint.
- F7 (director) Green is lit on any throttle. The throttle trace and arc use `roles.go` (`mod.rs:1135`, `mod.rs:1264`), against `race-dash.md:39`, "Don't light green for nominal" (C21).
- F8 (cold) The trace caption names three channels (THR BRK STR), but one green line and one grey line show.
- F9 (cold) The PEDALS label does not say which arc is throttle and which is brake.
- F10 (cold) At idle both encoder arcs disappear and leave bare knobs with labels.
- F11 (cold) The first shift stage lights the two corner lamps alone while the centre row stays dark (frame 21, 73% of the limiter; `mod.rs:22-23`).
- F12 (cold) Every lit lamp is the arc's blue until the shift point, so the lamps carry the stage by count only (`primary` until `over_shift`, `mod.rs:904`).
- F13 (cold) The ghost 8s read as a smudge beside a smooth sans face (`GHOST_8` 0.03, `mod.rs:111`; `D:\FH6\dashes\valkyrie_lmp1\review\seat_checker\window_01_1x.png`).
- F14 (cold) At idle the lit "0" sits about 25 px from the arc start, with a wide gap on its left.
- F15 (cold) The last digit of "118" and of "102" sits about 13 px from the rev arc at 1:1, with no touch (`window_02_1x.png`).
- F16 (cold) "118" reads as three separate figures. The tabular cells leave the 1s gapped, as the spec intends (`window_02_1x.png`) (C49).
- F17 (cold) The top of the gear digit sits about 30 px under the 4 and 5 scale numerals: close, but clear (`window_02_1x.png`).
- F18 (cold) The "N" is grey, not the white of the numbered gears (`window_01_1x.png`).
- F19 (cold) The right third of the window is sparse: about 100 px of empty black between "104 HP" and the trace (`window_02_1x.png`) (C60).
- F20 (director, UX, scout, artist) The window reads as a current flat round tach, not 2027: a flat arc, ticks, numerals, tabular figures and a polyline trace, with no depth beyond the faint rings (`D:\FH6\dashes\valkyrie_lmp1\review\seat_checker\window_02_1x.png`, `window_03_1x.png`).
- F21 (scout, cold) A viewer would not name the Valkyrie. The cold reviewer named no car or maker, and the chin shows the test car's PORSCHE wordmark (`D:\FH6\dashes\valkyrie_lmp1\review\seat_checker\face_left_02_1x.png`) (C34).
- F22 (scout) The screen shares BoschDdu's vocabulary: a blue 0 to 9 round tach, PEDALS, POWER hp and a G circle at lower left (`D:\FH6\dashes\valkyrie_lmp1\review\seat_scout\siblings_02.png`).
- F23 (director) The digit shapes do not match the outlined digits of the production photo R1.
- F24 (scout) "0 to 12" is never shown in a render. The review car's limiter is 8,700 rpm, so every state shows 0 to 9; only the unit test `scale_top(11_100)=12` covers 12 (`mod.rs:1396`) (C41).
- F25 (director, scout) No 1000+ HP render and no square-emblem render exists, so AHP11 is NOT ASSESSED.
- F26 (scout, director) The reference pictures are not on disk, so V15, AHP2 and V16 are NOT ASSESSED.
- F27 (director) `RESEARCH.md:96` gives the yoke as 1400:512 and calls it close to the replica's 2.05:1.
- F28 (director, artist, cold) The ten LED caps do not read as lenses. Lit, a cap is a flat fill: the gradient holds 100% to 0.55 of the radius and nothing is drawn on top (`mod.rs:909-915`; `D:\FH6\dashes\valkyrie_lmp1\review\seat_checker\pods_L_03_3x.png`). Unlit, it is a flat smoked…
- F29 (director) The lit lenses part from their rendered housings under G.
- F30 (artist) The gold knurl rings are static and over the 0.2 cap.
- F31 (UX) The rev arc's segment from 0 to idle stays lit #00B4FF at 0.399 whenever the engine runs.
- F32 (director, artist) The long ticks at each thousand are static and over the 0.2 cap: p95 0.212, max 0.230 (static areas 3, 4 and 5 in `D:\FH6\dashes\valkyrie_lmp1\review\static_cockpit.txt`).
- F33 (director, artist, cold) The forged carbon reads matte, with no clear-coat reflection: soft grey camouflage chips and no coat band (`D:\FH6\dashes\valkyrie_lmp1\review\seat_checker\face_left_02_1x.png`).
- F34 (artist) The encoder well, a piano-black part, renders as a flat lifted grey: #333333, flat from p5 to p95 (0.0331) (C31).
- F35 (artist, cold) The knurl aliases into single-pixel gold sparkle.
- F36 (artist) A block of about 5 parallel lines sits in the carbon between the left single pod and the partition, visible at 3x (`pods_L_01_3x.png`, `pods_L_04_3x.png`).
- F37 (UX) With the wheel face turned off, the hood view's encoder labels, arcs and pods have no keyline, Pool or halo over the bonnet.
- F38 (director, scout) The limiter state on the dial departs from the family spec, and the docs are stale.
- F39 (UX, cold) On the limiter, the strip's off phase leaves the dial as the only steady cue, and the red band is thin.
- F40 (director, UX) The gear's upshift entry covers the RPM x1000 label for one to two frames.
- F41 (director, cold) The rev tunnel's rings are faint (0.06 to 0.50, `mod.rs:146-150`) and simply concentric, and the limiter gives them no state of their own.
- F42 (UX) The brake trace draws a red line along the baseline for about 23 px before the step (`D:\FH6\dashes\valkyrie_lmp1\review\seat_checker\trace_04_3x.png`).
- F43 (UX) POWER % is the share of the highest power seen since the cluster was built.
- F44 (director, scout) `RESEARCH.md` cites none of the five goldens.
- F45 (scout) The code and the research still contradict the sixth-pass corrections.
- F46 (scout) The sibling table compares against AmgOneF1 only "per its brief" (`RESEARCH.md:179-183`).
- F47 (scout) The frozen hue tolerance for the tach blue names no colour space.
- F48 (artist) The ledger and the prebuild manifest name different masters for the computed tile.
- F49 (artist) Three unused prebuild sprites are tracked in git: `assets/clusters/valkyrie_lmp1/prebuild/sprites/encoder_ring_knurled_184_{0,1,2}.png`.

- Done when: every item is ticked on issue #95, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF ValkyrieLmp1: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
