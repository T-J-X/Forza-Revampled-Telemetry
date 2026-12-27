# HakosukaS20: recovered development source

Source: PR #173, exact incoming commit `d632c24113775f07f08b39534351cdef7ab262ef`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active scaffold and current recipe are unchanged.

Branch explicitly asks not to merge its 39 inherited files; this extracts only its own source. r5 passed R0 but r6 precedes new plates, the old PVC grains fail tile-vet and r5 parts have no Asset check row. No inherited source, art or fonts imported.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the files below into their original paths as one coherent revision, reconcile any current shared APIs, format, compile and run existing gates. Do not combine the older and newer plate sets or promote the draft recipe independently.
- Review the source commit and current TASK before any promotion. Shared files from the original PR were deliberately excluded.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/counter.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/counter.rs` | `4672d2ee9483bc70c81eb7c16570e2c3c73681f7` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/drawn.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/drawn.rs` | `d6c548ad4408abb91b76b0c5385bf5cfb6642d24` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/drum.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/drum.rs` | `3c4e653df9aead70e25ef0331382763136e9a793` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/lamps.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/lamps.rs` | `03cd46950a82669150de18adb5db6b784ee04920` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/lights.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/lights.rs` | `0e40b0982755696a3bea48e86b0142e60d6ae8c8` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/mod.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/mod.rs` | `35b1f4878f01bf45fbb482dbe3b399add950bfc6` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/needles.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/needles.rs` | `b4ab1b2d28ac448b9330b144841ecdb3a64fdae9` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/print.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/print.rs` | `ef7ce49a3f6cd41d08b8dc6e14e4c0c81b61c6de` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/scale.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/scale.rs` | `29f9b39aeb14f10d55373a1a0fde1b0437bc9643` |
| `crates/fh6-clusters/src/clusters/hakosuka_s20/development/wheels.rs` | `crates/fh6-clusters/src/clusters/hakosuka_s20/wheels.rs` | `ba76b48b289fb7070a3f338460e2d83ea3dcf0c3` |
| `tools/asset-forge/src/recipes/hakosuka_s20/development/mod.rs` | `tools/asset-forge/src/recipes/hakosuka_s20.rs` | `212d800d4621e305e964bd9fbc138d410db85f3f` |
| `tools/asset-forge/src/recipes/hakosuka_s20/development/font.rs` | `tools/asset-forge/src/recipes/hakosuka_s20/font.rs` | `12b021df5ca8a2a63af0360f9a54c9c480e5226f` |
| `tools/asset-forge/src/recipes/hakosuka_s20/development/grain.rs` | `tools/asset-forge/src/recipes/hakosuka_s20/grain.rs` | `e4a173270274901e82d5bb66c90f1a7d03bf67c3` |
| `tools/asset-forge/src/recipes/hakosuka_s20/development/print.rs` | `tools/asset-forge/src/recipes/hakosuka_s20/print.rs` | `5e530353f4f74423f9c73d6503e478b2326ead81` |
| `tools/asset-forge/src/recipes/hakosuka_s20/development/scene.rs` | `tools/asset-forge/src/recipes/hakosuka_s20/scene.rs` | `a3af6fb71e4f7840ad58f29cb021cf562d0f5302` |

Compatibility note: the staged `development/drawn.rs` uses the current shared placement helper instead of the old direct layout constructor. Original exact blob `d6c548ad4408abb91b76b0c5385bf5cfb6642d24` remains at the source PR commit; staged compatibility blob `c59425780ced33040a4f562b137c7dcaa8778d3c`. No runtime registration or visual qualification changed.
