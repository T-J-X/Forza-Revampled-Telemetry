# AuroraVeil: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · First scaffold
Commit `33dcc78a` (Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness) touched this module. Scaffold goldens followed on 2026-11-23 (`be26a4fa`).

### 2026-11-27 · Scaffold goldens for the code re-cut
Commit `49124801` wrote scaffold goldens for the 64 scaffold dashes, this one included.

### 2026-11-28 · Code re-cut and category review
Commit `2d1f114a` (72 dashes in 9 categories) placed the dash at build #32, catalog row 45. The category review of 2026-11-28 moved it to Psychedelic (CATALOG, "How this catalog was made", "Membership"); its family stays Sci-Fi.

### 2026-11-28 · Pre-research
Commit `016a9617` added `RESEARCH.md`, written by the thread "Research the upcoming dashes ahead". It names the Eielson aurora photograph as the benchmark, confirms both maths-row test values, finds that `spectrum_to_linear_srgb` turns the 557.7 and 427.8 nm lines black, corrects the blue line's height, flags the red and violet lines' closeness to `warning` and `shift`, asks for a ruling on which layer is the rank-4 figure, and lists three LIBRARY GAP lines. PREBUILD.md made no kit: the dash draws its figure from the model.

### 2026-11-28 · Brief and spec corrected
Commit `f21404ad` swept the pre-research corrections into the catalog brief and `spec.md`.

### 2026-11-30 · Goldens on lavapipe
Commit `b9e65d5f` regenerated every golden on lavapipe in WSL, these four scaffold goldens included (TJX, 2026-11-30: "WSL lavapipe here").

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" from the fact packet, `RESEARCH.md`, `spec.md`, `README.md`, the audit and the shared rule files. No thread, branch, pull request, board, render, asset or TJX verdict of its own exists yet. The fact packet's "Local work found" section lists nothing local to copy. The FH6 drive folder `D:\FH6\dashes\aurora_veil\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`) and `renders\goldens-main\` (the four scaffold goldens); `boards\` and `masters\` are empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\aurora_veil\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\aurora_veil\research\references\`, and everything else to `D:\FH6\dashes\aurora_veil\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 · Board r1 and its review
orch-psychedelic drew board r1 (one state, 02 mid cruise) on Penpot page `07 · AuroraVeil`. orch-reviewers (seat 1, hat 3C) did not pass it: the rays read as an equaliser (straight top, hard lower arc, no folds, no colour along the height); rpm numerals 1.2–1.6:1 and a 6 px tip; the keogram 1.3–1.5:1; still centre gear with speed beside; the lower row and ridge outside the envelope. Findings: `D:\FH6\dashes\aurora_veil\boards\r1_review_orch-reviewers\FINDINGS.md`.

### 2026-12-16 · Board r2 (the dash's own chat, "Build AuroraVeil dash")
TJX, 2026-12-16 07:47 UTC: "thats fine we might aswell spank alot out". The chat opened from orch-psychedelic's brief and drew r2 for the r1 findings, with five states (01 idle, 02 mid cruise, 03 at shift held, 03 limiter on-frame, 04 drift braking). The curtain is a folded Chapman sheet with 64 rays on their own phases, a fade-up, a lit lower border and colour up the height; the 16-pod strip is gone and the field arc is the strip (SIBLINGS.md); a horizon massif lit by the curtain carries the rpm scale, gear and speed; the keogram carries the last 60 s with upshift marks. Every lit pixel is inside the envelope in all five states. Board art rendered at 4K by a scratch script (kept as `boards\r2\render_r2_board_art.py.txt` on the FH6 drive) and composed in Penpot; IDs in README.md. P1 posted (POSTS.md), R0 requested from Lead · Design (`reviewers\requests\20261216-0933_AuroraVeil_board_r2_R0.md`).

### 2026-12-22 · Board r2 passed with four changes; board r2.1
Lead · Design passed r2 with four changes (`D:\FH6\dashes\aurora_veil\boards\r2_review_orch-reviewers\FINDINGS.md`) and let both plates start. Changes: the violet arc moves to the shift and stays steady, and on the limiter only the bead over the gear flashes; the curtain stays at 0.50 or less in cruise and the idle beads at 0.35; the print grows until it reads 2.5:1; the logo is the brand's own artwork. The green moves to that of reference photo 1. The mountains must be snow and rock that catch the curtain's light, not two outlines.
Board r2.1 makes the four changes and adds the compact layout (1200 x 540): big in six frames, compact in five, the compact also at 1:1 in the GT-R and the Subaru. Measured on the frames: changed box on the limiter 32 x 34 px, light sum 102k at the shift against 73k on the limiter, cruise 0.50 at most, idle 0.35 at most, no lit pixel outside the envelope. The mountains on it are a stand-in from a scratch renderer. Scripts are kept as text in `boards\r21\src\`. P2 posted, re-check requested (`reviewers\requests\20261222-0918_AuroraVeil_board_r21_recheck.md`).
Lead · Design passed r2.1 at 09:19 UTC, full and compact, with one change for the code: the bead stays dark until the limiter.

### 2026-12-22 · The mountains: grown, not drawn
The stand-in on the board looked etched: rivers had cut every face down to a pixel. The new land (`recipes/aurora_veil/terrain.rs`) is eroded from coarse to fine, slides back to a snow-holding slope, gets rock beds that break the steep faces, and carries old snow with thin ledges and bare crests, as on reference photo 2. Two freestanding peaks from two seeds (320107 left, 320123 right) stand at the sides over a windblown shore; the range across the fjord is a chain of 46 more, grown at full size and shrunk 6.8 times (seed 320137), so it ends 18 px above the ice, below the feet of the digits. Seeds and versions were compared on a CPU preview; the Blender render decides.
