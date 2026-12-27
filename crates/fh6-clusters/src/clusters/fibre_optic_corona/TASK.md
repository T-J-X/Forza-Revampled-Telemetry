# FibreOpticCorona: task

## Now

- Stage: board
- On the branch `claude/orch-liquid-glass-d0376d` (PR 93, head `8e469a0c`, 2026-12-15 13:48 UTC): research step 1 and the board records. On `main`: only the scaffold in `mod.rs` and the older research note. No code, texture or render exists.
- Board v1r3 (2026-12-08) came back from the design review of 2026-12-09 with "no" on glass and "fails" on the fibre light. Gear (at least 18.6:1) and speed (at least 7.4:1) passed on contrast. R0 has not passed.
- Measured on v1r3 on 2026-12-22: each lit thread keeps 0.047 to 0.049 from collar to bar, so no knot forms, and all 50 lit tips stand at 0.874. RL18 allows a live reading 0.50 in cruise (note of 2026-12-22).
- Lead · Design ruled on 2026-12-22: the tips are curved and uneven, as on the real lamp, and the separate row of 15 dots goes.
- `boards\v1r4_ref_crop.png` is the mid-cruise frame of v1r3 cut to the envelope, not a new round.
- Its mailbox holds two open rows, the GO of 2026-12-16 09:00 and the RAM limit of 13:55. It has no `POSTS.md` yet (checked 2026-12-22).
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC. The queue is paused for PC memory (1.8 GB free at 2026-12-22 10:11 UTC, `D:\FH6\orchestrators\efficiency\LOG.md`): nothing starts until memory allows.
- Needs: Penpot, then a build slot, then the 3070, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\fibre_optic_corona\archive\pages_2026-12-21\`.

## Next action

Draft the v1r4 mid-cruise fan as an SVG and draw it with `%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe render-svg <board>.svg --guide --dash fibre_optic_corona`. That runs on the CPU and waits for no lane. 96 threads leave one mouth about 28 px wide at the collar's top, at (0, +104), as on photo 05 (Lead · Design, 2026-12-22, no. 216). They run in two layers and end on a curve, uneven by depth. The sapphire bar goes: the tips end free on the curve, as on the lamp (Lead · Design, 2026-12-22, no. 217). Lit threads stand at 1/25 of their tips and add up (`mix-blend-mode: screen`); tips are at most 0.50, each at its own level. Put the mouth and the row at 1:1 beside the two crops of `05_fantasia_leland_12.jpg` that AGENTS.md names, on one sheet. The sheet shows a knot at half the tips' level, where v1r3 has 0.05.

## Left, in order

### 1. The fan, as a draft
Lane: none
Threads are space curves that turn toward the driver. The first solve (2026-12-22) ends on a level row; since the ruling of that day each tip needs its own height on the curve, so solve again. The first solve: a cubic from (0.29(k + 0.5), +104, -96) to (7 + 14k, -40, 0), arriving along z, with the handles that bend it least. The first thread leaves upright, the last 12 degrees above the level, the others evenly between. Result: tightest bend 73 px, lengths 194 to 734 px, tips reached after 49 to 184 ms, and in the middle of the fan an arc of 16 to 22 px seen from the front. Do not aim a thread straight at its tip: from the front it is then a straight spoke. One pair still crosses, 34 and 35, because each handle was searched alone; tie the handles to a smooth curve over k.
Done when: the draft passes every line under "You send it back when" in AGENTS.md, no thread loses more than 20% by `bend_loss`, none crosses its neighbour outside the mouth, and the unlit fan does not shimmer at 5x.
- Done: no

### 2. Board v1r4, everything on one sheet
Lane: Penpot
One round, so that R0 is asked once. It holds: rest, build-up, shift and limiter as AGENTS.md describes them; a gear "10" frame inside the dome's clear zone; the mouth, the collar and the 37 hexagons; the brake cue; the Porsche logo; and the 1200 x 540 compact layout over the GT-R at 1:1. The full row is 1,354 px wide and does not fit there: draw 28 threads a side at 20 px, 1,124 px.
Done when: the four pictures differ at 960x540 and in grey; nothing above 0.20 rests at idle; the pods and the ghost 888 are gone; RL1 to RL22 are answered; P1 is posted with its row in `POSTS.md`.
- Done: no

### 3. Glass study and R0
Lane: a build slot, the 3070, a review
Done when: an `OpticalGlass` render of the numeral magnified by the gear dome stands beside the board; Lead · Design has passed the round.
- Done: no

### 4. Swept tube and the recipe
Lane: a build slot
The tube does not depend on the board: write it while item 3 waits.
Done when: `geom::tube` is in the hero library with its test (SKILLS.md, Gaps); the recipe builds the cockpit fan and the compact fan from the same curve table as the code; `cargo test -p asset-forge` passes.
- Done: no

### 5. Plates, in one request to Asset check
Lane: the 3070, a review
The panorama that the chrome and the dome mirror comes first: it is this dash's one ComfyUI asset, and the cells of the collar's face get no texture (Lead · Design, 2026-12-22, no. 218). Then one Blender job for everything in SKILLS.md, both layouts together. What reads flat today: the chrome is a painted grey ring that mirrors nothing, the cells are flat dots, and the threads have no depth.
Done when: the panorama closes without a seam; beside the film's aluminium still and reference 05 at the same size you can name the light in the chrome and see threads in front of threads; FG1 to FG12 are answered; Asset check and Lead · Design say yes.
- Done: no

### 6. First build
Lane: a build slot, the 3070
Done when: `mod.rs` draws the board in all states and both layouts with no scaffold; tests hold the fibre numbers, the wave's arrival times and the rev states; the matrix row lists every field used; the direction check is posted.
- Done: no

### 7. Verify
Lane: the 3070, WSL goldens
Done when: orch-scrim agrees with the housing; the blind read, the flash audit on the wave and the held limiter, and the live bench pass; the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-liquid-glass has run the gate and the six-lead panel, each confirmed finding is fixed, and `MERGED FibreOpticCorona` is posted.
- Done: no

## While you wait

- Write `fan.rs`: the curve table, the polygon for N lit threads, the band between two equal lengths, the glint table, the fixed tip levels. Tests: length, tightest bend, `bend_loss` of 20% or less, no crossing, level spread of 2.5 or more.
- Write `revs.rs`: the lit count with hysteresis, shift, limiter, the leak on the kit's `limiter_held` (no timer of its own), `no_shift_cue`. Test it at limiters of 4,500, 7,000, 7,050, 8,700, 9,500, 12,000, 18,000 and above 20,000 rpm (RL15).
- Bring RESEARCH.md up to date: the turn toward the driver, the mouth, the curved tips without a bar, the panorama in place of the faceplate texture, and the middle pair in 0.2, 0.8, 4.7 and 4.8, and the section "Housing in the wheel delete", which it lacks.
- Lay out the FG1 sheet with its left half filled: ferrule crop, crown crop, `02-natural-aluminium-G04351.png`, all at one scale. Only our render is then missing.
- Measure on photo 05 how the threads bunch: threads per tuft and the gaps between tufts. It sets the recipe's sideways scatter, which must stay under a third of the pitch so that no thread crosses its neighbour.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Unit and offset of combined tyre slip, which would spread the G cell | a run in the real game | 2026-12-01 |

## Recovered branch checkpoint (historical)

Preserved for continuity. The instructions above include the later board and review work; old commands, dates, and reported completion below are historical, not new authorization or proof of a current pass. Verify against the current tree and live review evidence.

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0 and a new section 4.8; on PR 93 until it merges).
- Board: Penpot page `07 · FibreOpticCorona`, round 2, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); review parked under the pace rule. Assets: none, no pre-build kit; the recipe is an empty stub.
- Goldens: four scaffold goldens, which the real dash replaces.
- Thread, branch, pull request: none.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). View the lamp photos of entries 1 and 3 to 6 and confirm what each listing says; tie the fibre equations to Hecht and Senior (DGM10); read the SCHOTT faceplate page and patents US 6,487,351 and US 3,536,908. Add the five-golden notes (the `LiquidGlass` goldens first) and confirm the sibling check against `LumenEtch`.
- Done when: `RESEARCH.md` has the confirmed benchmark, textbook ties, golden notes and sibling check with sources.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\fibre_optic_corona\references\`; 31 corrections; 29 photos; the sibling table in section 0

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: `OpticalGlass`, the `liquid_glass` studio plate, `chrome_matcap` and `chrome_fresnel`, `VirtualLight`, `ShiftLights`, `TabularSpeed`, the blue-noise tile. Ask the coordinator for the two kit-code gaps: a fibre-optic section in `optics.md` with `optics.rs` functions and tests, and the fibre materials in `Dispersion`.
- Done when: the inventory is recorded and the kit request is sent.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0 (KPR1–5 yes); the kit request (a swept tube `geom::tube` in the hero library) is not yet sent)

### 3. Step 2: Penpot board
Page `07 · FibreOpticCorona` (drawn ahead on 2026-12-01; skeleton changed by RESEARCH.md section 0, "the slit lamp": the catalog's 210° arc round the gear was the skeleton four Liquid Glass dashes shared). A chrome collar low at X 1920 (r 64 at (0, +172)) feeds 96 PMMA fibres that fan left and right into a straight sapphire tip bar (1360 × 24 at y −52..−28, tip pitch 14), lit centre-out by rpm; the gear (cap 160) on a flat sapphire disc at (0, −166); speed at (−400, −166) (cells on a 100 px pitch); the 15-pod strip at the crown; the 37-cell faceplate as the collar's face. Four states and motion notes for the upshift wave along the bar, the limiter tips and the faceplate spread. Decide RESEARCH.md §9 (PMMA confirmed in section 0). Zone table in `mod.rs`; IDs in `README.md`; exports to `D:\FH6\dashes\fibre_optic_corona\boards\`.
- Done when: the board fits the 1440×560 envelope, keeps tip spacing at least 14 px, passes AHP11 and the board checks of `driver-glance-and-motion-audit`, and its IDs are in `README.md`.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 2; exports in `D:\FH6\dashes\fibre_optic_corona\boards\`. Left for the thread: the zone table in `mod.rs` (code step); the board fits the envelope with a 14 px tip pitch, but the driver-glance-and-motion-audit board checks wait for its review)
