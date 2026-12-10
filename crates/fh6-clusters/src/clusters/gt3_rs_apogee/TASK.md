# Gt3RsApogee: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28), `spec.md`, `README.md`, the pre-build kit (ring, docking lights, foil height, star field, heat-shield coating), four scaffold goldens, an empty recipe.
- Does not exist: reference photos on D:, a Penpot board, the attitude ball and cage, bespoke assets, `HANDOVER.md`.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. The audit's findings on the family's pattern-setter `PorscheAnalog` (TJX: "amater hour") are the family failure modes this dash avoids (AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Check whether a 992.2 GT3 RS has been shown; open a photo of the 992.1 RS dial face (numerals, needle colour, lettering, whether a sweep happens at start); find the shift assistant's bar shape, segments, start rpm and flash rate; read the RS gear ratios; fetch the 13 references of RESEARCH.md §2 to `D:\FH6\dashes\gt3_rs_apogee\references\`; settle the FDAI ball's markings from photos 1 to 3; open the Hohmann sources; record the five-golden notes and the sibling check against `PorscheAnalog` and `AmgMbuxSupersport`.
- Done when: every "unconfirmed" in RESEARCH.md is settled or carried with a reason, and the reference photos are on D:.
- Done: yes (2026-12-08, orch-supercar: RESEARCH.md section 11 (11.1 re-checks, 11.2 photos, 11.7 'Still open' carries the rest with reasons); 16 reference files in D:\FH6\dashes\gt3_rs_apogee\research\references\ with SOURCES.md)

### 2. Run the reuse gate (step 1b)
KPR1 to KPR5 in RESEARCH.md: the kit items, the shared matcaps (`polished_steel_matcap`, `chrome_matcap`, `spun_titanium`), the D: gold maps, `common::needle_dial`, `ShiftLights`, `felt_force`, the mesh pass.
- Done when: the KPR answers are in RESEARCH.md.
- Done: yes (2026-12-08, orch-supercar: RESEARCH.md section 11.5: KPR1 to KPR3, KPR5, KPR9 answered; KPR4 and KPR8 marked NOT ASSESSED with the reason)

### 3. Draw the Penpot board (step 2)
Page `07 · Gt3RsApogee`: the Ø500 hubless ring at (0, −20) with the craft on the rim, the gear (cap 190) and speed (cap 96) in the centre, 12 docking lights on a 760 × 30 strip, the Ø260 ball left, the 300 × 300 transfer plot right, the two yellow bars; answers to RESEARCH.md §9 (red band from the limiter beyond 12, landing-rpm θ, `fast` at about 130 ms, the yellow role, no classic-face default, no power on the first board, no R8, nothing that reads as navigation, rate pointers after check C); the four states and the transfer burn.
- Done when: the page exists with four states and the signature moment, and its IDs are in README.md.
- Done: yes (2026-12-09, orch-supercar: board v6 PASSED orch-reviewers, D:\FH6\dashes\gt3_rs_apogee\boards\v6\review_orch-reviewers\FINDINGS.md; the transfer burn is judged with the plate and sprites per V15, V17, TV1 to TV3 and TV6; the V6 numerals are settled by the static print rule, PM Update 11)

### 4. ComfyUI textures (step 3)
Vet `mli_foil_crinkle_height` and `star_field_tile` at 1:1 (KPR8); make only what the kit lacks, prompted as raw material.
- Done when: each texture used has an ASSETS.md row and its master on D:.
- Done: no

### 5. Blender hardware (step 4)
The LIBRARY GAP parts through the hero library: the attitude ball (glTF about 2,000 triangles, equirectangular 4096 × 2048 albedo, sprite fallback at three tilts), the gimbal cage, the rim craft, safety-wired fasteners; re-render the ring if step 1 changes its width; the gold matcap and Fresnel table.
- Done when: the runtime files are in `assets/clusters/gt3_rs_apogee/` with ASSETS.md rows and masters on D:.
- Done: partly (2026-12-09, orch-supercar: pod and ball sprites at three light azimuths, with black-oxide fasteners, lockwire and cage screws, are in `assets/clusters/gt3_rs_apogee/` with ASSETS.md rows and masters on D:, commit 4da5236a, orch-reviewers no objection; the glTF ball, equirect albedo and gold matcap are not made)

### 6. First build and direction check (step 5)
Replace the scaffold with the ring plate, craft, ball and plot roughed in; render `02_mid_cruise` in the cockpit composite; real-vs-render and sibling sheets; post `DIRECTION CHECK Gt3RsApogee`.
- Done when: the decision and findings are in HANDOVER.md and the post is made.
- Done: no

### 7. Build the dash (step 6)
The turned 240° scale scaled to the driven car's `max_rpm`; the craft on the `needle` spring; the learned `[f32; 10]` speed-per-rpm table (learn only with clutch 0, throttle over 0.2, |β| under 3°, steady rpm); θ from the landing rpm; vis-viva brightness; the ellipse closing on `fast`; docking lights with 120 rpm hysteresis; steady yellow bars; ball pitch and roll from felt force (1 g = 30°, clamp 60°); prograde marker by β; the replacements of RESEARCH.md §5 (mission elapsed time, event pages, Δv to shift, low-drag window labelled MODEL); edge cases of §6 (EV "SINGLE STAGE", unlearned gears dashed); logo zone, custom name, OSD carousel entry.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no

### 8. Test the maths (step 7)
The "Real geometry and maths" row (CATALOG.md, "Other categories": Kepler orbits) and the values of AGENTS.md "Done means", asserted without a GPU: r(0) = r₁ and r(π) = r₂; speed at the low point ÷ speed at the high point = r₂ ÷ r₁; e = 1/6 and r(π/2) = 116.667 for r₁ = 100, r₂ = 140; θ = 0 at the learned landing rpm.
- Done when: `cargo test -p fh6-clusters gt3_rs_apogee` passes with them.
- Done: no

### 9. Verify (step 7)
`preview-export` under 0.5 ms GPU p99 (est. 0.25 ms); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated; live bench with a scaffold baseline and `parked`; 3× macro crops; flash, static and cvd; sibling sheets.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 10. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/Gt3RsApogee/index.html`; HANDOVER.md with departures D1 to D7; the closing checklist; the six-lead panel and checker; merge by root AGENTS.md rule 16 and post `MERGED Gt3RsApogee · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## New direction (2026-12-10, TJX via the Project lead)
TJX: "it looks kind of basic", and "I was kind of expecting a more modern GT3 RS, like 2023." The dash is now the 992.1 GT3 RS cluster (2023, ordinal 3781), recreated and made better. Board v7.1 and the space theme (attitude ball, orbit plot, docking lights, fastener pods) are superseded; the items above that build them are void. The build chat starts from `D:\FH6\orchestrators\orch-supercar\START-Gt3RsApogee.md`. The pod re-render without the lockwire (v8) had already finished before the stop; it is left uncommitted and unused.
- Done: no
