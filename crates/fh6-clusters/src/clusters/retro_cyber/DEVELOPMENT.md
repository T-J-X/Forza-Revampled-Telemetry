# RetroCyber: recovered development source

Source: PR #168, exact incoming commit `152d58d0cc7ad437db673e5d11db75cd868db66c`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active cluster and current recipe are unchanged.

Current TASK: original on-main build was rejected in design sign-off issue #102 (36 findings; no six-lead panel). R2.5 has R0 board approval and revised code/recipe, but that code was uncompiled in the recorded handoff and the v2 plates were rejected. Specialist correction and R2.6 board review must precede plate rerender; existing 0.54–0.60 ms results exceeded the 0.5 ms budget. Preserve active RetroCyber and its approved shared limiter behavior. Reconcile current kit APIs and verify issue #102 before activation.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the relevant files into their original paths as one coherent revision, reconcile the current shared APIs, format, compile and run existing gates. Do not replace reviewed art or promote the draft recipe independently.
- Review the source commit and current TASK before promotion. Shared files from the original PR were deliberately excluded except the clearly labelled exact Eva geometry excerpts in development, never in shared runtime.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Staged Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/retro_cyber/development/mod.rs` | `crates/fh6-clusters/src/clusters/retro_cyber/mod.rs` | `4cbc04bdd4d19be9bd3042a04a1d76741eabcddf` |
| `tools/asset-forge/src/recipes/retro_cyber/development/mod.rs` | `tools/asset-forge/src/recipes/retro_cyber.rs` | `e741852eab3be60130ee2ed09f34c759d1581a10` |
