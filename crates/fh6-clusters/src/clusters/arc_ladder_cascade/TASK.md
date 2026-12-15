# ArcLadderCascade: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (benchmark, Marx maths and corrections, telemetry, four LIBRARY GAP lines).
- Board: none. Assets: none, no pre-build kit; the recipe is an empty stub.
- Goldens: four scaffold goldens, which the real dash replaces.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Open photos 1 to 3 and confirm the descriptions and the white-cored, violet-fringed arc colour; take the erection time, the efficiency formula and the 1.2/50 µs shape from Kuffel, Zaengl and Kuffel (DGM10); add the five-golden notes and confirm the sibling check (`RattrapanteSector` also checks upshifts against the shift rpm).
- Done when: `RESEARCH.md` has the confirmed benchmark, the textbook values, the golden notes and the sibling check with sources.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: `chrome_matcap`, `chrome_fresnel`, `polished_steel_matcap`, `ShiftLights`, `TabularSpeed`, `HeroGear`, `VirtualLight`. Send the four LIBRARY GAP lines to the coordinator.
- Done when: the inventory is recorded.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 3. Step 2: Penpot board
Create `07 · ArcLadderCascade`: the twelve stages in a 220° horseshoe of radius 260 over the gear, each two 1 px plates with a ball gap; the gear electrode with its sphere rim (Saira Condensed 800, cap 210) and 90 px clearance; the straight 36 px 15-pod crown strip; speed (Saira Condensed 700, cap 100) right of the foot; the shift log as twelve unglowing impulse marks against one horizontal shift line. Four states and motion notes for the cascade, the recharge and the limiter corona. Decide RESEARCH.md §9: trigger-first order with stage 1 at the top (G2 recommended), linear or squared time map, arc colour. Zone table in `mod.rs`; IDs in `README.md`; exports to `D:\FH6\dashes\arc_ladder_cascade\boards\`.
- Done when: the board fits the 1440×560 envelope, passes AHP11 and the board checks of `driver-glance-and-motion-audit`, and its IDs are in `README.md`.
- Done: no

### 4. Step 3: ComfyUI arc core
Build `air_arc_core_luma` (2048×128 seamless greyscale) on the cloud lane; raw-material prompt; vet at 1:1 (KPR8, KPR9).
- Done when: master in `D:\FH6\dashes\arc_ladder_cascade\masters\`, runtime file and `ASSETS.md` row.
- Done: no

### 5. Step 4: Blender gap balls and insulators
Render `marx_ball_gap_pair` (rest key and two G-swing keys) and `ceramic_insulator_sheds_normal` through the hero library; compute `marx_charge_profile_lut` (12×1024) in the same recipe.
- Done when: all three exist with `ASSETS.md` rows, the table matches §4.3, and the recipe rebuilds them.
- Done: no

### 6. Step 5: first build and direction check
Replace the scaffold with the ladder (ball gaps at full strength), the charge profile, the gear electrode and the strip roughed in. Render, post the first-build update, run the DC review once and post `DIRECTION CHECK ArcLadderCascade`. Real versus render against "Zap!".
- Done when: the decision and findings are in `HANDOVER.md` and the post is made.
- Done: no

### 7. Step 6: build
Stage glow V_k(t*) with t* = 59.047 RC × f from the table; the cascade on a confirmed upshift edge (rpm falls within 300 ms), 50 ms trigger-first and accelerating, arcs under 3,000 px², then the recharge at 8 to 10 times speed; no cascade on R, N or N to 1; cascades at least 333 ms apart; the log tick against `Signals.shift_rpm` with go at |error| ≤ min(150, 0.5 × (max − shift)), caution if early, warning at the limiter; boost on the charge glow; clutch dims the gaps; reduced-flash mode drains over 150 ms. No allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and no unfinished stubs, and the cascade, recharge and limiter corona show in the sequence.
- Done: no

### 8. Step 7: verify
Unit tests for every value in AGENTS.md "Done means"; renders under 0.5 ms GPU (brief: about 0.1 ms); the flash audit of the cascade and the limiter; parked and dimmed cost; diesel and 12,000 rpm cases for the log window (DGM11); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated (boost, clutch, g_lat, and torque if used); clippy and rustfmt; live bench against a scaffold baseline.
- Done when: each command's real output is in `HANDOVER.md`.
- Done: no

### 9. Step 8 and 9: product page and handover
Generate `mockups/ArcLadderCascade/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and every departure (stylised timing, firing order, ball gaps, row wording, shift target).
- Done when: `HANDOVER.md` has every template section.
- Done: no

### 10. Step 10: closing review, panel and merge
Walk the closing checklist, run the review skills once, the six-lead panel and the checker; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post `MERGED ArcLadderCascade · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
