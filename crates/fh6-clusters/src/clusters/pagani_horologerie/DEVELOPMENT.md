# PaganiHorologerie: recovered development source

Source: PR #134, exact incoming commit `321affe4a897bbf9d9bb7ef600f4416b33721550`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active scaffold and current recipe are unchanged.

Board v4.0 R0 is recorded in current TASK; needle/porthole and compact review still owed. Plate v6.1 was BACK from both Asset check and Lead Design; v7 look test was queued, no final master. Incoming source describes the WIP build and recipe, not a qualified dashboard. #134 includes inherited Bugatti changes; none are imported.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the files below into their original paths as one coherent revision, reconcile any current shared APIs, format, compile and run existing gates. Do not combine the older and newer plate sets or promote the draft recipe independently.
- Review the source commit and current TASK before any promotion. Shared files from the original PR were deliberately excluded.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/draw.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/draw.rs` | `d4eead9034a8be44066a1eed4a419e235ca2a71a` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/drum.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/drum.rs` | `8598ca9f547f4a5f7ceb0f2f14942cbf2d66283b` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/geom.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/geom.rs` | `c1a8c8f89c9ab89b1e13c5349fa313a1082ac3e0` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/hardware.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/hardware.rs` | `ec0544fdfecb0ef7fbebde2edc6ae80ec8358cf9` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/mod.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/mod.rs` | `cb642a75c73ee2311f6d076e34a55f229d30ca93` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/needles.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/needles.rs` | `e6b13fd06849711944d326ed9441c896e63d5335` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/numerals.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/numerals.rs` | `2d7765fac9c7af84e3e004ad42458da5f5d4df3f` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/porthole.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/porthole.rs` | `515f3e2d8efc24c78384e007ed33ce55582092f4` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/readout.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/readout.rs` | `292174e59a6114a5b05703196d6a4431d66b28d6` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/scale.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/scale.rs` | `c0c975a1c043d9542df41d4400440f8671d09195` |
| `crates/fh6-clusters/src/clusters/pagani_horologerie/development/stages.rs` | `crates/fh6-clusters/src/clusters/pagani_horologerie/stages.rs` | `120afe14a9afc16110ad46a2c400a376c3250737` |
| `tools/asset-forge/src/recipes/pagani_horologerie/development/mod.rs` | `tools/asset-forge/src/recipes/pagani_horologerie.rs` | `449cd074332c84abc04ef2bff7e25d4063f0da41` |
| `tools/asset-forge/src/recipes/pagani_horologerie/development/shape.rs` | `tools/asset-forge/src/recipes/pagani_horologerie/shape.rs` | `7c88f828854ee9ce8dea67301849a9addeb720c4` |
