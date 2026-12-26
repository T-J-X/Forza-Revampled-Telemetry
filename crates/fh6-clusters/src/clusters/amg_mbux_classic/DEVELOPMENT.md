# AmgMbuxClassic: recovered development source

Source: PR #145, exact incoming commit `410a7efbc70b143674f54c1e6081576e89da85ce`. This is a development source transfer, not a visual sign-off or active dashboard installation. Current [TASK.md](TASK.md) remains authoritative.

Board v3.5 has recorded R0; plates v3 rims were sent back, v4 look test/build is pending, and build 2 was not compiled. The branch also changes shared housing/fit and old goldens; these are NOT carried into the active tree. Current default-off housing policy is preserved. No prior asset approval is implied by the source transfer.

- The exact own cluster and recipe source is below in each canonical development folder, not registered as a Rust module. Existing active scaffold, recipe, global tests, Face light list, shared trip/limiter code and goldens are unchanged.
- Follow the current task: complete v4 plate look/Asset check and design review, reconcile the default-off housing and active shared APIs, compile and run existing checks, then qualify the visual and runtime result. Keep source and assets from the same approved revision together.
- Original asset and alternative revisions remain at the exact original PR/commit and owner archive. No rejected plates, screenshots, goldens or unrelated inherited code were imported.

| Staged path | Original path | Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/amg_mbux_classic/development/draw.rs` | `crates/fh6-clusters/src/clusters/amg_mbux_classic/draw.rs` | `c672a03e4d98b4b63c1139b8ed670e927f0e9fb1` |
| `crates/fh6-clusters/src/clusters/amg_mbux_classic/development/geom.rs` | `crates/fh6-clusters/src/clusters/amg_mbux_classic/geom.rs` | `b161a729fb01ec39d15a16c16b7abd4a46167b0c` |
| `crates/fh6-clusters/src/clusters/amg_mbux_classic/development/hands.rs` | `crates/fh6-clusters/src/clusters/amg_mbux_classic/hands.rs` | `a2039c6177b7af744ce53ad9772870478e875eb0` |
| `crates/fh6-clusters/src/clusters/amg_mbux_classic/development/lights.rs` | `crates/fh6-clusters/src/clusters/amg_mbux_classic/lights.rs` | `558f0d9803210e09beb4339c4802a20b8751c554` |
| `crates/fh6-clusters/src/clusters/amg_mbux_classic/development/mod.rs` | `crates/fh6-clusters/src/clusters/amg_mbux_classic/mod.rs` | `971a78993712e2c3e626a856d4b2fc9a29dce960` |
| `crates/fh6-clusters/src/clusters/amg_mbux_classic/development/page.rs` | `crates/fh6-clusters/src/clusters/amg_mbux_classic/page.rs` | `e135b638f46f47bad4fb05fe49c8f198aa8fecb0` |
| `crates/fh6-clusters/src/clusters/amg_mbux_classic/development/plates.rs` | `crates/fh6-clusters/src/clusters/amg_mbux_classic/plates.rs` | `87cf71d36310c5a5f73920f6e0a571f868a0f978` |
| `tools/asset-forge/src/recipes/amg_mbux_classic/development/mod.rs` | `tools/asset-forge/src/recipes/amg_mbux_classic.rs` | `37fcde17292cbb5c15fa94fedf5266d88ec87417` |
| `tools/asset-forge/src/recipes/amg_mbux_classic/development/scene.rs` | `tools/asset-forge/src/recipes/amg_mbux_classic/scene.rs` | `3b8144301a854e675cd4904027dedbca209ec21b` |
| `tools/asset-forge/src/recipes/amg_mbux_classic/development/shape.rs` | `tools/asset-forge/src/recipes/amg_mbux_classic/shape.rs` | `cba11fd5378afdd7a5e93cea269f0d2743a5c42c` |
