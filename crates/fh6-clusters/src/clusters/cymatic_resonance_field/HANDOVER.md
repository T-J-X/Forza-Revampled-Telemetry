# CymaticResonanceField handover (in progress)

Penpot page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`): 8 state boards (cockpit and hood × 01–04). Draft PR: T-J-X/Forza-Revampled-Telemetry#57.

## Work log

- 2026-11-29, paused for usage staggering at about 20:48 UTC.
- **Done:**
  - research (RESEARCH.md §11–18);
  - board polished (Grabec-walk sand, additive grain light at the 20% cap, unlit forks outlined);
  - Blender recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`: plate, centre nut and tuning-fork sprite at 3 azimuths. It is not rendered yet and no GPU job has run. There is no ComfyUI texture, by KPR4.
  - First-build module:
    - `plate.rs`: free-plate modes and the rpm mapping with hysteresis;
    - `sand.rs`: deterministic Grabec walk, computed once per process;
    - `mod.rs`: plate, sand re-form and throw, tach ribbon, tines, readouts, logo.
- **Verified:** the code compiles (`cargo test --no-run`). 7 of 8 unit tests passed. The 8th, the mapping test, had a wrong hostile-input expectation; the test is now fixed but not re-run.
- **Next:**
  1. re-run `cargo test -p fh6-clusters --lib cymatic` and `cargo test -p asset-forge cymatic`;
  2. run `dash_gates` and update the `docs/TELEMETRY_USAGE_MATRIX.md` row from the observed inputs (expect `g_lat` and `shift_rpm` to be added);
  3. render the Blender assets on the local card under the `local` gpu-lock lane (`build --set cymatic_resonance_field`, no `--lane cloud`: Runpod is closed for good, TJX 2026-12-08: "we will do all modelling through comfyu ui and blender the same process as before on my local gpu as my funds ran out"; about 3 times slower than the cloud);
  4. `preview-export --cluster CymaticResonanceField`, then the direction check (CLUSTER_PROMPT step 5).
- Build rota: Group B (cargo at minutes :10–:19 and :40–:49 UTC), `CARGO_BUILD_JOBS=2`, target `E:\fh6-targets\cymatic_resonance_field`.
