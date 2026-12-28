# asset-forge

Reproducible asset pipeline for FH6 WheelDash. It rebuilds everything in `assets/` (textures, flipbooks, glTF cars, logos, fonts), writes the ledger (`assets/ASSETS.md`, `assets/assets.json`) and the review page (`assets/contact-sheet.html`).

## Offline checks

For [cloud dashboard review](../../program/orchestrators/README.md#cloud-dashboard-qualification), use the checked-out branch and its lockfile. With the Rust dependencies cached, run these checks at the workspace root under the build lock. Give concurrent test runs separate temporary directories. One fixture uses the fixed name `forge_remote_look`.

```sh
cargo check --locked --offline -p asset-forge --all-targets
cargo test --locked --offline -p asset-forge cloud::remote::tests -- --test-threads=1
cargo clippy --locked --offline -p asset-forge --all-targets -- -D warnings
```

The filtered tests check file planning and command strings without rendering or contacting a provider. On Unix, the simulated input files must use absolute paths native to the test host. On an LF checkout, use `cargo fmt --check -p fh6-clusters -p asset-forge -- --config newline_style=Unix` for a local comparison. Keep the repository settings and the normal CRLF check on Windows.

## Desktop commands

Use these only in an authorised production checkout. Read [GPU lanes](#gpu-lanes) first. Even `doctor` can start ComfyUI. For recipe names and seeds alone, `texture --list` returns before rendering.

```
cargo run --release -p asset-forge -- texture --list             # list recipes and seeds without starting GPU tools
cargo run --release -p asset-forge -- doctor
cargo run --release -p asset-forge -- build                      # every set
cargo run --release -p asset-forge -- build --set glass          # glass|fluid|scifi|classic|adas|fonts|logos|comfy
cargo run --release -p asset-forge -- build --set fluid --force  # ignore fingerprints
cargo run --release -p asset-forge -- build --only caustic       # jobs whose id contains the text
cargo run --release -p asset-forge -- sheet                      # rewrite ASSETS.md and the contact sheet
```

## How it works

- **Jobs and idempotence.** Each job (for example `glass/plates`) has a fingerprint: the bpy source, the parameters and seed, and a post-processing version. `assets/forge.lock.json` stores the fingerprint of the last good run. `build` skips a job whose fingerprint matches and whose files all exist, so a second `build` does nothing.
- **Blender (bpy as Rust strings).** The repo is Rust only, so each recipe is a `const &str` in `src/recipes/*.rs`. `blender::run` writes `PRELUDE` plus the recipe to `target/asset-forge/blender/<name>.py` (outside git) with a JSON parameter file, and runs `blender.exe -b --factory-startup --python-exit-code 3 -P <script> -- <params.json>`. Scripts print `FORGE-OK` when they finish; the log stays next to the script.
  - Data passes (normals, height, AO) are emission-only renders into 32-bit EXR, read back in Rust. An orthographic top-down camera makes world normals equal tangent-space normals.
  - Beauty renders use Cycles on the GPU (OptiX), OptiX denoise, AgX, Blender's bundled CC0 `studio.exr` and area lights.
  - Loops are exact: displacement samples 4D noise on a closed circle in noise space, so frame N equals frame 0.
  - Tileable materials use integer lattice frequencies and 4D-torus noise; the lit render uses only light at infinity, so it tiles too.
- **ComfyUI.** The [SDXL plate graph](workflows/sdxl_plate.json) is API-format workflow data with `{{placeholders}}`. `comfy.rs` starts the portable server if needed, queues the patched workflow, polls `/history` and downloads through `/view`. SDXL base 1.0 renders 1024², 4x-UltraSharp upscales to 4096²; Rust crushes near-black to `#000` and makes tiles seamless.
- **Rust maths.** Where an equation beats a render: refraction offsets and fresnel masks from the plate normals, lens caustics traced through the plate normals, tileable looping water caustics, void-and-cluster blue noise, Chladni plates, curl noise, the sheen arch, scanline / VFD / phosphor masks, and the vector reticle and road-decal sheets (SVG made in Rust, rasterised with resvg).
- **Logos.** `data/logos.json` pins each brand's source: an official Wikimedia Commons SVG (URL, licence, attribution), or a remade wordmark set in an OFL face from the font pack and outlined to paths. Each brand gets an SVG, a 4096 px full-colour PNG, a 4096 px white mono PNG and a 1024 px dial PNG.
- **Fonts.** Downloaded from github.com/google/fonts at one pinned commit, with each `OFL.txt`; `fonts.json` records weights, variable axes, roles, cap ratios and `tnum` support read from the font tables.

## GPU lanes

The [rented GPU lane closed on 8 December 2026](../../docs/cloud-gpu.md). Codex Cloud review uses the [available tools](../../SKILLS.md#cloud-dashboard-tools) in the current workspace. Do not start a pod, set `FH6_GPU_LANE=cloud` or pass `--lane cloud`. The [original handover](HANDOVER-cloud.md) records the retired implementation.

For desktop production, [the project lock rules](../../SKILLS.md) apply. The [default](src/paths.rs) is the local machine. [Global options](src/main.rs) can override this through `FH6_GPU_LANE` or `--lane`. Check inherited settings before a job.

`--masters <snake_name>` or `FH6_MASTERS` also writes private masters. Check the [destination](src/lane.rs) first. An explicit `FH6_MASTERS_DIR` takes priority over the FH6 drive. Otherwise Asset Forge prefers the FH6 drive (`FH6_DRIVE_DIR` or automatic discovery), then the mounted Drive copy. On the FH6 drive it uses `dashes/<snake_name>/masters/` for existing dashboards and routes other names under `shared/`. Record source hashes and approval evidence. Check rights for marks, models and generated plates separately before any distribution. Keep private paths and masters out of Git.

## Formats (what `fh6-kit` loads)

| Kind | Format | Notes |
|---|---|---|
| Colour | PNG 8-bit sRGB | straight alpha (`alpha` in the ledger says `straight`, `none` or `additive`) |
| Normals, flow, offsets, masks | KTX2 `R8G8B8A8_UNORM`, zstd, full mips | linear; normal mips renormalised |
| Glass normal masters | PNG 16-bit | the brief's master format; the kit currently squashes 16-bit PNG to 8-bit sRGB, so use the KTX2 copy at runtime |
| Flipbooks | atlas, row-major from the top-left | layout in `assets.json` (`flipbook.cols/rows/frames/fps/cell`) |
| Cars | binary glTF | Y up, nose towards +Z, centred, ground at y = 0, ≤ 5k triangles |
| Vectors | SVG | outlined, no font dependency |

## Requirements

Blender 5.3 at `%USERPROFILE%\Documents\Dash_Tools\blender-5.3.0-windows-x64\blender.exe` and ComfyUI portable at `%USERPROFILE%\Documents\Dash_Tools\ComfyUI_windows_portable\` with `sd_xl_base_1.0.safetensors` and `4x-UltraSharp.pth`. Override with `FH6_BLENDER`, `FH6_COMFYUI` and `FH6_COMFYUI_URL`. `doctor` checks for Blender 5.x, the portable Python executable, the expected model sizes and a reachable ComfyUI API. Verify the exact version and input hashes separately. Model files never go in git.

## Adding an asset

Add a job to the set in `src/sets/`: give it a fingerprint, render (Blender recipe, ComfyUI plate or Rust), then call `ctx.image(...)` or `ctx.file(...)` with a `Spec` (set, kind, colour space, alpha, generator, licence, clusters, QA). The ledger row, thumbnail and contact-sheet card follow automatically.
