# VisionSpatialGlass: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: merged at `28a8a7d` (PR #20, 2026-11-30); the Done rule holds. Merged is not accepted: the "Design sign-off board" thread plans a rework of every built dash on a `claude/rework-*` branch.
- Exists: [RESEARCH.md](RESEARCH.md) (sections 1 to 11), [HANDOVER.md](HANDOVER.md) (direction check, closing review, six-lead panel), Penpot boards v2 to v5, one runtime asset (`cabin_env.png`, ComfyUI panorama in the Blender studio), the module, four goldens written by the thread on WSL lavapipe.
- Missing: unit tests for the maths row's values, a `SOURCES.md` beside the references, board exports on D:, a cloud spend line for this dash.
- Thread "Build VisionSpatialGlass dash" is archived; GitHub deleted its branch `claude/project-thread-cx5bbu` after the merge. A rework runs on a new branch.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (one reviewer's first look at the thread's 4K crop of 2026-11-30; main's render was pending; the design sign-off board's cold review replaces it where they differ). Each finding is an item below (items 1 to 4).
- Two rpm sliders show the same value; the left one runs 8 to 1, which reads backwards.
- The logo sits inside the right slider's capsule under its scale.
- The shift-light bar is a dark strip whose cells are barely visible when unlit.
- The thin ray lines with dots at the four corners add clutter and carry no data.

Design sign-off issue: [#98](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/98), opened 2026-12-01 by the design sign-off board: `DESIGN SIGN-OFF VisionSpatialGlass: no`, 33 confirmed findings on the build of `main` 5fbe5a14.

## What is left, in order

### 1. One rpm reading, read the right way
The two wing ribbons mirror about the pane and show one value; the left scale runs 8 to 1 (audit; cold reviewer finding 1; panel H6). It was kept for board v5's symmetry. Decide on a Penpot board first: one scale, or two that each carry their own reading and both run low to high outward.
- Done when: the board and a render show no scale reading backwards and no two scales repeating one value, and a blind read gives the rpm zone right on 8 of 8 frames.
- Done: no

### 2. Move the logo out of the wing
The logo zone sits inside the right wing's capsule under its scale (audit; board v5 put it there). Place it on the board where no ring or rim crosses it, and render a square emblem (AHP11 NOT ASSESSED).
- Done when: a 1:1 crop shows the logo clear of the wing and the rings, and a square-emblem render reads without zoom.
- Done: no

### 3. Unlit pods that read as glass hardware
The blade's unlit cells barely show (audit); the panel's fix made them near-black slits (`POD_UNLIT` 0.012), and the lit pods have no lens of their own (D9). Keep unlit pods dark by the family rule, and give each pod a visible glass form (its own dome or rim catch light).
- Done when: at full frame the 15 pods read as 15 glass cells when unlit, with `static` p95 at or under 0.2, and lit pods keep 3:1 or more.
- Done: no

### 4. Corner rails that carry data or go
The four corner rails with dots read as clutter (audit) and a dated trope (D19, design critique 8). They carry the speed streaks (F14), which no still frame shows. Decide on the board whether the streaks earn them.
- Done when: the board records the decision and the render either drops the rails or a reviewer reads them as speed in the sequence.
- Done: no

### 5. Tests for the maths row
The catalog's row binds: far-edge scale = d ÷ (d + w sin ψ) and the slab shift t · sin(θ − θ_t) ÷ cos θ_t per channel; a sapphire slab at 45° shifts red, green and blue by 0.39832, 0.39907 and 0.40057 of its thickness. No test in `mod.rs` asserts them, and the wings use tapered capsules, not the homography (RESEARCH §9).
- Done when: unit tests assert the three values (CPU, no GPU) and the handover names the homography departure.
- Done: no

### 6. The limiter reads apart from the decoration, and the speed outlasts the tunnel
On the limiter the lit tunnel and the pods share one violet, and in the squint view the lit tunnel (rank 3) outlasts the speed (rank 2) (V10, D1, design critique 11). The tunnel is TJX's chosen concept; change its weight, not the idea.
- Done when: in `glance` squint views of all four states the speed fades after the tunnel, and a cold reviewer names the limiter state from the pods alone.
- Done: no

### 7. Speed placement and the idle "0"
The speed sits 16 px above the gear and reads weak; the idle "0" sits on the N's shoulder (D2, D3, H3; cold reviewer finding 3). A pane layout change goes to a Penpot board first.
- Done when: the board and a render show the speed and gear apart, and the idle frame centres its digits.
- Done: no

### 8. The puck clear of the pane, or the overlap justified
The puck sits 34 px over the pane's lower edge (glass on glass), and the drift bead is cut there (V19, D6, T2, OOP4, AHP12).
- Done when: V19 answers yes, or the board shows the overlap with its reason and the bead no longer cut.
- Done: no

### 9. Light through the glass instead of painted glints, and liquid fusion
The Z-hop glints are painted strokes (D4, OOP3) and no pieces fuse (D10); the kit lacks a per-piece rim-light gain and a smooth union across glass pieces. Ask the coordinator for the kit work, then use it.
- Done when: the glints come from the rim light and at least one fusion moment of the family spec (braking or limiter) is built, or the coordinator's refusal is in the handover.
- Done: no

### 10. Labels over 4.5:1 where they can be
"RPM ×1000", "MPH" and the wing numerals measure 2.0 to 2.6:1 over the lit tunnel in the blur gate (V6, H5, D12), bounded by the 0.2 static cap.
- Done when: the board moves the labels off the lit rings, and `glance` on the label zone gives 4.5:1 or the reason is recorded.
- Done: no

### 11. A cabin plate that shows, and a clean SDXL master
The cabin environment is a token the family studio dominates (T3); its raw SDXL master has invented lettering, gauges and an emblem (KPR9, T4); the recipe's cache key is partial (T5, S10).
- Done when: a new plate reads in the rims at full frame, its raw master passes a 1:1 check with no glyphs, and the cache key hashes the whole job.
- Done: no

### 12. Shared code and kit findings followed up
Move `Strip`, `static_ink`, `backlash` and the cube-map helpers to shared code; the `ShiftLights` release lag after an upshift (H2); the bevel stipple at a steep bevel (T7); a GPU timer for the dimmed frame (OOP9).
- Done when: each has the coordinator's answer recorded in the handover.
- Done: no

### 13. References, boards and spend on record
Write `SOURCES.md` beside R1 and R2 (AHP1), fetch the wanted WWDC frames (RESEARCH §10.2), export boards v2 to v5 to `D:\FH6\dashes\vision_spatial_glass\boards\`, copy the Drive masters to `masters\` once Drive is mounted, and record the cabin job's cloud spend (closing line 34).
- Done when: the files are on D: and the handover has the spend line.
- Done: no

### 14. Rework by the design sign-off board, then a new panel
Run the rework on a `claude/rework-*` branch: direction check, closing review, the six-lead panel, goldens on WSL lavapipe, merge by AGENTS.md rule 16.
- Done when: `REVIEW PANEL VisionSpatialGlass` and `MERGED` are posted for the rework, and the handover quotes TJX's verdict if TJX gives one.
- Done: no

### 15. Fix the design sign-off board's findings (issue #98)
The board reviewed the dash on 1:1 crops of the 4K review set of `main` 5fbe5a14 and confirmed 33 findings. Each is a checklist item on [issue #98](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/98), with its evidence and the fix asked; the one-line list below is a pointer, the issue is the record. Do this before the merge item above.

- F1 (hmi-ux-lead; cold-reviewer) The speed unit "MPH", the "RPM ×1000" label and the brand logo fail the 4.5:1 blur gate.
- F2 (hmi-design-director, hmi-ux-lead; cold-reviewer) Tunnel rings run through the wing numerals, "RPM ×1000" and the logo.
- F3 (hmi-design-director, hmi-ux-lead; cold-reviewer) On the limiter the lit tunnel takes the pods' hue, and the pods are dimmer than the stages before them.
- F4 (hmi-ux-lead; cold-reviewer) In luminance the red stage is the darkest stage, and the hue then changes to violet on the limiter.
- F5 (hmi-design-director) Horizontal stripe bands fill the pane behind the gear and the speed in the lit states.
- F6 (research-scout-lead; cold-reviewer) On the review car nothing marks the shift point on the rpm scale.
- F7 (cold-reviewer) At idle the single "0" of the speed sits right of centre, over the right stem of the "N".
- F8 (cold-reviewer; confirmed in part) The dashed diagonals to the four corners have no meaning that shows at a glance.
- F9 (cold-reviewer; confirmed in part) The round piece under the pane has no job that shows at a glance.
- F10 (cold-reviewer; confirmed in part) At low rpm one white ring sits apart from the lit blue rings, and the wings poke through it.
- F11 (cold-reviewer; confirmed in part) The speed is 64 px tall against a gear of 236 px, with about 15 px between them (`mod.rs:288, 290`).
- F12 (cold-reviewer; confirmed in part) The idle "N" is dimmer than the gear digits of the other states: 0.59 to 0.60 at f00, f05 and f09, against 0.84 in 02 and 0.99 in 03.
- F13 (research-scout-lead, cold-reviewer; confirmed in part; hmi-design-director answers V15 yes) A blind viewer did not name the benchmark.
- F14 (hmi-design-director, research-scout-lead) `RESEARCH.md` cites none of the five shipped goldens.
- F15 (research-scout-lead) Reference R2 does not show the glass material.
- F16 (research-scout-lead, review-panel-checker) `RESEARCH.md` contradicts the code on the puck.
- F17 (research-scout-lead) `RESEARCH.md` has no sibling-uniqueness section.
- F18 (research-scout-lead) Nothing sources the shift strip's stage thresholds, its colours or its outside-in fill.
- F19 (research-scout-lead; confirmed in part) `RESEARCH.md:128` attributes "1280 × 720 pt" to WWDC23 10076 and builds the 11 px overlap plan on it.
- F20 (hmi-design-director, tech-artist-lead; cold-reviewer) The puck's glass sits on the pane's glass and leaves a seam.
- F21 (hmi-design-director, tech-artist-lead; cold-reviewer) The pane's body is never off over black. In `01_idle.png` a 60x120 probe at 1665,1640 is 0.00% off, with a median luminance of 0.0015 (#050709). Just outside the pane, at 1580,1640, 88.15% is off. Frames 00, 05 and 09 give the same. `RESEARCH.md:254` keeps…
- F22 (tech-artist-lead; confirmed in part) Stepped contour bands show in the pane, the floor glow and the clouds in the stretched idle view.
- F23 (hmi-design-director, tech-artist-lead; confirmed in part; hmi-ux-lead answers V11 yes) Static rim light is over the 0.20 cap in small areas, while the overall static p95 of 0.190 passes.
- F24 (tech-artist-lead) The blade's pods read as flat discs, not as lights under glass.
- F25 (tech-artist-lead) The SDXL cabin plate inside the shipped `assets/clusters/vision_spatial_glass/cabin_env.png` has made-up lettering on the door sill, an emblem on the wheel and two gauge screens.
- F26 (hmi-ux-lead) The palette's base hue is 6%, 19%, 3% and 21% of the lit pixels in the four states.
- F27 (hmi-design-director) The family's liquid behaviour is missing, and it is not logged as a departure.
- F28 (hmi-ux-lead; confirmed in part) The review set shows neither a settled idle nor the re-show after a pause.
- F29 (hmi-ux-lead) Fit: on the still cockpit composite the wing tips and the outer tunnel rings reach past the scrim's black core onto the lit cabin.
- F30 (research-scout-lead; confirmed in part) No test covers an electric car's rev span.
- F31 (tech-artist-lead) The plate's cache fingerprint ignores the refiner.
- F32 (tech-artist-lead) The recipe copies the family recipe's cube-map helpers instead of calling them.
- F33 (tech-artist-lead) `RESEARCH.md` has no prebuild or reuse inventory: a search for "prebuild" or "reuse" finds nothing.

- Done when: every item is ticked on issue #98, or listed there as an open no with its reason, and the board has posted `DESIGN SIGN-OFF VisionSpatialGlass: yes` on the issue (or the remaining no's).
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
