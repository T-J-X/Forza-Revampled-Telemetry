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

Design sign-off issue: not opened yet (2026-12-01)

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
