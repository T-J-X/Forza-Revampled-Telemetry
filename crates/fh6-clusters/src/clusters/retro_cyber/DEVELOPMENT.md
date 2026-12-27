# RetroCyber: recovered development source

Source: PR #168, exact incoming commit `152d58d0cc7ad437db673e5d11db75cd868db66c`. This is a source transfer only; it does not activate this dashboard or certify its art, goldens, performance, or design. The active cluster and current recipe are unchanged.

Current TASK: original on-main build was rejected in design sign-off issue #102 (36 findings; no six-lead panel). R2.5 has R0 board approval and revised code/recipe, but that code was uncompiled in the recorded handoff and the v2 plates were rejected. Specialist correction and R2.6 board review must precede plate rerender; existing 0.54–0.60 ms results exceeded the 0.5 ms budget. Preserve active RetroCyber and its approved shared limiter behavior. Reconcile current kit APIs and verify issue #102 before activation.

Current [TASK.md](TASK.md) and review decisions remain authoritative. Do not interpret the earlier source as a completed deliverable. Artwork and alternative versions remain at the original source commit/PR and owner-maintained recovery reference; no rejected assets, output renders, or goldens were imported here.

## Continue development

- Cluster source and recipe stay separate in their respective `development/` directories. They are not registered as Rust modules, so this transfer does not change compiled/runtime behavior.
- After the intended art and design are reviewed, bring the relevant files into their original paths as one coherent revision, reconcile the current shared APIs, format, compile and run existing gates. Do not replace reviewed art or promote the draft recipe independently.
- Review the source commit and current TASK before promotion. Shared files from the original PR were deliberately excluded except the clearly labelled exact Eva geometry excerpts in development, never in shared runtime.

## Inactive moulding revision on 2026-12-27

Of the two transferred files, only the Asset Forge recipe has changed. Compare it with the same path at the signed baseline `7b2a3ed17bd0dea6d0adc4d1c1d36061eab7819e`. The cluster draft, both active modules, their registrations and all art remain unchanged.

- The body now sweeps `EdgeSpec::opening(10.0)` from the shared hero library around the existing A70 lens as a `Part::mesh`. The projected widths of the four finishes are about 5.0, 2.8, 1.0 and 1.2 local px. The 6 px shoulder fall and 1.6 px land rise follow step 4 of `film-grade-hardware`. The last flank uses the black wall material. The separate 5 px polished gunmetal lip retains roughness 0.20 and the same seat. The grained outer face and rolled edge split the remaining 6 px in cockpit and 2 px in hood equally.
- All stations use shared rays through the two rounded rectangles of the existing smooth union. Each chord is checked at a quarter, half and three quarters to catch cuts near the hood step. The mesh test samples 31 interior points to a 0.10 px limit in both views. The draft ledger now describes the stepped body. The light keys, 384 samples, 2× master scale, lens cut, luminance knee and computed phosphor are unchanged.
- In a disposable checkout only, substitute the draft recipe at its original path and run `cargo test --locked --offline -p asset-forge retro_cyber::tests`. Check `the_opening_has_four_measured_bands_and_a_raised_land` and `both_meshes_follow_every_station_and_meet_the_polished_lip` alongside the original tests. An ordinary workspace check omits this module. Keep the substitute outside the production tree. The tests cannot establish the appearance, glare or performance of the final asset.

## Original transfer preimages

The blob IDs below identify the incoming files before this revision. The recipe preimage has SHA-256 `ba9ba892ca4390c28fc6e93a4c9a0d064a48a461810925312f83b31a50805714`.

| Development location | Original source | Incoming Git blob |
|---|---|---|
| `crates/fh6-clusters/src/clusters/retro_cyber/development/mod.rs` | `crates/fh6-clusters/src/clusters/retro_cyber/mod.rs` | `4cbc04bdd4d19be9bd3042a04a1d76741eabcddf` |
| `tools/asset-forge/src/recipes/retro_cyber/development/mod.rs` | `tools/asset-forge/src/recipes/retro_cyber.rs` | `e741852eab3be60130ee2ed09f34c759d1581a10` |
