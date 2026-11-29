# HANDOVER: Dash · VernierLoupe (catalog row 31)

Draft, written as the thread works. Findings and yes/no answers only: no scores.

## Direction check

### Frozen expectations (written 2026-11-29 before the first render of the module was opened)
- **Rank order:** 1 the gear (Cyclops lens, centre bottom) and the 13 pods (top strip, dark until their stage); 2 the speed (left pill); 3 the rail fill and the loupe; 4 the vernier's lit line, the G-lens over the lattice, the rpm readout; 5 rail ticks and numerals, labels, the logo zone.
- **Benchmark features (Rolex Cyclops, RESEARCH.md §1, §11), with tolerance:**
  - B1/B3 a raised clear lens bubble over a flat print: the loupe reads as a separate round dome of clear glass over the rail (yes/no; no tint, no frost).
  - B2 magnification ×2.5 ± 0.1 at rest: magnified tick spacing = 2.5 × division within ±4% at the loupe's centre (cockpit 8700 rpm car: division 13.79 px, so 34.5 px ± 1.4).
  - B4 the same print at two sizes at once with a clean step at the lens edge: ticks outside the loupe at 1×, inside at ×2.5, lit in the primary colour inside only.
  - Bevel: a thin bright rim line from the studio, plus the ring-lamp circle inside each round rim (the dash's own light).
- **Layout (local px, cockpit):** pods y −296; rail y −214 from x −600 to 600; loupe R 64 centred 8 px below the rail at the rpm; gear lens r 180 at (0, 55); speed pill 400 × 150 at (−470, 55); G zone 380 × 150 at (470, 55), G-lens R 60; logo (−470, 195); rpm readout (470, 195). Each within ±4 px of the table.
- **Key frames:** shift point reached at sequence frame 29 or 30; strobe 30–41 on the pods only (3 frames on, 3 off at 60 fps); gear change at 42; the loupe swell visible over the last 300 rpm before the shift point; the whip smear only while the carriage moves fast (frames 42–46), sharp again after.
- **TJX's rejection patterns to check:** (a) nothing like its benchmark (a lens over a scale must read at a glance); (b) faint textures on vector shapes; (c) one slab with blobs, or a backing panel; (d) flat modern widgets instead of 2027-future; (e) murky, tinted or frosted glass.

## Work log
- 2026-11-29: research §11, Penpot board, bespoke assets (cloud), module and 12 unit tests, before render (scaffold), frozen expectations, dash_gates (all pass but G2/G3 before the matrix row; row updated in 91350b0). Paused twice for usage pacing.
- **Stopped at:** the first-build render was cancelled on the coordinator's pause before it ran; nothing is queued.
- **Next step on resume:** `gpu-lock run` → `E:\fh6-targets\slot-12\release\preview-export.exe --cluster VernierLoupe`; re-run `dash_gates` to confirm the new row; then the direction check (fh6-visual-review steps 1–6, cold reviewer, review panel); update the Penpot hood boards (speed pill x −440, loupe R 52); commit `assets/clusters/vernier_loupe/` with the build.
