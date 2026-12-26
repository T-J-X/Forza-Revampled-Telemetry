# RattrapanteSector: recovered development source

Source: PR #143, exact incoming commit `08a1e9c2f9e0ac55306b09662e5abdaf7e9fb58a`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active scaffold and current recipe are unchanged.

Current TASK says plate v1.4 was BACK and v2 contains unapproved appearance changes; code v2 is WIP, older GPU cost exceeded budget, no goldens. Shared housing, binnacle, SCRIM_FIT and global gpu-lock changes are not imported.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the files below into their original paths as one coherent revision, reconcile any current shared APIs, format, compile and run existing gates. Do not combine the older and newer plate sets or promote the draft recipe independently.
- Review the source commit and current TASK before any promotion. Shared files from the original PR were deliberately excluded.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/rattrapante_sector/development/art.rs` | `crates/fh6-clusters/src/clusters/rattrapante_sector/art.rs` | `52778315d3a269dd0ab1623f555c71cfe3891c5a` |
| `crates/fh6-clusters/src/clusters/rattrapante_sector/development/catchup.rs` | `crates/fh6-clusters/src/clusters/rattrapante_sector/catchup.rs` | `8cdff062c92b040e135845b77f36d7f3853767ea` |
| `crates/fh6-clusters/src/clusters/rattrapante_sector/development/geom.rs` | `crates/fh6-clusters/src/clusters/rattrapante_sector/geom.rs` | `7bd835d9f0a585508252a000216ce445901eb376` |
| `crates/fh6-clusters/src/clusters/rattrapante_sector/development/lights.rs` | `crates/fh6-clusters/src/clusters/rattrapante_sector/lights.rs` | `da860a2439bfdd7a37f3f7808fb1fa9bd33df3ae` |
| `crates/fh6-clusters/src/clusters/rattrapante_sector/development/mod.rs` | `crates/fh6-clusters/src/clusters/rattrapante_sector/mod.rs` | `474bd02b8c6e8c45783fac4241e27d961f7f2506` |
| `crates/fh6-clusters/src/clusters/rattrapante_sector/development/motion.rs` | `crates/fh6-clusters/src/clusters/rattrapante_sector/motion.rs` | `dc16c2b2f5fd070429b67bc8aba5b455a3e4e358` |
| `crates/fh6-clusters/src/clusters/rattrapante_sector/development/tiles.rs` | `crates/fh6-clusters/src/clusters/rattrapante_sector/tiles.rs` | `abe185a437f5af3eef9c1c49f2a76ef9927d2084` |
| `tools/asset-forge/src/recipes/rattrapante_sector/development/mod.rs` | `tools/asset-forge/src/recipes/rattrapante_sector.rs` | `33984b155551b5f269dc2041e59c04871c045205` |
| `tools/asset-forge/src/recipes/rattrapante_sector/development/metals.rs` | `tools/asset-forge/src/recipes/rattrapante_sector/metals.rs` | `72e6d512c9444ab22fe3ced8cd0be70b239cc214` |
| `tools/asset-forge/src/recipes/rattrapante_sector/development/parts.rs` | `tools/asset-forge/src/recipes/rattrapante_sector/parts.rs` | `0c27bbf5ef78fbc0662d0549ea2d2c4d50b011e6` |
| `tools/asset-forge/src/recipes/rattrapante_sector/development/ply.rs` | `tools/asset-forge/src/recipes/rattrapante_sector/ply.rs` | `938d3ee3544bc4b5244de071e08672c37d220135` |
| `tools/asset-forge/src/recipes/rattrapante_sector/development/scene.rs` | `tools/asset-forge/src/recipes/rattrapante_sector/scene.rs` | `4bd549c740f2bc1e5da599c7c474e34a8a45be72` |
| `tools/asset-forge/src/recipes/rattrapante_sector/development/shape.rs` | `tools/asset-forge/src/recipes/rattrapante_sector/shape.rs` | `b974c8e6eb11e939438a8f6da0e701d56b3ff210` |
