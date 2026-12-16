# TwinDialCharm: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-09

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: none yet. The orch-retro brief (`D:\FH6\orchestrators\orch-retro\briefs\TwinDialCharm.md`) and TJX's reference image are the starting point.
- Assets: none. Board and code: none. Goldens: eight scaffold goldens only (cockpit and hood).
- The shared G-force charm is not merged yet (the coordinator codes it after this row).
- No thread, no branch, no pull request.

## What is left, in order

### 1. Research
Choose the era and the real twin-dial instruments this dash draws on, collect photos to `D:\FH6\dashes\twin_dial_charm\references\`, inspect the five shipped goldens, and settle from the real packet what can drive the fuel and temperature arcs (AGENTS.md rule 1). Every fact Cited, Computed or Our reading.
- Done when: `RESEARCH.md` is written with a frozen feature inventory and the photos are on the FH6 drive.
- Done: no. `RESEARCH.md` and the frozen inventory are written (2026-12-15, commit f9ececd4). The photos are linked in `D:\FH6\dashes\twin_dial_charm\references\SOURCES.md`; keeping local copies waits on TJX's yes (asked through the desk).

### 2. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: `needle_dial`, `bezel`, `housing`, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, `fh6_core::trail`, the shared charm.
- Done when: the inventory has a yes or no per KPR line.
- Done: yes (`RESEARCH.md` §8; KPR4 NOT ASSESSED until step 4)

### 3. Penpot board
Take a Penpot copy and draw page `07 · TwinDialCharm`: 3840×2160 boards, cockpit envelope 1440×560 from (1200, 1515) and hood envelope 1760×400 from (1040, 1540), four states each, the centre page in nav and menu modes, the period shift lamp, and the charm's hang (anchor, length, clearance, rest pose, damping, limits). Review it with `fh6-visual-review`, then Lead · Design. Write IDs into `README.md`, export to `D:\FH6\dashes\twin_dial_charm\boards\`.
- Done when: the board has passed Lead · Design and its IDs are in `README.md`.
- Done: yes. Lead · Design passed board r2 at R0 on 2026-12-15 (`boards\r2_review_orch-reviewers\FINDINGS.md`). Its condition, CH2 at ±28°, is met on board r2.1 (2026-12-16; ids in `README.md`), and both departures are logged in `RESEARCH.md` §4.5. Carried to code: the RL13 flash audit on the whole-track strobe, with the red-sector-only fallback (§4.5), and the fob turning with its cord (§6).

### 4. ComfyUI and Blender assets
The period dial-face print and panel surfaces (ComfyUI); the dial cowls, needles, hub caps, crystals and shift lamp (Blender), at 4K, through `gpu-lock`.
- Done when: each master is in `masters\`, each runtime file has an `ASSETS.md` row, and each is used in the build.
- Done: no

### 5. First build and direction check
Replace the scaffold, render with `preview-export --cluster TwinDialCharm`, post the first-build update, then run the DC review once with real-vs-render sheets.
- Done when: `DIRECTION CHECK TwinDialCharm` is posted with its decision and the findings are in the handover.
- Done: no

### 6. Build, Retro keys, charm and tests
Finish the `Cluster` in both views: the dials on the `needle` spring, the shift lamp with hysteresis, the centre page, the side arcs, the Retro `config.extra` keys (named after the dash and listed in `spec.md`, `mod.rs` and the handover), and the charm on the shared charm code.
- Done when: `cargo test -p fh6-clusters twin_dial_charm` passes with the dash's own tests and the keys are documented in all three files.
- Done: no

### 7. Verify
Goldens on lavapipe in WSL, passing twice without a rewrite; `dash_gates` with the matrix row updated; GPU under 0.5 ms; live bench within 0.3 ms of a scaffold dash; `glance`, `flash`, `static`, `motion`, `cvd` and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 8. Handover, closing review, panel, merge
Write `HANDOVER.md`, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED TwinDialCharm · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no
