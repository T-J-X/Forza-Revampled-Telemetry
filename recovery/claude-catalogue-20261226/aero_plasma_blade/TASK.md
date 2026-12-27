# AeroPlasmaBlade: task

## Now

- Stage: board
- On `main` (`aa0fb3a2`, 2026-12-22): the scaffold, the research and the board ids; the folder last changed on 2026-12-09. No branch, no pull request, no chat of its own. No masters and no code.
- Board r3 (2026-12-09) passed Lead · Design on the S-curved edge (replaced since, item 1), the pods' weight and daylight (gear 19.7:1, speed 16.9:1, MPH 2.6:1). The glass got "partly": it reads as a tinted panel.
- That review did not check the rev-limiter rules, and r3 shows no logo, no name and no shift state. Measured on 2026-12-22, its glow also lies outside the edge, and its spirals lie flat at the tips. So one more board round comes before the plates, although the start brief says to go on to plates.
- Settled by Lead · Design on 2026-12-22, 07:40 UTC: the windward side breaks up in a slide; the fill runs from the tips to the apex; the pods go and the chevron strobes ([AGENTS.md](AGENTS.md), "The rev limiter").
- In the queue since 2026-12-16 08:21 UTC (`D:\FH6\orchestrators\START-QUEUE.md`). Queued dashes start one at a time, after every chat that exists has had its turn, and only with 5 GB of memory and 60 GB of `C:` free (`D:\FH6\orchestrators\BRIEFING.md`, 2026-12-22).
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- The tile step of asset-forge is mended on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first, then ComfyUI tiles and panoramas may run again. Here that is `dbd_filament_band_luma`.
- These pages were rewritten on 2026-12-21 from `main` at `9cdcf267`; the specialist's part came on 2026-12-22. The old ones are in `D:\FH6\dashes\aero_plasma_blade\archive\pages_2026-12-21\`.

## Next action

On Penpot page `07 · AeroPlasmaBlade`, copy the r3 boards to r4. Redraw both leading edges, with the curve in the nose and the rest straight (item 1). Take the 16 pods away, let fill and numerals run from the tips to the apex, turn the glow to the inner side, cut each edge into 20 pads, stand the coils up at 510 px, and draw the four rev states of [AGENTS.md](AGENTS.md) on the edges and the chevron. Proof: the four states side by side at 960 x 540, told apart without colour.

## Left, in order

### 1. Board r4: every open point on one sheet
Lane: Penpot, the 3070, a review
- The revs in the wing: rest, build-up, shift and limiter, the limiter lit and dark. Mark where the red zone starts (`shift_rpm`) and ends (`limiter_rpm`).
- The Porsche logo or the name TJX in a zone of its own, readable at 1:1.
- The corrections of "Who you are" in [AGENTS.md](AGENTS.md), and each tick square to its own piece of the new edge: r3 keeps them all at 66 degrees, also where its curve needs 84.
- An early render of wing, film, pads and fuselage: one Blender scene at screen size with one light, beside reference 07 and `03-black-titanium-G04621.png` of the film bar.
- The new leading edge, in place of r3's S-curve: the curve goes into the nose and the rest runs straight, as on the F-16XL of photo 19 (`ref_19_f16xl_top_down.jpg`). The scale reads better on it too (Lead · Design, 2026-12-22, no. 237). Take from the photo how much of the edge curves.
- The windward side dashed in the slide state. Name references 07 and 08d as the photos the electrode copies: a part that copies a named photo may use the brighter levels of a recreation once R0 says yes, an invented one keeps 0.20 and 0.35 (general answer A of the same ruling file).

Start `POSTS.md` in the dash's folder on `D:`.
Done when: Lead · Design passes R0 with the new edge, and the lit and dark limiter frames differ in a box of at most 42 px.
- Done: no

### 2. Plates: one texture, one scene, one request
Lane: the 3070, a review
First `dbd_filament_band_luma`, then the parts of the Blender plan in one scene at twice the size, with three light keys. Both go to Asset check in one row, with the FG answers.
Done when: Asset check says PASS on each master, the beads beside reference 08d and the pads and film beside reference 07, and Lead · Design says yes at 1:1 to the material of wing, fuselage and electrode.
- Done: no

### 3. The module without a picture
Lane: none
It runs beside step 2: wing geometry, rev steps, limiter states, the coil's formula, the slip angle and the movers, in files with no `Painter`, with their tests. On a branch named `claude/dash-aero-plasma-blade`, GitHub runs the tests at each push (`D:\FH6\orchestrators\BUILDS-ON-GITHUB.md`), so no build slot is needed.
Done when: `cargo test -p fh6-clusters aero_plasma_blade` passes with the values of RESEARCH.md 4 and 11.1, at 60, 120 and 144 Hz, and with cars that rev to 4,500 and 12,000 rpm.
- Done: no

### 4. First build
Lane: the 3070, a review
Replace the scaffold: wing glass, pads, discharge, gear, speed, logo zone, flow lines, coils, and every row of the motion plan or its reason for leaving it out. Measure the GPU cost of the glass on its own first.
Done when: the direction check is answered over a bright sky and over black, and the render matches board r4.
- Done: no

### 5. Verify
Lane: the 3070, a build slot, WSL goldens
Done when: the flash audit passes on the held limiter, static parts are inside the caps, the live bench is inside the budget active, parked and dimmed, the telemetry matrix row is updated, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Name the departures: the 17.55 degree view, the glass skin, leading-edge vortices, boost on the glow's width, no droop of the tips. Ask the coordinator to correct the catalog's maths row, which still says "a streak".
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED AeroPlasmaBlade` is posted.
- Done: no

## While you wait

- Write the recipe in `tools/asset-forge/src/recipes/aero_plasma_blade.rs`: 40 pads along the new edge, the film, the covered strip, the fuselage and the polyimide material. It renders when the lane is free.
- Write the files and tests of step 3. First values: 17.55 degrees, coil centre (1920 ± 510, 1804). Compute the length of an edge and the aspect ratio from the edge of r4: 942.8 px a side was r3's S-curve, and 2.80083 holds only if the new curve adds no area either.
- Make the FG1 sheet: reference 07 unlit and lit, reference 08d and the black titanium still, all at one scale, with the place for our crop left empty.
- Read the [paper on a 75 degree delta wing with plasma strips on its leading edges](https://ira.lib.polyu.edu.hk/bitstream/10397/106585/1/Wen_Leading_Edge_Vortex.pdf): both our benchmarks on one model. Measure the coil's height, width and place on its smoke sections.
- Make a bright-sky picture for `preview-export --backdrop`, so that every render is judged over sky and over black.
- Correct `RESEARCH.md` and add a `HISTORY.md` entry: 17.55 degrees, the new edge in place of r3's S-curve, the coil's place and incidence, reference 17, the windward side, the fill from the tips.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The dash has a hood view only, and TJX drives in the cockpit view. The shared rules also ask each dash that ships for one compact 1200 x 540 layout. Does it get a cockpit layout? | TJX | 2026-12-21 |
