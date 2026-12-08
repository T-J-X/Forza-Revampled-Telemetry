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

Design sign-off issue: not opened yet (2026-12-01)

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
