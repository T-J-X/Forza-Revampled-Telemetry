# EvaBioSync: recovered development source

Source: PR #150, exact incoming commit `603302e8474785e58cafe1b448f8902ebb08aca2`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active cluster and current recipe are unchanged.

Current TASK: r3 board passed, but render 1 failed (seam, relief, overbright/clipped foil, gel and lip); do not run committed render 2. Lead · Design removed the fourteen round lamps and gave the limiter to the innermost wing cells, so r4 board precedes new plates. The incoming runtime scaffold is already byte-identical on main and omitted. The isolated hex geometry and tests are exact excerpts of the shared hero library at the source commit; they are not standalone modules and are not compiled or registered. Reconcile the reusable geometry into the current library only after explicit review and tests; do not activate the old recipe.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the relevant files into their original paths as one coherent revision, reconcile the current shared APIs, format, compile and run existing gates. Do not replace reviewed art or promote the draft recipe independently.
- Review the source commit and current TASK before promotion. Shared files from the original PR were deliberately excluded except the clearly labelled exact Eva geometry excerpts in development, never in shared runtime.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Staged Git blob |
|---|---|---|
| `tools/asset-forge/src/recipes/eva_bio_sync/development/mod.rs` | `tools/asset-forge/src/recipes/eva_bio_sync.rs` | `783a138991eadb42471afcbfe5fccd6d377e3607` |
| `tools/asset-forge/src/recipes/eva_bio_sync/development/hex_geometry.rs` | `tools/asset-forge/src/hero/geom.rs` lines 536–622 (original blob `6840e83d021bb789763e298ed14d0bb8888c4998`) | `a0b433190ce256322619d8d34aee2c31191d207b` |
| `tools/asset-forge/src/recipes/eva_bio_sync/development/hex_geometry_tests.rs` | `tools/asset-forge/src/hero/geom.rs` lines 627–673 (original blob `6840e83d021bb789763e298ed14d0bb8888c4998`) | `f14ff13055f9b7ba2c36a4d274dd89bfa0a31ee6` |

The two geometry excerpts preserve the exact source line contents, with only trailing blank lines trimmed for repository whitespace checks. Original source blob remains linked above.
