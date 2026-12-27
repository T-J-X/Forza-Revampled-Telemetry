# CymaticResonanceField assets

Built by `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field` (recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. No picture places a grain: the recipe computes where the sand comes to rest from the plate's modes.

The plate is machined metal, made by the hero library's procedural lapped and bead finishes; ComfyUI's sand macro is a study that nothing draws.

## Runtime files (in git)

| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |
|---|---|---|---|---|---|---|
| `grains.bin` | where 2,400 grains of each figure lie on the unit disc | 10 figures x 2,400 | 94 KB | the recipe's own solver (`sand.rs`: free-plate modes, I. Grabec's random walk) | own work | the grains that fly at a gear change |

## 4K masters (FH6 drive, `dashes/cymatic_resonance_field/masters/`)

The joined plates at 2 px per 4K px, 16 bit, with a `*_preview.png` and a 1:1 sheet; `--masters cymatic_resonance_field` copies the render of each lamp group beside them, one sub-folder per job.

| Master | What it is |
|---|---|
| `comfyui/cymatic_resonance_field_sand_macro_b_base1024.png` | the sand macro, a study (SDXL base and refiner, seed 280202, CreativeML Open RAIL++-M) |
