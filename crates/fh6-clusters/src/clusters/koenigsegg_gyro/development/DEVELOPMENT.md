# KoenigseggGyro development source (inactive)

Preserves the original public PR #147 source and its review records at commit `0ef08da43fe590372568ecf8ccf2f9f2887f3f86`. Files in this development directory and `tools/asset-forge/src/recipes/koenigsegg_gyro/development/` are intentionally not registered as live modules, recipes, tests or assets. The existing scaffold remains active. Historic task and review records describe that original branch, not current release approval. Original runtime PNGs, goldens and handover pictures remain in the exact original branch/archival ref and have not been added to the active runtime here. ASSETS.record.md is the original ledger, not a current qualification.

## Required before activation

- The shared `Level::Recreation` gate was revoked on 2026-12-22. The static lacquer and metal must pass the current Normal gate (maximum linear luminance 0.35, 95th percentile at most 0.20, including pile, flat/still-face and banding checks). Do not use Print for the meter's lacquer or reinstate the retired gate. The three original meter PNGs recorded p95 0.254, 0.254, 0.250 and max 0.305, 0.305, 0.297; the metal-only p95 values were 0.193, 0.195, 0.195. An approved current-gate render/review is needed. Replace the three stale Recreation API references with Normal as part of future activation; retain the existing separate metal check and measured test assertions.
- On attempted integration G (`dee254e11dbdb72f99ec66ca29e8a15810fc0356`), the `binnacle::tests::who_goes_in_where_is_what_the_spec_says` fit gate rejected Skyline 2000 Turbo RS (full 0.782, compact 0.841) and GT-R R35 (full 0.447, compact 0.453). Reconcile actual measured fit geometry with the approved layout; do not weaken fit thresholds or tests. Original source code, research and measured evidence remain available here.
- Complete fresh current-main compilation, all tests, golden and visual review, and orchestrator/panel gates before registration.

Historical AGENTS/SKILLS/TASK documents in this inactive source archive are references only; canonical current project instructions and task gates retain precedence.
