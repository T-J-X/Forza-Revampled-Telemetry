# DriftGlass: recovered development source

Source: PR #24, exact incoming commit `c156d1db6dd3c27c52c0e23a0dfc8ea715447efd`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active cluster and current recipe are unchanged.

Current TASK and incoming TASK: v3 drawing is superseded by v8 board; v8.3 and v8.4 passed board checks and branch documents v8.9 lettering, but the film-grade look tests and asset approval were outstanding. Branch instructions say to replace the v3 draw only after approved plates; runtime source is kept solely as a development reference. Compact layout is not activated and neither hardware nor goldens are included. Follow current board motion, one shared limiter cue, gap/kerb measurements and review gate; do not promote the old drawing as a finished dashboard.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the relevant files into their original paths as one coherent revision, reconcile the current shared APIs, format, compile and run existing gates. Do not replace reviewed art or promote the draft recipe independently.
- Review the source commit and current TASK before promotion. Shared files from the original PR were deliberately excluded except the clearly labelled exact Eva geometry excerpts in development, never in shared runtime.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Staged Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/drift_glass/development/drift.rs` | `crates/fh6-clusters/src/clusters/drift_glass/drift.rs` | `d80c8af349cd64956ac8cd130b67d5f68892f626` |
| `crates/fh6-clusters/src/clusters/drift_glass/development/geom.rs` | `crates/fh6-clusters/src/clusters/drift_glass/geom.rs` | `ce8f48f6df35c4df9ecd264db10338401ac66143` |
| `crates/fh6-clusters/src/clusters/drift_glass/development/hardware.rs` | `crates/fh6-clusters/src/clusters/drift_glass/hardware.rs` | `18cb21ce8ae2b1b0f50669cac39781d9ba167051` |
| `crates/fh6-clusters/src/clusters/drift_glass/development/kerb.rs` | `crates/fh6-clusters/src/clusters/drift_glass/kerb.rs` | `0cfab34ad4e25f2e6eee0fb3bfccc02482ce3aa0` |
| `crates/fh6-clusters/src/clusters/drift_glass/development/mod.rs` | `crates/fh6-clusters/src/clusters/drift_glass/mod.rs` | `bbb2c0ba5a16f06e1a9fe707704f20c09074ecc1` |
| `crates/fh6-clusters/src/clusters/drift_glass/development/motion.rs` | `crates/fh6-clusters/src/clusters/drift_glass/motion.rs` | `65e7c9f1f4853373dd814288c43b341a0e2f0ff0` |
| `crates/fh6-clusters/src/clusters/drift_glass/development/rev.rs` | `crates/fh6-clusters/src/clusters/drift_glass/rev.rs` | `78515bb501108ae19571b04e626e0bb23c16cc35` |
| `crates/fh6-clusters/src/clusters/drift_glass/development/smoke.rs` | `crates/fh6-clusters/src/clusters/drift_glass/smoke.rs` | `af618677ffe1518e504d23b8a682fc28e69268c1` |
| `tools/asset-forge/src/recipes/drift_glass/development/mod.rs` | `tools/asset-forge/src/recipes/drift_glass.rs` | `368b6ee3de3158dd8420cc18f7ffa4a8f23a9cd2` |
| `tools/asset-forge/src/recipes/drift_glass/development/car.rs` | `tools/asset-forge/src/recipes/drift_glass/car.rs` | `d2822ba448664bd58ba51624438316a73559f7e1` |
| `tools/asset-forge/src/recipes/drift_glass/development/glow.rs` | `tools/asset-forge/src/recipes/drift_glass/glow.rs` | `29720ac37b799b17a4a9f7057050e320d28e84c6` |
| `tools/asset-forge/src/recipes/drift_glass/development/look.rs` | `tools/asset-forge/src/recipes/drift_glass/look.rs` | `676241e8709ae3031bd403116684e4e2b8084020` |
