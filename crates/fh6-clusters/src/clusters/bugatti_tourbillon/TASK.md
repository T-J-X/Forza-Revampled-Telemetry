# BugattiTourbillon: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28, written without viewing a photo), `spec.md`, `README.md`, the pre-build kit (`brushed_steel_linear`, `jewel_lens_30`), four scaffold goldens, an empty recipe.
- Does not exist: reference photos on D:, a Penpot board, the cage or gear-train geometry, bespoke assets, `HANDOVER.md`.
- The brief describes one dial with a cage; the research shows the real car has three dials and no cage. The board settles it.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. The audit's findings on `PorscheAnalog` (family) and `ValkyrieLmp1` and `AmgOneF1` (Hypercar) are the patterns to avoid (AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Look at the real cluster (step 1)
Fetch the 15 images of RESEARCH.md §2 to `D:\FH6\dashes\bugatti_tourbillon\references\` and view them; find Bugatti's 'A New Era' cluster episode and the 2024 gear-train video and take frame grabs of the hands moving; settle what the centre dial's second hand shows, where the digital window is and what it shows, the right dial's contents, the colours, numerals, typeface and red zone, and whether the hands sweep at start-up; check the `wheel_rotation_speed_*` unit by r_eff; record the five-golden notes and the sibling check against `PaganiHorologerie`, `KoenigseggGyro` and `RattrapanteSector`.
- Done when: RESEARCH.md §1.2 and §9 items 4 and 5 are settled from photos and video, with the frame grabs on D:.
- Done: no

### 2. Run the reuse gate (step 1b)
KPR1 to KPR5 in RESEARCH.md: the kit, the shared finishes (Clous de Paris, rose guilloché, polished steel, brushed and spun titanium, the arc rail, the dial ring), the D: Fresnel LUTs, `common::needle_dial` and `ShiftLights`.
- Done when: the KPR answers are in RESEARCH.md.
- Done: no

### 3. Draw the Penpot board (step 2)
Page `07 · BugattiTourbillon`: three dials as the real car (centre speed and rpm with the window, right power pair, left three-element satellite), or one dial with every departure listed; the jewel strip (11 jewels, 30 × 740 px); the visible trains and racks; the movement at ≤ 20% luminance and ≤ 12% of lit area; the cage only if kept, small and behind the window; the four states and the retrograde drop.
- Done when: the page exists with four states and both signature moments, and its IDs are in README.md.
- Done: no

### 4. Blender and ComfyUI assets (steps 3 and 4)
Add the hero library's guilloché 'stripes' mode, then render the Côtes de Genève, tapisserie and engine-turned tiles and the milled aluminium swatch; build the parametric wheel, pinion and rack recipe and render the trains the board shows; the cage glTF (≤ 15k triangles) only if kept; the aventurine stone in ComfyUI only if the board offers it. Vet the kit's swatch and jewel at 1:1.
- Done when: each asset is in `assets/clusters/bugatti_tourbillon/` with an ASSETS.md row and its master on D:, with at least one ComfyUI and one Blender asset visibly used.
- Done: no

### 5. First build and direction check (step 5)
Replace the scaffold with the dial plate and hands roughed in; render `02_mid_cruise` in the cockpit composite; real-vs-render sheets in both orders; post `DIRECTION CHECK BugattiTourbillon`.
- Done when: the decision and findings are in HANDOVER.md and the post is made.
- Done: no

### 6. Build the dash (step 6)
Speed and rpm hands on a near-critical spring; the rpm scale to the next thousand above the car's max rpm; the window with speed and gear (R in `warning`, N at 72% ink, two digits above 9); power and torque on the right pair (torque decoded, fallback from power); fuel power reserve and tyre temperature hands on the left, boost or lateral G on the third element; every wheel and rack driven by its hand's ratio, with teeth faded to a blur ring above their aliasing limit; the jewel strip with 150 rpm hysteresis, jewels in the palette accent; the light on the anglage from lateral G and parallax; logo zone with the driven car's logo or custom name; OSD carousel entry.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no

### 7. Test the maths (step 7)
The values of AGENTS.md "Done means", asserted without a GPU.
- Done when: `cargo test -p fh6-clusters bugatti_tourbillon` passes with them.
- Done: no

### 8. Verify (step 7)
`preview-export` under 0.5 ms GPU p99 (est. 0.3 ms); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated; live bench with a scaffold baseline and `parked`; 3× macro crops; flash, motion and static; the sibling sheet.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 9. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/BugattiTourbillon/index.html`; HANDOVER.md with every departure from the real cluster and from the brief; the closing checklist; the six-lead panel and checker; merge by root AGENTS.md rule 16 and post `MERGED BugattiTourbillon · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
