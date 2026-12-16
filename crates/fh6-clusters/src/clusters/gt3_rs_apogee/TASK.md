# Gt3RsApogee: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-16

Direction: the 992.1 GT3 RS (the car sold with the Manthey Kit; TJX 2026-12-15, RESEARCH.md section 12); `spec.md` rewritten to it. Board v10.4 (`D:\FH6\dashes\gt3_rs_apogee\boards\v10_4\`) answers orch-supercar's R0 of v10.1 (8 items), v10.2 (4 items) and v10.3 (1 item) and passed orch-supercar's R0 (`D:\FH6\dashes\gt3_rs_apogee\review\R0_v10_4\R0.md`); Lead · Design passed it for plates and code (2026-12-16; their plate terms: the side screens read as angled glass, the counter bezel as machined metal). The Blender recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs` is cut to v10.4 (light lacquer numeral ring for the Racing Yellow tint, hub r19, needle tail 22 / tip 246, the window's glossy cover with its straight top at +38, screens 840x456, pillar 568x500; the stroke script is dropped, the cluster draws the OFL wordmark, D12); not rendered yet (see Next step). Items 3 to 10 below still describe the superseded spaceflight dash and are re-cut when the board passes.

**Paused 2026-12-16 17:15 UTC** (TJX: "Bugatti finishes today"; resumes at the 12-22 reset or when the Project Lead rings). No queue entry or lock is held. The PNGs in `assets/clusters/gt3_rs_apogee/` are the old v8 plates, untracked: do not commit or use them (copy: `D:\FH6\dashes\gt3_rs_apogee\plates\v8_before\`).

**Next step, exactly:** the recipe's two tests, clippy and the release build passed on 2026-12-16. From the worktree root, render on the local lane: `gpu-lock run --thread Gt3RsApogee --lane local --minutes 90 --wait-minutes 240 -- C:\fh6-targets\gt3_rs_apogee\release\asset-forge.exe --masters gt3_rs_apogee build --set gt3_rs_apogee` (240 is the longest wait; re-queue if it runs out). Then, at 1:1: the screen's bevel p95 at or under 0.20 with peaks at or under 0.35 only on the arc facing the key (G29), one soft reflection, the bezel reads as machined metal, the ring tints to Racing Yellow. Post P3/P4, add the row to Tools · Asset check's `INBOX.md`, then Lead · Design stage 4. Dash code starts only after both pass.

Carried to code from the R0 of v10.1 to v10.4:
1. The speedometer pointer is clipped to the screen, not shortened (its corner touches the glass edge stroke at 171.6–178.4 km/h).
2. The tyre degree sign is drawn larger or bolder; if check C finds °F, the conversion ships with the dash.
3. Majors are about 1 px longer than minors; 1 px does not read, so lengthen them (Lead · Design).
4. Thinnest static print: ring 7 at 2.62:1 and "1/min × 1000" at 2.69:1; the tyre figures keep a 0.49 live margin; gear 7.23:1 at the shift.
5. The stage look switches on the stage flag on the crossing frame, not on the next 100-rpm tick (RL8, RL4).
6. Gear "N" and ring "10" each get a few px more room.
7. Lap and fuel hide rules as RESEARCH.md 12.1 writes them.

## State on 2026-12-15

Direction changed 2026-12-10 (HISTORY.md): the 2023 992.1 GT3 RS cluster; items 3 to 5 below are now the board v8 (Penpot, real vs board), the Blender rev counter (turned dial, bezel, needle, hub, dial print), screen glass and pillar. The ball, cage, transfer plot and docking lights are dropped. Board v8 is with Lead · Design. Branch `claude/dash-gt3-rs-apogee`.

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
- Done: no

### 2. Run the reuse gate (step 1b)
KPR1 to KPR5 in RESEARCH.md: the kit items, the shared matcaps (`polished_steel_matcap`, `chrome_matcap`, `spun_titanium`), the D: gold maps, `common::needle_dial`, `ShiftLights`, `felt_force`, the mesh pass.
- Done when: the KPR answers are in RESEARCH.md.
- Done: no

### 3. Draw the Penpot board (step 2)
Page `07 · Gt3RsApogee`: the Ø500 hubless ring at (0, −20) with the craft on the rim, the gear (cap 190) and speed (cap 96) in the centre, 12 docking lights on a 760 × 30 strip, the Ø260 ball left, the 300 × 300 transfer plot right, the two yellow bars; answers to RESEARCH.md §9 (red band from the limiter beyond 12, landing-rpm θ, `fast` at about 130 ms, the yellow role, no classic-face default, no power on the first board, no R8, nothing that reads as navigation, rate pointers after check C); the four states and the transfer burn.
- Done when: the page exists with four states and the signature moment, and its IDs are in README.md.
- Done: no

### 4. ComfyUI textures (step 3)
Vet `mli_foil_crinkle_height` and `star_field_tile` at 1:1 (KPR8); make only what the kit lacks, prompted as raw material.
- Done when: each texture used has an ASSETS.md row and its master on D:.
- Done: no

### 5. Blender hardware (step 4)
The LIBRARY GAP parts through the hero library: the attitude ball (glTF about 2,000 triangles, equirectangular 4096 × 2048 albedo, sprite fallback at three tilts), the gimbal cage, the rim craft, safety-wired fasteners; re-render the ring if step 1 changes its width; the gold matcap and Fresnel table.
- Done when: the runtime files are in `assets/clusters/gt3_rs_apogee/` with ASSETS.md rows and masters on D:.
- Done: no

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

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
