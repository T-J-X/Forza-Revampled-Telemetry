# RattrapanteSector: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; not yet checked by a dash thread.
- Assets: the pre-build swatch `spun_titanium_arc_rail` on `main`; no bespoke asset; recipe registered, empty.
- Board, code: none. Goldens: 8 scaffold goldens (cockpit and hood).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no RattrapanteSector section). Its family pattern-setter `PorscheAnalog` was called "amater hour" by TJX on 2026-12-01 and is being reworked; read that audit section before the board.

Design sign-off issue: not opened yet (2026-12-01)

## State on 2026-12-16

- Thread: the chat "Build RattrapanteSector dash" (since 07:12 UTC, TJX "work"), branch `claude/dash-rattrapante_sector`, draft PR #143.
- Board v3: R0 PASS (Lead · Design, 06:07), `D:\FH6\dashes\rattrapante_sector\boards\v3\`; it replaces the 15-baton chord and the linear 110° fan with the piecewise scale (idle −55°, shift 12 o'clock, limiter +20°).
- The bespoke ComfyUI asset (item 5; corrected 2026-12-22): the thin-ply carbon of the movement's main plate and of the chapter track, after the Richard Mille RM 50-03 split-seconds chronograph. SDXL draws the ply texture over a layer map computed from this dash's own parts; Blender lights it through a fibre-direction map. It must read at 1:1. The earlier note that no ComfyUI asset is needed was wrong.
- Blender plate v1.4 and sprites at f2f793ec: Asset check BACK on the rail crest only (plateau at 0.19), re-graded at knee 0.2 / ceiling 0.34 with dither (plate v1.5); everything else yes. Stage-4 look requested from Lead · Design.
- Dash code v1 (item 8, first cut): `geom.rs` (board geometry, scale, envelope tests), `catchup.rs` (capture, ratio confirm, hold, snap, shot ring, with tests), `mod.rs` (draw).

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH RattrapanteSector`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold (cockpit and hood) and keep both `02_mid_cruise` full frames.
- Done when: the introduction is posted, the draft PR is open, the before renders are saved.
- Done: no

### 2. Check and extend the research (step 1)
Check every point of RESEARCH.md; open the 13 photos at full size; measure the hand tails and counterweights; research the four unresearched references of §9 item 11; settle 12 o'clock = shift rpm in writing. Send the LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md carries each point confirmed or corrected and the five-golden notes, with `PorscheAnalog`'s audit findings named as what to avoid.
- Done: no

### 3. Reuse gate (step 1b)
Run KPR1–KPR5; vet `spun_titanium_arc_rail` at 1:1; list the shared studies; pick the one bespoke ComfyUI asset.
- Done when: the answers and the ComfyUI choice are in RESEARCH.md.
- Done: no

### 4. Penpot board (step 2)
On `07 · RattrapanteSector`: the fan at R 878 (or ±54.9°) in the cockpit and R ≤ 938 (or a narrower fan) in the hood; hands passing behind the sapphire lens; the catch-up as split, band fill, hold and snap; the shot group under the speed; the baton chord with its double centre baton; limiter; four states per view. Write the page and board IDs into README.md.
- Done when: the board exists with four states per view and the catch-up steps, IDs recorded, exports in `D:\FH6\dashes\rattrapante_sector\boards\`.
- Done: no

### 5. ComfyUI asset (step 3)
Make the chosen bespoke surface on the cloud lane, raw material words only; vet at 1:1.
- Done when: the master is on the FH6 drive with an `ASSETS.md` row and its use on the board is named.
- Done: no

### 6. Blender hardware (step 4)
Render the lume baton sprite (unlit and lit keys), the pink-gold matcap (if the board keeps the metal pairing), the blued-steel matcap (computed), the rail from the swatch and the pivot cap in `recipes/rattrapante_sector.rs`.
- Done when: the runtime files are in `assets/clusters/rattrapante_sector/` with `ASSETS.md` rows, masters on the FH6 drive.
- Done: no

### 7. First build and direction check (step 5)
First build with the rendered rail, hands and batons at full strength and the data roughed in; post it; run the DC review and post `DIRECTION CHECK RattrapanteSector`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 8. Build (step 6)
Implement the piecewise scale (idle → shift on −55° → 0°, shift → max on 0° → +20°), the capture on the forward gear edge with the previous frame's rpm, confirmation by the rpm drop matching k_{g+1} ÷ k_g within 15%, the live [f32; 10] table, the 1.2 s hold and `snap` catch-up, the [f32; 5] shot ring, the optional downshift rev-match, the split-hand role fallback, the sapphire lens through `OpticalGlass`. No capture into or out of R and N, on |g| > 3 or airborne; EVs hide the coach.
- Done when: unit tests assert the values listed in AGENTS.md "Done means".
- Done: no

### 9. Verify (step 7)
`preview-export` for both views (GPU under 0.5 ms; brief estimate 0.12 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the updated matrix row (gear edges, clutch, speed, g_lat), clippy, rustfmt, the live bench against a scaffold baseline. Log the clutch byte across automatic and manual shifts if check C allows.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/RattrapanteSector/index.html`; write `HANDOVER.md` with the departures (lens physics, hood radius, 12 o'clock, scale density, `snap` spring, split hand on top, roles or metals, lume on the main hand, clutch, late band).
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel (`hmi-design-director` on hat 3B) and the checker; fix confirmed findings; post `REVIEW PANEL RattrapanteSector`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
