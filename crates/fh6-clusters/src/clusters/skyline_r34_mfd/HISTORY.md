# SkylineR34Mfd: history

Rule: this log is append-only, dated, oldest first. From 2026-12-01 the dash's own thread ("Build SkylineR34Mfd dash") owns this file and adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Code re-cut and pre-build kit
The re-cut to 72 dashes in 9 categories adds this dash as a new scaffold, Retro shelf 2 (2d1f114a), from TJX's "for retro i want some nice twists on some nismo / skyline variants some retro and some modern" (CATALOG.md brief). The pre-build kit lands in f8f65dde (manifest, README, 1:1 sprites), e59abb14 and ecc75e5e: `tach_ring_440`, `lcd_backlight_mura`, `diagonal_wear_streaks` (the last at the thread's request).

### 2026-11-28 · Thread "Build SkylineR34Mfd dash" starts; research
Branch `claude/project-thread-tenxez`, draft PR #22. Research note from text sources (025e38d9); from the reference photos: MFD pages, colours, stock and Nismo meters (e6943cd1); ATTESA E-TS Pro for a modelled torque split (25b24d58); type and library parts (02ad6543); the ATTESA model study, telemetry mapping, motion and edge cases (631f2290); the full 88-field packet changes the drop list (bc9df164); the F-TORQUE dial, peak-hold needle, night meters and Nismo pages (25f4f435).

### 2026-11-28 · TJX's direction on the meters
10:53, on the night meters and the real MFD dials: "Yes these old school ones that look realistic is what I'm looking for", "Retro"; this became the Retro wish for the whole category in CATALOG.md. 10:55: "Yes and you can change for example needle color etc" (6aee25c5). Customisable presets from the real faces: Stock night, Stock day, Nismo black, Nismo white (349ecc9c). Design board plan for Penpot written after LIBRARY DONE (64e3f03b).

### 2026-11-29 · Five-golden inspection, reuse gate and the Penpot board
RESEARCH.md §18 (five-golden inspection, sibling check) and §19 (KPR1–KPR5) written before the board. Penpot page `07 · SkylineR34Mfd`: four 4K state boards and a motion, signature and presets board (0592f968); board v2 the same day: the tach grows to Ø480 so the gear window in the oil-pressure slot holds a cap of 150, gear and speed become lit numerals on navy LCD glass, printed ink held under 0.20. Asset recipe (ComfyUI print and plastic, Blender hardware) and board v2 IDs (ce421d86).

### 2026-11-29 · Board v3, assets and the first module
Board v3: the fuel dial becomes a mini 0–180 speedometer driven by verified speed, and F-TORQUE is labelled `MODEL` (states 2–4 exported; state 1's export timed out). Cloud asset runs: the Blender sprites vetted clean at 1:1 (tach ring with the gear-window frame, hub, needle at 8 angles, mini speedometer, lamp caps); the SDXL dial print and pod plastic failed vetting twice (v1 reptile scales and dune ridges; v2 fabric folds, sand patches and seam crosses), and v3 used the wording that gave `PorscheAnalog` a clean grain. Module written in `mod.rs`, `model.rs`, `hardware.rs`, `mfd.rs`, `tests.rs`; 15 unit tests pass, clippy clean; Retro OSD keys documented in `spec.md`. First render on the local card under `gpu-lock` (GPU 0.28 ms p50, written to `E:\fh6-scratch\slot-5-r34\mockups\`); its one finding (the tiles showed the start-up logo in every settled state) fixed and committed with the rest as e5f462b9.

### 2026-11-29 · Paused
The coordinator pauses the dash under TJX's "Pace, 3 at once" (CATALOG.md). Render 2 was cancelled in the queue before it ran. The start-up fix compiled but had not been through clippy or the tests. Resume notes are in the description of PR #22: check that fix, run render 2, then the direction check with the panel.

### 2026-11-30 · Merged main into the branch
8aefaf5e merges `origin/main` into `claude/project-thread-tenxez` (branch head on 2026-12-01).

### 2026-12-01 · Audit and orchestrator findings
The quality audit (`D:\FH6\audit\2026-12-01\findings.md`): "only the Penpot board sheet was found; no build render to assess." orch-retro writes `D:\FH6\dashes\skyline_r34_mfd\FINDINGS_orch-retro_2026-12-01.md` on board v2 and the first render (which predates the e5f462b9 commit): the analogue speedometer replaced by a flat digital box; every part in its own dark rounded box where the real binnacle has a silver surround; mid-grey tach numerals; the gear window against the 0 and 10 numerals; unlit lamps as grey domes; tiles showing only a wordmark and the brand printed three times; yes on the MFD tile language and on the italic numerals. It asks for a board round on findings 1–5 before code, then a render of the current code with a real-photo, board and render sheet.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive". Copied to `D:\FH6\dashes\skyline_r34_mfd\`: from the branch worktree `%USERPROFILE%\Documents\fh6-worktrees\slot-5-r34`, the module docs (`research\branch-slot-5-r34\`), the runtime sprites and prebuild (`masters\runtime-branch-slot-5-r34\`), the asset-forge outputs (`masters\asset-forge-slot-5-r34\`) and the mockups with the board sheet (`renders\slot-5-r34\`); from `E:\fh6-scratch\slot-5-r34`, the board exports (`boards\scratch-slot-5-r34\`), the first render and the vetting crops (`renders\scratch-slot-5-r34\`); `main`'s four scaffold goldens (`renders\goldens-main\`). Google Drive was not mounted, so the Drive masters and reference photos were not copied.
