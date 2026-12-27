# GlyphDotMatrix: recovered development source

Source: PR #163, exact incoming commit `4fb1110039c543f0a5fd9493bde7e81fce2be491`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active scaffold and current recipe are unchanged.

Current TASK records board r7 in code, but nine local files were uncommitted and r8 visible changes are pending. No Asset check row exists. Incoming branch competes with existing category assets and recipe; current active assets/recipe stay unchanged and branch alternative remains separate.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the files below into their original paths as one coherent revision, reconcile any current shared APIs, format, compile and run existing gates. Do not combine the older and newer plate sets or promote the draft recipe independently.
- Review the source commit and current TASK before any promotion. Shared files from the original PR were deliberately excluded.

## Exact source map

| Staged source (repo relative) | Original source (repo relative) | Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/glyph_dot_matrix/development/dyno.rs` | `crates/fh6-clusters/src/clusters/glyph_dot_matrix/dyno.rs` | `655ccbe6671a33f6e4818694e1da08f8a028df53` |
| `crates/fh6-clusters/src/clusters/glyph_dot_matrix/development/geom.rs` | `crates/fh6-clusters/src/clusters/glyph_dot_matrix/geom.rs` | `f291ebcdffeb92b7cdcb07a76a73446c83773568` |
| `crates/fh6-clusters/src/clusters/glyph_dot_matrix/development/glyphs.rs` | `crates/fh6-clusters/src/clusters/glyph_dot_matrix/glyphs.rs` | `a56608f2f755c002f9ebd3446c15972b73c6ce8b` |
| `crates/fh6-clusters/src/clusters/glyph_dot_matrix/development/hardware.rs` | `crates/fh6-clusters/src/clusters/glyph_dot_matrix/hardware.rs` | `a53e8e787556207a13935f2ada1047d9e0ee5d8d` |
| `crates/fh6-clusters/src/clusters/glyph_dot_matrix/development/mod.rs` | `crates/fh6-clusters/src/clusters/glyph_dot_matrix/mod.rs` | `67d14b83dc5fc060e0b4e976e0126b6fe3e8fda0` |
| `crates/fh6-clusters/src/clusters/glyph_dot_matrix/development/tests.rs` | `crates/fh6-clusters/src/clusters/glyph_dot_matrix/tests.rs` | `2d715f2b081b597bece4c5e8eee5344f6b4132ba` |
| `tools/asset-forge/src/recipes/glyph_dot_matrix/development/mod.rs` | `tools/asset-forge/src/recipes/glyph_dot_matrix.rs` | `062dba44af911b0dd045de1ccedc9a81438602f0` |
