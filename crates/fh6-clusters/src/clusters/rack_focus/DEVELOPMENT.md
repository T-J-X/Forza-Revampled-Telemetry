# RackFocus: recovered development source

Source: PR #174, exact incoming commit `e1f9163f01ec5d39132bc353042dfdcfc6af3f29`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active scaffold and current recipe are unchanged.

Current TASK records v1 plate acceptance before latest film bar, replaced by v2; board r7 is still draft and no R0 request exists. Incoming recipe uses independently added relief material support; shared bpy.rs is not changed by this extraction. Current category recipe and art stay unchanged.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the files below into their original paths as one coherent revision, reconcile any current shared APIs, format, compile and run existing gates. Do not combine the older and newer plate sets or promote the draft recipe independently.
- Review the source commit and current TASK before any promotion. Shared files from the original PR were deliberately excluded.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/rack_focus/development/art.rs` | `crates/fh6-clusters/src/clusters/rack_focus/art.rs` | `0615328fb73632b5ff39b6bd9132dff90349ef20` |
| `crates/fh6-clusters/src/clusters/rack_focus/development/barrel.rs` | `crates/fh6-clusters/src/clusters/rack_focus/barrel.rs` | `a66a1ce5074e7f9b11e4f8c8047fcdfcdd198c35` |
| `crates/fh6-clusters/src/clusters/rack_focus/development/face.rs` | `crates/fh6-clusters/src/clusters/rack_focus/face.rs` | `ddf04089082d86edb4312e24bcbed04adb246f10` |
| `crates/fh6-clusters/src/clusters/rack_focus/development/geom.rs` | `crates/fh6-clusters/src/clusters/rack_focus/geom.rs` | `23d6c5dde892d1ee814461a80217a499346ac6ad` |
| `crates/fh6-clusters/src/clusters/rack_focus/development/mod.rs` | `crates/fh6-clusters/src/clusters/rack_focus/mod.rs` | `3353cc28b45e360d2d9be347659984144067e948` |
| `crates/fh6-clusters/src/clusters/rack_focus/development/rack.rs` | `crates/fh6-clusters/src/clusters/rack_focus/rack.rs` | `53aac1d08695d0c625b315d98b6710a77fc15947` |
| `crates/fh6-clusters/src/clusters/rack_focus/development/revs.rs` | `crates/fh6-clusters/src/clusters/rack_focus/revs.rs` | `8564be57c92ba5d5c2c427aa87b4c76fe780bf99` |
| `crates/fh6-clusters/src/clusters/rack_focus/development/tiles.rs` | `crates/fh6-clusters/src/clusters/rack_focus/tiles.rs` | `9af2f357000ac04c81e12361cf5053bc04e4dd21` |
| `tools/asset-forge/src/recipes/rack_focus/development/mod.rs` | `tools/asset-forge/src/recipes/rack_focus.rs` | `cc201cf33dd4eaa309f6967b512b6cbc591813ab` |
| `tools/asset-forge/src/recipes/rack_focus/development/plate.rs` | `tools/asset-forge/src/recipes/rack_focus/plate.rs` | `07524e8f5df0144bf512a9f9256002d8b57f5e3e` |
| `tools/asset-forge/src/recipes/rack_focus/development/stone.rs` | `tools/asset-forge/src/recipes/rack_focus/stone.rs` | `1202bcd60d7351ce61e44e33ec8302705b6ab0c6` |
| `tools/asset-forge/src/recipes/rack_focus/development/studio.rs` | `tools/asset-forge/src/recipes/rack_focus/studio.rs` | `e93946ff8790259f4bc2adc6b0d986fcf5adbb81` |
