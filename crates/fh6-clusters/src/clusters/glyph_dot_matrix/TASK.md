# GlyphDotMatrix: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28), `spec.md`, `README.md`, four scaffold goldens, an empty recipe, the removed v1 code in git history, filter and halo masters on D: from a pre-build worktree (not on `main`).
- Does not exist: a Penpot board (none recorded), bespoke assets, `assets/clusters/glyph_dot_matrix/`, `HANDOVER.md`.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. Its "Seen across the concept dashes" line on grey unlit shift beads applies as a pattern to avoid (AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Read the HP 1986 catalogue for the HDSP-2000 dot size and pitch, the Kingbright TA07 datasheet and the ghosting sources; find the Glyph Matrix's physical diameter and pitch (B11); convert 635 nm and 583 nm to sRGB with the CIE 1931 tables; fetch refs 6 to 17 to `D:\FH6\dashes\glyph_dot_matrix\references\`; read the v1 code at `21e8a06`; look for a Penpot page `07 · GlyphDotMatrix` from before 2026-11-27; record the five-golden notes and the sibling check against `RetroCyber` and `SynthwaveOutrun`. The open item in `docs/PROGRESS.md` on a torque field is answered by the decoded `torque` (offset 264) once check C confirms it.
- Done when: every "unconfirmed" in RESEARCH.md is settled or carried with a reason.
- Done: no

### 2. Run the reuse gate (step 1b)
KPR1 to KPR5 in RESEARCH.md: no kit on `main`; `shift_led_32_*` and `antiglare_matte_grain` from the SimPitWall kit; the D: `prebuild-worktree` contrast filter, LED halo and smoked substrate masters (accept or reject each against RESEARCH.md §1.3 and §8).
- Done when: the KPR answers are in RESEARCH.md.
- Done: no

### 3. Draw the Penpot board (step 2)
Page `07 · GlyphDotMatrix`: the 11 super-dots, the gear cell (5 × 7 on 30 px, 150 × 210 px, at X 1920), speed in three cells on 16 px (272 px wide) 280 px right, the 64 × 3 bar (1,152 px), the dyno under gear and speed at ≤ 30% luminance, wells only inside cells and tracks, the tilted filter; the four states, the self-drawing dyno and the re-raster; answers to RESEARCH.md §9 items 1 to 10.
- Done when: the page exists with four states and the signature moment, and its IDs are in README.md.
- Done: yes (orch-retro, board r6; the gear rim cue goes into r7, 2026-12-16)

### 4. Make the bespoke assets (steps 3 and 4)
ComfyUI: the filter's micro-scratch layer, raw material only, vetted at 1:1. Blender: the domed LED lens in a black well (30 px, and 16 / 18 px; off and on), the black module face with recessed wells, the 45° louvre, and one lit lens reduced to a radial halo table per filter tint. Computed: exact filter transmission per tint.
- Done when: each asset is in `assets/clusters/glyph_dot_matrix/` with an ASSETS.md row and its master on D:, and at least one ComfyUI and one Blender asset are visibly used.
- Done: yes for the first set (orch-retro, 3070, `assets/clusters/glyph_dot_matrix/`); lamp strip and gear housing v2 asked for on 2026-12-16

### 5. First build and direction check (step 5)
Replace the scaffold with the dot fields over the wells and filter; render `02_mid_cruise` in the cockpit composite; check moiré at 1:1 and the gear's rank; real-vs-render against a lit LED module; post `DIRECTION CHECK GlyphDotMatrix`.
- Done when: the decision and findings are in HANDOVER.md and the post is made.
- Done: yes (2026-12-16: go with changes, HANDOVER.md "Direction check")

### 6. Build the dash (step 6)
Original 5 × 7 bitmaps for R, N and 1 to 10 (two cells at 22 px pitch for 11 and above, or the clamp of RESEARCH.md §6); the dyno with bin filling between samples, a power spike cap at 1.5 × the running 95th percentile and the airborne check; torque from `torque` with the power derivation as fallback; the operating point and crown; the 60% shift hint; the super-dot strobe with lit rims on off frames; the replacements of RESEARCH.md §5 (pull counter, throttle column, race clock only in races); the Retro `config.extra` keys (`GlyphDotMatrixFilter`, `GlyphDotMatrixLouvre`, `GlyphDotMatrixGhost`, `GlyphDotMatrixDot`) in `spec.md` and `mod.rs`; logo zone, custom name, OSD carousel entry.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no (in progress: `mod.rs` has no `Scaffold::new` since 0cd7caef; the gear rim fix and the v2 sprites are pending)

### 7. Test the maths (step 7)
The values of AGENTS.md "Done means", asserted without a GPU, plus power and decoded torque agreeing within the tolerance check C sets.
- Done when: `cargo test -p fh6-clusters glyph_dot_matrix` passes with them.
- Done: yes (29 tests, 2026-12-16; the speed width follows board r6: HDSP dice at 14 px pitch in a 376 px package, not the brief's 272 px on 16 px)

### 8. Verify (step 7)
`preview-export` under 0.5 ms GPU p99 (est. 0.05 ms); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated; live bench with a scaffold baseline and `parked`; tiles, glance, flash, static and cvd; the sibling sheet; every filter and colour choice still reads.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 9. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/GlyphDotMatrix/index.html`; HANDOVER.md with the Retro keys and the departures of RESEARCH.md §9; the closing checklist; the six-lead panel and checker; merge by root AGENTS.md rule 16 and post `MERGED GlyphDotMatrix · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
