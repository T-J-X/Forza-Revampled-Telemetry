# Lead · Design stage 4: StarSailOrigami film crinkle v3c (2026-12-16)
Request: reviewers\requests\20261216-1238_StarSailOrigami_plate_stage4.md (Asset check condition met). POSTS.md row present. Findings and yes/no only.

**Verdict: BACK.** At 1:1, the facet reads as cracked plaster or dried mud, not as crinkled aluminised film.

- Q1, does it read as crinkled aluminised film: **no.**
  - **Black crack lines.** Thin, hard lines 1–3 px wide, near black, run across the master and the facet crops. They are cell edges where the height steps, so the slope there is huge and n·l goes to 0. Film creases are folds: a lit side and a shadowed side next to each other, a few px wide, never a black line.
  - **Dashed, aliased edges.** The master crop shows dotted white and grey lines along the polygon edges (for example the long arcs at the left and bottom right). That is stair-stepping in the height field, not a material feature.
  - **The small bumps are isotropic** and evenly spread, which reads as stucco. Crinkled polyimide (IKAROS, RESEARCH 8) has larger, nearly flat planes between creases, and the creases run in directions (fold lines and radial wrinkles from the tension points), not a uniform cell fill.
  - The 2x2 repeat check is acceptable, given the per-facet golden-ratio offsets.
- Q2, is ±30% the right strength: **no, it is too strong as diffuse.** Aluminised film shows its crinkle mostly through **specular**: bright creases where a fold catches the key, over a broad, soft diffuse. Take the diffuse multiply to about **±12–15%** (sd near 0.07–0.08 over a mean of 0.55), and put the life in a narrow highlight on the crease ridges that face the rest light. Those highlights stay ≤0.35 linear through a knee, and the static p95 stays ≤0.20 on the dash render.
- **For v4:**
  1. Make the height continuous: no step edges, and crease profiles as soft V or ridge shapes. Anti-alias the creases, or build at 2x and downsample, so no dashed lines remain.
  2. Use fewer, longer, directional creases (folds and radial wrinkles) with near-flat facets between them, each facet tens of px across on screen.
  3. Shade with a gentle diffuse plus a specular crease lobe, as above.
  4. Post a 1:1 crop of the dash render (render 2) beside the IKAROS reference. Re-submit through Asset check first if the recipe changes beyond the shading.
