# ZNismoSport: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (the RZ34 TFT meter and the three pods); not yet checked by a dash thread.
- Assets: the pre-build kit (two pod sprites, two computed surfaces); the cowl sprite and crackle paint do not match the real car. Board and code: none. Goldens: four scaffold goldens only.
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it). The Retro category's lead `PorscheAnalog` has findings there and TJX's "amater hour"; read them before the board.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Frame the start-up video (PH11) and an owner NISMO start; find a sharp NISMO meter photo (red outline or red face); find a night photo of the pods; confirm the US pod order and boost face units, the strip's fill direction, the 6,800 rpm redline and 14.7 psi from a primary source; measure the pod sweep on PH1. Fetch PH1 to PH14 to `D:\FH6\dashes\z_nismo_sport\research\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each S and P line confirmed or corrected, and the photos are on the FH6 drive.
- Done: no

### 2. Report the catalog wording
Send the coordinator the corrections of RESEARCH.md §9 items 1 to 3 if the brief still differs: red zone starts at 12 o'clock, idle sits lower right, the pods are the RZ34's own period-style gauges with a fine-grain matte finish.
- Done when: the message is sent and its answer is recorded in HISTORY.md.
- Done: no

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: `pod_crystal_170` (use), `hooded_pod_170` (remake), `crackle_black_paint` (reject), `dash_top_leatherette` (check), `needle_dial`, `bezel`, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, `antiglare_matte_grain`, `lcd_backlight_mura`.
- Done when: the inventory has a yes or no per KPR line.
- Done: no

### 4. Penpot board
Take a Penpot copy and draw page `07 · ZNismoSport`: 3840×2160 board, cockpit envelope 1440×560 from (1200, 1515), four states, plus one board of the Retro colour choices. Show the Ø440 Sport tach at (0, +10) with the red start at 12 o'clock, idle lower right, the red outline, the gear in the centre, the 10-cell green-yellow-red strip at the top of the screen part, speed 380 px left of the gear, and the three visor-topped pods at y −230 (G left, power centre, boost right) with black faces, white print and orange-red needles. Check a 4-digit power face and a square emblem (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\z_nismo_sport\boards\`, write the zone table in `mod.rs`.
- Done when: the four states and the colour board are on the page, IDs are in `README.md`, exports are on the FH6 drive.
- Done: no

### 5. ComfyUI assets
Make the pod face print in the RZ34 style and the fine-grain dash-top surface, 4096², raw-material prompts with no "gauge" or "dial" words, through `--lane cloud`; vet at 1:1 (`KPR8`, `KPR9`).
- Done when: the masters are in `masters\` and each has a row in `assets/clusters/z_nismo_sport/ASSETS.md`.
- Done: no

### 6. Blender assets
Through the hero library: the visor-topped cowl with a dark satin bezel, the orange-red needle and black hub cap (lit and unlit passes, tintable for the needle-colour key), and the screen's thin frame, three light azimuths each.
- Done when: each is rendered at 4K, used in the build, and has an `ASSETS.md` row.
- Done: no

### 7. First build and direction check
Replace the scaffold: the cowls, crystals and needles at full strength, the screen tach, strip, gear and speed roughed in. Render with `preview-export --cluster ZNismoSport`, post the first-build update, then run the DC review once with real-vs-render sheets against PH1, PH2 and PH5 and the Retro house rule.
- Done when: `DIRECTION CHECK ZNismoSport` is posted with its decision and the findings are in the handover.
- Done: no

### 8. Build, Retro keys and tests
Finish the `Cluster`: the tach rotation from `shift_rpm`, the strip with hysteresis (on at 1.0, off below 0.97), the pods on the `needle` spring (G, power in `power_unit` with a 0 to 5 or 0 to 10 face, boost in ×100 kPa), the Retro `config.extra` keys for pod needle, face and print lighting (and bezel, outline, emblem, shift ramp if kept), named after the dash and listed in `spec.md`, `mod.rs` and the handover. Tests assert the RESEARCH.md §4 values.
- Done when: `cargo test -p fh6-clusters z_nismo_sport` passes with those tests and the keys are documented in all three files.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL, passing twice without a rewrite; `dash_gates` with the matrix row updated (boost, power, g_long, g_lat if read); GPU under 0.5 ms in the sequence p99 and parked; live bench within 0.3 ms of a scaffold dash; `glance` in every OSD colour choice, `unwrap`, `flash`, `static`, `motion`, `cvd`, the 3× macro and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 10. Handover, closing review, panel, merge
Write `HANDOVER.md` with the kept parts, departures and Retro keys, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED ZNismoSport · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
