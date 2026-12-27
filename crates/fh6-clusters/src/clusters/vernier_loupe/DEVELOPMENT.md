# VernierLoupe: recovered development source

Source: PR #55, exact incoming commit `ff0b7a3c5f19c3185c57807112eab6572bf779bb`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active cluster and current recipe are unchanged.

Current TASK: six-lead panel returned no with 62 confirmed findings; issue #107 stays open. Previously accepted bench plates and studio map were withdrawn on 22 December because of the seam defect; earlier limiter implementation does not meet current strobe rules. Current board/optic corrections, reviewer and Asset check precede activation. The original PR also changed shared renderer, shader, preview and optics paths; those were deliberately excluded. Reconcile with current shared glass implementation rather than bringing old global code back.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the relevant files into their original paths as one coherent revision, reconcile the current shared APIs, format, compile and run existing gates. Do not replace reviewed art or promote the draft recipe independently.
- Review the source commit and current TASK before promotion. Shared files from the original PR were deliberately excluded except the clearly labelled exact Eva geometry excerpts in development, never in shared runtime.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Staged Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/vernier_loupe/development/mod.rs` | `crates/fh6-clusters/src/clusters/vernier_loupe/mod.rs` | `fc30b0f938581d0f555e409bcdd08658f5f0dbec` |
| `crates/fh6-clusters/src/clusters/vernier_loupe/development/tests.rs` | `crates/fh6-clusters/src/clusters/vernier_loupe/tests.rs` | `6d63ac24e67ee0e3c42153b067c940ca9fa69309` |
| `tools/asset-forge/src/recipes/vernier_loupe/development/mod.rs` | `tools/asset-forge/src/recipes/vernier_loupe.rs` | `ecc77b931726b50c87bd50d7453abac7129a9826` |
