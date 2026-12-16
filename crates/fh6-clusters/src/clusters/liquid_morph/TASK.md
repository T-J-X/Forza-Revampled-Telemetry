# LiquidMorph: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28), `spec.md`, `README.md`, four scaffold goldens, an empty recipe, caustic and Young–Laplace masters on D: from a pre-build worktree (not on `main`).
- Does not exist: reference photos on D:, a Penpot board, bespoke assets, `assets/clusters/liquid_morph/`, `HANDOVER.md`.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. Its "Seen across the concept dashes" section, and its findings on the glass siblings `VisionPetals` and `VernierLoupe`, apply as patterns to avoid (AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Take frames of the WWDC25 323 morph and the 219 Dynamics chapter; look for a satellite-drop size ratio (Eggers and Villermaux §3.3); open de Gennes et al. chapter 2 for the puddle height; fetch the 13 references to `D:\FH6\dashes\liquid_morph\references\`; write the maths pre-flight (DGM15); record the five-golden notes and the sibling check against `LiquidGlass`, `VisionPetals` and `KineticLiquidMetal`.
- Done when: every "unconfirmed" in RESEARCH.md is settled or carried with a reason.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)

### 2. Run the reuse gate (step 1b)
KPR1 to KPR5 in RESEARCH.md: `OpticalGlass`, `Shape::Blob`, `Outline::Capsule`, the springs and easing LUTs, `common::liquid`, the `liquid_glass` studio and panorama, the D: caustic and Young–Laplace masters (accept or reject each), and why `liquid_light.png` is not used.
- Done when: the KPR answers are in RESEARCH.md.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)

### 3. Draw the Penpot board (step 2)
Page `07 · LiquidMorph`: the gear drop Ø250 at (0, −30) with Saira Condensed 700 cap 160; speed and power drops 280 × 150 at (±330, −30); ten drops Ø34 at 81 px pitch on y −292 and the 18 px, about 817 px thread; the 1100 × 36 channel at y +170 with etched ticks and labels; flat tops (bevel at most 36 px on the gear drop, 18 px on the others); the row as three bodies and as one; answers to RESEARCH.md §9; the four states.
- Done when: the page exists with four states and the signature moment, and its IDs are in README.md.
- Done: no

### 4. ComfyUI, Blender and computed assets (steps 3 and 4)
ComfyUI: the bespoke studio panorama (4096 × 2048, seamless, darker than the pilot's). Blender: the bespoke studio environment carrying it (octahedral 4096², black within 44° of the viewer). CPU: the ray-traced caustic tile for a dome and a puddle at rest and ±25°. Optional: the Young–Laplace edge table after its optics.md entry.
- Done when: each asset is in `assets/clusters/liquid_morph/` with an ASSETS.md row and its master on D:.
- Done: no

### 5. First build and direction check (step 5)
Replace the scaffold with the drops, thread and channel roughed in over the studio; render `02_mid_cruise` in the cockpit composite; post `DIRECTION CHECK LiquidMorph`.
- Done when: the decision and findings are in HANDOVER.md and the post is made.
- Done: no

### 6. Build the dash (step 6)
Thirteen pieces in blob groups; the thread as a capsule with a 3 to 8 px blend, growing from both ends as stages light; the strobe on the thread only, on a clock starting lit; the break-up at the Rayleigh–Plateau wavelength with the two-thirds pinch (MODEL, about 200 ms); the three large drops' blend length from low-passed g_long (20, 30, 60 px at −0.5, 0, +0.3 g) with the join at +0.19 g and the part at +0.12 g; the outer drops' lean (8 px per g, clamp 12 px); power with the peak held; materialise over 200 ms by thickness; the replacements of RESEARCH.md §5 the board keeps; logo zone, custom name, OSD carousel entry.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no

### 7. Test the maths (step 7)
The values of AGENTS.md "Done means", asserted without a GPU.
- Done when: `cargo test -p fh6-clusters liquid_morph` passes with them.
- Done: no

### 8. Verify (step 7)
`preview-export` under 0.5 ms GPU p99 (est. 0.3 ms); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated; live bench with a scaffold baseline and `parked`; glance, stretch, flash, motion, the upshift sheet and static; the sibling sheet.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 9. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/LiquidMorph/index.html`; HANDOVER.md with the departures of RESEARCH.md §9 (including the braking difference from the family spec); the closing checklist; the six-lead panel and checker; merge by root AGENTS.md rule 16 and post `MERGED LiquidMorph · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
