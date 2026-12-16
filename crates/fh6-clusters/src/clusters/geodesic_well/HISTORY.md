# GeodesicWell: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
The Phase 7 setup scaffolded the dash among the 48 dashes of the Phase 3 catalog (catalog row 40). Evidence: commit `33dcc78a`.

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Apple Vision category (build #45, shelf 7), family ADAS & HUD, cockpit and hood, and kept its scaffold module and an empty registered recipe. Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the GP-B concept art as benchmark, the maths row checked (K(0) right, unit and zero at ρ = s added), RK4 and Clairaut values, the κ_g correction, the comfort and moiré rules. Drive references folder with `SOURCES.md`. No pre-build kit: procedural only by its brief. Evidence: commit `c840ac0c`.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief gained its "Checked by pre-research" line. Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash: it has no build to review.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\geodesic_well\renders\goldens-main\` holds copies of the eight scaffold goldens (cockpit and hood) from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\geodesic_well\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\geodesic_well\research\references\`, and everything else to `D:\FH6\dashes\geodesic_well\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build chat; board R2
The dash got its own build chat (orch-apple-vision, brief `D:\FH6\orchestrators\orch-apple-vision\START-GeodesicWell.md`). It pulled RESEARCH.md section 11, README ids and the Apple Vision category files from `claude/orch-apple-vision-54779c`, set the stopped R2 draft aside (it kept the shared skeleton and a 12-marble row) and drew board R2 at full 4K: the well rim is the one rev instrument (fill, whole well lit violet at the shift, rim white-hot on the limiter with one 32x20 px far-point jewel as the only strobe), the readouts round the well, a steel-ball puck, the grip-loss tear as the signature, and a parallax pair whose diff shows the ornament plane unchanged. Files `D:\FH6\dashes\geodesic_well\boards\R2_round2\`; R0 request to Lead · Design.

### 2026-12-16 · Board R2 R0 passed; R2.1; plate recipe
Lead · Design passed R2 at R0 (09:12) with one condition: the tear covered the LAP label at F. R2.1 masks the whole tear (the black rift too) under the readouts and labels, as the lattice is; LAP reads 9.1:1 (`boards\R2_round2\R2.1\`). Kept from R0: MPH at or below 0.20, and the steel-ball plate goes through Asset check and Lead · Design's stage 4 with the highlight under a knee (0.35). The recipe `tools/asset-forge/src/recipes/geodesic_well.rs` was written: a ComfyUI studio panorama, then the Blender steel ball (three key swings and a rim-reflection pass), then a knee on linear luminance in Rust.
