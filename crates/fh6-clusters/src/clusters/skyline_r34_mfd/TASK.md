# SkylineR34Mfd: task

Rule: from 2026-12-01 the dash's own thread ("Build SkylineR34Mfd dash") owns this file and keeps it current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: ◐ in progress; `mod.rs` is the scaffold, the goldens are the scaffold's, the prebuild kit is in `assets/clusters/skyline_r34_mfd/prebuild/`.
- On the branch `claude/project-thread-tenxez` (draft PR #22, head 8aefaf5e; code at e5f462b9): `RESEARCH.md`, `README.md` with the board plan and Penpot IDs, `spec.md` with the Retro OSD keys, the first module in five files with 15 unit tests, the Blender sprites and the v3 SDXL textures.
- Penpot: four state boards and a motion, signature and presets board (v3). One render exists, of the code just before e5f462b9; no render of e5f462b9.
- Not done: the direction check, `HANDOVER.md`, goldens, `dash_gates`, the live bench.
- The thread is paused by the coordinator ("Pace, 3 at once") and resumes only on its message.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`:
- "SkylineR34Mfd: only the Penpot board sheet was found; no build render to assess." A first render does exist in `E:\fh6-scratch\slot-5-r34\mockups\SkylineR34Mfd\` (now also under `D:\FH6\dashes\skyline_r34_mfd\renders\scratch-slot-5-r34\`); item 3 makes a render of the current code.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Board round on orch-retro findings 1 to 5
On the Penpot page first (board first, even for small moves): (1) the stock analogue 0–180 km/h speedometer with its odometer window in place of a flat digital box, or a logged reason; (2) the silver brushed binnacle surround (RESEARCH.md C1, C5) in place of separate dark rounded boxes; (3) tach numerals in the stock white or cool-white #ACB1B7 at the static cap; (4) the gear window clear of every tick and numeral at 1:1; (5) unlit lamps that read as period lamp caps, not grey buttons.
- Done when: the board shows each change (or the handover logs why not), and every board change goes through ComfyUI and Blender before the next render.
- Done: no

### 2. Check the start-up fix
Run clippy and the unit tests on e5f462b9's start-up fix (it compiled, nothing more), and confirm both MFD tiles show their pages in every running state and the logo appears once (orch-retro finding 6).
- Done when: `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings` is clean and `cargo test -p fh6-clusters skyline_r34_mfd` passes.
- Done: no

### 3. Render the current code
`preview-export --cluster SkylineR34Mfd` under `gpu-lock` on the local card, then post a progress update with a `visual-review annotate` screenshot.
- Done when: a 4K render of the current head is in `mockups/SkylineR34Mfd/` (or the E: scratch folder) and posted in the thread.
- Done: no

### 4. Record the texture vetting
Vet the v3 dial print and pod plastic at 1:1 (tiling, seams, no ghost numerals) and write the result in `RESEARCH.md`; if v3 fails, take the fallback the thread named (`PorscheAnalog`'s approved dial grain) and keep the pod plastic as the bespoke ComfyUI asset, so at least one bespoke ComfyUI asset is visibly used.
- Done when: the 1:1 result is written, and the ComfyUI asset in use has an `ASSETS.md` row.
- Done: no

### 5. Direction check (step 5)
Write the frozen expectations first; cold look; one `cold-reviewer` run with the logo masked; a sheet of the real stock night meter photo, the board and the render in both orders; the DC lines of `fh6-visual-review`, `automotive-hardware-parity` (AHP7, the Retro rule), `optical-oled-physics-audit`, `driver-glance-and-motion-audit`; `design:design-critique`; the six-lead panel and its checker with TV1–TV6. Decide, write it in `HANDOVER.md`, post `DIRECTION CHECK SkylineR34Mfd`.
- Done when: the decision and every finding with what is done about it are in `HANDOVER.md`.
- Done: no

### 6. Hold the Retro rule
The OSD presets (`StockNight` default, `StockDay`, `NismoBlack`, `NismoWhite`) and the needle, backlight and face keys work and stay physically believable; gear, speed and lamps pass the glance gate in every preset; the keys are listed in `spec.md`, `mod.rs` and `HANDOVER.md`.
- Done when: a sheet of the four presets passes `glance` and `static`, and the three files list the same keys.
- Done: no

### 7. Telemetry honesty
Name in the handover which inputs are verified and which are not: the ATTESA front-torque model reads tyre slip, which the 97% rule has not cleared; it stays labelled `MODEL`. List every dropped real readout (injector duty, oil, water, cabin, intake and exhaust temperatures, oil pressure, front-axle torque, fuel, lap timer) with its replacement (RESEARCH.md §5, §15).
- Done when: the handover's departures and telemetry sections list each.
- Done: no

### 8. Correct the branch README
Its "Status: scaffold" line is stale; add the board v3 change and state where renders live.
- Done when: README.md matches the branch.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL, written and checked twice (the scaffold goldens fail once the module lands); `dash_gates` with the matrix row updated to what the dash reads; GPU under 0.5 ms in every state and the sequence p99; the live bench with a scaffold baseline; the parked bench; extreme car specs for the scale (low-rev to 20,000 rpm); gear "10" in the window (cap 109 per the board); the OSD live view (carousel, brand logo on car change, custom name).
- Done when: every number and command output is in `HANDOVER.md`.
- Done: no

### 10. Product page and handover
`mockups/SkylineR34Mfd/index.html`; `HANDOVER.md` from the template with renders, handover shots, the before (the scaffold) and after pair, perf, the asset list, the master list on D: or Drive, cloud spend and `cloud down`, and "my calls".
- Done when: the handover holds each section of `program/HANDOVER_TEMPLATE.md`.
- Done: no

### 11. Closing review, panel and merge
Walk closing lines 1–44 with the review skills once each; the six-lead panel and its checker on the final build; `REVIEW PANEL SkylineR34Mfd`; merge `origin/main`, run the workspace gate, `READY FOR MERGE`, fast-forward `main` by AGENTS.md rule 16, `MERGED SkylineR34Mfd · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no
