# CymaticResonanceField assets

Built by `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field` (recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. The sand is not an asset: the cluster computes it from the plate's modes at load.

The plate is machined metal, made by the hero library's procedural lapped and bead finishes; ComfyUI makes the sand macro (an organic surface).

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `sand_macro.png` | dry quartz sand, flat-lit macro, greyscale luminance (sRGB) | 896x896 | 465 KB | comfyui:sdxl (recipe `cymatic_resonance_field_sand_macro_b`, seed 280202, `sd_xl_base_1.0` + `sd_xl_refiner_1.0` at 0.8, dpmpp_2m karras 30 steps, CFG 6, 1024² base with no seam pass and no upscale; box-resized to 896 and reduced to luminance) | CreativeML Open RAIL++-M (SDXL output) | each computed sand grain's brightness and glint; it places no grain. Master `comfyui/cymatic_resonance_field_sand_macro_b_base1024.png` |
| `grains.bin` | where 2,400 grains of each figure lie on the unit disc | 10 figures x 2,400 | 94 KB | the recipe's own solver (`sand.rs`: free-plate modes, I. Grabec's random walk) | own work | the grains that fly at a gear change |

## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/cymatic_resonance_field/`)

Copied by `--masters cymatic_resonance_field`: the Blender outputs into one sub-folder per job, and a `*_preview.png` beside each.

| Master | What it is |
|---|---|

