# AmgOneF1 handover

Thread `Build AmgOneF1 dash`, branch `claude/dash-amg_one_f1`, draft PR #56. Not finished: the dash is not reviewed and must not merge yet.

## Work log

### 2026-11-29, paused at 20:21 UTC for usage staggering (coordinator: "stagger them")

Done:
- Step 1 research, five-golden inspection, reuse gate KPR1–KPR5 (`RESEARCH.md`, commit `09c0f3a`).
- Assets: `tools/asset-forge/src/recipes/amg_one_f1.rs` builds the yoke's carbon top bar with 12 domed LED lenses in black cups and alcantara shoulders (ComfyUI alcantara tile, then Blender at 3 key azimuths, on the cloud lane). The runtime files `assets/clusters/amg_one_f1/wheel_bar_{0,1,2}.png` and `ASSETS.md` are committed; the 4K masters are in the Drive folder `amg_one_f1/`. Recipe tests pass (4).
- The first Rust build (zones right, look flat grey) was rendered and **rejected by TJX**: "okay this looks nothing like the real life version".
- Penpot board v3 (page `07 · AmgOneF1`, board `AmgOneF1 · v3 real screen · 02 mid cruise`, id `93a2be9b-27c0-8018-8009-057ea7442ff1`) was redrawn from a 6x crop of press photo 22C0211_047. TJX approved it: "Yes, recode it". The sheet comparing real, board and rejected build is `mockups/AmgOneF1/review/v3_vs_real.png` (not committed).
- `mod.rs` recoded to board v3 (commit `a010c06`): ice-blue rail with leaning ticks, OFF and a yellow wedge and pointer, red pill with boxed zone numerals, blue bracket arcs with neighbours and a selector row, red road edges bending with lateral G, fan lines and speed rungs, blue crest, centred left stack, segmented power ring with a yellow arrow, scaled pedal bars, AMG badge plate. `cargo test -p fh6-clusters --lib amg_one_f1`: 16 passed, no warnings.
- `housing.rs`: `AmgOneF1` added to the default-off arm (DESIGN_BAR §2).

- After the pause: merged `origin/main` (4354009, the shared logo-zone fix) into the branch (`45a6930`). The logo plate now follows `LogoZone` (Brand, Name, Both) through `logo_zone` and the kit's `logo::draw`; the separate name plate was removed so the name never shows twice. **This edit is not compiled yet** (no cargo outside the window during the pause).

Not done (next steps, in order):
0. First cargo step after the restart: `cargo test -p fh6-clusters --lib amg_one_f1` to compile the logo-zone edit and the merge.
1. In a Group B cargo window (:10–:19 or :40–:49 UTC), with `CARGO_BUILD_JOBS=2` and `CARGO_TARGET_DIR=E:\fh6-targets\slot-11`: `cargo build --release -p preview-export`, then render through `gpu-lock run` (`preview-export --cluster AmgOneF1`). The v3 code has not been rendered yet.
2. Sheet the real screen (`mockups/AmgOneF1/review/real_screen_x6.png`), the board and the render side by side (`visual-review sheet`) and post it. Check that the glows read as on the board and that every static part stays under 0.20 (`visual-review static`).
3. Write `spec.md` and `README.md` for the v3 look, the matrix row in `docs/TELEMETRY_USAGE_MATRIX.md`, and the goldens.
4. Run `dash_gates`, clippy, fmt and the workspace gate; then the closing review and the six-lead review panel; then merge by AGENTS.md rule 16.

Locks: none held (the Penpot copy `penpot-1` was released at 20:21 UTC).
